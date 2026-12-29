//! Scene rewards and shared cash calls, ported from Kino141 `mods/intimacy/src/rewards.rs`.
//!
//! 1. **Shared cash** ([`credit_locked`], [`charge_locked`]): one place for paying or charging the
//!    player. Each call makes the real Wallet transaction, plays the text alert and `[sounds] paid`
//!    (credits), and refreshes the HUD cash counter [`HUD_REFRESH_DELAY_MS`] later, once the
//!    inventory transaction has committed, logging the checked change.
//! 2. **Finished-scene rewards** ([`on_scene_completed`]): the reward decision layer for scenes
//!    without their own money flow (escort jobs, strip-club VIP, Mandy missions and partner trio /
//!    NPC-asked payouts keep their existing VISE flows and are excluded here to avoid double
//!    credits):
//!    - **Jason pays** (`intimacy.jason_pays`): free encounters, Pester dates, flirt pickups, Mandy.
//!    - **Jason's Cut** (`intimacy.pay_tier`): with `jason_pays` off, free encounters pay the player.
//!    - **Relationship:** a finished scene between Jason and Lucia raises the game's
//!      Jason/Lucia relationship score (`intimacy.relationship_boost`) through `Rel_SetScore`.
//!
//! Rewards need at least `min_scene_secs` of scene time, so start/stop spam earns nothing.
//! Script-thread work runs from the `undress` `hook_unlock` pumps under `RVA_NATIVES_LOCK`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

use crate::animation::sounds;
use crate::people::undress;
use crate::runtime::rva::{self, CashAddResult, CashDeductResult, LiveCashSnapshot};

/// The HUD cash counter is refreshed this long after a Wallet transaction (it commits async).
pub const HUD_REFRESH_DELAY_MS: u64 = 450;

#[derive(Clone, Copy, Debug)]
struct HudRefresh {
    tag: &'static str,
    delta_usd: i64,
    op_id: u32,
    before: LiveCashSnapshot,
    at_ms: u64,
}

static HUD_REFRESHES: Mutex<Vec<HudRefresh>> = Mutex::new(Vec::new());
static HUD_REFRESH_PENDING: AtomicBool = AtomicBool::new(false);

fn queue_hud_refresh(r: HudRefresh) {
    if let Ok(mut q) = HUD_REFRESHES.lock() {
        q.push(r);
        HUD_REFRESH_PENDING.store(true, Ordering::Release);
    }
}

/// Cash the player is shown having after `r` (the immediate read can lag the commit).
pub fn balance_after_credit(r: &CashAddResult, usd: u32) -> i64 {
    let usd = i64::from(usd);
    if r.before.is_sp_inv {
        r.after_immediate.sp_96f2.max(r.before.sp_96f2 + usd)
    } else {
        r.after_immediate.total.max(r.before.total + usd)
    }
}

/// A credit that went through: what was added and the balance to show.
#[derive(Clone, Copy, Debug)]
pub struct Credited {
    pub usd: u32,
    pub balance: i64,
}

/// Pays the player `usd` of real Wallet cash: the text alert and `[sounds] paid`, then the HUD
/// refresh after the transaction commits. `None` when the Wallet call failed (logged).
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn credit_locked(usd: u32, tag: &'static str, now_ms: u64) -> Option<Credited> {
    if usd == 0 {
        return None;
    }
    let Some(r) = (unsafe { rva::add_player_cash_locked(usd) }) else {
        tracing::warn!("intimacy[{tag}]: add_player_cash_locked(+${usd}) failed; payout dropped");
        return None;
    };
    rva::play_text_alert_sound();
    sounds::fire(sounds::Event::Paid);
    queue_hud_refresh(HudRefresh {
        tag,
        delta_usd: i64::from(usd),
        op_id: r.op_id,
        before: r.before,
        at_ms: now_ms.saturating_add(HUD_REFRESH_DELAY_MS),
    });
    let balance = balance_after_credit(&r, usd);
    tracing::info!(
        "intimacy[{tag}]: credited +${usd} (op_id=0x{:08X}, cash now ${balance})",
        r.op_id
    );
    Some(Credited { usd, balance })
}

/// Takes up to `usd` from the player's Wallet (never below zero), then refreshes the HUD after the
/// transaction commits. `None` when the Wallet call failed (logged).
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn charge_locked(usd: u32, tag: &'static str, now_ms: u64) -> Option<CashDeductResult> {
    if usd == 0 {
        return None;
    }
    let Some(r) = (unsafe { rva::remove_player_cash_locked(usd) }) else {
        tracing::warn!(
            "intimacy[{tag}]: remove_player_cash_locked(-${usd}) failed; charge dropped"
        );
        return None;
    };
    if r.deducted_usd > 0 {
        queue_hud_refresh(HudRefresh {
            tag,
            delta_usd: -r.deducted_usd,
            op_id: r.op_id,
            before: r.before,
            at_ms: now_ms.saturating_add(HUD_REFRESH_DELAY_MS),
        });
    }
    tracing::info!(
        "intimacy[{tag}]: charged ${} of ${usd} (op_id=0x{:08X})",
        r.deducted_usd,
        r.op_id
    );
    Some(r)
}

/// Refreshes the HUD for every transaction that is due and logs the checked change.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
unsafe fn pump_hud_refreshes_locked(now_ms: u64) {
    let due: Vec<HudRefresh> = {
        let Ok(mut q) = HUD_REFRESHES.lock() else {
            return;
        };
        let (due, keep): (Vec<_>, Vec<_>) = q.drain(..).partition(|r| now_ms >= r.at_ms);
        *q = keep;
        HUD_REFRESH_PENDING.store(!q.is_empty(), Ordering::Release);
        due
    };
    if due.is_empty() || !rva::local_player_ped().is_some_and(rva::is_ped_live) {
        return;
    }
    unsafe { rva::refresh_native_hud_cash_locked() };
    let Some(after) = (unsafe { rva::snapshot_player_cash_locked() }) else {
        return;
    };
    for r in due {
        tracing::info!(
            "intimacy[{}]: verified {:+} $ (op_id=0x{:08X}): Wallet {} -> {} (delta={:+}), total {} -> {} (delta={:+})",
            r.tag,
            r.delta_usd,
            r.op_id,
            r.before.sp_96f2,
            after.sp_96f2,
            after.sp_96f2 - r.before.sp_96f2,
            r.before.total,
            after.total,
            after.total - r.before.total,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Settings / tuning
// ---------------------------------------------------------------------------------------------

static PAY_TIER: AtomicU32 = AtomicU32::new(PayTier::Normal as u32);
static JASON_PAYS: AtomicBool = AtomicBool::new(false);
static MIN_SCENE_SECS: AtomicU32 = AtomicU32::new(10);
static FULL_PAY_SCENE_SECS: AtomicU32 = AtomicU32::new(300);
static RELATIONSHIP_BOOST: AtomicI32 = AtomicI32::new(3);

/// How much Jason makes from a finished free encounter when `intimacy.jason_pays` is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayTier {
    Off = 0,
    Small = 1,
    Normal = 2,
    Generous = 3,
}

impl PayTier {
    pub fn labels() -> Vec<String> {
        vec![
            "Off".to_owned(),
            format!("Small (${}-{})", pay_small().0, pay_small().1),
            format!("Normal (${}-{})", pay_normal().0, pay_normal().1),
            format!("Generous (${}-{})", pay_generous().0, pay_generous().1),
        ]
    }

    fn from_idx(i: usize) -> Self {
        match i {
            0 => Self::Off,
            1 => Self::Small,
            3 => Self::Generous,
            _ => Self::Normal,
        }
    }

    fn range(self) -> (u32, u32) {
        match self {
            Self::Off => (0, 0),
            Self::Small => pay_small(),
            Self::Normal => pay_normal(),
            Self::Generous => pay_generous(),
        }
    }
}

pub fn pay_tier_idx() -> usize {
    PAY_TIER.load(Ordering::Relaxed) as usize
}

pub fn set_pay_tier_idx(i: usize) {
    PAY_TIER.store(PayTier::from_idx(i) as u32, Ordering::Relaxed);
}

pub fn jason_pays() -> bool {
    JASON_PAYS.load(Ordering::Acquire)
}

pub fn set_jason_pays(on: bool) {
    JASON_PAYS.store(on, Ordering::Release);
}

pub fn min_scene_secs() -> i32 {
    MIN_SCENE_SECS.load(Ordering::Acquire) as i32
}

pub fn set_min_scene_secs(v: i32) {
    MIN_SCENE_SECS.store(v.max(0) as u32, Ordering::Release);
}

pub fn full_pay_scene_secs() -> i32 {
    FULL_PAY_SCENE_SECS.load(Ordering::Acquire) as i32
}

pub fn set_full_pay_scene_secs(v: i32) {
    FULL_PAY_SCENE_SECS.store(v.max(1) as u32, Ordering::Release);
}

pub fn relationship_boost() -> i32 {
    RELATIONSHIP_BOOST.load(Ordering::Acquire)
}

pub fn set_relationship_boost(v: i32) {
    RELATIONSHIP_BOOST.store(v.clamp(0, 25), Ordering::Release);
}

const fn pay_small() -> (u32, u32) {
    (20, 60)
}
const fn pay_normal() -> (u32, u32) {
    (50, 150)
}
const fn pay_generous() -> (u32, u32) {
    (120, 300)
}
const fn jason_pay() -> (u32, u32) {
    (60, 250)
}
const fn quick_jason_pay() -> (u32, u32) {
    (10, 50)
}
const fn quick_lucia_pay() -> (u32, u32) {
    (20, 80)
}

// ---------------------------------------------------------------------------------------------
// Finished-scene rewards
// ---------------------------------------------------------------------------------------------

/// What a just-finished scene was (VISE-adapted: flows already handled by
/// `companion::PendingClientCredit`, strip-club tips or escort jobs are marked `paid_or_mission`).
#[derive(Clone, Copy, Debug)]
pub struct Completion {
    /// Scene time (including the finisher), in milliseconds.
    pub scene_ms: u64,
    /// The player is Jason (not Lucia).
    pub player_is_jason: bool,
    /// Bootycall, escort job, strip-club VIP, Mandy mission, partner trio or NPC-asked scene.
    pub paid_or_mission: bool,
    /// The pair was Jason (`actor0`) and Lucia (`actor1`): the relationship gets a boost.
    pub jason_and_lucia: bool,
    /// Started with the Quick Start hotkey.
    pub quick_start: bool,
}

/// Who pays whom after a finished scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Money {
    None,
    /// The player receives this, with this toast title.
    Earn(u32, &'static str),
    /// The player pays this.
    Pay(u32),
}

/// Decides the money for a finished scene (pure; `jitter` is any `u64`).
pub fn scene_money(tier: PayTier, c: &Completion, jitter: u64) -> Money {
    let amount = |range: (u32, u32)| scaled_usd(range, c.scene_ms, jitter);
    let earn = |range, title| match amount(range) {
        0 => Money::None,
        usd => Money::Earn(usd, title),
    };
    // Jason & Lucia: free, except a Quick Start scene, which pays the player a small tip.
    if c.jason_and_lucia {
        return if c.quick_start && !c.paid_or_mission {
            if c.player_is_jason {
                earn(quick_jason_pay(), "JASON'S TIP")
            } else {
                earn(quick_lucia_pay(), "LUCIA'S TIP")
            }
        } else {
            Money::None
        };
    }
    // Quick Start with anyone who has no money flow of their own: a small take for the player.
    if c.quick_start && !c.paid_or_mission {
        return if c.player_is_jason {
            earn(quick_jason_pay(), "JASON'S TIP")
        } else {
            earn(quick_lucia_pay(), "LUCIA'S TIP")
        };
    }
    // Already-paid flows (companion/escort/club/trio/npc-asked) keep their own payouts.
    if c.paid_or_mission {
        return Money::None;
    }
    if !c.player_is_jason {
        return Money::None;
    }
    if jason_pays() {
        return match amount(jason_pay()) {
            0 => Money::None,
            usd => Money::Pay(usd),
        };
    }
    if tier != PayTier::Off {
        return earn(tier.range(), "JASON'S CUT");
    }
    Money::None
}

/// An amount in `(lo, hi)` dollars for `scene_ms` of scene time: `lo` at `min_scene_secs`, rising
/// linearly to `hi` at `full_pay_scene_secs`, ±10% from `jitter` (any `u64`), rounded to $5.
fn scaled_usd((lo, hi): (u32, u32), scene_ms: u64, jitter: u64) -> u32 {
    let min_ms = min_scene_secs().max(0) as u64 * 1000;
    let full_ms = (full_pay_scene_secs().max(0) as u64 * 1000).max(min_ms + 1);
    if hi == 0 || scene_ms < min_ms {
        return 0;
    }
    let span = (full_ms - min_ms) as f32;
    let t = ((scene_ms - min_ms) as f32 / span).clamp(0.0, 1.0);
    let base = lo as f32 + (hi - lo) as f32 * t;
    let wobble = 0.9 + 0.2 * ((jitter % 1001) as f32 / 1000.0);
    let usd = ((base * wobble) / 5.0).round() * 5.0;
    (usd as u32).clamp(lo.saturating_sub(5).max(5), hi + 30)
}

static PENDING_PAY_USD: AtomicU32 = AtomicU32::new(0);
static PENDING_PAY_TITLE: Mutex<&'static str> = Mutex::new("JASON'S CUT");
static PENDING_CHARGE_USD: AtomicU32 = AtomicU32::new(0);
static PENDING_RELATIONSHIP: AtomicI32 = AtomicI32::new(0);

/// Queues the rewards for a finished scene (called from `stop_scene` on a user exit).
pub fn on_scene_completed(c: Completion, now_ms: u64) {
    if c.scene_ms < min_scene_secs().max(0) as u64 * 1000 {
        tracing::info!(
            "intimacy[rewards]: scene lasted {} s (< {} s) -> no rewards",
            c.scene_ms / 1000,
            min_scene_secs()
        );
        return;
    }
    let tier = PayTier::from_idx(pay_tier_idx());
    match scene_money(tier, &c, now_ms ^ c.scene_ms.rotate_left(17)) {
        Money::Earn(usd, title) => {
            if let Ok(mut t) = PENDING_PAY_TITLE.lock() {
                *t = title;
            }
            PENDING_PAY_USD.fetch_add(usd, Ordering::AcqRel);
            tracing::info!(
                "intimacy[rewards]: queued +${usd} ({title}, {} s scene)",
                c.scene_ms / 1000
            );
        }
        Money::Pay(usd) => {
            PENDING_CHARGE_USD.fetch_add(usd, Ordering::AcqRel);
            tracing::info!(
                "intimacy[rewards]: queued -${usd} (Jason pays her, {} s scene)",
                c.scene_ms / 1000
            );
        }
        Money::None => tracing::info!("intimacy[rewards]: no money for this scene ({c:?})"),
    }
    let points = relationship_boost();
    if c.jason_and_lucia && points > 0 {
        PENDING_RELATIONSHIP.fetch_add(points, Ordering::AcqRel);
        tracing::info!("intimacy[rewards]: queued Jason/Lucia relationship +{points}");
    }
}

/// Script-thread work is pending: a payout, a charge, a relationship boost or a HUD refresh.
pub fn has_script_work() -> bool {
    PENDING_PAY_USD.load(Ordering::Acquire) != 0
        || PENDING_CHARGE_USD.load(Ordering::Acquire) != 0
        || PENDING_RELATIONSHIP.load(Ordering::Acquire) != 0
        || HUD_REFRESH_PENDING.load(Ordering::Acquire)
}

/// Credits/charges the finished-scene money, applies the relationship boost, refreshes the HUD.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let usd = PENDING_PAY_USD.swap(0, Ordering::AcqRel);
    if usd != 0 {
        if let Some(c) = unsafe { credit_locked(usd, "rewards", now_ms) } {
            let title = PENDING_PAY_TITLE.lock().map_or("PAID", |t| *t);
            undress::request_toast(title, &format!("+${} (Cash: ${})", c.usd, c.balance), 3.5);
        }
    }

    let owed = PENDING_CHARGE_USD.swap(0, Ordering::AcqRel);
    if owed != 0 {
        match unsafe { charge_locked(owed, "rewards", now_ms) } {
            Some(r) if r.deducted_usd > 0 => {
                undress::request_toast("PAID HER", &format!("-${}", r.deducted_usd), 3.5)
            }
            Some(_) => {
                undress::request_toast("PAID HER", "Wallet empty - she left unpaid", 3.5);
                tracing::info!("intimacy[rewards]: Jason owed ${owed} but the Wallet is empty");
            }
            None => {}
        }
    }

    let points = PENDING_RELATIONSHIP.swap(0, Ordering::AcqRel);
    if points != 0 {
        match unsafe { rva::boost_relationship_locked(points) } {
            Some((before, after)) if after > before => {
                undress::request_toast(
                    "RELATIONSHIP",
                    &format!("Jason & Lucia +{} ({after})", after - before),
                    3.5,
                );
                tracing::info!("intimacy[rewards]: relationship {before} -> {after}");
            }
            Some((before, _)) => {
                tracing::info!("intimacy[rewards]: relationship already at its cap ({before})")
            }
            None => tracing::warn!(
                "intimacy[rewards]: relationship boost +{points} unavailable; dropped"
            ),
        }
    }

    if HUD_REFRESH_PENDING.load(Ordering::Acquire) {
        unsafe { pump_hud_refreshes_locked(now_ms) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn completion(player_is_jason: bool) -> Completion {
        Completion {
            scene_ms: 120_000,
            player_is_jason,
            paid_or_mission: false,
            jason_and_lucia: false,
            quick_start: false,
        }
    }

    #[test]
    fn payout_scales_with_scene_time_and_respects_tiers() {
        let min_ms = 10_000;
        let full_ms = 300_000;
        assert_eq!(scaled_usd(pay_normal(), min_ms - 1, 0), 0);
        assert_eq!(scaled_usd((0, 0), full_ms, 0), 0);
        let short = scaled_usd(pay_normal(), min_ms, 500);
        let long = scaled_usd(pay_normal(), full_ms * 3, 500);
        assert_eq!((short, long), (50, 150));
        for j in [0, 250, 999, 12345] {
            let v = scaled_usd(pay_small(), 120_000, j);
            assert!((15..=90).contains(&v) && v % 5 == 0, "{v}");
            let g = scaled_usd(pay_generous(), full_ms, j);
            assert!((110..=330).contains(&g), "{g}");
        }
    }

    #[test]
    fn jasons_cut_and_jason_pays_are_mutually_exclusive() {
        set_jason_pays(false);
        assert!(matches!(
            scene_money(PayTier::Normal, &completion(true), 7),
            Money::Earn(_, "JASON'S CUT")
        ));
        assert_eq!(scene_money(PayTier::Off, &completion(true), 7), Money::None);
        set_jason_pays(true);
        assert!(matches!(
            scene_money(PayTier::Normal, &completion(true), 7),
            Money::Pay(_)
        ));
        set_jason_pays(false);
    }

    #[test]
    fn paid_flows_and_lucia_are_untouched_and_quick_start_tips() {
        let paid = Completion {
            paid_or_mission: true,
            ..completion(true)
        };
        assert_eq!(scene_money(PayTier::Normal, &paid, 7), Money::None);
        assert_eq!(
            scene_money(PayTier::Normal, &completion(false), 7),
            Money::None
        );
        let q = Completion {
            quick_start: true,
            ..completion(true)
        };
        assert!(matches!(
            scene_money(PayTier::Off, &q, 7),
            Money::Earn(_, "JASON'S TIP")
        ));
        let jl = Completion {
            jason_and_lucia: true,
            ..completion(true)
        };
        assert_eq!(scene_money(PayTier::Off, &jl, 7), Money::None);
    }

    #[test]
    fn shown_balance_never_lags_the_credit() {
        let snap = |sp: i64, total: i64| LiveCashSnapshot {
            total,
            is_sp_inv: true,
            sp_96f2: sp,
        };
        let r = CashAddResult {
            before: snap(100, 100),
            after_immediate: snap(100, 100),
            op_id: 1,
        };
        assert_eq!(balance_after_credit(&r, 50), 150);
        let r = CashAddResult {
            after_immediate: snap(150, 150),
            ..r
        };
        assert_eq!(balance_after_credit(&r, 50), 150);
        let r = CashAddResult {
            before: LiveCashSnapshot {
                is_sp_inv: false,
                ..snap(0, 400)
            },
            after_immediate: snap(0, 400),
            ..r
        };
        assert_eq!(balance_after_credit(&r, 50), 450);
    }
}
