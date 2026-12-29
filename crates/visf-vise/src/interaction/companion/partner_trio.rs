//! Partner threesome (ported from Kino141/main `mods/intimacy/src/partner_trio.rs`):
//! with your partner (Lucia when you play Jason, Jason when you play Lucia) standing close by on
//! foot, a flirted / Pester / Fappages follower's Spend Time offers Trio, and Trio plays the
//! existing trio packs with the partner as the second guest (`threesome_mff` / `threesome_mmf`).
//! After a finished threesome the guest pays the player (Mod Settings > Threesome).

use std::sync::Mutex;

use super::GuestId;
use crate::runtime::rva::{
    JASON_MODEL_KEY, LUCIA_MODEL_KEY, entity_handle, entity_world_pos, for_each_live_ped,
    is_jason_ped, is_lucia_ped, is_ped_dead_or_dying, is_ped_live, local_player_ped,
    ped_current_vehicle,
};
use crate::util::math::Vec3;

/// The partner may stand this much higher or lower than the player.
const MAX_DZ_M: f32 = 2.2;
/// The ped pool is walked at most this often; in between the found partner is re-checked.
const SCAN_MS: u64 = 250;

/// `(last scan ms, ped, handle)` of the partner found by the last scan (`ped == 0`: none).
static FOUND: Mutex<(u64, usize, u32)> = Mutex::new((0, 0, 0));

/// Mod Settings > Threesome > Partner Threesome.
pub(super) fn enabled() -> bool {
    ENABLED.load(std::sync::atomic::Ordering::Acquire)
}

pub(super) static ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub(super) fn set_enabled(on: bool) {
    ENABLED.store(on, std::sync::atomic::Ordering::Release);
}

/// Pay range for the trio guest, by player protagonist. `(min, max)` USD; `(0, 0)` = off.
fn pay_range(player_is_jason: bool) -> (u32, u32) {
    if player_is_jason {
        (
            JASON_PAY_MIN.load(std::sync::atomic::Ordering::Acquire),
            JASON_PAY_MAX.load(std::sync::atomic::Ordering::Acquire),
        )
    } else {
        (
            LUCIA_PAY_MIN.load(std::sync::atomic::Ordering::Acquire),
            LUCIA_PAY_MAX.load(std::sync::atomic::Ordering::Acquire),
        )
    }
}

pub(super) static JASON_PAY_MIN: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(200);
pub(super) static JASON_PAY_MAX: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(500);
pub(super) static LUCIA_PAY_MIN: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(200);
pub(super) static LUCIA_PAY_MAX: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(500);

/// `ped` is the other lead for a player who is Jason (`player_is_jason`) or Lucia.
fn is_partner(ped: usize, player_is_jason: bool) -> bool {
    if player_is_jason {
        is_lucia_ped(ped)
    } else {
        is_jason_ped(ped)
    }
}

/// `ped` stands within `max_m` of `pos`, on foot and alive.
fn usable(ped: usize, pos: Vec3, max_m: f32) -> bool {
    is_ped_live(ped)
        && !is_ped_dead_or_dying(ped)
        && ped_current_vehicle(ped).is_none()
        && entity_world_pos(ped)
            .is_some_and(|p| p.dist(pos) <= max_m && (p.z - pos.z).abs() <= MAX_DZ_M)
}

/// Your partner as a trio guest, when the switch is on and they stand within `max_m` of the
/// player (`player` at `pos`) on foot.
pub(super) fn guest(player: usize, pos: Vec3, max_m: f32) -> Option<GuestId> {
    if !enabled() {
        return None;
    }
    let player_is_jason = is_jason_ped(player);
    if !player_is_jason && !is_lucia_ped(player) {
        return None;
    }
    let now = crate::now_ms();
    let mut found = FOUND.lock().ok()?;
    let (scanned, ped, handle) = *found;
    let still = ped != 0
        && entity_handle(ped) == Some(handle)
        && is_partner(ped, player_is_jason)
        && usable(ped, pos, max_m);
    if !still && now.saturating_sub(scanned) >= SCAN_MS {
        let mut best = (f32::MAX, 0usize);
        for_each_live_ped(player, |p, ppos, _| {
            let d = ppos.dist(pos);
            if d < best.0 && is_partner(p, player_is_jason) && usable(p, pos, max_m) {
                best = (d, p);
            }
        });
        *found = (
            now,
            best.1,
            if best.1 == 0 {
                0
            } else {
                entity_handle(best.1).unwrap_or(0)
            },
        );
    } else if !still {
        return None;
    }
    let (_, ped, handle) = *found;
    if ped == 0 || handle == 0 {
        return None;
    }
    let male = !player_is_jason;
    Some(GuestId {
        ped,
        handle,
        key: if male {
            JASON_MODEL_KEY
        } else {
            LUCIA_MODEL_KEY
        },
        male,
        name: if male { "Jason" } else { "Lucia" },
    })
}

/// The trio's second guest `ped` is the partner (a lead who is not the player).
pub(super) fn is_partner_guest(ped: usize) -> bool {
    ped != 0 && local_player_ped() != Some(ped) && (is_jason_ped(ped) || is_lucia_ped(ped))
}

/// Pay amount for a finished partner threesome, scaled by scene time and jittered within range.
/// `(0, "")` means the payout is off.
pub(super) fn payout(player_is_jason: bool, scene_ms: u64, jitter: u64) -> (u32, &'static str) {
    let (lo, hi) = pay_range(player_is_jason);
    if hi == 0 || hi < lo {
        return (0, "");
    }
    // Scale by scene time around a 120 s reference, clamp to [lo, hi].
    let scale = (scene_ms as f64 / 120_000.0).clamp(0.75, 1.35);
    let mid = (lo as f64 + hi as f64) * 0.5 * scale;
    let span = (hi - lo) as f64 * 0.5;
    let j = ((jitter % 1001) as f64 / 1000.0) * 2.0 - 1.0;
    let amount = (mid + j * span).round().clamp(lo as f64, hi as f64) as u32;
    let title = if player_is_jason {
        "SHE PAID YOU BOTH"
    } else {
        "HE PAID YOU BOTH"
    };
    (amount, title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payout_respects_range_and_off() {
        let (amt, title) = payout(true, 120_000, 500);
        assert!((200..=500).contains(&amt));
        assert_eq!(title, "SHE PAID YOU BOTH");
        assert_eq!(payout(false, 120_000, 500).1, "HE PAID YOU BOTH");
        JASON_PAY_MIN.store(0, std::sync::atomic::Ordering::Relaxed);
        JASON_PAY_MAX.store(0, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(payout(true, 120_000, 500).0, 0);
        JASON_PAY_MIN.store(200, std::sync::atomic::Ordering::Relaxed);
        JASON_PAY_MAX.store(500, std::sync::atomic::Ordering::Relaxed);
    }
}
