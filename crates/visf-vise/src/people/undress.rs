//! Completely standalone per-ped clothing strip, Mandy nude-piece injection, re-dress guard,
//! and clean exit restoration for the VISE plugin (zero dependency on `larp-mods/src/undress.rs`).
//!
//! Runs directly on the game's script thread by detouring `RVA_UNLOCK` (`0x04D9_DAB0`) when the
//! mutex argument equals `base + RVA_NATIVES_LOCK` (`0x0AAD_44E0`) — meaning the script thread
//! STILL holds `RVA_NATIVES_LOCK` at that exact instant, with zero conflict against `undress_log`
//! (which hooks `RVA_LOCK`).
//!
//! Verified nude piece IDs (`council/undress/helper-B.md` & `packs.rpf@3a60010`):
//! - Jason (`mr1`, `0xb2dbf11f`): already carries male genitals (`0x7d49e472`) underneath his clothes.
//! - Mandy (`fr1`, `0xde172cc1`): carries NO nude pieces in her actor file — we explicitly add:
//!   - Mandy-tone-matched nipples: `0x768f_20fb` (slot `0x560b_fb65`, `BODYNIPPLES`)
//!   - Shared `fr1` female genitals: `0x5ba5_864b` (slot `0xc8bc_4e01`)
//!   - Shared `fr1` pubic hair: `0x1058_a252` (slot `0xa228_cc57`)
//!   and remove those added pieces + re-add every stripped clothing piece cleanly on scene exit.

use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::CString;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use crate::animation::pack::StripLevel;
use crate::runtime::rva::{
    RVA_COMP_MUL, RVA_COMP_POOL, RVA_COMP_TABLE, RVA_LOCK, RVA_NATIVES_LOCK,
    RVA_PED_COMP_IS_REQ_MODE, RVA_PED_POOL, RVA_UNLOCK, base, clear_ped_tasks_immediately_locked,
    clear_ped_tasks_immediately_real_locked, entity_world_pos, for_each_live_object,
    freeze_entity_locked, freeze_vehicle_locked, is_jason_ped, is_lucia_ped, is_mandy_ped,
    is_object_live, is_ped_live, is_valid_ptr, item_def_exists, ped_model_key64, ped_model_number,
    rd, set_entity_collision_locked, set_entity_coords_locked, set_object_visible_locked,
};
use crate::util::math::{Vec3, unpack_world_pos};

// Verified atomic clothing-request RVAs (1.0.2.1, exact sequence of `0x143850c10`:
// `req_alloc -> req_init -> req_attach -> req_remove* -> req_add* -> req_submit`).
const RVA_GET_PED_COMP: usize = 0x00FE_83B0;
const RVA_GET_PED_FLAGS: usize = 0x04EF_6280;
const RVA_GET_REQ_INFO: usize = 0x04E5_9150;
const RVA_REQ_ALLOC: usize = 0x01AD_8D40;
const RVA_REQ_INIT: usize = 0x01AA_B2B0;
const RVA_REQ_ATTACH: usize = 0x01AD_8A60;
const RVA_REQ_REMOVE: usize = 0x0277_7040;
const RVA_REQ_ADD: usize = 0x01D8_E120;
const RVA_REQ_SUBMIT: usize = 0x0279_93D0;
const RVA_ITEM_DEF: usize = 0x0006_5FB0;
const RVA_CLOTH_LOCK: usize = 0x0789_5AB8;
const RVA_GET_NUDE_TOKEN: usize = 0x03E4_9960;
const RVA_WHITELIST_ADD: usize = 0x0277_6A40;
const GET_NUDE_TOKEN_ENTRY: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xD6, 0x89, 0xCA, 0x44,
];
const WHITELIST_ADD_ENTRY: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48,
];
const RVA_CB1_INVOKE: usize = 0x0279_9230;
const RVA_CB1_COPY: usize = 0x0236_C450;
const RVA_CB2_INVOKE: usize = 0x0279_9220;
const RVA_CB2_COPY: usize = 0x013B_41F0;
const RVA_CB_NOOP: usize = 0x0000_4380;

pub static ORIG_EVERY_FRAME_STREAM: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_PED_SET_MATRIX: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_ENTITY_SET_POSITION: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_CAN_PED_BE_DELETED: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_QUEUE_DESTROY_ENTITY: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_DESTROY_PED: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_DESTROY_VEHICLE: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_REQ_APPLY: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_APPLY_OUTFIT: AtomicUsize = AtomicUsize::new(0);
static HAS_WORK: AtomicBool = AtomicBool::new(false);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OutfitPreload {
    ped: usize,
    handle: u32,
    male: bool,
    stage: bool,
}

static OUTFIT_PRELOADS: Mutex<std::collections::VecDeque<OutfitPreload>> =
    Mutex::new(std::collections::VecDeque::new());
static OUTFIT_PRELOAD_PENDING: AtomicBool = AtomicBool::new(false);

fn enqueue_outfit_preload(
    queue: &mut std::collections::VecDeque<OutfitPreload>,
    job: OutfitPreload,
) {
    if let Some(index) = queue.iter().position(|pending| {
        pending.ped == job.ped && pending.handle == job.handle && pending.male == job.male
    }) {
        if !job.stage || queue[index].stage {
            return;
        }
        queue.remove(index);
    }
    if job.stage {
        let index = queue
            .iter()
            .position(|pending| !pending.stage)
            .unwrap_or(queue.len());
        queue.insert(index, job);
    } else {
        queue.push_back(job);
    }
}

fn queue_outfit_preload(ped: usize, male: bool, stage: bool) {
    let Some(handle) = crate::runtime::rva::entity_handle(ped) else {
        return;
    };
    let job = OutfitPreload {
        ped,
        handle,
        male,
        stage,
    };
    let Ok(mut queue) = OUTFIT_PRELOADS.lock() else {
        tracing::error!("intimacy[stream]: outfit preload queue mutex poisoned");
        return;
    };
    enqueue_outfit_preload(&mut queue, job);
    OUTFIT_PRELOAD_PENDING.store(true, Ordering::Release);
}

fn next_outfit_preload() -> Option<OutfitPreload> {
    let mut queue = OUTFIT_PRELOADS.lock().ok()?;
    let job = queue.pop_front();
    OUTFIT_PRELOAD_PENDING.store(!queue.is_empty(), Ordering::Release);
    job
}

/// Tracks the last `(model_number << 32) | genitals_item` signature whose nude packs were preloaded,
/// so both `CPedPool` slot reuse across different escorts AND shared-model Pester dates with different
/// skin tones (e.g. `a_m_x_aa_activewear_sport_mixed_mid_00` Black vs Latino) NEVER skip preloading.
static LAST_PRELOADED_FEMALE_SIG: AtomicU64 = AtomicU64::new(u64::MAX);
static LAST_PRELOADED_MALE_SIG: AtomicU64 = AtomicU64::new(u64::MAX);
static LAST_PRELOADED_MALE_MS: AtomicU64 = AtomicU64::new(0);
static PRELOAD_LOOK_PENDING: AtomicBool = AtomicBool::new(false);
static NEXT_PRELOAD_LOOK_ID: AtomicU64 = AtomicU64::new(1);
/// `(request_id, model_idx, look12, active_load)` — `active_load=true` submits `RVA_LOAD_LOOK`
/// (async flag 1) from the frame-boundary stream hook when the look is not resident yet, instead
/// of only polling `has_look_loaded`. Essential for freshly spawned street clients: the game only
/// pins their default look when it is already resident, so a residency-only check times out and
/// `CreatePedDirect` falls back to a stock look with no visible drawable.
static PRELOAD_LOOK: Mutex<VecDeque<(u64, u32, [u8; 12], bool)>> = Mutex::new(VecDeque::new());
static PRELOAD_LOOK_DONE: Mutex<VecDeque<(u64, u32, [u8; 12], bool)>> = Mutex::new(VecDeque::new());
static LAST_STEP_MS: AtomicU64 = AtomicU64::new(0);
static LAST_KEEP_MS: AtomicU64 = AtomicU64::new(0);
static LAST_LOCK_KEEP_MS: AtomicU64 = AtomicU64::new(0);
static RESTORE_DIAGNOSTICS: Mutex<Vec<(usize, u64)>> = Mutex::new(Vec::new());

/// Active locked scene actor `CPed*` pointers whose external `CPed::SetMatrix` (`0x14506E300`) and
/// `CEntity::SetPosition` (`0x1452AE150`) overwrites are blocked unless `ALLOW_LOCKED_MOVE` is set.
static LOCKED_POS_PEDS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static BLOCKED_POS_WRITES: AtomicU64 = AtomicU64::new(0);
/// Active non-player VISF scene/modal partner `CPed*` pointers protected from ambient
/// `CPedPopulation` / scenario recycling (`CanPedBeDeleted` `0x1450C1070` and
/// `CEntity::QueueDestroy` `0x1409EA7E0`) so nudist-beach & street scenario NPCs never despawn
/// mid-scene without leaking permanent mission-entity slots.
static PROTECTED_SCENE_PEDS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static PROTECTED_ESCORT_PED: AtomicUsize = AtomicUsize::new(0);
static PROTECTED_ESCORT_VEH: AtomicUsize = AtomicUsize::new(0);
static PROTECTED_COMPANION_PED: AtomicUsize = AtomicUsize::new(0);
static BLOCKED_CAN_DELETE: AtomicU64 = AtomicU64::new(0);
static BLOCKED_QUEUE_DESTROY: AtomicU64 = AtomicU64::new(0);
static BLOCKED_DESTROY_PED: AtomicU64 = AtomicU64::new(0);
static BLOCKED_DESTROY_VEHICLE: AtomicU64 = AtomicU64::new(0);
/// Active stripped scene actor `CPed*` pointers whose unauthorized external `APPLY_OUTFIT`
/// (`0x142778520`) re-dresses (such as the game's companion-protagonist outfit script re-applying
/// tank top + denim shorts + necklace onto stripped NPC Lucia every ~300 ms) are rejected cleanly
/// while our own `put_pieces_atomic_locked` requests (`OUR_CLOTH_REQS` -> `hook_req_apply`) pass.
static OUTFIT_LOCKED_PEDS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static BLOCKED_OUTFIT_APPLIES: AtomicU64 = AtomicU64::new(0);
static OUR_CLOTH_REQS: Mutex<Vec<(usize, u32, u64)>> = Mutex::new(Vec::new());
static DEGRADED_GUARD_LOGGED: AtomicBool = AtomicBool::new(false);
/// In coexistence mode a foreign dress gate (Modmee) may apply its look/body/skin to a stripped
/// actor. Let that through, then force an immediate keep-stripped re-assertion so the actor's
/// Modmee body/skin survive while clothing pieces are removed again.
static COEXIST_LOOK_APPLIES: AtomicU64 = AtomicU64::new(0);
static COEXIST_REDRESS_PED: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static IN_HOOK: Cell<bool> = const { Cell::new(false) };
    static IN_STREAM_HOOK: Cell<bool> = const { Cell::new(false) };
    static ALLOW_LOCKED_MOVE: Cell<bool> = const { Cell::new(false) };
    static ALLOW_OUTFIT_APPLY: Cell<bool> = const { Cell::new(false) };
}

/// Post-resume warp watch (diagnostics only): logs any single-call jump > 1.5m on Mandy within 3s of resume.
static POST_RESUME_WATCH_PED: AtomicUsize = AtomicUsize::new(0);
static POST_RESUME_WATCH_UNTIL_MS: AtomicU64 = AtomicU64::new(0);

/// Arms a temporary post-resume position-jump diagnostic watch on `ped` (no blocking; read-only log).
pub fn arm_post_resume_warp_watch(ped: usize, duration_ms: u64) {
    if ped == 0 {
        return;
    }
    POST_RESUME_WATCH_PED.store(ped, Ordering::Release);
    POST_RESUME_WATCH_UNTIL_MS.store(
        crate::now_ms().saturating_add(duration_ms),
        Ordering::Release,
    );
}

fn add_locked_pos_ped(ped: usize) {
    if ped == 0 {
        return;
    }
    for slot in &LOCKED_POS_PEDS {
        if slot.load(Ordering::Acquire) == ped
            || slot
                .compare_exchange(0, ped, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        {
            return;
        }
    }
}

pub fn clear_locked_pos_ped(ped: usize) {
    if ped == 0 {
        return;
    }
    for slot in &LOCKED_POS_PEDS {
        let _ = slot.compare_exchange(ped, 0, Ordering::AcqRel, Ordering::Acquire);
    }
}

pub fn clear_all_locked_pos_peds() {
    for slot in &LOCKED_POS_PEDS {
        slot.store(0, Ordering::Release);
    }
}

fn set_protected_scene_peds(a0: usize, a1: usize, a2: usize) {
    let player = crate::runtime::rva::local_player_ped().unwrap_or(0);
    let p0 = if a0 != 0 && a0 != player { a0 } else { 0 };
    let p1 = if a1 != 0 && a1 != player && a1 != p0 {
        a1
    } else {
        0
    };
    PROTECTED_SCENE_PEDS[0].store(p0, Ordering::Release);
    PROTECTED_SCENE_PEDS[1].store(p1, Ordering::Release);
    PROTECTED_SCENE_PEDS[2].store(if a2 != player { a2 } else { 0 }, Ordering::Release);
    BLOCKED_CAN_DELETE.store(0, Ordering::Relaxed);
    BLOCKED_QUEUE_DESTROY.store(0, Ordering::Relaxed);
    BLOCKED_DESTROY_PED.store(0, Ordering::Relaxed);
    BLOCKED_DESTROY_VEHICLE.store(0, Ordering::Relaxed);
}

fn clear_protected_scene_ped(ped: usize) {
    if ped == 0 {
        return;
    }
    for slot in &PROTECTED_SCENE_PEDS {
        let _ = slot.compare_exchange(ped, 0, Ordering::AcqRel, Ordering::Acquire);
    }
}

pub fn clear_all_protected_scene_peds() {
    for slot in &PROTECTED_SCENE_PEDS {
        slot.store(0, Ordering::Release);
    }
}

pub fn set_protected_escort_entities(ped: usize, veh: usize) {
    let player = crate::runtime::rva::local_player_ped().unwrap_or(0);
    PROTECTED_ESCORT_PED.store(
        if ped != 0 && ped != player { ped } else { 0 },
        Ordering::Release,
    );
    PROTECTED_ESCORT_VEH.store(veh, Ordering::Release);
}

pub fn clear_protected_escort_entities() {
    PROTECTED_ESCORT_PED.store(0, Ordering::Release);
    PROTECTED_ESCORT_VEH.store(0, Ordering::Release);
}

/// Protects a live recruited world ped (club or street woman adopted by `companion.rs` or mid-flirt)
/// from ambient `CPedPopulation` / interior-exit recycling across `CanPedBeDeleted`,
/// `CEntity::QueueDestroy`, and `DestroyPed`. Pass `0` to clear protection on dismissal.
pub fn set_protected_companion_ped(ped: usize) {
    let player = crate::runtime::rva::local_player_ped().unwrap_or(0);
    PROTECTED_COMPANION_PED.store(
        if ped != 0 && ped != player { ped } else { 0 },
        Ordering::Release,
    );
}

#[inline]
fn is_protected_scene_ped(ped: usize) -> bool {
    ped != 0
        && (PROTECTED_SCENE_PEDS
            .iter()
            .any(|p| p.load(Ordering::Acquire) == ped)
            || PROTECTED_ESCORT_PED.load(Ordering::Acquire) == ped
            || PROTECTED_ESCORT_VEH.load(Ordering::Acquire) == ped
            || PROTECTED_COMPANION_PED.load(Ordering::Acquire) == ped)
}

pub fn despawn_block_counts() -> (u64, u64, u64, u64) {
    (
        BLOCKED_CAN_DELETE.load(Ordering::Relaxed),
        BLOCKED_QUEUE_DESTROY.load(Ordering::Relaxed),
        BLOCKED_DESTROY_PED.load(Ordering::Relaxed),
        BLOCKED_DESTROY_VEHICLE.load(Ordering::Relaxed),
    )
}

pub fn reset_pos_block_count() {
    BLOCKED_POS_WRITES.store(0, Ordering::Relaxed);
}

pub fn pos_block_count() -> u64 {
    BLOCKED_POS_WRITES.load(Ordering::Relaxed)
}

#[inline]
fn is_locked_pos_ped(ped: usize) -> bool {
    if ped == 0 {
        return false;
    }
    LOCKED_POS_PEDS
        .iter()
        .any(|p| p.load(Ordering::Acquire) == ped)
}

/// Public check for whether `ped` is currently position-locked (`EntityCmd::Lock` executed at `tid == 0`).
pub fn is_ped_pos_locked(ped: usize) -> bool {
    is_locked_pos_ped(ped)
}

fn with_allowed_locked_move<R>(f: impl FnOnce() -> R) -> R {
    struct Guard(bool);
    impl Drop for Guard {
        fn drop(&mut self) {
            ALLOW_LOCKED_MOVE.with(|c| c.set(self.0));
        }
    }
    let prev = ALLOW_LOCKED_MOVE.with(|c| c.replace(true));
    let _g = Guard(prev);
    f()
}

fn with_allowed_outfit_apply<R>(f: impl FnOnce() -> R) -> R {
    struct Guard(bool);
    impl Drop for Guard {
        fn drop(&mut self) {
            ALLOW_OUTFIT_APPLY.with(|c| c.set(self.0));
        }
    }
    let prev = ALLOW_OUTFIT_APPLY.with(|c| c.replace(true));
    let _g = Guard(prev);
    f()
}

pub(crate) fn add_outfit_locked_ped(ped: usize) {
    if ped == 0 {
        return;
    }
    if is_outfit_locked_ped(ped) {
        return;
    }
    for slot in &OUTFIT_LOCKED_PEDS {
        let old = slot.load(Ordering::Acquire);
        if (old == 0 || !is_ped_live(old))
            && slot
                .compare_exchange(old, ped, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        {
            return;
        }
    }
}

fn clear_outfit_locked_ped(ped: usize) {
    if ped == 0 {
        return;
    }
    for slot in &OUTFIT_LOCKED_PEDS {
        let _ = slot.compare_exchange(ped, 0, Ordering::AcqRel, Ordering::Acquire);
    }
}

/// Releases the ownership lock when an outfit scope exits without a baseline to restore.
pub(crate) fn clear_scope_lock(ped: usize) {
    clear_outfit_locked_ped(ped);
}

pub(crate) fn clear_all_outfit_locked_peds() {
    for slot in &OUTFIT_LOCKED_PEDS {
        slot.store(0, Ordering::Release);
    }
    BLOCKED_OUTFIT_APPLIES.store(0, Ordering::Relaxed);
    COEXIST_REDRESS_PED.store(0, Ordering::Release);
}

/// Standalone: reject every foreign re-dress. Coexistence: allow a foreign dress gate's look
/// through and rely on immediate keep-stripped re-assertion instead.
#[inline]
fn outfit_apply_coexist_allow(locked: bool, ours: bool, coexist: bool) -> bool {
    locked && !ours && coexist
}

#[inline]
fn is_outfit_locked_ped(ped: usize) -> bool {
    ped != 0
        && OUTFIT_LOCKED_PEDS
            .iter()
            .any(|p| p.load(Ordering::Acquire) == ped)
}

fn register_our_cloth_req(ped: usize, req_id: u32, now_ms: u64) {
    if let Ok(mut list) = OUR_CLOTH_REQS.lock() {
        list.retain(|&(_, _, t)| now_ms.saturating_sub(t) < 15_000);
        if list.len() >= 32 {
            list.remove(0);
        }
        if !list.iter().any(|&(p, id, _)| p == ped && id == req_id) {
            list.push((ped, req_id, now_ms));
        }
    }
}

fn take_our_cloth_req(ped: usize, req_id: u32) -> bool {
    let Ok(mut list) = OUR_CLOTH_REQS.lock() else {
        return false;
    };
    if let Some(pos) = list.iter().position(|&(p, id, _)| p == ped && id == req_id) {
        list.remove(pos);
        true
    } else {
        false
    }
}

fn has_pending_our_cloth_req(ped: usize) -> bool {
    let now_ms = crate::now_ms();
    let Ok(mut list) = OUR_CLOTH_REQS.lock() else {
        return true;
    };
    list.retain(|&(_, _, registered_ms)| now_ms.saturating_sub(registered_ms) < 15_000);
    list.iter()
        .any(|&(registered_ped, _, _)| registered_ped == ped)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub item: u32,
    pub variant: u32,
    pub slot: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FemaleNudeProfile {
    pub nipples: u32,
    pub areolas: u32,
    pub stage_skin: u32,
    pub genitals: u32,
    pub genitals_variant: u32,
    pub pubic_hair: u32,
    pub is_mandy: bool,
}

impl FemaleNudeProfile {
    pub const fn mandy() -> Self {
        Self {
            nipples: ITEM_MANDY_NIPPLES,
            areolas: 0,
            stage_skin: 0,
            genitals: ITEM_MANDY_GENITALS,
            genitals_variant: BASE_VARIANT,
            pubic_hair: 0,
            is_mandy: true,
        }
    }

    pub const fn lucia_default() -> Self {
        Self {
            nipples: ITEM_FR1_NIPPLES,
            areolas: 0,
            stage_skin: 0,
            genitals: ITEM_FR1_GENITALS,
            genitals_variant: BASE_VARIANT,
            pubic_hair: ITEM_FR1_PUBIC_HAIR,
            is_mandy: false,
        }
    }

    pub const fn stripper(nipples: u32, areolas: u32, stage_skin: u32, genitals: u32) -> Self {
        // Verified against `packs.rpf@123e010`, `@42a1010`, and `@63b7010`:
        // - `@123e010` nude looks wear `v2` (`0x9D90_363B`) for Light Cau (`0x1ee1_efb2`), Deep Brown
        //   (`0xcda1_a082`), and Fair Asian (`0xf4e0_c036`), and `v4` (`0xC152_FDC0`) for Olive Latina
        //   (`0x2b55_a578`, whose `Base` variant is empty/wrong skin tone in `@123e010`).
        // - `@42a1010` (`0x0d0f_4c0d`) and `@63b7010` (`0x5ba5_864b`) wear `Base` (`0x44E2_1C90`).
        let genitals_variant = match genitals {
            ITEM_GENITALS_OLIVE_LATINA => GENITAL_VARIANT_V4,
            ITEM_GENITALS_LIGHT_CAU | ITEM_GENITALS_DEEP_BROWN | ITEM_GENITALS_FAIR_ASIAN => {
                GENITAL_VARIANT_V2
            }
            _ => BASE_VARIANT,
        };
        Self {
            nipples,
            areolas,
            stage_skin,
            genitals,
            genitals_variant,
            pubic_hair: 0,
            is_mandy: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaleNudeProfile {
    pub genitals: u32,
    pub genitals_variant: u32,
    pub is_jason: bool,
}

impl MaleNudeProfile {
    pub const fn jason_native() -> Self {
        Self {
            genitals: ITEM_JASON_GENITALS,
            genitals_variant: BASE_VARIANT,
            is_jason: true,
        }
    }

    pub const fn caucasian() -> Self {
        Self {
            genitals: ITEM_MALE_GENITALS_CAU,
            genitals_variant: BASE_VARIANT,
            is_jason: false,
        }
    }

    pub const fn deep_brown() -> Self {
        Self {
            genitals: ITEM_MALE_GENITALS_BLK,
            genitals_variant: BASE_VARIANT,
            is_jason: false,
        }
    }

    pub const fn tan_latino() -> Self {
        Self {
            genitals: ITEM_MALE_GENITALS_TAN,
            genitals_variant: BASE_VARIANT,
            is_jason: false,
        }
    }

    pub const fn fair_asian() -> Self {
        Self {
            genitals: ITEM_MALE_GENITALS_FAIR,
            genitals_variant: BASE_VARIANT,
            is_jason: false,
        }
    }
}

#[derive(Clone, Copy)]
struct GuestProfile {
    ped: usize,
    profile: FemaleNudeProfile,
    valeria: bool,
}

static PED_NUDE_PROFILES: Mutex<Vec<GuestProfile>> = Mutex::new(Vec::new());
static PED_MALE_NUDE_PROFILES: Mutex<Vec<(usize, MaleNudeProfile)>> = Mutex::new(Vec::new());

pub fn register_ped_nude_profile(ped: usize, profile: FemaleNudeProfile) {
    register_companion_profile(ped, profile, 0, None);
}

pub fn register_companion_profile(
    ped: usize,
    profile: FemaleNudeProfile,
    model: u64,
    outfit: Option<u32>,
) {
    if ped == 0 {
        return;
    }
    let valeria = model == 0x34AC_974D_6DDD_663E && outfit == Some(0x4727_7F21);
    let guest = GuestProfile {
        ped,
        profile,
        valeria,
    };
    if let Ok(mut list) = PED_NUDE_PROFILES.lock() {
        if let Some(entry) = list.iter_mut().find(|g| g.ped == ped) {
            *entry = guest;
        } else {
            if list.len() >= 16 {
                list.remove(0);
            }
            list.push(guest);
        }
    }
}

fn guest_profile(ped: usize) -> Option<GuestProfile> {
    PED_NUDE_PROFILES
        .lock()
        .ok()?
        .iter()
        .find(|g| g.ped == ped)
        .copied()
}

// packs.rpf@5c5010, outfit 39. Face 1daaffaa, body 399e6a3e, tone tag 1ed4ab90.
// The base model's default body belongs to a different face. Never replace the head.
const VALERIA_HEAD: u32 = 0x151C_C8FC;
const VALERIA_BODY: [Piece; 3] = [
    Piece {
        slot: 0x3817_131D,
        item: 0x6675_A3A8,
        variant: BASE_VARIANT,
    },
    Piece {
        slot: 0x4492_5BFD,
        item: 0x06BE_D6F8,
        variant: BASE_VARIANT,
    },
    Piece {
        slot: 0x2B7F_9BC8,
        item: 0xC132_B33B,
        variant: BASE_VARIANT,
    },
];

fn sync_guest_skin(
    ped: usize,
    level: StripLevel,
    worn: &[Piece],
    remove: &mut Vec<Piece>,
    add: &mut Vec<Piece>,
    available: impl Fn(u32) -> bool,
) {
    if level != StripLevel::Full
        || !guest_profile(ped).is_some_and(|g| g.valeria)
        || !worn
            .iter()
            .any(|p| p.slot == 0x378A_D10C && p.item == VALERIA_HEAD)
    {
        return;
    }
    // Resolve all definitions before touching any skin slot. A streaming retry can
    // then use the same atomic wardrobe path without partially changing the body.
    let current = VALERIA_BODY.map(|target| worn.iter().find(|p| p.slot == target.slot).copied());
    let matches = |i: usize| {
        current[i].is_some_and(|p| {
            p.item == VALERIA_BODY[i].item && matches!(p.variant, 0 | BASE_VARIANT)
        })
    };
    if remove.is_empty() && add.is_empty() && (0..3).all(matches) {
        return;
    }
    if !(0..3).all(|i| (i < 2 && matches(i)) || available(VALERIA_BODY[i].item)) {
        return;
    }
    // Refresh the face's native skin tone LAST when layers change, including
    // delayed wardrobe additions. Keep the original pieces for normal restore.
    for (i, target) in VALERIA_BODY.into_iter().enumerate() {
        if i < 2 && matches(i) {
            continue;
        }
        if let Some(old) = current[i] {
            if !remove.iter().any(|p| p.item == old.item) {
                remove.push(old);
            }
        }
        add.push(target);
    }
}

/// Registers an explicit skin-tone-matched `MaleNudeProfile` for a spawned male companion ped.
pub fn register_ped_male_nude_profile(ped: usize, profile: MaleNudeProfile) {
    if ped == 0 {
        return;
    }
    if let Ok(mut list) = PED_MALE_NUDE_PROFILES.lock() {
        if let Some(entry) = list.iter_mut().find(|(p, _)| *p == ped) {
            entry.1 = profile;
        } else {
            if list.len() >= 16 {
                list.remove(0);
            }
            list.push((ped, profile));
        }
    }
}

/// Removes any registered female/male nude profile when a companion ped is cleaned up.
pub fn clear_ped_nude_profile(ped: usize) {
    if ped == 0 {
        return;
    }
    if let Ok(mut list) = PED_NUDE_PROFILES.lock() {
        list.retain(|g| g.ped != ped);
    }
    if let Ok(mut list) = PED_MALE_NUDE_PROFILES.lock() {
        list.retain(|(p, _)| *p != ped);
    }
}

fn detect_swapped_female_profile(worn: &[Piece]) -> Option<FemaleNudeProfile> {
    if worn
        .iter()
        .any(|p| p.item == ITEM_MANDY_BODYLOWERS || p.item == ITEM_MANDY_BODYUPPERS)
    {
        return Some(FemaleNudeProfile::mandy());
    }
    if worn
        .iter()
        .any(|p| p.item == ITEM_VICKI_BODYLOWERS || p.item == ITEM_VICKI_BODYUPPERS)
    {
        return Some(FemaleNudeProfile::stripper(
            ITEM_VICKI_NIPPLES,
            ITEM_VICKI_AREOLAS,
            ITEM_VICKI_STAGE_SKIN,
            ITEM_GENITALS_VICKI_TAN,
        ));
    }
    None
}

/// Detects an exact skin-tone-matched `FemaleNudeProfile` for any arbitrary live ambient/club
/// female ped by matching her worn `CPedComp` head item hash against the game's 613-entry
/// `FEMALE_HEAD_SKIN_TABLE` (`packs.rpf`).
pub fn detect_ambient_female_profile_from_worn(worn: &[Piece]) -> Option<FemaleNudeProfile> {
    if let Some(swapped) = detect_swapped_female_profile(worn) {
        return Some(swapped);
    }
    for p in worn {
        if let Some(tier) = crate::people::female_skin_table::lookup_head_skin_tier(p.item) {
            return Some(match tier {
                0 => FemaleNudeProfile::stripper(
                    0x768F_20FB,
                    0x5B0D_65BE,
                    0,
                    ITEM_GENITALS_LIGHT_CAU,
                ),
                1 => FemaleNudeProfile::stripper(
                    0x42D6_759A,
                    0xB3AC_D627,
                    0,
                    ITEM_GENITALS_DEEP_BROWN,
                ),
                3 => FemaleNudeProfile::stripper(
                    0x1E03_60B1,
                    0x7998_A2D4,
                    0,
                    ITEM_GENITALS_FAIR_ASIAN,
                ),
                _ => FemaleNudeProfile::stripper(
                    0xC132_81A0,
                    0x7998_A2D4,
                    0,
                    ITEM_GENITALS_OLIVE_LATINA,
                ),
            });
        }
    }
    None
}

/// Public helper resolving the best skin-tone-matched `FemaleNudeProfile` for any live world ped.
pub fn detect_female_profile_for_ped(ped: usize) -> FemaleNudeProfile {
    if is_mandy_ped(ped) {
        return FemaleNudeProfile::mandy();
    }
    let worn = worn_pieces(ped);
    if is_lucia_ped(ped) {
        return detect_swapped_female_profile(&worn)
            .unwrap_or_else(FemaleNudeProfile::lucia_default);
    }
    detect_ambient_female_profile_from_worn(&worn).unwrap_or_else(FemaleNudeProfile::lucia_default)
}

fn resolve_female_profile(ped: usize) -> FemaleNudeProfile {
    if let Some(guest) = guest_profile(ped) {
        return guest.profile;
    }
    if is_mandy_ped(ped) {
        return FemaleNudeProfile::mandy();
    }
    let worn = worn_pieces(ped);
    // Real Lucia (`LUCIA_MODEL_KEY`) always keeps her native Lucia anatomy unless Character-Swapped
    // to Mandy or Vicki — never let `FEMALE_HEAD_SKIN_TABLE` override her with a generic NPC profile.
    if is_lucia_ped(ped) {
        if let Some(swapped) = detect_swapped_female_profile(&worn) {
            tracing::info!(
                "intimacy: detected character-swapped Lucia body on ped={ped:#x} -> genitals={:#x} nipples={:#x} is_mandy={}",
                swapped.genitals,
                swapped.nipples,
                swapped.is_mandy,
            );
            return swapped;
        }
        return FemaleNudeProfile::lucia_default();
    }
    // Any other live ambient club / street female ped matches via the game's 613-entry
    // `FEMALE_HEAD_SKIN_TABLE` so nipples/areolas/genitals match her exact skin tone.
    if let Some(detected) = detect_ambient_female_profile_from_worn(&worn) {
        tracing::info!(
            "intimacy: auto-matched female skin profile on ped={ped:#x} (worn={}) -> genitals={:#x} nipples={:#x} is_mandy={}",
            worn.len(),
            detected.genitals,
            detected.nipples,
            detected.is_mandy,
        );
        return detected;
    }
    FemaleNudeProfile::lucia_default()
}

fn resolve_male_profile(ped: usize) -> MaleNudeProfile {
    if is_jason_ped(ped) {
        return MaleNudeProfile::jason_native();
    }
    if let Ok(list) = PED_MALE_NUDE_PROFILES.lock() {
        if let Some(&(_, prof)) = list.iter().find(|(p, _)| *p == ped) {
            return prof;
        }
    }
    if let Some(tier) =
        ped_model_key64(ped).and_then(crate::people::male_skin_table::lookup_model_skin_tier)
    {
        return match tier {
            1 => MaleNudeProfile::deep_brown(),
            2 => MaleNudeProfile::tan_latino(),
            3 => MaleNudeProfile::fair_asian(),
            _ => MaleNudeProfile::caucasian(),
        };
    }
    MaleNudeProfile::caucasian()
}

#[derive(Clone, Copy, Debug)]
struct ActiveTarget {
    ped: usize,
    is_female: bool,
    profile: FemaleNudeProfile,
    male_profile: MaleNudeProfile,
    level: StripLevel,
    nude_retries: u8,
}

#[derive(Clone, Debug)]
struct AtomicClothBatch {
    ped: usize,
    steps: Vec<(u32, u32, bool)>,
    retries: u8,
    label: &'static str,
}

/// Top-layer clothing slot hashes (complete 42-slot VICBBE `FULL_NAKED_STRIP` upper/fullbody coverage;
/// never touches body, head, hair, eyes, skin, nails, piercings, tattoos, or body-shape slots).
const TOP_SLOTS: &[u32] = &[
    0xB717_4333,
    0x3F50_F104,
    0x1B3E_549C,
    0x70D4_BE6A,
    0xB82D_0DBA,
    0xAC64_1C9A,
    0x690F_FEE0,
    0x96B7_9275,
    0xE067_789F,
    0xAC82_AD6B,
    0xA292_6F9B,
    0x8024_7D56,
    0xA90A_E93C,
    0xBCFE_AD6C,
    0xF2A8_5059,
    0xE06D_30CE,
    0x485E_E834,
    0x1F46_FAEE,
    0x1B2A_E76C, // tops / shirts / jackets / dresses / jumpsuits / rompers / coats / vests / sweaters
    0xA997_270C,
    0x3459_6CE1,
    0xB26E_035D,
    0x1FA3_2872,
    0xB448_9362, // bras / basetops / lingerie / swimsuit / pasties
    0x284F_1925, // necklaces (prevents stretched necklace chain across neck/chest in kneeling/lying poses)
];

/// Pants/shorts/skirts + underwear only (used for keeping tops on while exposing lower anatomy).
const BOTTOMS_ONLY_SLOTS: &[u32] = &[
    0x1D4C_528A,
    0x9173_11A8,
    0xA0E3_AB7F, // pants / shorts / skirts
    0x768B_C00A,
    0x4E34_7DC1, // undies / basebottoms
];

/// Full-strip additional slot hashes (bottoms, underwear, footwear, and detached/clipping accessories —
/// completes all 42 verified VICBBE `FULL_NAKED_STRIP` slots including hats, scarves, belts, and gloves).
const FULL_EXTRA_SLOTS: &[u32] = &[
    0x1D4C_528A,
    0x9173_11A8,
    0xA0E3_AB7F, // pants / shorts / skirts
    0x768B_C00A,
    0x4E34_7DC1, // undies / basebottoms
    0xD7C6_BADD,
    0x777E_C6EF,
    0x7B42_0F92, // shoes / boots / socks
    0x7FE8_4E9E, // watches (Watch_Root is parented to SKEL_ROOT and otherwise floats at entity origin)
    0xE42F_A6F7,
    0xD49A_5421,
    0xB8F8_D0AE,
    0x7939_AA29, // bracelets / shades / bandanas / rings
    0x9925_C067,
    0x2A22_B906,
    0xA6D1_34C6,
    0xEABE_0032, // hats / scarves / belts / gloves
];

/// Verified body-nude slots, item hashes, and default variant (`wardrobe.rs`, `undress.rs`, `helper-B.md`).
/// Passing variant `0` causes `0x143E47940` inside `RVA_PUT_PIECE` to silently fail — must be `joaat("Base")`.
/// Mandy uses her own tone-matched nipple mesh (`ITEM_MANDY_NIPPLES = 0x768F_20FB`, from `packs.rpf@3a60010`,
/// diffuse `27d85c83d55837f1`) so the 3D nipple tip matches Mandy's `bodyuppers` skin and the patched
/// areola texture seamlessly (avoiding Vicki's pale `0xC4F3_ABEA` nipple cap mismatch).
const BASE_VARIANT: u32 = 0x44E2_1C90;
/// Verified `@123e010` nude look genital variants (`joaat("v2")` / `joaat("v4")`,
/// drawables `bodygenitalsgen_fr1_008_regular_ws00_full_alt_00` / `_alt_02`, normal `h3=0x5091e86de6196bc3`).
const GENITAL_VARIANT_V2: u32 = 0x9D90_363B;
const GENITAL_VARIANT_V4: u32 = 0xC152_FDC0;
const SLOT_BODYNIPPLES: u32 = 0x560B_FB65;
const SLOT_AREOLAS: u32 = 0x0458_B227;
const SLOT_VICKI_STAGE_SKIN: u32 = 0x8F42_DC14;
const SLOT_FEMALE_GENITALS: u32 = 0xC8BC_4E01;
const SLOT_BODYHAIR_GENITALS: u32 = 0xA228_CC57;
const SLOT_MALE_GENITALS: u32 = 0x2A7A_13A4;

/// Mandy-tone-group `fr1` nipples (`packs.rpf@3a60010`, parent = shared fr1 nipples `0x74e793f4`,
/// diffuse `27d85c83d55837f1`, exact match to Mandy's own `bodyuppers` & `Mandy-Areola-Patcher`).
const ITEM_MANDY_NIPPLES: u32 = 0x768F_20FB;
const ITEM_VICKI_NIPPLES: u32 = 0xC4F3_ABEA;
const ITEM_VICKI_AREOLAS: u32 = 0xB6EB_5CA8;
const ITEM_VICKI_STAGE_SKIN: u32 = 0xCE4D_EE0E;
const ITEM_FR1_NIPPLES: u32 = 0xC4A5_0FF5;
/// Verified Character-Swap body pieces (`mods/undress-wardrobe/src/undress.rs`) used to detect
/// Lucia playing as Mandy or Vicki even though `ped` still uses Lucia's model key (`4653`).
const ITEM_MANDY_BODYUPPERS: u32 = 0x806B_7D17;
const ITEM_MANDY_BODYLOWERS: u32 = 0x2D33_8191;
const ITEM_VICKI_BODYUPPERS: u32 = 0x0E90_6361;
const ITEM_VICKI_BODYLOWERS: u32 = 0x322B_75C7;
/// Lucia's `fr1` female genitals (`packs.rpf@63b7010`, lower diffuse `0x684784bdaaf9dd3c`, exact match to Lucia's `bodylowers`).
const ITEM_FR1_GENITALS: u32 = 0x5BA5_864B;
/// Mandy-tone-group `fr1` female genitals (`packs.rpf@3a60010`, parent `0x7f6c_d8ad` -> `bodygenitalsgen_fr1_008_regular_ws00_full`,
/// lower diffuse `0x02c1b0930d8c1f3f`, byte-for-byte identical to Mandy's own `bodylowers` `0x2d33_8191`).
const ITEM_MANDY_GENITALS: u32 = 0x1EE1_EFB2;
/// Additional verified `fr1` skin-tone-matched `FEM_GENITALS` pieces from `packs.rpf@123e010` & `@42a1010`:
pub const ITEM_GENITALS_LIGHT_CAU: u32 = 0x1EE1_EFB2;
pub const ITEM_GENITALS_VICKI_TAN: u32 = 0x0D0F_4C0D;
pub const ITEM_GENITALS_DEEP_BROWN: u32 = 0xCDA1_A082;
pub const ITEM_GENITALS_OLIVE_LATINA: u32 = 0x2B55_A578;
pub const ITEM_GENITALS_FAIR_ASIAN: u32 = 0xF4E0_C036;
const ITEM_FR1_PUBIC_HAIR: u32 = 0x1058_A252;

/// Verified `mr1` `SLOT_MALE_GENITALS` (`0x2A7A_13A4`) leaf item hashes from `packs.rpf`:
/// - Jason native (`packs.rpf@63fe010`, parent `0x8D68_149D`): `0x7D49_E472`
/// - Non-protag `mr1` shared template `0xDC0F_0754` (`bodygenitalsgen_mr1_000_regular_ws00_full`, `Base`):
///   - Caucasian / Light-Tan (`cs_naked_john` `@3947010`): `0xF0B4_20A0`
///   - Deep Brown / Black (`cs_boobie_ike` `@3231010`): `0x557E_EA34`
///   - Olive / Latino / Middle Eastern (`cs_omar_dawoud` `@39b3010`): `0x1D30_F999`
///   - Fair / Pale / Asian (`cs_bert` `@31e0010`): `0x0E67_5C06`
pub const ITEM_JASON_GENITALS: u32 = 0x7D49_E472;
pub const ITEM_MALE_GENITALS_CAU: u32 = 0xF0B4_20A0;
pub const ITEM_MALE_GENITALS_BLK: u32 = 0x557E_EA34;
pub const ITEM_MALE_GENITALS_TAN: u32 = 0x1D30_F999;
pub const ITEM_MALE_GENITALS_FAIR: u32 = 0x0E67_5C06;

#[inline]
fn is_non_protag_genitals_item(item: u32) -> bool {
    matches!(
        item,
        ITEM_GENITALS_LIGHT_CAU
            | ITEM_GENITALS_VICKI_TAN
            | ITEM_GENITALS_DEEP_BROWN
            | ITEM_GENITALS_OLIVE_LATINA
            | ITEM_GENITALS_FAIR_ASIAN
            | 0xD292_A2E0
            | ITEM_MALE_GENITALS_CAU
            | ITEM_MALE_GENITALS_BLK
            | ITEM_MALE_GENITALS_TAN
            | ITEM_MALE_GENITALS_FAIR
    )
}

/// Verified cross-character stage lingerie pieces (`wardrobe.rs`, variant `BASE_VARIANT`):
/// - **Mandy** (`packs.rpf@387e010`): Bikini Top (`0x662D_9BF7`), Bikini Bottom (`0x191C_995C`),
///   Heels (`0x9690_A6D0`), Necklace (`0xBCB9_EEF9`).
/// - **Lucia / Vicki** (`packs.rpf@3c74010`, Vicki's G-String Bikini + Thigh-High Stage Boots):
///   Bikini Top (`0x4A3A_9B7B`), G-String (`0xD4EB_5470`), Stage Boots (`0xFB74_931B`),
///   Necklace (`0x5981_B546`), Bracelet (`0x0358_22C8`).
const SLOT_BRAS: u32 = 0xA997_270C;
const SLOT_UNDIES: u32 = 0x768B_C00A;
const SLOT_SHOES: u32 = 0xD7C6_BADD;
const SLOT_BOOTS: u32 = 0x777E_C6EF;
const SLOT_NECKLACES: u32 = 0x284F_1925;
const SLOT_BRACELETS: u32 = 0xE42F_A6F7;
const ITEM_MANDY_BIKINI_TOP: u32 = 0x662D_9BF7;
const ITEM_MANDY_BIKINI_BOTTOM: u32 = 0x191C_995C;
const ITEM_MANDY_HEELS: u32 = 0x9690_A6D0;
const ITEM_MANDY_NECKLACE: u32 = 0xBCB9_EEF9;
const ITEM_STAGE_BIKINI_TOP: u32 = 0x4A3A_9B7B;
const ITEM_STAGE_GSTRING: u32 = 0xD4EB_5470;
const ITEM_STAGE_BOOTS: u32 = 0xFB74_931B;
const ITEM_STAGE_NECKLACE: u32 = 0x5981_B546;
const ITEM_STAGE_BRACELET: u32 = 0x0358_22C8;

#[inline]
fn is_stage_lingerie_item(item: u32, is_mandy: bool) -> bool {
    if is_mandy {
        matches!(
            item,
            ITEM_MANDY_BIKINI_TOP
                | ITEM_MANDY_BIKINI_BOTTOM
                | ITEM_MANDY_HEELS
                | ITEM_MANDY_NECKLACE
        )
    } else {
        matches!(
            item,
            ITEM_STAGE_BIKINI_TOP
                | ITEM_STAGE_GSTRING
                | ITEM_STAGE_BOOTS
                | ITEM_STAGE_NECKLACE
                | ITEM_STAGE_BRACELET
        )
    }
}

#[derive(Clone, Copy, Debug)]
enum EntityCmd {
    FreezeInPlace {
        ped: usize,
    },
    Lock {
        ped: usize,
        pos: Vec3,
        yaw: f32,
        clear_tasks: bool,
    },
    LockLapCustomer {
        ped: usize,
        pos: Vec3,
        yaw: f32,
    },
    Move {
        ped: usize,
        pos: Vec3,
        yaw: f32,
    },
    Unlock {
        ped: usize,
        restore_pos: Option<(Vec3, f32)>,
        clear_tasks: bool,
        not_before_ms: u64,
    },
    LockVehicle {
        veh: usize,
    },
    UnlockVehicle {
        veh: usize,
    },
    /// Force `MOTIONSTATE_IDLE` after a scripted dance animation ends so the actor returns to a
    /// standing idle instead of retaining the last seated pose.
    ForceIdleMotion {
        ped: usize,
    },
}

#[derive(Clone, Copy, Debug)]
enum PropCmd {
    HideNearby { mandy_pos: Vec3 },
    RestoreAll,
}

#[derive(Clone, Copy, Debug)]
struct LockedActor {
    ped: usize,
    pos: Vec3,
    yaw: f32,
    teleport_on_drift: bool,
    needs_post_blend_sync: bool,
    pre_scene: Option<(Vec3, f32)>,
    clear_tasks: bool,
}

/// Feed handle of the last replacing toast (`0` = none).
static LAST_REPLACING_TOAST: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

struct ToastMsg {
    title: CString,
    body: CString,
    duration: f32,
    /// Takes the place of the previous replacing toast instead of lining up behind it.
    replaces: bool,
}

struct DressState {
    atomic_batches: VecDeque<AtomicClothBatch>,
    saved: Vec<(usize, Vec<Piece>)>,
    added_nude: Vec<(usize, Vec<Piece>)>,
    targets: Vec<ActiveTarget>,
    restore_targets: Vec<(usize, Vec<Piece>)>,
    entity_cmds: VecDeque<EntityCmd>,
    locked: Vec<LockedActor>,
    locked_vehicle: Option<usize>,
    prop_cmds: VecDeque<PropCmd>,
    hidden_objects: Vec<usize>,
    toasts: VecDeque<ToastMsg>,
    /// Temporarily hidden upper-body pieces (`BODYUPPERS`, nipples, upper body hair) on actor0
    /// ONLY while inside a first-person POV pack (`sfm_pov_pack`) in `Actor0Pov`, always restored
    /// immediately on leaving the pack, switching cameras, or exiting the scene.
    pov_hidden_upper: Option<(usize, Vec<Piece>)>,
}

/// Verified native upper-body & chest/arm hair slots temporarily hidden on actor0 ONLY
/// during first-person POV pack playback (never touches `BODYLOWERS` `0x44925BFD`,
/// `MALE_GENITALS` `0x2A7A13A4`, or `GENITALHAIR` `0x8C8F5410`).
const POV_UPPER_HIDE_SLOTS: &[u32] = &[
    0x3817_131D, // bodyuppers (`hand_mr1_000_nude_cull`)
    0x560B_FB65, // bodynipples
    0x0458_B227, // areolas
    0xAAC3_C8C0, // joaat("areolas")
    0x13CF_4B00, // armpithair
    0xA228_CC57, // bodyhair (Jason's torso/chest/arm hair!)
    0x7751_84B7, // chesthair
    0xFF24_3619, // bodyhairchest
    0x1598_1F15, // bodyhairtorso
    0x84A0_A61B, // bodyhairarms
    0x781E_392C, // bodyhairback
];

static STATE: Mutex<DressState> = Mutex::new(DressState {
    atomic_batches: VecDeque::new(),
    saved: Vec::new(),
    added_nude: Vec::new(),
    targets: Vec::new(),
    restore_targets: Vec::new(),
    entity_cmds: VecDeque::new(),
    locked: Vec::new(),
    locked_vehicle: None,
    prop_cmds: VecDeque::new(),
    hidden_objects: Vec::new(),
    toasts: VecDeque::new(),
    pov_hidden_upper: None,
});

/// Reads all worn clothing/body pieces on `ped` (works for both player and NPC peds).
pub fn worn_pieces(ped: usize) -> Vec<Piece> {
    read_worn_pieces(ped).0
}

pub(crate) fn read_worn_pieces(ped: usize) -> (Vec<Piece>, bool) {
    let b = base();
    let mut out = Vec::new();
    if b == 0 || !is_ped_live(ped) {
        return (out, false);
    }
    unsafe {
        let Some(handle) = rd::<u32>(ped + 0x9C) else {
            return (out, false);
        };
        if handle & 0x3E_0000 != 0x6_0000 {
            return (out, false);
        }
        let (Some(mul), Some(table), Some(pool)) = (
            rd::<u32>(b + RVA_COMP_MUL),
            rd::<usize>(b + RVA_COMP_TABLE),
            rd::<usize>(b + RVA_COMP_POOL),
        ) else {
            return (out, false);
        };
        let idx = ((handle & 0x1_FFFF).wrapping_mul(mul)).wrapping_add(7) as usize;
        let Some(e) = rd::<u16>(table + idx * 2).filter(|&e| e != 0xFFFF) else {
            return (out, false);
        };
        let (Some(stride), Some(first)) = (rd::<u64>(pool + 0x78), rd::<u64>(pool + 0x70)) else {
            return (out, false);
        };
        let v = (e as u64).wrapping_mul(stride).wrapping_add(first) as usize;
        let Some(count) = rd::<u32>(v + 0x160) else {
            return (out, false);
        };
        let mut complete = count <= 400;
        let count = count.min(400) as usize;
        for i in 0..count {
            let Some(page) = rd::<usize>(v + 0x168 + (i / 3) * 8) else {
                complete = false;
                break;
            };
            let Some(item) = rd::<usize>(page + (i % 3) * 0x28 + 8) else {
                complete = false;
                continue;
            };
            if let Some(w) = rd::<[u32; 4]>(item) {
                out.push(Piece {
                    item: w[0],
                    variant: w[1],
                    slot: w[3],
                });
            } else {
                complete = false;
            }
        }
        (out, complete)
    }
}

// ---- Dress-load watchdog (ported from froudump/VISF-VISE-Port `undress.rs`) ----
//
// Upstream records only the pieces it strips and never checks the result: an atomic restore request
// rebuilds the whole ped from the pieces the game knows at that moment, so a street ped's look pieces
// that streamed out during the scene (including hair / head) are silently dropped without an error.
// Here we record EVERYTHING worn before the first strip, keep those pieces resident by walking the
// model's looks on the streaming-safe tick, and hold restore requests while a still-worn piece is
// unloaded: better undressed than without a head.

/// Longest wait for unloaded pieces before a restore request is sent anyway.
const DRESS_RESTORE_WAIT_MAX_MS: u64 = 8_000;
/// Interval between model-look residency/load probes.
const DRESS_LOOK_EVERY_MS: u64 = 100;
const DRESS_MAX_LOOKS: u32 = 128;
const DRESS_KEEP_EVERY_MS: u64 = 1_000;

#[derive(Clone, Copy, Debug, Default)]
struct LookHunt {
    idx: u32,
    first: u32,
    next_ms: u64,
    done: bool,
}

impl LookHunt {
    /// Walks the model's looks one at a time, submitting each on the streaming-safe tick so that
    /// streamed-out look pieces (hair, head, accessories) become resident again before restore.
    fn step(&mut self, model: u32, now_ms: u64) {
        if self.done || now_ms < self.next_ms {
            return;
        }
        self.next_ms = now_ms + DRESS_LOOK_EVERY_MS;
        let Some(look) = (self.idx < DRESS_MAX_LOOKS)
            .then(|| crate::runtime::rva::default_model_look(model, self.idx))
            .flatten()
        else {
            self.done = true;
            return;
        };
        let id = u32::from_le_bytes([look[0], look[1], look[2], look[3]]);
        if self.idx == 0 {
            self.first = id;
        } else if id == self.first {
            self.done = true;
            return;
        }
        self.idx += 1;
        crate::runtime::rva::load_look_on_stream_thread(model, look);
    }
}

#[derive(Clone, Debug)]
struct WornBefore {
    ped: usize,
    handle: u32,
    model: u32,
    pieces: Vec<Piece>,
    hunt: LookHunt,
    next_ms: u64,
    said_unloaded: bool,
    /// First time a restore request was held back for this ped (0 = not waiting).
    restore_wait_ms: u64,
    /// Last time the "holding restore" warning was emitted (throttled to 1 Hz).
    last_hold_log_ms: Option<u64>,
}

impl WornBefore {
    fn unloaded(&self) -> Vec<Piece> {
        self.pieces
            .iter()
            .copied()
            .filter(|p| !item_def_exists(p.item))
            .collect()
    }

    fn vital_unloaded(&self) -> Vec<Piece> {
        self.unloaded()
            .into_iter()
            .filter(|p| is_vital_worn(p))
            .collect()
    }
}

/// Only shoes and accessories may be missing when a restore request goes out.
fn is_vital_worn(p: &Piece) -> bool {
    BOTTOMS_ONLY_SLOTS.contains(&p.slot)
        || (TOP_SLOTS.contains(&p.slot) && p.slot != SLOT_NECKLACES)
        || !(TOP_SLOTS.contains(&p.slot) || FULL_EXTRA_SLOTS.contains(&p.slot))
}

static WORN_BEFORE: Mutex<Vec<WornBefore>> = Mutex::new(Vec::new());

pub(crate) use crate::people::modmee_outfit::modmee_loaded;

fn clear_restore_stuck(ped: usize) {
    crate::people::modmee_outfit::clear_ped_state(ped);
}

fn drop_external_garments_from_snapshot(ped: usize, items: &[u32]) {
    if items.is_empty() {
        return;
    }
    if let Ok(mut st) = STATE.lock() {
        if let Some((_, snap)) = st.restore_targets.iter_mut().find(|(p, _)| *p == ped) {
            snap.retain(|piece| !items.contains(&piece.item));
        }
        st.atomic_batches
            .retain(|b| b.ped != ped || b.label != "restore_snapshot");
    }
    if let Ok(mut worn) = WORN_BEFORE.lock() {
        if let Some(entry) = worn.iter_mut().find(|w| w.ped == ped) {
            entry.pieces.retain(|piece| !items.contains(&piece.item));
        }
    }
}

/// Replays the exact `APPLY_OUTFIT` token Modmee handed to the game before we stripped this ped.
/// This restores Modmee's complete modified look (including custom layered garments `REQ_ADD`
/// cannot create) in one atomic call, with zero `restore_snapshot` ping-pong.
fn try_replay_modmee_look(ped: usize, snapshot: &[Piece], now_ms: u64) -> bool {
    let Some(look) = crate::people::modmee_outfit::take_look_replay(ped, now_ms) else {
        return false;
    };
    let orig_addr = ORIG_APPLY_OUTFIT.load(Ordering::Acquire);
    if orig_addr == 0 || !is_ped_live(ped) {
        return false;
    }
    // A missing/invalid outfit-record token (`-1`) or a corrupted descriptor made the game's
    // APPLY_OUTFIT read `0xFFFFFFFFFFFFFFFF`, faulting our VISE tick and causing VISE to
    // quarantine the plugin.
    if !crate::people::modmee_outfit::replay_token_valid(&look) {
        return false;
    }
    let words = look.words;
    let ptr = words.as_ptr() as usize;
    // Replay the two 32-byte outfit descriptors by value from our own stack: the caller's
    // stack buffers that held them at capture time are long gone.
    let desc_a7 = look.desc_a7.unwrap_or([0; 4]);
    let desc_a8 = look.desc_a8.unwrap_or([0; 4]);
    // Call through the live `APPLY_OUTFIT` entry (front-chained by Modmee's dress gate) instead
    // of our raw trampoline: Modmee's wardrobe must see the restored look so it does not strip
    // the custom garments again on its next dress tick. Without Modmee the entry lands directly
    // on our hook, which forwards to `orig_addr` under `ALLOW_OUTFIT_APPLY`.
    let entry_addr = crate::runtime::rva::base()
        .checked_add(crate::runtime::rva::RVA_APPLY_OUTFIT)
        .filter(|&addr| addr != 0)
        .unwrap_or(orig_addr);
    let orig: extern "win64" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> u8 =
        unsafe { std::mem::transmute(entry_addr) };
    clear_outfit_locked_ped(ped);
    let result = with_allowed_outfit_apply(|| {
        orig(
            ped,
            ptr,
            look.mode,
            look.a4,
            look.token,
            look.change_list,
            desc_a7.as_ptr() as usize,
            desc_a8.as_ptr() as usize,
        )
    });
    if result == 0 {
        return false;
    }
    let current = worn_pieces(ped);
    let missing: Vec<u32> = snapshot
        .iter()
        .filter(|piece| {
            !current.iter().any(|worn| {
                worn.item == piece.item && wear_variant(worn.variant) == wear_variant(piece.variant)
            })
        })
        .map(|piece| piece.item)
        .collect();
    tracing::info!(
        "intimacy: replayed Modmee look token for ped={ped:#x}: {} snapshot piece(s), {} still missing",
        snapshot.len(),
        missing.len()
    );
    if missing.is_empty() {
        // Do NOT clear `restore_targets` here. Modmee's dress gate can run a beat later with its
        // own shrunk "kept ready" wardrobe and strip the garments back off; leaving the snapshot
        // in place lets the next restore poll either confirm them (steps empty -> completed) or
        // re-add them via REQ_ADD (steps non-empty). `take_look_replay` already prevents a second
        // replay in this restore cycle.
        return true;
    }
    false
}

/// Records everything `ped` wears before the first strip so streamed-out look pieces can be
/// reloaded and checked before an atomic restore rebuilds the ped.
fn note_worn_before(ped: usize, pieces: &[Piece]) {
    if pieces.is_empty() {
        return;
    }
    let Some(handle) = crate::runtime::rva::entity_handle(ped) else {
        return;
    };
    let model = ped_model_number(ped).unwrap_or(u32::MAX);
    if model == u32::MAX {
        return;
    }
    let Ok(mut worn) = WORN_BEFORE.lock() else {
        return;
    };
    if let Some(entry) = worn.iter_mut().find(|w| w.ped == ped && w.handle == handle) {
        for p in pieces {
            if !entry.pieces.iter().any(|w| w.item == p.item) {
                entry.pieces.push(*p);
            }
        }
        return;
    }
    worn.retain(|w| w.ped != ped);
    worn.push(WornBefore {
        ped,
        handle,
        model,
        pieces: pieces.to_vec(),
        hunt: LookHunt::default(),
        next_ms: 0,
        said_unloaded: false,
        restore_wait_ms: 0,
        last_hold_log_ms: None,
    });
}

fn remove_worn_before(ped: usize) {
    if let Ok(mut worn) = WORN_BEFORE.lock() {
        worn.retain(|w| w.ped != ped);
    }
}

fn clear_worn_before() {
    if let Ok(mut worn) = WORN_BEFORE.lock() {
        worn.clear();
    }
}

/// Streaming-safe main-thread tick: keep the pieces of whoever is undressed resident by walking
/// their model's looks until no worn piece is unloaded.
fn pump_dress_loads(now_ms: u64) {
    let Ok(mut worn) = WORN_BEFORE.lock() else {
        return;
    };
    worn.retain(|w| {
        is_ped_live(w.ped) && crate::runtime::rva::entity_handle(w.ped) == Some(w.handle)
    });
    for w in worn.iter_mut() {
        if now_ms < w.next_ms {
            continue;
        }
        if w.hunt.done {
            w.next_ms = now_ms + DRESS_KEEP_EVERY_MS;
            continue;
        }
        let gone = w.unloaded();
        if gone.is_empty() {
            w.next_ms = now_ms + DRESS_KEEP_EVERY_MS;
            continue;
        }
        // While pieces are unloaded, `LookHunt::step` paces the probes at DRESS_LOOK_EVERY_MS.
        if !w.said_unloaded {
            w.said_unloaded = true;
            tracing::info!(
                "intimacy/dress: ped={:#x} has {} unloaded worn piece(s) during the scene; reloading model looks",
                w.ped,
                gone.len()
            );
        }
        w.hunt.step(w.model, now_ms);
    }
}

/// True while a restore request for `ped` must be held back because a still-worn vital piece
/// (head, hair, etc.) is unloaded and submitting the atomic request now would silently drop it.
/// Bounded by `DRESS_RESTORE_WAIT_MAX_MS` so restoration can never hang forever.
fn restore_blocked_by_unloaded(ped: usize, now_ms: u64) -> bool {
    let Ok(mut worn) = WORN_BEFORE.lock() else {
        return false;
    };
    let Some(w) = worn.iter_mut().find(|w| w.ped == ped) else {
        return false;
    };
    let vital = w.vital_unloaded();
    if vital.is_empty() {
        w.restore_wait_ms = 0;
        return false;
    }
    if w.restore_wait_ms == 0 {
        w.restore_wait_ms = now_ms;
    }
    let blocked = now_ms.saturating_sub(w.restore_wait_ms) < DRESS_RESTORE_WAIT_MAX_MS;
    if blocked {
        // This gate is polled on every script tick (2x/frame). Throttle the warning to once
        // per second so an 8-second streaming wait does not flood visf.log with 400+ lines
        // of disk I/O on the game thread.
        let should_log = w
            .last_hold_log_ms
            .map_or(true, |last| now_ms.saturating_sub(last) >= 1_000);
        if should_log {
            w.last_hold_log_ms = Some(now_ms);
            tracing::warn!(
                "intimacy/dress: holding restore for ped={ped:#x}: {} vital worn piece(s) still unloaded",
                vital.len()
            );
        }
    }
    blocked
}

/// Variant as clothing requests want it (`0` means the base variant).
pub fn wear_variant(variant: u32) -> u32 {
    if variant == 0 { BASE_VARIANT } else { variant }
}

/// Nude below the waist: nothing worn in the pants / skirt / underwear slots and the genitals piece
/// showing. Jason's own body has no separate genitals piece, so for him bare is enough.
/// (Ported from Kino141 `undress/nude_check.rs`.)
pub fn worn_is_nude(worn: &[Piece], is_jason: bool) -> bool {
    !worn.is_empty()
        && !worn.iter().any(|p| BOTTOMS_ONLY_SLOTS.contains(&p.slot))
        && (is_jason
            || worn
                .iter()
                .any(|p| p.slot == SLOT_FEMALE_GENITALS || p.slot == SLOT_MALE_GENITALS))
}

/// True if `ped` is nude (bystanders, NPC sex, crowd).
pub fn is_ped_nude(ped: usize) -> bool {
    worn_is_nude(&worn_pieces(ped), crate::runtime::rva::is_jason_ped(ped))
}

/// True while a scene is changing this ped's clothes.
pub fn is_outfit_in_use(ped: usize) -> bool {
    STATE.lock().is_ok_and(|st| {
        st.saved.iter().any(|(p, _)| *p == ped)
            || st.added_nude.iter().any(|(p, _)| *p == ped)
            || st.targets.iter().any(|t| t.ped == ped)
            || st.restore_targets.iter().any(|(p, _)| *p == ped)
    })
}

/// Called under the natives lock immediately after validating the companion handle.
/// The contact job owns retries so each attempt can revalidate the entity.
pub unsafe fn apply_contact_outfit_locked(
    ped: usize,
    off: &[Piece],
    on: &[Piece],
) -> Result<(), u8> {
    let mut steps: Vec<(u32, u32, bool)> = off.iter().map(|p| (p.item, p.variant, false)).collect();
    steps.extend(on.iter().map(|p| (p.item, wear_variant(p.variant), true)));
    unsafe { put_pieces_atomic_locked(ped, &steps) }
}

fn piece_should_strip_for(p: Piece, level: StripLevel, is_mandy: bool) -> bool {
    match level {
        StripLevel::None => false,
        StripLevel::StageLingerie => {
            if is_stage_lingerie_item(p.item, is_mandy) {
                false
            } else {
                // Strip all conflicting street clothes (tops, default bra, pants, shoes/sneakers,
                // socks, watches, accessories) cleanly so the native Stage Lingerie outfit
                // (Vicki's G-String Bikini + Thigh-High Boots for Lucia/Vicki, or Mandy's Bikini +
                // Heels for Mandy) replaces default clothes cleanly without overlaps.
                TOP_SLOTS.contains(&p.slot) || FULL_EXTRA_SLOTS.contains(&p.slot)
            }
        }
        StripLevel::BottomsOnly => BOTTOMS_ONLY_SLOTS.contains(&p.slot),
        StripLevel::Bikini => {
            if !is_mandy {
                // Non-Mandy escorts/strippers already wear their own stage lingerie/bikini/heels:
                // keep their outfit intact while Jason strips completely.
                false
            } else if p.item == ITEM_MANDY_BIKINI_TOP || p.item == ITEM_MANDY_BIKINI_BOTTOM {
                // Keep Mandy's exact bikini top & bikini bottom; strip outerwear, shorts, shoes, accessories.
                false
            } else {
                TOP_SLOTS.contains(&p.slot) || FULL_EXTRA_SLOTS.contains(&p.slot)
            }
        }
        StripLevel::Top => TOP_SLOTS.contains(&p.slot),
        StripLevel::Full => TOP_SLOTS.contains(&p.slot) || FULL_EXTRA_SLOTS.contains(&p.slot),
    }
}

fn piece_should_strip(p: Piece, level: StripLevel) -> bool {
    piece_should_strip_for(p, level, true)
}

fn required_female_pieces(
    profile: FemaleNudeProfile,
    cur_worn: &[Piece],
    level: StripLevel,
) -> Vec<Piece> {
    let mut need = Vec::new();
    let add_chest = |out: &mut Vec<Piece>| {
        if profile.is_mandy {
            if profile.nipples != 0 {
                out.push(Piece {
                    item: profile.nipples,
                    variant: BASE_VARIANT,
                    slot: SLOT_BODYNIPPLES,
                });
            }
            if profile.areolas != 0 {
                out.push(Piece {
                    item: profile.areolas,
                    variant: BASE_VARIANT,
                    slot: SLOT_AREOLAS,
                });
            }
            if profile.stage_skin != 0 {
                out.push(Piece {
                    item: profile.stage_skin,
                    variant: BASE_VARIANT,
                    slot: SLOT_VICKI_STAGE_SKIN,
                });
            }
        } else {
            // Preserve built-in stage nipples/areolas if the stripper ped already wears them;
            // otherwise add her exact skin-tone-matched pieces.
            if profile.nipples != 0 && !cur_worn.iter().any(|w| w.slot == SLOT_BODYNIPPLES) {
                out.push(Piece {
                    item: profile.nipples,
                    variant: BASE_VARIANT,
                    slot: SLOT_BODYNIPPLES,
                });
            }
            if profile.areolas != 0 && !cur_worn.iter().any(|w| w.slot == SLOT_AREOLAS) {
                out.push(Piece {
                    item: profile.areolas,
                    variant: BASE_VARIANT,
                    slot: SLOT_AREOLAS,
                });
            }
            if profile.stage_skin != 0 && !cur_worn.iter().any(|w| w.item == profile.stage_skin) {
                out.push(Piece {
                    item: profile.stage_skin,
                    variant: BASE_VARIANT,
                    slot: SLOT_VICKI_STAGE_SKIN,
                });
            }
        }
    };
    let add_genitals = |out: &mut Vec<Piece>| {
        // Mandy and swapped Vicki always enforce their exact tone-matched genitals (overriding any
        // stale Lucia `ITEM_FR1_GENITALS` on Lucia's ped). Ambient/nudist-beach women who already
        // wear their own native `SLOT_FEMALE_GENITALS` keep it intact instead of stacking a second mesh.
        let force_exact = profile.is_mandy || profile.genitals == ITEM_GENITALS_VICKI_TAN;
        let already_has_genitals = if force_exact {
            cur_worn
                .iter()
                .any(|w| w.slot == SLOT_FEMALE_GENITALS && w.item == profile.genitals)
        } else {
            cur_worn.iter().any(|w| w.slot == SLOT_FEMALE_GENITALS)
        };
        if profile.genitals != 0 && !already_has_genitals {
            let var = if profile.genitals_variant != 0 {
                profile.genitals_variant
            } else {
                BASE_VARIANT
            };
            out.push(Piece {
                item: profile.genitals,
                variant: var,
                slot: SLOT_FEMALE_GENITALS,
            });
        }
        if profile.pubic_hair != 0
            && !cur_worn
                .iter()
                .any(|w| w.slot == SLOT_BODYHAIR_GENITALS && w.item == profile.pubic_hair)
        {
            out.push(Piece {
                item: profile.pubic_hair,
                variant: BASE_VARIANT,
                slot: SLOT_BODYHAIR_GENITALS,
            });
        }
    };
    match level {
        StripLevel::None => {}
        StripLevel::StageLingerie => {
            if profile.is_mandy {
                need.push(Piece {
                    item: ITEM_MANDY_BIKINI_TOP,
                    variant: BASE_VARIANT,
                    slot: SLOT_BRAS,
                });
                need.push(Piece {
                    item: ITEM_MANDY_BIKINI_BOTTOM,
                    variant: BASE_VARIANT,
                    slot: SLOT_UNDIES,
                });
                need.push(Piece {
                    item: ITEM_MANDY_HEELS,
                    variant: BASE_VARIANT,
                    slot: SLOT_SHOES,
                });
                need.push(Piece {
                    item: ITEM_MANDY_NECKLACE,
                    variant: BASE_VARIANT,
                    slot: SLOT_NECKLACES,
                });
            } else {
                // Equip Vicki's verified `fr1` G-String Bikini + Thigh-High Stage Boots + Jewelry
                // (`packs.rpf@3c74010`, proven in `wardrobe.rs:346-356`) so Lucia puts on real
                // native stripper clothes even when clocking in from default street clothes!
                need.push(Piece {
                    item: ITEM_STAGE_BIKINI_TOP,
                    variant: BASE_VARIANT,
                    slot: SLOT_BRAS,
                });
                need.push(Piece {
                    item: ITEM_STAGE_GSTRING,
                    variant: BASE_VARIANT,
                    slot: SLOT_UNDIES,
                });
                need.push(Piece {
                    item: ITEM_STAGE_BOOTS,
                    variant: BASE_VARIANT,
                    slot: SLOT_BOOTS,
                });
                need.push(Piece {
                    item: ITEM_STAGE_NECKLACE,
                    variant: BASE_VARIANT,
                    slot: SLOT_NECKLACES,
                });
                need.push(Piece {
                    item: ITEM_STAGE_BRACELET,
                    variant: BASE_VARIANT,
                    slot: SLOT_BRACELETS,
                });
            }
        }
        StripLevel::Bikini => {
            if profile.is_mandy {
                need.push(Piece {
                    item: ITEM_MANDY_BIKINI_TOP,
                    variant: BASE_VARIANT,
                    slot: SLOT_BRAS,
                });
                need.push(Piece {
                    item: ITEM_MANDY_BIKINI_BOTTOM,
                    variant: BASE_VARIANT,
                    slot: SLOT_UNDIES,
                });
            }
        }
        StripLevel::BottomsOnly => {
            add_genitals(&mut need);
        }
        StripLevel::Top => {
            add_chest(&mut need);
        }
        StripLevel::Full => {
            add_chest(&mut need);
            add_genitals(&mut need);
        }
    }
    need
}

fn required_male_pieces(
    profile: MaleNudeProfile,
    cur_worn: &[Piece],
    level: StripLevel,
) -> Vec<Piece> {
    let mut need = Vec::new();
    if profile.is_jason || profile.genitals == 0 {
        return need;
    }
    match level {
        StripLevel::Full | StripLevel::BottomsOnly => {
            if !cur_worn.iter().any(|w| w.slot == SLOT_MALE_GENITALS) {
                let var = if profile.genitals_variant != 0 {
                    profile.genitals_variant
                } else {
                    BASE_VARIANT
                };
                need.push(Piece {
                    item: profile.genitals,
                    variant: var,
                    slot: SLOT_MALE_GENITALS,
                });
            }
        }
        StripLevel::None | StripLevel::StageLingerie | StripLevel::Bikini | StripLevel::Top => {}
    }
    need
}

/// Queues stripping `ped` down to `level`, recording every removed piece for clean exit restoration,
/// and adding skin-tone-matched nipples/areolas + `fr1` female genitals (for female NPCs) or
/// skin-tone-matched `mr1` male genitals (for non-Jason male NPCs) with `BASE_VARIANT`.
pub fn request_strip(ped: usize, level: StripLevel, is_female: bool) {
    if level == StripLevel::None || !is_ped_live(ped) {
        return;
    }
    let is_local_stage_shift =
        level == StripLevel::StageLingerie && crate::runtime::rva::local_player_ped() == Some(ped);
    if is_local_stage_shift {
        // Never block the player's own Wardrobe or Undress Wheel `APPLY_OUTFIT` during a free-roam shift.
        clear_outfit_locked_ped(ped);
    } else {
        add_outfit_locked_ped(ped);
    }
    let profile = if is_female {
        resolve_female_profile(ped)
    } else {
        FemaleNudeProfile::lucia_default()
    };
    let male_profile = if !is_female {
        resolve_male_profile(ped)
    } else {
        MaleNudeProfile::jason_native()
    };
    let want_stage_pack = is_female && level == StripLevel::StageLingerie;
    let pieces = worn_pieces(ped);
    note_worn_before(ped, &pieces);
    if is_female {
        let cur_model = ped_model_number(ped).unwrap_or(u32::MAX);
        let stage_bit = if want_stage_pack { 1u64 << 63 } else { 0 };
        let sig =
            stage_bit | (((cur_model as u64) & 0x7FFF_FFFF) << 32) | (profile.genitals as u64);
        let required_missing = required_female_pieces(profile, &pieces, level)
            .iter()
            .any(|piece| !item_def_exists(piece.item));
        if cur_model == u32::MAX
            || LAST_PRELOADED_FEMALE_SIG.load(Ordering::Relaxed) != sig
            || required_missing
        {
            queue_female_preload(ped, want_stage_pack);
        }
    } else if !male_profile.is_jason {
        let cur_model = ped_model_number(ped).unwrap_or(u32::MAX);
        let sig = ((cur_model as u64) << 32) | (male_profile.genitals as u64);
        let age_ms = crate::now_ms().saturating_sub(LAST_PRELOADED_MALE_MS.load(Ordering::Relaxed));
        if cur_model == u32::MAX
            || LAST_PRELOADED_MALE_SIG.load(Ordering::Relaxed) != sig
            || age_ms >= 15_000
        {
            queue_male_preload(ped);
        }
    }

    let mut to_remove: Vec<Piece> = pieces
        .iter()
        .copied()
        .filter(|&p| piece_should_strip_for(p, level, is_female && profile.is_mandy))
        .collect();

    let mut to_add = Vec::new();
    let mut waiting_stage_defs = false;
    if is_female {
        let req = required_female_pieces(profile, &pieces, level);
        if level == StripLevel::StageLingerie && !req.is_empty() {
            let core_ready = req.iter().take(2).all(|np| item_def_exists(np.item));
            if !core_ready {
                // Wait for `packs.rpf@3c74010` / `@387e010` to finish streaming so we swap
                // default street clothes -> stage lingerie atomically in ONE request (zero naked flicker).
                waiting_stage_defs = true;
                to_remove.clear();
            }
        }
        if !waiting_stage_defs {
            for np in req {
                if !pieces.iter().any(|w| w.item == np.item) && item_def_exists(np.item) {
                    to_add.push(np);
                }
            }
        }
    } else {
        for np in required_male_pieces(male_profile, &pieces, level) {
            if !pieces.iter().any(|w| w.item == np.item) && item_def_exists(np.item) {
                to_add.push(np);
            }
        }
    }

    if is_female {
        sync_guest_skin(
            ped,
            level,
            &pieces,
            &mut to_remove,
            &mut to_add,
            item_def_exists,
        );
    }
    let Ok(mut st) = STATE.lock() else { return };
    let st = &mut *st;
    st.atomic_batches
        .retain(|b| b.ped != ped || b.label == "pov_restore_upper");
    st.restore_targets.retain(|(p, _)| *p != ped);
    if let Some(t) = st.targets.iter_mut().find(|t| t.ped == ped) {
        t.level = level;
        t.is_female = is_female;
        t.profile = profile;
        t.male_profile = male_profile;
        t.nude_retries = 0;
    } else {
        st.targets.push(ActiveTarget {
            ped,
            is_female,
            profile,
            male_profile,
            level,
            nude_retries: 0,
        });
    }

    let mut steps: Vec<(u32, u32, bool)> = Vec::new();
    if !to_remove.is_empty() {
        let added_snapshot: Vec<Piece> = st
            .added_nude
            .iter()
            .find(|(p, _)| *p == ped)
            .map(|(_, l)| l.clone())
            .unwrap_or_default();
        let entry = if let Some((_, list)) = st.saved.iter_mut().find(|(p, _)| *p == ped) {
            list
        } else {
            st.saved.push((ped, Vec::new()));
            &mut st.saved.last_mut().unwrap().1
        };
        for p in to_remove {
            // Never record mod-injected pieces (e.g. Stage Lingerie when later cycling to Nude) into `saved`.
            if !added_snapshot.iter().any(|a| a.item == p.item)
                && !entry.iter().any(|s| s.item == p.item)
            {
                entry.push(p);
            }
            steps.push((p.item, p.variant, false));
        }
    }

    if !to_add.is_empty() {
        let entry = if let Some((_, list)) = st.added_nude.iter_mut().find(|(p, _)| *p == ped) {
            list
        } else {
            st.added_nude.push((ped, Vec::new()));
            &mut st.added_nude.last_mut().unwrap().1
        };
        for p in to_add {
            if !entry.iter().any(|a| a.item == p.item) {
                entry.push(p);
            }
            let var = if p.variant == 0 {
                BASE_VARIANT
            } else {
                p.variant
            };
            steps.push((p.item, var, true));
        }
    }

    if !steps.is_empty() {
        st.atomic_batches.push_back(AtomicClothBatch {
            ped,
            steps,
            retries: 0,
            label: "strip",
        });
    } else if waiting_stage_defs {
        tracing::info!(
            "intimacy: StageLingerie waiting for stripper pack stream (ped={ped:#x}, is_mandy={})",
            profile.is_mandy
        );
    }

    HAS_WORK.store(true, Ordering::Release);
}

/// Preloads the native stripper lingerie pack (`packs.rpf@3c74010` / `@387e010`) onto `ped` on the
/// streaming-safe main-thread tick (`0x140C4CE10`) as soon as Lucia walks into a strip club, so
/// clicking `Clock In (Stage Lingerie)` swaps default clothes -> stripper outfit on frame 0!
pub fn request_preload_stage_lingerie(ped: usize) {
    if ped == 0 || !is_ped_live(ped) {
        return;
    }
    queue_female_preload(ped, true);
}

/// Queues a residency check for a specific 12-byte look descriptor at the frame-boundary callback.
/// Passive (no `RVA_LOAD_LOOK`) — used by saved-look scans that walk up to 40 looks per actor.
pub fn request_preload_look(model_idx: u32, look12: [u8; 12]) -> u64 {
    queue_preload_look(model_idx, look12, false)
}

/// Queues an active look load for a specific ped model, submitted on the next frame-boundary
/// stream hook with the proven asynchronous flag (`1`). Used before spawning a ped whose exact
/// look must be resident so `CreatePedDirect` never creates an invisible stock-look shell.
pub fn request_load_look(model_idx: u32, look12: [u8; 12]) -> u64 {
    queue_preload_look(model_idx, look12, true)
}

fn queue_preload_look(model_idx: u32, look12: [u8; 12], active_load: bool) -> u64 {
    let id = NEXT_PRELOAD_LOOK_ID.fetch_add(1, Ordering::Relaxed);
    let Ok(mut queue) = PRELOAD_LOOK.lock() else {
        tracing::error!("intimacy[stream]: preload look queue mutex poisoned");
        return 0;
    };
    queue.push_back((id, model_idx, look12, active_load));
    if queue.len() > 64 {
        let dropped = queue.pop_front();
        tracing::warn!("intimacy[stream]: dropped stale preload look request {dropped:?}");
    }
    PRELOAD_LOOK_PENDING.store(true, Ordering::Release);
    id
}

/// Consumes the matching residency-check result for `request_id`.
pub fn take_preloaded_look(request_id: u64) -> Option<([u8; 12], bool)> {
    let mut done = PRELOAD_LOOK_DONE.lock().ok()?;
    let index = done.iter().position(|(id, _, _, _)| *id == request_id)?;
    let (_, _, look, loaded) = done.remove(index)?;
    Some((look, loaded))
}

/// Queues preloading Mandy's chest/nude clothing packs on the streaming-safe main-thread tick (`0x140C4CE10`).
pub fn request_preload_mandy_files(ped: usize) {
    if ped != 0 {
        queue_female_preload(ped, false);
    }
}

/// Queues preloading a non-Jason male NPC's skin-tone-matched `mr1` genital pack on `0x140C4CE10`.
pub fn request_preload_male_files(ped: usize) {
    if ped != 0 && !is_jason_ped(ped) {
        queue_male_preload(ped);
    }
}

fn queue_female_preload(ped: usize, need_stage_pack: bool) {
    queue_outfit_preload(ped, false, need_stage_pack);
    if need_stage_pack {
        // This signature deduplicates requests, not residency. Explicit stage-pack retries must
        // invalidate it until the required item definitions are actually visible.
        LAST_PRELOADED_FEMALE_SIG.store(u64::MAX, Ordering::Release);
    }
}

fn should_submit_female_preload(
    model_num: u32,
    previous_sig: u64,
    signature: u64,
    required_missing: bool,
) -> bool {
    model_num == u32::MAX || previous_sig != signature || required_missing
}

fn queue_male_preload(ped: usize) {
    queue_outfit_preload(ped, true, false);
}

fn take_pending_preload_requests() -> [(usize, bool); 2] {
    if let Some(job) = next_outfit_preload() {
        if !is_ped_live(job.ped) || crate::runtime::rva::entity_handle(job.ped) != Some(job.handle)
        {
            return [(0, false); 2];
        }
        if job.male {
            [(0, false), (job.ped, false)]
        } else {
            [(job.ped, job.stage), (0, false)]
        }
    } else {
        [(0, false); 2]
    }
}

pub fn outfit_transition_busy(ped: usize) -> bool {
    if has_pending_our_cloth_req(ped) {
        return true;
    }
    STATE.lock().is_ok_and(|state| {
        state.atomic_batches.iter().any(|batch| batch.ped == ped)
            || state
                .restore_targets
                .iter()
                .any(|(target_ped, _)| *target_ped == ped)
    })
}

/// Freezes both actors in place (without teleporting) while the native Pipework choice dialog is open
/// so Mandy does not walk away before the player chooses an option.
pub fn request_freeze_for_modal(a0: usize, a1: usize) {
    crate::runtime::mission::mandy_sink::set_frozen_task_peds(a0, a1, 0);
    set_protected_scene_peds(a0, a1, 0);
    let Ok(mut st) = STATE.lock() else { return };
    st.locked.clear();
    for ped in [a0, a1] {
        if let Some(pos) = entity_world_pos(ped) {
            st.locked.push(LockedActor {
                ped,
                pos,
                yaw: 0.0,
                teleport_on_drift: false,
                needs_post_blend_sync: false,
                pre_scene: None,
                clear_tasks: false,
            });
            st.entity_cmds.push_back(EntityCmd::FreezeInPlace { ped });
        }
    }
    if !st.entity_cmds.is_empty() {
        HAS_WORK.store(true, Ordering::Release);
    }
}

/// Returns true while queued script-thread `EntityCmd`s (such as `Unlock` safe-exit teleports)
/// are still waiting to run on `scrThread::UpdateAll` (`tid == 0`).
pub fn has_pending_entity_cmds() -> bool {
    STATE.lock().is_ok_and(|st| !st.entity_cmds.is_empty())
}

/// Queues locking both scene actors on the script thread: freezes their C++ `aiTaskTree`, disables
/// collision, teleports both peds cleanly to their anchor transforms, and freezes physics solid.
/// `pre_a0` / `pre_a1` optionally record safe separated exit transforms to restore cleanly on exit
/// BEFORE collision is re-enabled (preventing wall/furniture/car capsule overlap & sky launches).
/// `clear_tasks` clears stale climb/vault/follow AI tasks at `tid == 0` for free-roam scenes
/// (`false` for Pipework's Mandy kitchen mission so her `CAnimScene` stays intact).
pub fn request_lock_actors(
    a0: usize,
    pos0: Vec3,
    yaw0: f32,
    a1: usize,
    pos1: Vec3,
    yaw1: f32,
    pre_a0: Option<(Vec3, f32)>,
    pre_a1: Option<(Vec3, f32)>,
    third: Option<(usize, Vec3, f32, (Vec3, f32))>,
    clear_tasks: bool,
) {
    let a2 = third.map_or(0, |t| t.0);
    crate::runtime::mission::mandy_sink::set_frozen_task_peds(a0, a1, a2);
    clear_all_locked_pos_peds();
    set_protected_scene_peds(a0, a1, a2);
    let Ok(mut st) = STATE.lock() else { return };
    st.locked.clear();
    let pair = [(a0, pos0, yaw0, pre_a0), (a1, pos1, yaw1, pre_a1)];
    let extra = third.map(|(p, pos, yaw, pre)| (p, pos, yaw, Some(pre)));
    for (ped, pos, yaw, pre_scene) in pair.into_iter().chain(extra) {
        st.locked.push(LockedActor {
            ped,
            pos,
            yaw,
            pre_scene,
            clear_tasks,
            teleport_on_drift: true,
            needs_post_blend_sync: false,
        });
        st.entity_cmds.push_back(EntityCmd::Lock {
            ped,
            pos,
            yaw,
            clear_tasks,
        });
    }
    HAS_WORK.store(true, Ordering::Release);
}

/// Queues hiding Mandy's nearby handheld/counter `CObject` props (such as the wooden cigar box)
/// using the game's real `CEntity::SetIsVisibleForModule` (`0x140B19CC0`, module bit 15, `update_attached = 1`)
/// without detaching or deleting mission props.
pub fn request_hide_nearby_props(mandy_pos: Vec3, _anchor_pos: Vec3) {
    let Ok(mut st) = STATE.lock() else { return };
    st.prop_cmds.push_back(PropCmd::HideNearby { mandy_pos });
    HAS_WORK.store(true, Ordering::Release);
}

/// Queues restoring stock visibility on all props hidden during the intimacy scene (`0x140B19CC0`).
pub fn request_restore_hidden_props() {
    let Ok(mut st) = STATE.lock() else { return };
    st.prop_cmds.push_back(PropCmd::RestoreAll);
    HAS_WORK.store(true, Ordering::Release);
}

/// Updates a locked actor's physics/world coordinates immediately (used when nudging alignment live).
pub fn request_move_actor(ped: usize, pos: Vec3, yaw: f32) {
    let Ok(mut st) = STATE.lock() else { return };
    if let Some(la) = st.locked.iter_mut().find(|x| x.ped == ped) {
        la.pos = pos;
        la.yaw = yaw;
    }
    st.entity_cmds.push_back(EntityCmd::Move { ped, pos, yaw });
    HAS_WORK.store(true, Ordering::Release);
}

/// Updates the stored lock coordinates without issuing a mid-crossfade `SET_ENTITY_COORDS` teleport
/// (safe for per-stage offset adjustments smoothly interpolated by `anchor_ped_matrix`; once the
/// stage cross-fade completes, `enforce_keep_locked` syncs `phInst` once cleanly).
pub fn update_locked_target(ped: usize, pos: Vec3, yaw: f32) {
    let Ok(mut st) = STATE.lock() else { return };
    if let Some(la) = st.locked.iter_mut().find(|x| x.ped == ped) {
        la.pos = pos;
        la.yaw = yaw;
        la.needs_post_blend_sync = true;
    }
}

/// Freezes a parked `CVehicle*` for the duration of a car scene so it never rolls away on a slope
/// or shifts when actors detach from the seats; automatically unfrozen by `request_unlock_all()`.
pub fn request_lock_vehicle(veh: usize) {
    if veh == 0 {
        return;
    }
    let Ok(mut st) = STATE.lock() else { return };
    if st.locked_vehicle == Some(veh) {
        return;
    }
    if let Some(prev) = st.locked_vehicle.replace(veh) {
        st.entity_cmds
            .push_back(EntityCmd::UnlockVehicle { veh: prev });
    }
    st.entity_cmds.push_back(EntityCmd::LockVehicle { veh });
    HAS_WORK.store(true, Ordering::Release);
}

/// Unfreezes all locked actors (and any locked car-scene vehicle), restores pre-scene/car-exit
/// transforms if recorded, and re-enables collision.
pub fn request_unlock_all() {
    let Ok(mut st) = STATE.lock() else { return };
    let prev = std::mem::take(&mut st.locked);
    if prev.is_empty() {
        crate::runtime::mission::mandy_sink::clear_all_frozen_task_peds();
        clear_all_locked_pos_peds();
        clear_all_protected_scene_peds();
    }
    let restore_pending = st.atomic_batches.iter().any(|b| b.label == "restore");
    let unlock_not_before = if restore_pending {
        crate::now_ms().saturating_add(220)
    } else {
        0
    };
    for la in prev {
        st.entity_cmds.push_back(EntityCmd::Unlock {
            ped: la.ped,
            restore_pos: la.pre_scene,
            clear_tasks: la.clear_tasks,
            not_before_ms: unlock_not_before,
        });
    }
    if let Some(veh) = st.locked_vehicle.take() {
        st.entity_cmds.push_back(EntityCmd::UnlockVehicle { veh });
    }
    if !st.entity_cmds.is_empty() {
        HAS_WORK.store(true, Ordering::Release);
    }
}

/// Locks a single ped cleanly onto a stripper pole anchor at `tid == 0` (`scrThread::UpdateAll`):
/// disables Havok collision with the solid pole collider, snaps to `(pos, yaw)`, freezes root
/// physics so gravity cannot pull the dancer through the floor, and blocks position drift while
/// `TASK_SCRIPTED_ANIMATION` animates the skeleton freely.
pub fn request_pole_lock(ped: usize, pos: Vec3, yaw: f32) {
    if ped == 0 {
        return;
    }
    let Ok(mut st) = STATE.lock() else { return };
    st.entity_cmds.push_back(EntityCmd::Lock {
        ped,
        pos,
        yaw,
        clear_tasks: false,
    });
    HAS_WORK.store(true, Ordering::Release);
}

/// Clears the customer's ambient tasks at the tid-0 barrier before locking them for a paired dance.
pub fn request_lap_customer_lock(ped: usize, pos: Vec3, yaw: f32) {
    if ped == 0 {
        return;
    }
    let Ok(mut st) = STATE.lock() else { return };
    st.entity_cmds
        .push_back(EntityCmd::LockLapCustomer { ped, pos, yaw });
    HAS_WORK.store(true, Ordering::Release);
}

/// Repositions a pole-locked ped cleanly at `tid == 0` (`scrThread::UpdateAll`) when switching to a
/// pole move with a different local hand-grip offset relative to the metal pole cylinder.
pub fn request_pole_move(ped: usize, pos: Vec3, yaw: f32) {
    if ped == 0 {
        return;
    }
    let Ok(mut st) = STATE.lock() else { return };
    st.entity_cmds.push_back(EntityCmd::Move { ped, pos, yaw });
    HAS_WORK.store(true, Ordering::Release);
}

/// Unlocks a pole-dancing ped cleanly at `tid == 0` (`scrThread::UpdateAll`), teleporting her to a
/// safe grounded exit point clear of the pole BEFORE unfreezing and re-enabling collision.
pub fn request_pole_unlock(ped: usize, exit_pos: Vec3, exit_yaw: f32) {
    if ped == 0 {
        return;
    }
    clear_locked_pos_ped(ped);
    let Ok(mut st) = STATE.lock() else { return };
    st.entity_cmds.push_back(EntityCmd::Unlock {
        ped,
        restore_pos: Some((exit_pos, exit_yaw)),
        clear_tasks: false,
        not_before_ms: 0,
    });
    HAS_WORK.store(true, Ordering::Release);
}

/// Forces `ped` back to `MOTIONSTATE_IDLE` at the `tid == 0` barrier after a paired lap dance,
/// clearing any residual `CTaskScriptedAnimation` pose that survived `STOP_ANIM_TASK`.
pub fn request_force_idle_motion(ped: usize) {
    if ped == 0 {
        return;
    }
    let Ok(mut st) = STATE.lock() else { return };
    st.entity_cmds.push_back(EntityCmd::ForceIdleMotion { ped });
    HAS_WORK.store(true, Ordering::Release);
}

/// Queues a native in-game Type 1 on-screen feed notification to display on the next script tick.
/// Every mod message replaces the one before it straight away instead of waiting in line.
pub fn request_toast(title: &str, body: &str, duration_secs: f32) {
    push_toast(title, body, duration_secs, true);
}

/// Same as [`request_toast`], but cancels the previous replacing toast (shown or still waiting) first.
pub fn request_replacing_toast(title: &str, body: &str, duration_secs: f32) {
    push_toast(title, body, duration_secs, true);
}

fn push_toast(title: &str, body: &str, duration_secs: f32, replaces: bool) {
    let title = crate::vise::i18n::translate_owned(title);
    let body = crate::vise::i18n::translate_owned(body);
    let Ok(t) = CString::new(title.replace('\0', "")) else {
        return;
    };
    let Ok(b) = CString::new(body.replace('\0', "")) else {
        return;
    };
    let Ok(mut st) = STATE.lock() else { return };
    if replaces {
        st.toasts.retain(|t| !t.replaces);
    }
    if st.toasts.len() >= 4 {
        st.toasts.pop_front();
    }
    st.toasts.push_back(ToastMsg {
        title: t,
        body: b,
        duration: duration_secs,
        replaces,
    });
    HAS_WORK.store(true, Ordering::Release);
}

static LAST_POV_HIDE_CHECK_MS: AtomicU64 = AtomicU64::new(0);

/// Temporarily hides or restores actor0's `BODYUPPERS` + upper body-hair pieces ONLY while inside
/// a first-person POV pack (`sfm_pov_pack`) in `Actor0Pov`, keeping his hips (`BODYLOWERS`) and
/// entire erect penis (`MALE_GENITALS`) 100% visible while preventing chest/arm mesh blocking.
///
/// Race-proof against initial `strip`: waits until any queued batch on `ped` finishes AND until
/// `strip`'s async callback commits, and re-verifies every 350 ms while active so a late `strip`
/// callback can never leave chest hair on screen. Restores immediately when `hide == false`.
pub fn sync_pov_hide_upper(ped: usize, hide: bool) {
    if ped == 0 {
        return;
    }
    if hide {
        if !is_ped_live(ped) {
            return;
        }
        let now = crate::now_ms();
        let already_hidden = {
            let Ok(st) = STATE.lock() else { return };
            if st.atomic_batches.iter().any(|b| b.ped == ped) {
                return;
            }
            st.pov_hidden_upper.as_ref().is_some_and(|(p, _)| *p == ped)
        };
        if already_hidden {
            let prev = LAST_POV_HIDE_CHECK_MS.load(Ordering::Relaxed);
            if now.saturating_sub(prev) < 350 {
                return;
            }
            LAST_POV_HIDE_CHECK_MS.store(now, Ordering::Relaxed);
        }
        let worn = worn_pieces(ped);
        if !already_hidden
            && worn
                .iter()
                .any(|&p| piece_should_strip(p, StripLevel::Full))
        {
            return;
        }
        let to_hide: Vec<Piece> = worn
            .into_iter()
            .filter(|p| POV_UPPER_HIDE_SLOTS.contains(&p.slot))
            .collect();
        if to_hide.is_empty() {
            return;
        }
        LAST_POV_HIDE_CHECK_MS.store(now, Ordering::Relaxed);
        let desc: Vec<String> = to_hide
            .iter()
            .map(|p| format!("{:#x}:{:#x}", p.slot, p.item))
            .collect();
        tracing::info!(
            "intimacy/pov: {} {} upper-body piece(s) on ped={ped:#x} [{}]",
            if already_hidden {
                "re-hiding"
            } else {
                "hiding"
            },
            to_hide.len(),
            desc.join(", ")
        );
        let steps: Vec<(u32, u32, bool)> =
            to_hide.iter().map(|p| (p.item, p.variant, false)).collect();
        if let Ok(mut st) = STATE.lock() {
            match st.pov_hidden_upper.as_mut() {
                Some((p, saved_list)) if *p == ped => {
                    for pc in to_hide {
                        if !saved_list.contains(&pc) {
                            saved_list.push(pc);
                        }
                    }
                }
                _ => {
                    st.pov_hidden_upper = Some((ped, to_hide));
                }
            }
            st.atomic_batches.push_back(AtomicClothBatch {
                ped,
                steps,
                retries: 0,
                label: "pov_hide_upper",
            });
            HAS_WORK.store(true, Ordering::Release);
        }
    } else if let Ok(mut st) = STATE.lock() {
        LAST_POV_HIDE_CHECK_MS.store(0, Ordering::Relaxed);
        if let Some((saved_ped, pieces)) = st.pov_hidden_upper.take() {
            if !pieces.is_empty() && is_ped_live(saved_ped) {
                tracing::info!(
                    "intimacy/pov: restoring {} upper-body piece(s) on ped={saved_ped:#x}",
                    pieces.len()
                );
                let steps: Vec<(u32, u32, bool)> = pieces
                    .iter()
                    .map(|p| {
                        let var = if p.variant == 0 {
                            BASE_VARIANT
                        } else {
                            p.variant
                        };
                        (p.item, var, true)
                    })
                    .collect();
                st.atomic_batches.push_back(AtomicClothBatch {
                    ped: saved_ped,
                    steps,
                    retries: 0,
                    label: "pov_restore_upper",
                });
                HAS_WORK.store(true, Ordering::Release);
            }
        }
    }
}

fn snapshot_restore_steps(
    current: &[Piece],
    snapshot: &[Piece],
    managed_added: &[Piece],
) -> Vec<(u32, u32, bool)> {
    let mut steps: Vec<(u32, u32, bool)> = Vec::new();
    let in_snapshot = |piece: &Piece| snapshot.iter().any(|saved| saved.item == piece.item);
    let is_snapshot_managed_slot = |slot: u32| {
        TOP_SLOTS.contains(&slot)
            || FULL_EXTRA_SLOTS.contains(&slot)
            || matches!(
                slot,
                SLOT_BODYNIPPLES
                    | SLOT_AREOLAS
                    | SLOT_FEMALE_GENITALS
                    | SLOT_MALE_GENITALS
                    | SLOT_BODYHAIR_GENITALS
                    | SLOT_VICKI_STAGE_SKIN
            )
    };
    for piece in current
        .iter()
        .filter(|piece| !in_snapshot(piece) && is_snapshot_managed_slot(piece.slot))
        .chain(managed_added.iter().filter(|piece| {
            !in_snapshot(piece) && current.iter().any(|worn| worn.item == piece.item)
        }))
    {
        if !steps
            .iter()
            .any(|(item, _, add)| *item == piece.item && !*add)
        {
            steps.push((piece.item, piece.variant, false));
        }
    }
    for piece in snapshot {
        if !current.iter().any(|worn| {
            worn.item == piece.item && wear_variant(worn.variant) == wear_variant(piece.variant)
        }) {
            let variant = wear_variant(piece.variant);
            steps.push((piece.item, variant, true));
        }
    }
    steps
}

fn original_outfit_snapshot(current: &[Piece], saved: &[Piece], added: &[Piece]) -> Vec<Piece> {
    let saved_slot = |slot: u32| saved.iter().any(|piece| piece.slot == slot);
    let mut snapshot: Vec<Piece> = current
        .iter()
        .copied()
        .filter(|piece| {
            !saved_slot(piece.slot)
                && !added
                    .iter()
                    .any(|added_piece| added_piece.item == piece.item)
                && is_snapshot_managed_piece(*piece)
        })
        .collect();
    for piece in saved {
        if !snapshot.iter().any(|present| present.slot == piece.slot) {
            snapshot.push(*piece);
        }
    }
    snapshot
}

#[inline]
fn is_snapshot_managed_piece(piece: Piece) -> bool {
    TOP_SLOTS.contains(&piece.slot)
        || FULL_EXTRA_SLOTS.contains(&piece.slot)
        || matches!(
            piece.slot,
            SLOT_BODYNIPPLES
                | SLOT_AREOLAS
                | SLOT_FEMALE_GENITALS
                | SLOT_MALE_GENITALS
                | SLOT_BODYHAIR_GENITALS
                | SLOT_VICKI_STAGE_SKIN
        )
}

/// Restores the exact outfit captured before a private dance and retries until the snapshot is
/// present. This avoids rebuilding streamed Stage Lingerie from a level-only description.
pub fn request_restore_outfit_snapshot(ped: usize, snapshot: &[Piece]) {
    if snapshot.is_empty() || !is_ped_live(ped) {
        return;
    }
    clear_outfit_locked_ped(ped);
    let current = worn_pieces(ped);
    let Ok(mut st) = STATE.lock() else { return };
    st.atomic_batches.retain(|batch| batch.ped != ped);
    st.targets.retain(|target| target.ped != ped);
    st.restore_targets
        .retain(|(target_ped, _)| *target_ped != ped);
    st.restore_targets.push((ped, snapshot.to_vec()));
    let managed_added = st
        .added_nude
        .iter()
        .find(|(target_ped, _)| *target_ped == ped)
        .map(|(_, pieces)| pieces.as_slice())
        .unwrap_or(&[]);
    let steps = snapshot_restore_steps(&current, snapshot, managed_added);
    if !steps.is_empty() {
        st.atomic_batches.push_back(AtomicClothBatch {
            ped,
            steps,
            retries: 0,
            label: "restore_snapshot",
        });
    }
    HAS_WORK.store(true, Ordering::Release);
    tracing::info!(
        "intimacy: private-dance outfit snapshot restore queued for ped={ped:#x}: {} piece(s)",
        snapshot.len()
    );
}

/// Restores one actor's original outfit and removes any injected nude pieces. Unlike a one-shot
/// atomic batch, this registers a `restore_targets` snapshot so `enforce_keep_stripped` keeps
/// re-checking the ped (streaming missing look definitions and retrying) until the outfit is
/// actually back on — adopted world companions are often still streaming when they are dismissed.
pub fn request_restore_ped(ped: usize) {
    if !is_ped_live(ped) {
        return;
    }
    clear_outfit_locked_ped(ped);
    let Ok(mut st) = STATE.lock() else { return };
    st.atomic_batches.retain(|b| b.ped != ped);
    st.targets.retain(|t| t.ped != ped);
    st.restore_targets.retain(|(p, _)| *p != ped);
    let saved: Vec<Piece> = st
        .saved
        .iter()
        .find(|(p, _)| *p == ped)
        .map(|(_, pieces)| pieces.clone())
        .unwrap_or_default();
    let added: Vec<Piece> = st
        .added_nude
        .iter()
        .find(|(p, _)| *p == ped)
        .map(|(_, pieces)| pieces.clone())
        .unwrap_or_default();
    st.saved.retain(|(p, _)| *p != ped);
    st.added_nude.retain(|(p, _)| *p != ped);
    let mut upper: Vec<Piece> = Vec::new();
    if let Some((hp, pieces)) = st.pov_hidden_upper.take() {
        if hp == ped {
            upper = pieces;
        } else {
            st.pov_hidden_upper = Some((hp, pieces));
        }
    }
    let current = worn_pieces(ped);
    let mut snapshot = original_outfit_snapshot(&current, &saved, &added);
    for p in upper {
        if !snapshot.iter().any(|s| s.item == p.item) {
            snapshot.push(p);
        }
    }
    let steps = snapshot_restore_steps(&current, &snapshot, &added);
    st.restore_targets.push((ped, snapshot.clone()));
    if !steps.is_empty() {
        st.atomic_batches.push_back(AtomicClothBatch {
            ped,
            steps,
            retries: 0,
            label: "restore_snapshot",
        });
    }
    HAS_WORK.store(true, Ordering::Release);
    tracing::info!(
        "intimacy: outfit restore target registered for ped={ped:#x}: {} snapshot piece(s), {} immediate step(s)",
        snapshot.len(),
        st.atomic_batches
            .iter()
            .find(|b| b.ped == ped)
            .map(|b| b.steps.len())
            .unwrap_or(0)
    );
}

/// Queues removing any injected nude pieces and putting back every clothing piece removed during the scene
/// using ONE atomic game clothing request per ped (`put_pieces_atomic_locked`), retrying cleanly if `flags_busy`.
pub fn request_restore_all() {
    request_restore_all_inner(None);
}

/// Restores every ped but retains `preserve_ped`'s original-outfit bookkeeping for a later
/// terminal restore. Used when a club VIP VISF scene stops: first re-establish the captured shift
/// outfit, while retaining the player's pre-shift street outfit for a later clock-out.
pub fn request_restore_all_preserving_baseline(preserve_ped: usize) {
    request_restore_all_inner((preserve_ped != 0).then_some(preserve_ped));
}

fn request_restore_all_inner(preserve_ped: Option<usize>) {
    clear_all_outfit_locked_peds();
    if let Ok(mut diagnostics) = RESTORE_DIAGNOSTICS.lock() {
        diagnostics.clear();
    }
    // Allow subsequent scenes to re-pin the male skin-tone genital pack in VRAM after removal.
    LAST_PRELOADED_MALE_SIG.store(u64::MAX, Ordering::Relaxed);
    let Ok(mut st) = STATE.lock() else { return };
    st.atomic_batches.clear();
    st.targets.clear();
    st.restore_targets.clear();
    let added = std::mem::take(&mut st.added_nude);
    let mut saved = std::mem::take(&mut st.saved);
    if saved.is_empty() && added.is_empty() {
        clear_worn_before();
    }
    LAST_POV_HIDE_CHECK_MS.store(0, Ordering::Relaxed);
    if let Some((hp, upper_pieces)) = st.pov_hidden_upper.take() {
        if let Some((_, list)) = saved.iter_mut().find(|(p, _)| *p == hp) {
            for up in upper_pieces {
                if !list.contains(&up) {
                    list.push(up);
                }
            }
        } else {
            saved.push((hp, upper_pieces));
        }
    }
    if let Some(ped) = preserve_ped {
        st.added_nude.extend(
            added
                .iter()
                .filter(|(target_ped, _)| *target_ped == ped)
                .cloned(),
        );
        st.saved.extend(
            saved
                .iter()
                .filter(|(target_ped, _)| *target_ped == ped)
                .cloned(),
        );
    }

    // Collect distinct peds in order (Jason + Mandy) and build one atomic batch per ped:
    // all injected-nude removals first, then all saved original clothing additions.
    let mut peds: Vec<usize> = Vec::new();
    for (ped, _) in &saved {
        if !peds.contains(ped) {
            peds.push(*ped);
        }
    }
    for (ped, _) in &added {
        if !peds.contains(ped) {
            peds.push(*ped);
        }
    }
    for ped in peds {
        if crate::people::outfit_scope::is_scoped(ped) {
            // The flow-level ownership boundary captured this ped's complete entry outfit.
            // Rebuilding from `saved` here would treat still-worn pre-flow garments in managed
            // slots as if we had injected them, strip them, and then fail to re-add items whose
            // wardrobe definitions are not in REQ_ADD's catalog (observed on male street clients).
            tracing::info!(
                "intimacy[outfit-scope]: deferring global restore for scoped ped={ped:#x}; flow exit restores full baseline"
            );
            continue;
        }
        let added_for_ped = added
            .iter()
            .find(|(target_ped, _)| *target_ped == ped)
            .map(|(_, pieces)| pieces.as_slice())
            .unwrap_or(&[]);
        let saved_for_ped = saved
            .iter()
            .find(|(target_ped, _)| *target_ped == ped)
            .map(|(_, pieces)| pieces.as_slice())
            .unwrap_or(&[]);
        if !saved_for_ped.is_empty() {
            let desc: Vec<String> = saved_for_ped
                .iter()
                .map(|p| format!("{:#x}:{:#x}(var={:#x})", p.slot, p.item, p.variant))
                .collect();
            tracing::info!(
                "intimacy: atomic restore queued for ped={ped:#x}: {} saved piece(s) [{}]",
                saved_for_ped.len(),
                desc.join(", ")
            );
        }
        let current = worn_pieces(ped);
        let snapshot = original_outfit_snapshot(&current, saved_for_ped, added_for_ped);
        let steps = snapshot_restore_steps(&current, &snapshot, added_for_ped);
        st.restore_targets
            .retain(|(target_ped, _)| *target_ped != ped);
        st.restore_targets.push((ped, snapshot));
        if !steps.is_empty() {
            st.atomic_batches.push_back(AtomicClothBatch {
                ped,
                steps,
                retries: 0,
                label: "restore",
            });
        }
    }

    if !st.atomic_batches.is_empty()
        || !st.restore_targets.is_empty()
        || !st.entity_cmds.is_empty()
        || !st.prop_cmds.is_empty()
        || !st.hidden_objects.is_empty()
    {
        LAST_STEP_MS.store(0, Ordering::Relaxed);
        HAS_WORK.store(true, Ordering::Release);
    } else {
        HAS_WORK.store(false, Ordering::Release);
    }
}

pub fn clear_strip_target(ped: usize) {
    if let Ok(mut st) = STATE.lock() {
        st.targets.retain(|target| target.ped != ped);
        st.atomic_batches
            .retain(|batch| batch.ped != ped || batch.label == "restore");
    }
}

/// Reads `(layer_count_at_154, ped_comp_is_req_mode)` from `CPedComponent*` (`0x140FE83B0` & `0x1405C79A0`).
/// `APPLY_OUTFIT` (`0x1427785DF`) hard-rejects any `add` when `[comp + 0x154] > 0x17` (23).
fn ped_comp_diag(ped: usize) -> Option<(u32, u8)> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let ped_handle = unsafe { rd::<u32>(ped + 0x9C)? };
    unsafe {
        let get_comp: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_COMP);
        let comp = get_comp(ped_handle);
        if comp < 0x1_0000 {
            return None;
        }
        let layers = rd::<u32>(comp + 0x154).unwrap_or(0);
        let is_req_mode: extern "win64" fn(usize) -> u8 =
            std::mem::transmute(b + RVA_PED_COMP_IS_REQ_MODE);
        Some((layers, is_req_mode(comp)))
    }
}

/// Applies all removals and additions for `ped` in ONE atomic game clothing request
/// (exact verified sequence of `0x143850c10` / `wardrobe.rs:1169-1286`):
/// `req_alloc -> req_init -> req_attach -> req_remove* -> req_add* -> req_submit`.
/// Works natively on BOTH player peds (`kind == 3`) AND preset NPCs like Mandy (`kind == 4`):
/// `ReqAttachInner` (`0x141AD8E10`) clones `worn_pieces` (`[comp + 0x160]`) and `ReqApply`
/// (`0x1427782F0`) passes `r8b = 2` (replace all layers) to `0x1419E4E60`, converting Mandy
/// cleanly to a single composed `kind == 3` layer (`[comp + 0x154] == 1`) instead of stacking
/// `kind == 1` layers past `APPLY_OUTFIT`'s 24-layer limit (`0x1427785DF`).
///
/// Returns `Err(3)` when the ped's clothing state machine is busy (`b94 & 0x80` or `b120 & 0x80`).
unsafe fn put_pieces_atomic_locked(ped: usize, steps: &[(u32, u32, bool)]) -> Result<(), u8> {
    if steps.is_empty() {
        return Ok(());
    }
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return Err(1);
    }
    let Some(ped_handle) = (unsafe { rd::<u32>(ped + 0x9C) }) else {
        return Err(1);
    };
    unsafe {
        let get_comp: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_COMP);
        let comp = get_comp(ped_handle);
        if comp < 0x1_0000 {
            return Err(2);
        }
        let get_flags: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_FLAGS);
        let fl = get_flags(ped_handle);
        if fl >= 0x1_0000 {
            let b94 = rd::<u8>(fl + 0x94).unwrap_or(0);
            let b120 = rd::<u8>(fl + 0x120).unwrap_or(0);
            if (b94 & 0x80) != 0 || (b120 & 0x80) != 0 {
                return Err(3);
            }
        }
        let get_info: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_REQ_INFO);
        let info = get_info(ped_handle);
        if info < 0x1_0000 {
            return Err(5);
        }
        let req_flags = rd::<u8>(info + 0x2A).unwrap_or(0);

        let pool = rd::<usize>(b + RVA_PED_POOL).unwrap_or(0);
        if pool < 0x1_0000 {
            return Err(6);
        }
        let (Some(pool_base), Some(pool_stride), Some(pool_flags)) = (
            rd::<usize>(pool),
            rd::<u32>(pool + 0x08),
            rd::<usize>(pool + 0x28),
        ) else {
            return Err(6);
        };
        if pool_stride == 0 || ped < pool_base || pool_flags < 0x1_0000 {
            return Err(6);
        }
        let idx = (ped - pool_base) / (pool_stride as usize);
        let Some(slot_word) = rd::<u32>(pool_flags + idx * 4) else {
            return Err(6);
        };
        let guid = (slot_word & 0x07FE_0000) | ((idx as u32) & 0x1_FFFF);

        let req_alloc: extern "win64" fn(*mut u32, *mut [u8; 24], u8) =
            std::mem::transmute(b + RVA_REQ_ALLOC);
        let req_init: extern "win64" fn(u32) = std::mem::transmute(b + RVA_REQ_INIT);
        let req_attach: extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_REQ_ATTACH);
        let req_remove: extern "win64" fn(u32, u32) = std::mem::transmute(b + RVA_REQ_REMOVE);
        let req_add: extern "win64" fn(*const [u32; 2], u32, u32, u32) =
            std::mem::transmute(b + RVA_REQ_ADD);
        let req_submit: extern "win64" fn(u32, u8, *const [usize; 4], *const [usize; 4]) =
            std::mem::transmute(b + RVA_REQ_SUBMIT);

        let mut req_id = 0xFFFF_FFFFu32;
        let mut tmp = [0u8; 24];
        req_alloc(&mut req_id, &mut tmp, req_flags);
        if (req_id as u16) == 0xFFFF {
            return Err(7);
        }
        register_our_cloth_req(ped, req_id, crate::now_ms());
        req_init(req_id);
        req_attach(ped, req_id);
        for &(item, _, add) in steps {
            if !add {
                req_remove(item, req_id);
            }
        }
        for &(item, variant, add) in steps {
            if add {
                if is_non_protag_genitals_item(item) {
                    whitelist_nude_token_locked(b, item, variant);
                }
                let pair = [item, variant];
                req_add(&pair, req_id, 0, 0);
            }
        }

        let ctx1: [u32; 2] = [guid, req_id];
        let ctx2: u32 = req_id;
        let cb1: [usize; 4] = [
            ctx1.as_ptr() as usize,
            b + RVA_CB1_INVOKE,
            b + RVA_CB1_COPY,
            b + RVA_CB_NOOP,
        ];
        let cb2: [usize; 4] = [
            (&ctx2 as *const u32) as usize,
            b + RVA_CB2_INVOKE,
            b + RVA_CB2_COPY,
            b + RVA_CB_NOOP,
        ];
        req_submit(req_id, 1, &cb1, &cb2);
        Ok(())
    }
}

/// Registers an item's `0x92f4b557` genitals token in the game's global whitelist (`0x1478a94e0`,
/// checked by `req_add` at `0x141d8e224..0x141d8e25d`). Rockstar's `0x142773ff0` only whitelists
/// Jason (`0x7d49e472`/`0x76978833`) and Lucia (`0x5ba5864b`/`0x1058a252`/`0xc4a50ff5`), so
/// `req_add` silently rejects Mandy's `0x1ee1_efb2` unless its token is added via `0x142776a40`.
unsafe fn whitelist_nude_token_locked(b: usize, item: u32, variant: u32) {
    unsafe {
        if std::slice::from_raw_parts(
            (b + RVA_GET_NUDE_TOKEN) as *const u8,
            GET_NUDE_TOKEN_ENTRY.len(),
        ) != GET_NUDE_TOKEN_ENTRY
            || std::slice::from_raw_parts(
                (b + RVA_WHITELIST_ADD) as *const u8,
                WHITELIST_ADD_ENTRY.len(),
            ) != WHITELIST_ADD_ENTRY
        {
            return;
        }
        let item_def: extern "win64" fn(u32, u32) -> usize = std::mem::transmute(b + RVA_ITEM_DEF);
        let get_token: extern "win64" fn(u32, u32, u32) -> usize =
            std::mem::transmute(b + RVA_GET_NUDE_TOKEN);
        let whitelist_add: extern "win64" fn(u64) = std::mem::transmute(b + RVA_WHITELIST_ADD);
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + RVA_UNLOCK);

        let def = item_def(0, item);
        if def < 0x1_0000 {
            return;
        }
        let id = rd::<u32>(def).unwrap_or(item);
        let tag = get_token(id, variant, 0);
        if tag < 0x1_0000 {
            return;
        }
        let token = rd::<u64>(tag + 8).unwrap_or(0);
        if token == 0 {
            return;
        }
        lock(b + RVA_CLOTH_LOCK);
        whitelist_add(token);
        unlock(b + RVA_CLOTH_LOCK);
        tracing::info!(
            "intimacy: whitelisted nude token {token:#018x} for item {item:#010x}/{variant:#010x}"
        );
    }
}

/// Diagnostic helper: logs worn piece count, `CPedComponent` layer count `[comp + 0x154]`,
/// `PedCompIsReqMode`, and whether body genital/nipple/areola slots are present.
pub fn log_worn_summary(label: &str, ped: usize) {
    let list = worn_pieces(ped);
    if guest_profile(ped).is_some_and(|g| g.valeria) {
        let part = |slot| {
            list.iter()
                .find(|p| p.slot == slot)
                .map(|p| (p.item, p.variant))
        };
        tracing::info!(
            "intimacy: Valeria skin {label} ped={ped:#x} head={:x?} upper={:x?} lower={:x?} tone={:x?}",
            part(0x378A_D10C),
            part(VALERIA_BODY[0].slot),
            part(VALERIA_BODY[1].slot),
            part(VALERIA_BODY[2].slot)
        );
    }
    let has_nip = list.iter().any(|p| p.slot == SLOT_BODYNIPPLES);
    let nip_item = list
        .iter()
        .find(|p| p.slot == SLOT_BODYNIPPLES)
        .map(|p| p.item)
        .unwrap_or(0);
    let has_areola = list.iter().any(|p| p.slot == SLOT_AREOLAS);
    let has_fgen = list.iter().any(|p| p.slot == SLOT_FEMALE_GENITALS);
    let (fgen_item, fgen_var) = list
        .iter()
        .find(|p| p.slot == SLOT_FEMALE_GENITALS)
        .map(|p| (p.item, p.variant))
        .unwrap_or((0, 0));
    let has_mgen = list.iter().any(|p| p.slot == SLOT_MALE_GENITALS);
    let (mgen_item, mgen_var) = list
        .iter()
        .find(|p| p.slot == SLOT_MALE_GENITALS)
        .map(|p| (p.item, p.variant))
        .unwrap_or((0, 0));
    let fgen_def = item_def_exists(ITEM_FR1_GENITALS);
    let mgen_f_def = item_def_exists(ITEM_MANDY_GENITALS);
    let mnip_def = item_def_exists(ITEM_MANDY_NIPPLES);
    let vare_def = item_def_exists(ITEM_VICKI_AREOLAS);
    let (layers, req_mode) = ped_comp_diag(ped).unwrap_or((u32::MAX, u8::MAX));
    let cloth: Vec<Piece> = list
        .iter()
        .copied()
        .filter(|&p| piece_should_strip(p, StripLevel::Full))
        .collect();
    if cloth.is_empty() {
        tracing::info!(
            "intimacy[diag] {label}: ped={ped:#x} worn={} layers={layers} req_mode={req_mode} clothing_pieces=0 male_gen={has_mgen}(item={mgen_item:#x},var={mgen_var:#x}) fem_gen={has_fgen}(item={fgen_item:#x},var={fgen_var:#x},lucia_def={fgen_def},mandy_def={mgen_f_def}) nipples={has_nip}(item={nip_item:#x},mandy_def={mnip_def}) areolas={has_areola}(def={vare_def})",
            list.len()
        );
    } else {
        let slots: Vec<String> = cloth
            .iter()
            .map(|p| format!("{:#x}:{:#x}", p.slot, p.item))
            .collect();
        tracing::info!(
            "intimacy[diag] {label}: ped={ped:#x} worn={} layers={layers} req_mode={req_mode} clothing_pieces={} [{}] male_gen={has_mgen}(item={mgen_item:#x},var={mgen_var:#x}) fem_gen={has_fgen}(item={fgen_item:#x},var={fgen_var:#x},lucia_def={fgen_def},mandy_def={mgen_f_def}) nipples={has_nip}(item={nip_item:#x},mandy_def={mnip_def}) areolas={has_areola}(def={vare_def})",
            list.len(),
            cloth.len(),
            slots.join(", ")
        );
    }
}

/// Re-checks active targets every ~450 ms so streamed Vicki/Lucia nude pieces attach promptly
/// via ONE atomic composed batch (`put_pieces_atomic_locked`) and mission scripts cannot re-dress
/// Mandy mid-scene (capped at 6 retries; never stacks raw `RVA_PUT_PIECE` layers).
fn enforce_keep_stripped(now_ms: u64, allow_modmee_look_replay: bool) {
    // Without the APPLY_OUTFIT guard (Modmee dress_gate owns 0x02778520), a foreign dress gate
    // can re-dress stripped actors between our polls. Poll faster and lift the retry cap so the
    // atomic ReqApply path continuously re-asserts the stripped state instead.
    let guard_degraded = !crate::runtime::hook_policy::feature_active(
        crate::runtime::hook_policy::Feature::OutfitGuard,
    );
    if guard_degraded && !DEGRADED_GUARD_LOGGED.swap(true, Ordering::Relaxed) {
        tracing::warn!(
            "intimacy: APPLY_OUTFIT guard unavailable (coexistence mode); enforcing keep-stripped via ReqApply polling"
        );
    }
    let forced_ped = COEXIST_REDRESS_PED.swap(0, Ordering::AcqRel);
    let interval = if guard_degraded || forced_ped != 0 {
        150
    } else {
        450
    };
    if forced_ped == 0 && now_ms.saturating_sub(LAST_KEEP_MS.load(Ordering::Relaxed)) < interval {
        return;
    }
    LAST_KEEP_MS.store(now_ms, Ordering::Relaxed);
    let (restore_targets, targets): (Vec<(usize, Vec<Piece>)>, Vec<ActiveTarget>) = {
        let Ok(st) = STATE.lock() else { return };
        if (st.targets.is_empty() && st.restore_targets.is_empty()) || !st.atomic_batches.is_empty()
        {
            return;
        }
        (st.restore_targets.clone(), st.targets.clone())
    };
    for (ped, mut snapshot) in restore_targets {
        if !is_ped_live(ped) {
            clear_restore_stuck(ped);
            if let Ok(mut diagnostics) = RESTORE_DIAGNOSTICS.lock() {
                diagnostics.retain(|(target, _)| *target != ped);
            }
            if let Ok(mut st) = STATE.lock() {
                st.restore_targets
                    .retain(|(target_ped, _)| *target_ped != ped);
            }
            continue;
        }
        if has_pending_our_cloth_req(ped) {
            continue;
        }
        // Preferred coexistence restore: replay the exact Modmee Look12 token recorded before we
        // stripped this ped (one atomic APPLY_OUTFIT, including custom layered garments that
        // REQ_ADD cannot create). If it restores the whole snapshot we are done with zero flicker.
        if allow_modmee_look_replay
            && !crate::people::outfit_scope::is_scoped(ped)
            && crate::people::modmee_outfit::is_managed_ped(ped)
            && try_replay_modmee_look(ped, &snapshot, now_ms)
        {
            continue;
        }
        // Only peds with an actual external-editor Look12 participate in Modmee quarantine
        // arbitration. Street/date NPCs have no dress gate to hand garments back to, so their
        // snapshot must be rebuilt in full from the flow-entry baseline.
        let coexist = crate::people::modmee_outfit::is_managed_ped(ped);
        let quarantined = if coexist {
            crate::people::modmee_outfit::quarantined_items(ped)
        } else {
            Vec::new()
        };
        if !quarantined.is_empty() {
            snapshot.retain(|piece| !quarantined.contains(&piece.item));
        }
        let current = worn_pieces(ped);
        let managed_added = STATE
            .lock()
            .ok()
            .and_then(|st| {
                st.added_nude
                    .iter()
                    .find(|(target_ped, _)| *target_ped == ped)
                    .map(|(_, pieces)| pieces.clone())
            })
            .unwrap_or_default();
        // Per-item arbitration: detects both "REQ_ADD can never attach this" and the Modmee wheel
        // ping-pong (-6df76a12 +a285e721 +dfbf3156 <-> reverse) even when every poll's step set
        // differs. Quarantined items are delegated to Modmee's dress gate and never re-requested.
        let newly_quarantined = if coexist {
            let snapshot_add_items: Vec<u32> = snapshot.iter().map(|piece| piece.item).collect();
            let current_items: Vec<u32> = current.iter().map(|piece| piece.item).collect();
            crate::people::modmee_outfit::observe_restore_poll(
                ped,
                &snapshot_add_items,
                &current_items,
                now_ms,
            )
        } else {
            Vec::new()
        };
        if !newly_quarantined.is_empty() {
            drop_external_garments_from_snapshot(ped, &newly_quarantined);
            snapshot.retain(|piece| !newly_quarantined.contains(&piece.item));
        }
        let steps = snapshot_restore_steps(&current, &snapshot, &managed_added);
        if steps.is_empty() {
            clear_restore_stuck(ped);
            if let Ok(mut diagnostics) = RESTORE_DIAGNOSTICS.lock() {
                diagnostics.retain(|(target, _)| *target != ped);
            }
            if let Ok(mut st) = STATE.lock() {
                st.restore_targets
                    .retain(|(target_ped, _)| *target_ped != ped);
            }
            tracing::info!(
                "intimacy: outfit restore completed for ped={ped:#x}: {} managed piece(s), {} delegated to Modmee dress gate",
                snapshot.len(),
                quarantined.len() + newly_quarantined.len()
            );
            remove_worn_before(ped);
            continue;
        }
        if let Ok(mut diagnostics) = RESTORE_DIAGNOSTICS.lock() {
            let last = diagnostics.iter_mut().find(|(target, _)| *target == ped);
            let should_log = match last {
                Some((_, last)) if now_ms.saturating_sub(*last) >= 10_000 => {
                    *last = now_ms;
                    true
                }
                Some(_) => false,
                None => {
                    diagnostics.push((ped, now_ms));
                    true
                }
            };
            if should_log {
                let missing: Vec<String> = snapshot
                    .iter()
                    .filter(|piece| {
                        !current.iter().any(|worn| {
                            worn.item == piece.item
                                && wear_variant(worn.variant) == wear_variant(piece.variant)
                        })
                    })
                    .map(|piece| {
                        format!(
                            "{:#x}:{:#x}(var={:#x},def={})",
                            piece.slot,
                            piece.item,
                            piece.variant,
                            item_def_exists(piece.item)
                        )
                    })
                    .collect();
                tracing::warn!(
                    "intimacy: outfit restore pending for ped={ped:#x}, missing=[{}], steps={steps:?}",
                    missing.join(", ")
                );
            }
        }
        if snapshot.iter().any(|piece| {
            !current.iter().any(|worn| worn.item == piece.item) && !item_def_exists(piece.item)
        }) {
            queue_female_preload(
                ped,
                snapshot
                    .iter()
                    .any(|piece| is_stage_lingerie_item(piece.item, false)),
            );
        }
        if let Ok(mut st) = STATE.lock() {
            // `enforce_keep_stripped` runs on a 450 ms cadence. Re-queueing an identical
            // `restore_snapshot` batch every tick while the previous atomic request is still
            // held back by `restore_blocked_by_unloaded` (or streaming) floods the queue with
            // duplicate full-ped rebuilds, stretching outfit restoration by many seconds.
            // Keep one pending batch per ped and only update it when the required steps change.
            if let Some(existing) = st
                .atomic_batches
                .iter_mut()
                .find(|b| b.ped == ped && b.label == "restore_snapshot")
            {
                if existing.steps != steps {
                    existing.steps = steps;
                    existing.retries = 0;
                }
            } else {
                st.atomic_batches.push_back(AtomicClothBatch {
                    ped,
                    steps,
                    retries: 0,
                    label: "restore_snapshot",
                });
            }
            HAS_WORK.store(true, Ordering::Release);
        }
    }
    for t in targets {
        if !is_ped_live(t.ped) || t.level == StripLevel::None {
            continue;
        }
        if has_pending_our_cloth_req(t.ped) {
            continue;
        }
        let cur = worn_pieces(t.ped);
        let mut re_strip: Vec<Piece> = cur
            .iter()
            .copied()
            .filter(|&p| piece_should_strip_for(p, t.level, t.is_female && t.profile.is_mandy))
            .collect();
        let mut re_add = Vec::new();
        let mut stage_complete = false;
        let max_fem_retries: u8 = if guard_degraded {
            u8::MAX
        } else if t.level == StripLevel::StageLingerie {
            8
        } else {
            4
        };
        if t.is_female && t.nude_retries < max_fem_retries {
            let req = required_female_pieces(t.profile, &cur, t.level);
            if t.level == StripLevel::StageLingerie && !req.is_empty() {
                let core_ready = req.iter().take(2).all(|np| item_def_exists(np.item));
                if !core_ready {
                    // Still waiting for Vicki/Mandy pack stream to populate C++ item store.
                    // Retry the explicit stage preload until item definitions exist. The global
                    // signature dedupe records "requested", not "resident", so it is not enough.
                    queue_female_preload(t.ped, true);
                    re_strip.clear();
                } else {
                    for np in &req {
                        if !cur.iter().any(|w| w.item == np.item) && item_def_exists(np.item) {
                            re_add.push(*np);
                        }
                    }
                    if re_add.is_empty() && re_strip.is_empty() {
                        stage_complete = true;
                    }
                }
            } else {
                for np in req {
                    if !cur.iter().any(|w| w.item == np.item) && item_def_exists(np.item) {
                        re_add.push(np);
                    }
                }
            }
        } else if !t.is_female && !t.male_profile.is_jason && (guard_degraded || t.nude_retries < 6)
        {
            for np in required_male_pieces(t.male_profile, &cur, t.level) {
                if !cur.iter().any(|w| w.item == np.item) && item_def_exists(np.item) {
                    re_add.push(np);
                }
            }
        }
        if stage_complete {
            // Once Stage Lingerie is confirmed worn, release active keep-stripped polling on the
            // player so Wardrobe / Undress Wheel stays 100% usable while `saved` + `added_nude`
            // remain intact for clean Clock-Out outfit restoration.
            if let Ok(mut st) = STATE.lock() {
                st.targets
                    .retain(|x| !(x.ped == t.ped && x.level == StripLevel::StageLingerie));
            }
            continue;
        }
        if t.is_female && t.nude_retries < max_fem_retries {
            sync_guest_skin(
                t.ped,
                t.level,
                &cur,
                &mut re_strip,
                &mut re_add,
                item_def_exists,
            );
        }
        if !re_strip.is_empty() || !re_add.is_empty() {
            if let Ok(mut st) = STATE.lock() {
                let st = &mut *st;
                let mut steps: Vec<(u32, u32, bool)> = Vec::new();
                if !re_strip.is_empty() {
                    let added_snapshot: Vec<Piece> = st
                        .added_nude
                        .iter()
                        .find(|(p, _)| *p == t.ped)
                        .map(|(_, l)| l.clone())
                        .unwrap_or_default();
                    let saved_entry =
                        if let Some((_, list)) = st.saved.iter_mut().find(|(p, _)| *p == t.ped) {
                            list
                        } else {
                            st.saved.push((t.ped, Vec::new()));
                            &mut st.saved.last_mut().unwrap().1
                        };
                    for p in re_strip {
                        if !added_snapshot.iter().any(|a| a.item == p.item)
                            && !saved_entry.iter().any(|s| s.item == p.item)
                        {
                            saved_entry.push(p);
                        }
                        steps.push((p.item, p.variant, false));
                    }
                }
                if !re_add.is_empty() {
                    if let Some(at) = st.targets.iter_mut().find(|x| x.ped == t.ped) {
                        at.nude_retries = at.nude_retries.saturating_add(1);
                    }
                    let added_entry = if let Some((_, list)) =
                        st.added_nude.iter_mut().find(|(p, _)| *p == t.ped)
                    {
                        list
                    } else {
                        st.added_nude.push((t.ped, Vec::new()));
                        &mut st.added_nude.last_mut().unwrap().1
                    };
                    for p in re_add {
                        if !added_entry.iter().any(|a| a.item == p.item) {
                            added_entry.push(p);
                        }
                        let var = if p.variant == 0 {
                            BASE_VARIANT
                        } else {
                            p.variant
                        };
                        steps.push((p.item, var, true));
                    }
                }
                if !steps.is_empty() {
                    st.atomic_batches.push_back(AtomicClothBatch {
                        ped: t.ped,
                        steps,
                        retries: 0,
                        label: "keep_stripped",
                    });
                    HAS_WORK.store(true, Ordering::Release);
                }
            }
        }
    }
}

/// Periodically keeps locked actors frozen and hidden nearby props invisible mid-scene.
fn enforce_keep_locked(now_ms: u64) {
    if now_ms.saturating_sub(LAST_LOCK_KEEP_MS.load(Ordering::Relaxed)) < 150 {
        return;
    }
    LAST_LOCK_KEEP_MS.store(now_ms, Ordering::Relaxed);
    let blending = crate::animation::skeleton::is_blending();
    let (locked, hidden_objs): (Vec<LockedActor>, Vec<usize>) = {
        let Ok(mut st) = STATE.lock() else { return };
        if st.locked.is_empty() && st.hidden_objects.is_empty() {
            return;
        }
        let snap = st.locked.clone();
        if !blending {
            for la in &mut st.locked {
                la.needs_post_blend_sync = false;
            }
        }
        (snap, st.hidden_objects.clone())
    };
    for la in locked {
        if !is_ped_live(la.ped) {
            continue;
        }
        unsafe {
            if la.teleport_on_drift && !blending {
                if la.needs_post_blend_sync {
                    // Sync physics collider once cleanly after a stage cross-fade finishes.
                    set_entity_collision_locked(la.ped, false);
                    with_allowed_locked_move(|| set_entity_coords_locked(la.ped, la.pos, la.yaw));
                } else if let Some(cur_pos) = entity_world_pos(la.ped) {
                    let drift_dist = cur_pos.dist(la.pos);
                    if drift_dist > 0.08 {
                        tracing::info!(
                            "intimacy: actor ped={:#x} drifted {:.2}m from locked anchor cur=({:.2},{:.2},{:.2}) target=({:.2},{:.2},{:.2}) -> re-locking",
                            la.ped,
                            drift_dist,
                            cur_pos.x,
                            cur_pos.y,
                            cur_pos.z,
                            la.pos.x,
                            la.pos.y,
                            la.pos.z,
                        );
                        set_entity_collision_locked(la.ped, false);
                        with_allowed_locked_move(|| {
                            set_entity_coords_locked(la.ped, la.pos, la.yaw)
                        });
                    }
                }
            }
            freeze_entity_locked(la.ped, true);
        }
    }
    for obj in hidden_objs {
        if !is_object_live(obj) {
            continue;
        }
        let flags = unsafe { rd::<u32>(obj + 0x34) }.unwrap_or(0);
        if (flags & 1) != 0 {
            unsafe { set_object_visible_locked(obj, false) };
        }
    }
}

/// Executes queued entity commands, prop visibility commands, native feed toasts, and at most one
/// clothing step on the game's script thread (caller holds `RVA_NATIVES_LOCK`).
///
/// `allow_entity_cmds` MUST only be `true` when called from `scrThread::UpdateAll` (where TLS
/// `+0x1478` is NULL so `FREEZE_ENTITY_POSITION` always uses consistent `tid == 0` for both
/// `InsertOverride` and `RemoveOverride`). All script-thread pumps now run exclusively at that
/// `tid == 0` barrier via `pump_under_natives_lock`, so entity commands execute immediately.
fn pump_one_locked(now_ms: u64, allow_entity_cmds: bool) {
    // 1) Drain immediate entity freeze / collision / teleport, prop visibility, and native modal commands.
    let (cmds, prop_cmds) = {
        let Ok(mut st) = STATE.lock() else { return };
        let cmds: Vec<EntityCmd> = if allow_entity_cmds {
            let pending_cmds: Vec<EntityCmd> = st.entity_cmds.drain(..).collect();
            let mut ready = Vec::new();
            let mut deferred = VecDeque::new();
            for cmd in pending_cmds {
                match cmd {
                    EntityCmd::Unlock {
                        ped, not_before_ms, ..
                    } if not_before_ms > 0
                        && (now_ms < not_before_ms
                            || st
                                .atomic_batches
                                .iter()
                                .any(|b| b.ped == ped && b.label == "restore")) =>
                    {
                        deferred.push_back(cmd);
                    }
                    other => ready.push(other),
                }
            }
            st.entity_cmds = deferred;
            ready
        } else {
            Vec::new()
        };
        let prop_cmds: Vec<PropCmd> = if allow_entity_cmds {
            st.prop_cmds.drain(..).collect()
        } else {
            Vec::new()
        };
        (cmds, prop_cmds)
    };
    // Run prop hide/restore commands BEFORE entity teleports so `HideNearby` scans while Mandy is
    // still standing right next to her wooden cigar box on the counter.
    for pcmd in prop_cmds {
        match pcmd {
            PropCmd::HideNearby { mandy_pos } => {
                // Note: ped `entity_world_pos.z` is already hip/waist height (~1.0 m above floor), NOT feet.
                // Scan `hm <= 0.85 m` and `z in [mandy_pos.z - 0.90, mandy_pos.z + 0.60]` around Mandy's
                // pre-scene counter mark so we hide the wooden cigar box (+ its attached hinged lid via
                // `update_attached = 1`) whether held in her hands (`0.12 m`) or resting on the counter
                // (`0.45..0.80 m`); every hidden prop is restored cleanly via `SetIsVisibleForModule` on exit.
                let z_min = mandy_pos.z - 0.90;
                let z_max = mandy_pos.z + 0.60;
                let mut candidates: Vec<(f32, usize, Vec3)> = Vec::new();
                let mut nearest_any: Option<(f32, usize, Vec3)> = None;
                let stats = for_each_live_object(|obj, pos| {
                    if pos.z < z_min || pos.z > z_max {
                        return;
                    }
                    let hm = ((pos.x - mandy_pos.x).powi(2) + (pos.y - mandy_pos.y).powi(2)).sqrt();
                    if nearest_any.map_or(true, |n| hm < n.0) {
                        nearest_any = Some((hm, obj, pos));
                    }
                    if hm <= 0.85 {
                        candidates.push((hm, obj, pos));
                    }
                });
                candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
                candidates.truncate(16);
                let mut newly_hidden = 0usize;
                if let Ok(mut st) = STATE.lock() {
                    for (d, obj, pos) in candidates {
                        unsafe { set_object_visible_locked(obj, false) };
                        let post_vis = unsafe { rd::<u32>(obj + 0x34) }.unwrap_or(0) & 1;
                        if !st.hidden_objects.contains(&obj) {
                            st.hidden_objects.push(obj);
                            newly_hidden += 1;
                            tracing::info!(
                                "intimacy: hid nearby prop CObject={obj:#x} at ({:.2}, {:.2}, {:.2}) hdist={:.2}m vis_bit={post_vis} mandy=({:.2},{:.2},{:.2}) (pool_count={} live={})",
                                pos.x,
                                pos.y,
                                pos.z,
                                d,
                                mandy_pos.x,
                                mandy_pos.y,
                                mandy_pos.z,
                                stats.count,
                                stats.live
                            );
                        }
                    }
                }
                if newly_hidden == 0 {
                    if let Some((nd, nobj, npos)) = nearest_any {
                        tracing::info!(
                            "intimacy: HideNearby scanned CObjectPool(ptr={:#x} stride={:#x} count={} live={}) z=[{:.2}..{:.2}] around mandy=({:.2},{:.2},{:.2}) -> 0 within 0.85m; nearest CObject={nobj:#x} at ({:.2},{:.2},{:.2}) hdist={:.2}m",
                            stats.pool,
                            stats.stride,
                            stats.count,
                            stats.live,
                            z_min,
                            z_max,
                            mandy_pos.x,
                            mandy_pos.y,
                            mandy_pos.z,
                            npos.x,
                            npos.y,
                            npos.z,
                            nd
                        );
                    } else {
                        tracing::info!(
                            "intimacy: HideNearby scanned CObjectPool(ptr={:#x} stride={:#x} count={} live={}) z=[{:.2}..{:.2}] -> 0 matching live objects",
                            stats.pool,
                            stats.stride,
                            stats.count,
                            stats.live,
                            z_min,
                            z_max
                        );
                    }
                }
            }
            PropCmd::RestoreAll => {
                let objs: Vec<usize> = {
                    let Ok(mut st) = STATE.lock() else { continue };
                    std::mem::take(&mut st.hidden_objects)
                };
                let mut restored = 0usize;
                for obj in objs {
                    if is_object_live(obj) {
                        unsafe { set_object_visible_locked(obj, true) };
                        restored += 1;
                    }
                }
                if restored > 0 {
                    tracing::info!("intimacy: restored visibility on {restored} hidden prop(s)");
                }
            }
        }
    }

    for cmd in cmds {
        match cmd {
            EntityCmd::FreezeInPlace { ped } => {
                if is_ped_live(ped) {
                    unsafe { freeze_entity_locked(ped, true) };
                    add_locked_pos_ped(ped);
                    tracing::info!(
                        "intimacy: froze ped={ped:#x} in place while VISE choice notice is open"
                    );
                }
            }
            EntityCmd::Lock {
                ped,
                pos,
                yaw,
                clear_tasks,
            } => {
                if is_ped_live(ped) {
                    unsafe {
                        // Safe ONLY here (`allow_entity_cmds == true` inside `scrThread::UpdateAll`, `tid == 0`,
                        // zero parallel ped-task workers running): clear stale free-roam climb/vault/follow tasks
                        // so physics velocity never keeps integrating during the scene. Pipework mission keeps tasks.
                        if clear_tasks {
                            clear_ped_tasks_immediately_locked(ped);
                        }
                        set_entity_collision_locked(ped, false);
                        with_allowed_locked_move(|| set_entity_coords_locked(ped, pos, yaw));
                        freeze_entity_locked(ped, true);
                    }
                    add_locked_pos_ped(ped);
                    tracing::info!(
                        "intimacy: locked ped={ped:#x} at ({:.2}, {:.2}, {:.2}) yaw={:.2} (collision off, frozen, pos_lock on, clear_tasks={clear_tasks})",
                        pos.x,
                        pos.y,
                        pos.z,
                        yaw
                    );
                }
            }
            EntityCmd::LockLapCustomer { ped, pos, yaw } => {
                if is_ped_live(ped) {
                    if !unsafe { clear_ped_tasks_immediately_real_locked(ped, false) } {
                        tracing::warn!(
                            "intimacy[club]: unable to clear lap customer tasks ped={ped:#x}"
                        );
                        continue;
                    }
                    unsafe {
                        set_entity_collision_locked(ped, false);
                        with_allowed_locked_move(|| set_entity_coords_locked(ped, pos, yaw));
                        freeze_entity_locked(ped, true);
                    }
                    add_locked_pos_ped(ped);
                    tracing::info!(
                        "intimacy[club]: cleared and locked lap customer ped={ped:#x} at ({:.2}, {:.2}, {:.2}) yaw={:.2}",
                        pos.x,
                        pos.y,
                        pos.z,
                        yaw
                    );
                }
            }
            EntityCmd::Move { ped, pos, yaw } => {
                if is_ped_live(ped) {
                    unsafe {
                        with_allowed_locked_move(|| set_entity_coords_locked(ped, pos, yaw));
                        freeze_entity_locked(ped, true);
                    }
                }
            }
            EntityCmd::Unlock {
                ped,
                restore_pos,
                clear_tasks,
                ..
            } => {
                clear_locked_pos_ped(ped);
                clear_protected_scene_ped(ped);
                crate::runtime::mission::mandy_sink::clear_frozen_task_ped(ped);
                if is_ped_live(ped) {
                    unsafe {
                        if clear_tasks {
                            // Use the real CLEAR_PED_TASKS_IMMEDIATELY with force_idle_motion=1
                            // so actors do not keep the last seated dance pose on scene exit.
                            let _ = clear_ped_tasks_immediately_real_locked(ped, true);
                        }
                        if let Some((pos, yaw)) = restore_pos {
                            with_allowed_locked_move(|| set_entity_coords_locked(ped, pos, yaw));
                        }
                        freeze_entity_locked(ped, false);
                        set_entity_collision_locked(ped, true);
                    }
                    let after = entity_world_pos(ped).unwrap_or(Vec3::ZERO);
                    tracing::info!(
                        "intimacy: unlocked ped={ped:#x} (unfrozen tid=0, collision on, clear_tasks={clear_tasks}, restored_pos={}, pos=({:.2},{:.2},{:.2}))",
                        restore_pos.is_some(),
                        after.x,
                        after.y,
                        after.z
                    );
                }
            }
            EntityCmd::LockVehicle { veh } => {
                unsafe { freeze_vehicle_locked(veh, true) };
                tracing::info!("intimacy: froze parked car CVehicle={veh:#x} for car scene");
            }
            EntityCmd::UnlockVehicle { veh } => {
                unsafe { freeze_vehicle_locked(veh, false) };
                tracing::info!("intimacy: unfroze parked car CVehicle={veh:#x} on scene exit");
            }
            EntityCmd::ForceIdleMotion { ped } => {
                if is_ped_live(ped) {
                    let ok = unsafe { clear_ped_tasks_immediately_real_locked(ped, true) };
                    tracing::info!("intimacy: forced standing idle motion on ped={ped:#x} ok={ok}");
                }
            }
        }
    }

    // 3) Keep locked actors frozen & prevent mission scripts from walking Mandy away (ONLY at tid == 0).
    if allow_entity_cmds {
        enforce_keep_locked(now_ms);
    }

    enforce_keep_stripped(now_ms, !allow_entity_cmds);

    // 4) Drain atomic clothing batches (strip, keep_stripped, and post-exit restore — 1 atomic
    //    `req_alloc -> req_submit` per ped, retrying cleanly while flags or request slots are busy;
    //    ZERO raw `PutPiece`
    //    fallback so `APPLY_OUTFIT`'s 24-layer limit `[comp + 0x154] <= 23` is never overflowed).
    //    Distinct peds (Jason + Mandy) can submit in the same pump so both strip/restore immediately.
    if now_ms.saturating_sub(LAST_STEP_MS.load(Ordering::Relaxed)) >= 40 {
        let mut submitted_peds = [0usize; 3];
        let mut submitted_count = 0usize;
        for _ in 0..submitted_peds.len() {
            let batch_opt = {
                let Ok(mut st) = STATE.lock() else { return };
                let idx = st
                    .atomic_batches
                    .iter()
                    .position(|b| !submitted_peds[..submitted_count].contains(&b.ped));
                idx.and_then(|i| st.atomic_batches.remove(i))
            };
            let Some(mut batch) = batch_opt else { break };
            // Hold restore requests while a still-worn vital piece (head, hair, etc.) is unloaded:
            // an atomic request rebuilds the whole ped and would silently drop such pieces.
            // Ported from froudump/VISF-VISE-Port `undress.rs`.
            if matches!(batch.label, "restore" | "restore_snapshot")
                && restore_blocked_by_unloaded(batch.ped, now_ms)
            {
                if let Ok(mut st) = STATE.lock() {
                    st.atomic_batches.push_front(batch);
                }
                HAS_WORK.store(true, Ordering::Release);
                break;
            }
            LAST_STEP_MS.store(now_ms, Ordering::Relaxed);
            submitted_peds[submitted_count] = batch.ped;
            submitted_count += 1;
            if is_ped_live(batch.ped) {
                if has_pending_our_cloth_req(batch.ped) {
                    if let Ok(mut st) = STATE.lock() {
                        st.atomic_batches.push_front(batch);
                    }
                    HAS_WORK.store(true, Ordering::Release);
                    break;
                }
                let (layers_before, req_mode_before) =
                    ped_comp_diag(batch.ped).unwrap_or((u32::MAX, u8::MAX));
                let res = unsafe { put_pieces_atomic_locked(batch.ped, &batch.steps) };
                match res {
                    Ok(()) => {
                        tracing::info!(
                            "intimacy: atomic outfit '{}' submitted for ped={:#x} ({} step(s), retries={}, layers={layers_before}, req_mode={req_mode_before})",
                            batch.label,
                            batch.ped,
                            batch.steps.len(),
                            batch.retries
                        );
                    }
                    Err(3 | 7) if batch.retries < 60 => {
                        batch.retries = batch.retries.saturating_add(1);
                        if let Ok(mut st) = STATE.lock() {
                            st.atomic_batches.push_back(batch);
                        }
                    }
                    Err(code) => {
                        tracing::warn!(
                            "intimacy: atomic outfit '{}' FAILED for ped={:#x} with Err({code}) after {} retries (layers={layers_before}, req_mode={req_mode_before})",
                            batch.label,
                            batch.ped,
                            batch.retries
                        );
                        if batch.label == "keep_stripped" {
                            if let Ok(mut st) = STATE.lock() {
                                st.targets.retain(|target| target.ped != batch.ped);
                            }
                        }
                    }
                }
            }
        }
    }

    let still_busy = {
        let Ok(st) = STATE.lock() else { return };
        !st.atomic_batches.is_empty()
            || !st.targets.is_empty()
            || !st.restore_targets.is_empty()
            || !st.locked.is_empty()
            || !st.entity_cmds.is_empty()
            || !st.prop_cmds.is_empty()
            || !st.hidden_objects.is_empty()
            || !st.toasts.is_empty()
    };
    if !still_busy {
        clear_worn_before();
    }
    HAS_WORK.store(still_busy, Ordering::Release);
}

pub(crate) fn pump_vise_toasts() {
    let toasts: Vec<ToastMsg> = {
        let Ok(mut st) = STATE.lock() else {
            tracing::error!("intimacy[VISE]: toast queue mutex poisoned");
            return;
        };
        st.toasts.drain(..).collect()
    };
    for msg in toasts {
        if msg.replaces {
            let old = LAST_REPLACING_TOAST.swap(0, Ordering::Relaxed);
            if old != 0 {
                if let Err(status) = crate::ui::vise_bridge::cancel_notice(old) {
                    tracing::warn!("intimacy[VISE]: notice_cancel({old}) failed status={status}");
                }
            }
        }
        let handle = match crate::ui::vise_bridge::show_toast(&msg.title, &msg.body, msg.duration) {
            Ok(id) => id,
            Err(status) => {
                tracing::error!("intimacy[VISE]: toast dropped after VISE error status={status}");
                0
            }
        };
        if msg.replaces {
            LAST_REPLACING_TOAST.store(handle, Ordering::Relaxed);
        }
    }
}

/// Runs `f` on the main script thread (`tid == 0`) while holding `RVA_NATIVES_LOCK` safely
/// (re-entrancy guarded via `IN_HOOK`, releasing via the unhooked game `RVA_UNLOCK`).
pub(crate) fn with_natives_lock(f: impl FnOnce()) {
    let b = base();
    if b == 0 {
        return;
    }
    let entered = IN_HOOK.with(|flag| {
        if flag.get() {
            false
        } else {
            flag.set(true);
            true
        }
    });
    if !entered {
        return;
    }
    let lock_ptr = b + RVA_NATIVES_LOCK;
    let lock_fn: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(b + RVA_LOCK) };
    let unlock_fn: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(b + RVA_UNLOCK) };
    unsafe {
        lock_fn(lock_ptr);
        f();
        unlock_fn(lock_ptr);
    }
    IN_HOOK.with(|flag| flag.set(false));
}

/// Pumps the photography queues at the `scrThread::UpdateAll` (`tid == 0`) barrier while zero
/// parallel ped-task workers are running. Acquires `RVA_NATIVES_LOCK` via `RVA_LOCK`, runs the
/// `tid == 0` queues (which dispatch `TASK_SCRIPTED_ANIMATION` after `pump_script_handler_locked`
/// has requested/loaded the anim dict), and releases via the unhooked `RVA_UNLOCK`.
///
/// Deliberately does NOT hook `RVA_UNLOCK` (`0x04D9_DAB0`): that entry is signature-checked by
/// Modmee Character Editor and cannot be chained by VISE's 5-byte E9 detours. Running at the
/// `tid == 0` barrier also lets `pump_one_locked` execute entity commands immediately instead of
/// deferring them to the next frame.
pub(crate) fn pump_under_natives_lock() {
    let undress_work = HAS_WORK.load(Ordering::Acquire);
    let escort_t0 = crate::interaction::escort::has_tid0_work();
    let escort_work = crate::interaction::escort::has_script_work();
    let bootycall_work = crate::interaction::companion::has_script_work();
    let limp_work = crate::animation::finisher::has_limp_work();
    let npc_env_work = crate::ambient::npc::has_script_work();
    let rewards_work = crate::interaction::rewards::has_script_work();
    if !undress_work
        && !escort_t0
        && !escort_work
        && !bootycall_work
        && !limp_work
        && !npc_env_work
        && !rewards_work
    {
        return;
    }
    with_natives_lock(|| {
        let now = crate::now_ms();
        if undress_work {
            pump_one_locked(now, true);
        }
        if limp_work || crate::animation::finisher::has_limp_work() {
            unsafe { crate::animation::finisher::pump_limp_locked(now) };
        }
        // Companion follow / CPedGroup state machine needs no live CGameScriptHandler*, so also
        // drive it here at the tid == 0 UpdateAll barrier: VISE's script tick scheduler can skip
        // frames whose script has no resource container, and relying solely on on_vise_tick can
        // stall indoor follow-through (e.g. walking into the safehouse bedroom).
        if bootycall_work || crate::interaction::companion::has_script_work() {
            unsafe { crate::interaction::companion::pump_script_thread_locked(now) };
        }
        // Street client AI / blip / prompt pumps share the same tick-skip risk: if a VISE script
        // tick is skipped the client can stall in his car or lose blip updates. Commands are
        // already throttled inside the pump, so this barrier is a safe fallback driver.
        if escort_work || crate::interaction::escort::has_script_work() {
            unsafe { crate::interaction::escort::pump_script_thread_locked(now) };
        }
        if escort_t0 || crate::interaction::escort::has_tid0_work() {
            unsafe { crate::interaction::escort::pump_tid0_locked(now) };
        }
        if npc_env_work || crate::ambient::npc::has_script_work() {
            unsafe { crate::ambient::npc::pump_script_thread_locked(now) };
        }
        if rewards_work || crate::interaction::rewards::has_script_work() {
            unsafe { crate::interaction::rewards::pump_script_thread_locked(now) };
        }
    });
}

/// Mirrors the former `RVA_UNLOCK` detour from VISE's script-thread tick callback (inside
/// `scrThread_interp`, `TLS + 0x1478 != 0`), leaving `0x04D9_DAB0` untouched for Modmee
/// coexistence. Drives the clothing/keep-stripped/atomic-batch queue (`allow_entity_cmds=false`),
/// all other script-thread queues including `STREAMING::REQUEST_ANIM_DICT` / `HAS_ANIM_DICT_LOADED`
/// for dance clips and PTFX assets, and the native prompt occupancy scan. Entity freeze/unlock
/// commands stay deferred to the `tid == 0` `pump_under_natives_lock` barrier.
pub fn pump_script_handler_locked() {
    let b = base();
    if b == 0 {
        return;
    }
    let undress_work = HAS_WORK.load(Ordering::Acquire);
    let bootycall_work = crate::interaction::companion::has_script_work();
    let escort_work = crate::interaction::escort::has_script_work();
    let flirt_work = crate::interaction::flirt::has_script_work();
    let strip_club_work = crate::interaction::strip_club::has_script_work();
    let strangers_work = crate::people::strangers::has_script_work();
    let capture_work = crate::people::person_capture::has_script_work();
    let npc_env_work = crate::ambient::npc::has_script_work();
    if !(undress_work
        || bootycall_work
        || escort_work
        || flirt_work
        || strip_club_work
        || strangers_work
        || capture_work
        || npc_env_work)
    {
        // Match the original `hook_unlock` idle path: zero lock acquisitions or prompt scans
        // when no queue is pending (every VISE tick acquires the game's native lock otherwise).
        return;
    }
    with_natives_lock(|| {
        let now = crate::now_ms();
        // Scan the native prompt manager every script tick, even without a native interaction
        // *ped* target: vanilla hold prompts (vehicle entry, pickups) share `INPUT_CONTEXT_Y`'s
        // physical key but have no ped target.
        unsafe { crate::ui::prompt::refresh_native_context_prompt_occupied(b) }
        // Clothing / keep-stripped / atomic-batch queue: in the original build this ran on every
        // `RVA_UNLOCK` native-lock release (`allow_entity_cmds == false`). Restoring it here keeps
        // the 40 ms `LAST_STEP_MS` cadence and `Err(3|7)` retry drain independent of frame rate,
        // while entity freeze/unlock commands stay deferred to the `tid == 0` UpdateAll barrier.
        if undress_work {
            pump_one_locked(now, false);
        }
        if bootycall_work {
            unsafe { crate::interaction::companion::pump_script_thread_locked(now) };
        }
        if escort_work {
            unsafe { crate::interaction::escort::pump_script_thread_locked(now) };
        }
        if flirt_work {
            unsafe { crate::interaction::flirt::pump_script_thread_locked(now) };
        }
        if strip_club_work {
            unsafe { crate::interaction::strip_club::pump_script_thread_locked(now) };
        }
        if strangers_work {
            crate::people::strangers::pump_script_thread_locked(now);
        }
        if capture_work {
            unsafe { crate::people::person_capture::pump_script_thread_locked(now) };
        }
        if npc_env_work || crate::ambient::npc::has_script_work() {
            unsafe { crate::ambient::npc::pump_script_thread_locked(now) };
        }
    });
}

/// Detour of the every-frame callback (`0x140C4CE10`). It runs the original first, then services
/// queued look residency checks and the proven post-callback preload requests.
pub extern "win64" fn hook_every_frame_stream() {
    let orig_addr = ORIG_EVERY_FRAME_STREAM.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn() = unsafe { std::mem::transmute(orig_addr) };
        orig();
    }

    let preload_outfit = OUTFIT_PRELOAD_PENDING.load(Ordering::Acquire);
    let preload_look = PRELOAD_LOOK_PENDING.load(Ordering::Acquire);
    let dress_watch = WORN_BEFORE.lock().map_or(false, |w| !w.is_empty());
    if preload_outfit || preload_look || dress_watch {
        let entered = IN_STREAM_HOOK.with(|f| {
            if f.get() {
                false
            } else {
                f.set(true);
                true
            }
        });
        if entered {
            // Keep streamed-out look pieces of undressed peds resident before restore.
            pump_dress_loads(crate::now_ms());
            if preload_look {
                let job = PRELOAD_LOOK.lock().ok().and_then(|mut q| {
                    let job = q.pop_front();
                    PRELOAD_LOOK_PENDING.store(!q.is_empty(), Ordering::Release);
                    job
                });
                if let Some((request_id, model_idx, look12, active_load)) = job {
                    let mut resolved = look12;
                    let mut loaded = crate::runtime::rva::has_look_loaded(model_idx, &resolved);
                    if active_load && !loaded {
                        resolved =
                            crate::runtime::rva::load_look_on_stream_thread(model_idx, look12);
                        loaded = crate::runtime::rva::has_look_loaded(model_idx, &resolved);
                        tracing::info!(
                            "intimacy[stream]: active look load model_idx={model_idx} look={:#010x} -> loaded={loaded}",
                            u32::from_le_bytes([
                                resolved[0],
                                resolved[1],
                                resolved[2],
                                resolved[3]
                            ])
                        );
                    }
                    if let Ok(mut done) = PRELOAD_LOOK_DONE.lock() {
                        done.push_back((request_id, model_idx, resolved, loaded));
                    }
                }
                if !PRELOAD_LOOK_PENDING.load(Ordering::Acquire) {
                    PRELOAD_LOOK_DONE.lock().map_or_else(
                        |_| tracing::error!("intimacy[stream]: preload completion mutex poisoned"),
                        |mut done| {
                            while done.len() > 64 {
                                done.pop_front();
                            }
                        },
                    );
                }
            }
            let [(ped, need_stage_pack), (male_ped, _)] = take_pending_preload_requests();
            if ped != 0 && is_ped_live(ped) {
                let profile = resolve_female_profile(ped);
                let model_num = ped_model_number(ped).unwrap_or(u32::MAX);
                let stage_bit = if need_stage_pack { 1u64 << 63 } else { 0 };
                let sig = stage_bit
                    | (((model_num as u64) & 0x7FFF_FFFF) << 32)
                    | (profile.genitals as u64);
                let current = worn_pieces(ped);
                let required_missing = required_female_pieces(
                    profile,
                    &current,
                    if need_stage_pack {
                        StripLevel::StageLingerie
                    } else {
                        StripLevel::Full
                    },
                )
                .iter()
                .any(|piece| !item_def_exists(piece.item));
                let previous = if model_num != u32::MAX {
                    LAST_PRELOADED_FEMALE_SIG.swap(sig, Ordering::AcqRel)
                } else {
                    u64::MAX
                };
                if should_submit_female_preload(model_num, previous, sig, required_missing) {
                    crate::runtime::rva::preload_mandy_nude_files(
                        ped,
                        profile.is_mandy,
                        profile.genitals,
                        need_stage_pack,
                    );
                }
            }
            if male_ped != 0 && is_ped_live(male_ped) && !is_jason_ped(male_ped) {
                let profile = resolve_male_profile(male_ped);
                let model_num = ped_model_number(male_ped).unwrap_or(u32::MAX);
                let sig = ((model_num as u64) << 32) | (profile.genitals as u64);
                let now = crate::now_ms();
                let previous = LAST_PRELOADED_MALE_SIG.load(Ordering::Acquire);
                let age_ms = now.saturating_sub(LAST_PRELOADED_MALE_MS.load(Ordering::Acquire));
                if model_num == u32::MAX || previous != sig || age_ms >= 15_000 {
                    if model_num != u32::MAX {
                        LAST_PRELOADED_MALE_SIG.store(sig, Ordering::Release);
                    }
                    LAST_PRELOADED_MALE_MS.store(now, Ordering::Release);
                    crate::runtime::rva::preload_male_nude_files(male_ped, profile.genitals);
                }
            }
            IN_STREAM_HOOK.with(|f| f.set(false));
        }
    }
}

/// Detour of `CPed::SetMatrix(CPed*, const Mat34V*, u8 updPhys, u8 updBounds, u8 warp)` (`0x14506E300`).
/// Blocks unauthorized engine snap-backs to locked scene actors (preventing 0.84m counter snaps and
/// `smhGroom` hair thrashing) while allowing our own `set_entity_coords_locked` calls through cleanly.
pub extern "win64" fn hook_ped_set_matrix(
    this: usize,
    mat: usize,
    upd_phys: u8,
    upd_bounds: u8,
    warp: u8,
) {
    // A paired private lap-dance clip can carry authored male root motion through
    // `CPed::SetMatrix`. Allow small non-warp matrix updates (<= 0.35m from the current locked
    // position) so the engine does not abort the clip, while still blocking large snap-backs.
    // Scene locks are unaffected because `LAP_DANCING_FAST` is false outside lap dances.
    let lap_root_motion_ok = crate::interaction::strip_club::is_lap_dancing_fast()
        && warp == 0
        && is_locked_pos_ped(this)
        && entity_world_pos(this)
            .zip(if is_valid_ptr(mat) {
                unsafe { rd::<[u32; 4]>(mat + 0x30) }
            } else {
                None
            })
            .is_some_and(|(cur, raw)| cur.dist(unpack_world_pos(raw)) <= 0.35);
    if is_locked_pos_ped(this) && !ALLOW_LOCKED_MOVE.with(|c| c.get()) && !lap_root_motion_ok {
        let n = BLOCKED_POS_WRITES.fetch_add(1, Ordering::Relaxed);
        if n < 6 {
            let pos = if is_valid_ptr(mat) {
                unsafe { rd::<[u32; 4]>(mat + 0x30) }.map(unpack_world_pos)
            } else {
                None
            };
            tracing::info!(
                "intimacy: blocked unauthorized CPed::SetMatrix #{n} on locked ped={this:#x} (upd_phys={upd_phys} warp={warp} raw_pos={pos:?})"
            );
        }
        return;
    }
    if POST_RESUME_WATCH_PED.load(Ordering::Acquire) == this && !ALLOW_LOCKED_MOVE.with(|c| c.get())
    {
        let now = crate::now_ms();
        let until = POST_RESUME_WATCH_UNTIL_MS.load(Ordering::Acquire);
        if now <= until {
            if let (Some(cur), Some(new_raw)) = (
                entity_world_pos(this),
                if is_valid_ptr(mat) {
                    unsafe { rd::<[u32; 4]>(mat + 0x30) }
                } else {
                    None
                },
            ) {
                let new_pos = unpack_world_pos(new_raw);
                let dist = cur.dist(new_pos);
                if dist > 1.5 {
                    tracing::warn!(
                        "intimacy[diag] post-resume CPed::SetMatrix jump on ped={this:#x}: ({:.2},{:.2},{:.2}) -> ({:.2},{:.2},{:.2}) dist={:.2}m (upd_phys={upd_phys} warp={warp})",
                        cur.x,
                        cur.y,
                        cur.z,
                        new_pos.x,
                        new_pos.y,
                        new_pos.z,
                        dist
                    );
                }
            }
        } else {
            POST_RESUME_WATCH_PED.store(0, Ordering::Release);
        }
    }
    let orig_addr = ORIG_PED_SET_MATRIX.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize, usize, u8, u8, u8) =
            unsafe { std::mem::transmute(orig_addr) };
        orig(this, mat, upd_phys, upd_bounds, warp);
    }
}

/// Detour of `CEntity::SetPosition(CEntity*, const Vec3V*, u8 updPhys, u8 updBounds, u8 warp)` (`0x1452AE150`).
/// Blocks unauthorized engine position overwrites to locked scene actors while allowing our own
/// `set_entity_coords_locked` calls through cleanly.
pub extern "win64" fn hook_entity_set_position(
    this: usize,
    pos_ptr: usize,
    upd_phys: u8,
    upd_bounds: u8,
    warp: u8,
) {
    let lap_root_motion_ok = crate::interaction::strip_club::is_lap_dancing_fast()
        && warp == 0
        && is_locked_pos_ped(this)
        && entity_world_pos(this)
            .zip(if is_valid_ptr(pos_ptr) {
                unsafe { rd::<[f32; 3]>(pos_ptr) }
            } else {
                None
            })
            .is_some_and(|(cur, v)| cur.dist(Vec3::new(v[0], v[1], v[2])) <= 0.35);
    if is_locked_pos_ped(this) && !ALLOW_LOCKED_MOVE.with(|c| c.get()) && !lap_root_motion_ok {
        let n = BLOCKED_POS_WRITES.fetch_add(1, Ordering::Relaxed);
        if n < 6 {
            let v = if is_valid_ptr(pos_ptr) {
                unsafe { rd::<[f32; 3]>(pos_ptr) }
            } else {
                None
            };
            tracing::info!(
                "intimacy: blocked unauthorized CEntity::SetPosition #{n} on locked ped={this:#x} (upd_phys={upd_phys} warp={warp} attempted={v:?})"
            );
        }
        return;
    }
    if POST_RESUME_WATCH_PED.load(Ordering::Acquire) == this && !ALLOW_LOCKED_MOVE.with(|c| c.get())
    {
        let now = crate::now_ms();
        let until = POST_RESUME_WATCH_UNTIL_MS.load(Ordering::Acquire);
        if now <= until {
            if let (Some(cur), Some(v)) = (
                entity_world_pos(this),
                if is_valid_ptr(pos_ptr) {
                    unsafe { rd::<[f32; 3]>(pos_ptr) }
                } else {
                    None
                },
            ) {
                let new_pos = Vec3::new(v[0], v[1], v[2]);
                let dist = cur.dist(new_pos);
                if dist > 1.5 {
                    tracing::warn!(
                        "intimacy[diag] post-resume CEntity::SetPosition jump on ped={this:#x}: ({:.2},{:.2},{:.2}) -> ({:.2},{:.2},{:.2}) dist={:.2}m (upd_phys={upd_phys} warp={warp})",
                        cur.x,
                        cur.y,
                        cur.z,
                        new_pos.x,
                        new_pos.y,
                        new_pos.z,
                        dist
                    );
                }
            }
        } else {
            POST_RESUME_WATCH_PED.store(0, Ordering::Release);
        }
    }
    let orig_addr = ORIG_ENTITY_SET_POSITION.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize, usize, u8, u8, u8) =
            unsafe { std::mem::transmute(orig_addr) };
        orig(this, pos_ptr, upd_phys, upd_bounds, warp);
    }
}

/// Detour of `CanPedBeDeleted(CPed*, u8 allow_flag) -> u8` (`0x1450C1070`).
/// Prevents `CPedPopulation` and scenario cleanup (`0x144A7xxxx`) from selecting an active
/// VISF ambient/nudist-beach partner for recycling while the scene or choice modal is running.
pub extern "win64" fn hook_can_ped_be_deleted(ped: usize, allow_flag: u8) -> u8 {
    if is_protected_scene_ped(ped) {
        let n = BLOCKED_CAN_DELETE.fetch_add(1, Ordering::Relaxed);
        if n < 4 {
            tracing::info!(
                "intimacy: blocked CanPedBeDeleted #{n} on protected scene ped={ped:#x} (allow_flag={allow_flag})"
            );
        }
        return 0;
    }
    let orig_addr = ORIG_CAN_PED_BE_DELETED.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize, u8) -> u8 = unsafe { std::mem::transmute(orig_addr) };
        orig(ped, allow_flag)
    } else {
        1
    }
}

/// Detour of `CEntity::QueueDestroy(CEntity*) -> u8` (`0x1409EA7E0`).
/// Backstop guard across all 86 entity-despawn callers so a protected VISF ambient/nudist-beach
/// partner can never be queued for destruction mid-scene. Returns `0` (same native return value
/// as the function's built-in already-queued guard).
pub extern "win64" fn hook_queue_destroy_entity(entity: usize) -> u8 {
    if is_protected_scene_ped(entity) {
        let n = BLOCKED_QUEUE_DESTROY.fetch_add(1, Ordering::Relaxed);
        if n < 4 {
            tracing::info!(
                "intimacy: blocked CEntity::QueueDestroy #{n} on protected scene ped={entity:#x}"
            );
        }
        return 0;
    }
    let orig_addr = ORIG_QUEUE_DESTROY_ENTITY.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize) -> u8 = unsafe { std::mem::transmute(orig_addr) };
        orig(entity)
    } else {
        0
    }
}

/// Detour of `CPed::Destroy(CPed* ped, u8 flag) -> u8` (`0x14124D700`).
/// Single engine funnel for ALL 10 ped destruction sites — including the game's population/area
/// cleanup sweep (`0x141AA60E0`) which bypasses `CEntity::QueueDestroy` (`0x1409EA7E0`) for
/// `kind == 3` peds and previously deleted locked ambient car-sex clients 52ms into a scene.
/// Returns `0` (native no-op/failed return handled cleanly by both `0x14138BBC5` and `0x141AA60E0`).
pub extern "win64" fn hook_destroy_ped(ped: usize, flag: u8) -> u8 {
    crate::ambient::npc::on_ped_destroyed(ped);
    if is_protected_scene_ped(ped) {
        let n = BLOCKED_DESTROY_PED.fetch_add(1, Ordering::Relaxed);
        if n < 4 {
            tracing::info!(
                "intimacy: blocked CPed::Destroy #{n} on protected scene ped={ped:#x} (flag={flag})"
            );
        }
        return 0;
    }
    let orig_addr = ORIG_DESTROY_PED.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize, u8) -> u8 = unsafe { std::mem::transmute(orig_addr) };
        orig(ped, flag)
    } else {
        0
    }
}

/// Detour of `CVehicle::Destroy(CVehicle* veh, u8 flag) -> u8` (`0x142363D20`).
/// Closes all 8 direct vehicle-destruction paths for protected escort/car-sex vehicles.
pub extern "win64" fn hook_destroy_vehicle(veh: usize, flag: u8) -> u8 {
    if is_protected_scene_ped(veh) {
        let n = BLOCKED_DESTROY_VEHICLE.fetch_add(1, Ordering::Relaxed);
        if n < 4 {
            tracing::info!(
                "intimacy: blocked CVehicle::Destroy #{n} on protected scene veh={veh:#x} (flag={flag})"
            );
        }
        return 0;
    }
    let orig_addr = ORIG_DESTROY_VEHICLE.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize, u8) -> u8 = unsafe { std::mem::transmute(orig_addr) };
        orig(veh, flag)
    } else {
        0
    }
}

/// Detour of `ReqApply(CPed*, u32 req_id, cb_ok, cb_fail) -> u8` (`0x1427782F0`).
/// Marks our own asynchronous `put_pieces_atomic_locked` completion callbacks with thread-local
/// `ALLOW_OUTFIT_APPLY` so they pass straight through `hook_apply_outfit` while external scripts
/// trying to re-dress stripped scene actors (e.g. NPC Lucia's companion-protagonist script) are
/// blocked cleanly before touching `CPedComponent`.
pub extern "win64" fn hook_req_apply(ped: usize, req_id: u32, cb_ok: usize, cb_fail: usize) -> u8 {
    let orig_addr = ORIG_REQ_APPLY.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: extern "win64" fn(usize, u32, usize, usize) -> u8 =
        unsafe { std::mem::transmute(orig_addr) };
    if take_our_cloth_req(ped, req_id) {
        with_allowed_outfit_apply(|| orig(ped, req_id, cb_ok, cb_fail))
    } else {
        orig(ped, req_id, cb_ok, cb_fail)
    }
}

/// Detour of `APPLY_OUTFIT(CPed*, const Look12*, u8 mode, ...) -> u8` (`0x142778520`).
/// Rejects unauthorized external outfit overwrites on active stripped scene actors (returning `0`,
/// which every one of the 6 callers handles cleanly by invoking `cb_fail` / freeing `req_id` /
/// returning synchronously), eliminating the ~300 ms flashing-clothes fight on NPC Lucia/Jason.
///
/// Win64 ABI is eight arguments (four register + four stack at `entry_rsp+0x28..+0x40`):
/// `a5` is the outfit-record token that Modmee's `dressgate.inc` validates against
/// `record_of(look12)+0x3D8`, `a6` is the optional change list, and `a7`/`a8` point to two
/// 32-byte outfit descriptors that the game copies and calls through (`0x01B880F0`,
/// `call [desc+0x10]`). Declaring extra stack arguments makes us reject legitimate calls
/// whose shadow/stack slots beyond `a8` contain stale data; declaring fewer makes the
/// compiler re-materialize `a5..a8`, clobbering the descriptors and faulting on `-1`.
pub extern "win64" fn hook_apply_outfit(
    ped: usize,
    appearance: usize,
    mode: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
) -> u8 {
    let ours = ALLOW_OUTFIT_APPLY.with(|c| c.get());
    let locked = is_outfit_locked_ped(ped);
    // Coexistence mode: let Modmee's dress gate apply its look/body/skin to the stripped actor,
    // then immediately re-assert our strip state on the next pump. The snapshot taken at scene
    // start is the Modmee look, so restoring at clock-out returns to that look, not the game's
    // native outfit. Standalone mode still blocks unauthorized re-dresses outright (0 flicker).
    // Use runtime `modmee_loaded()`, NOT hook-install-time `coexist_mode_active()`: Modmee
    // front-chains its dress gate lazily after our hooks are installed, so COEXIST_ACTIVE stays
    // false and blocking its APPLY_OUTFIT made the game's original outfit flash through and
    // prevented Modmee's look from being restored at clock-out.
    // Inside a VISF clothing flow we own the ped's outfit: veto foreign dress-gate applies so
    // Modmee cannot rewrite the outfit between intermediate states. Outside any flow, Modmee is
    // free to change the appearance and we only observe its look for the next flow's baseline.
    let scoped = crate::people::outfit_scope::is_scoped(ped);
    let coexist_apply = outfit_apply_coexist_allow(locked, ours, modmee_loaded() && !scoped);
    if (locked || scoped) && !ours && !coexist_apply {
        let n = BLOCKED_OUTFIT_APPLIES.fetch_add(1, Ordering::Relaxed);
        if n < 8 {
            let (id, filed, kind) = if is_valid_ptr(appearance) {
                unsafe {
                    (
                        rd::<u32>(appearance).unwrap_or(0),
                        rd::<u32>(appearance + 4).unwrap_or(0),
                        rd::<u32>(appearance + 8).unwrap_or(0),
                    )
                }
            } else {
                (0, 0, 0)
            };
            tracing::info!(
                "intimacy: blocked unauthorized APPLY_OUTFIT #{n} on stripped ped={ped:#x} (look id={id:#010x} filed={filed:#010x} kind={kind:#010x} mode={mode:#x})"
            );
        }
        return 0;
    }
    let orig_addr = ORIG_APPLY_OUTFIT.load(Ordering::Acquire);
    // Never forward a call whose token or descriptor callback is `-1`/unreadable: the game's
    // dress routine would fault at `0x01B8817E` (`call [desc+0x10]`) and VISE would quarantine
    // our entire plugin.
    if !crate::people::modmee_outfit::foreign_apply_args_sane(a5, a6, a7, a8) {
        tracing::warn!(
            "intimacy: refused APPLY_OUTFIT with invalid stack args on ped={ped:#x} (token={a5:#x} change_list={a6:#x} desc_a7={a7:#x} desc_a8={a8:#x})"
        );
        return 0;
    }
    let result = if orig_addr != 0 {
        let orig: extern "win64" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> u8 =
            unsafe { std::mem::transmute(orig_addr) };
        orig(ped, appearance, mode, a4, a5, a6, a7, a8)
    } else {
        0
    };
    if result != 0 && ours {
        crate::people::outfit_scope::note_outfit_activity(ped);
    }
    if result != 0 && !ours {
        // Record Modmee's exact Look12 token and both outfit descriptors so a later restore
        // can replay it atomically without reading stale/garbage/`-1` stack slots.
        crate::people::modmee_outfit::note_foreign_apply(
            ped,
            appearance,
            mode,
            a4,
            a5,
            a6,
            a7,
            a8,
            crate::now_ms(),
            locked || scoped,
        );
    }
    if coexist_apply && result != 0 {
        COEXIST_LOOK_APPLIES.fetch_add(1, Ordering::Relaxed);
        COEXIST_REDRESS_PED.store(ped, Ordering::Release);
        refresh_restore_snapshot_from_look(ped);
    }
    result
}

/// When Modmee's dress gate is allowed to apply its look to a stripped actor, adopt that look as
/// our restore target so clock-out returns to the Modmee outfit rather than the pre-strip game kit.
fn refresh_restore_snapshot_from_look(ped: usize) {
    if !modmee_loaded() {
        return;
    }
    clear_restore_stuck(ped);
    let quarantined = crate::people::modmee_outfit::quarantined_items(ped);
    let current = worn_pieces(ped);
    let managed: Vec<Piece> = current
        .iter()
        .copied()
        .filter(|p| is_snapshot_managed_piece(*p) && !quarantined.contains(&p.item))
        .collect();
    if managed.is_empty() {
        return;
    }
    let clothing_count = |pieces: &[Piece]| {
        pieces
            .iter()
            .filter(|p| TOP_SLOTS.contains(&p.slot) || FULL_EXTRA_SLOTS.contains(&p.slot))
            .count()
    };
    if let Ok(mut st) = STATE.lock() {
        if let Some((_, snap)) = st.restore_targets.iter_mut().find(|(p, _)| *p == ped) {
            // Modmee's dress gate sees our REQ_ADD strip removals as a new game outfit and can
            // shrink its "kept ready" wardrobe (e.g. dropping a custom dress, shoes and bottoms).
            // Never adopt a look with fewer clothing pieces than the pre-strip snapshot.
            if clothing_count(&managed) < clothing_count(snap) {
                return;
            }
            if *snap != managed {
                *snap = managed.clone();
                st.atomic_batches
                    .retain(|b| b.ped != ped || b.label != "restore_snapshot");
                tracing::info!(
                    "intimacy: adopted Modmee look as restore snapshot for ped={ped:#x} ({} managed piece(s))",
                    managed.len()
                );
            }
        }
    }
    note_worn_before(ped, &current);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outfit_apply_arbitration_preserves_standalone_and_enables_modmee_look() {
        // Standalone: our own apply passes; foreign apply is always rejected.
        assert!(!outfit_apply_coexist_allow(true, false, false));
        assert!(!outfit_apply_coexist_allow(true, true, true));
        assert!(!outfit_apply_coexist_allow(false, false, true));
        // Coexistence: foreign dress gate is allowed only on stripped actors.
        assert!(outfit_apply_coexist_allow(true, false, true));
    }

    #[test]
    fn valeria_uses_her_own_body_and_tone_only_for_the_matching_contact() {
        let ped = 0xCA11_FEED;
        let head = Piece {
            slot: 0x378A_D10C,
            item: VALERIA_HEAD,
            variant: BASE_VARIANT,
        };
        let old = Piece {
            item: 0x806B_7D17,
            ..VALERIA_BODY[0]
        };
        let worn = [head, old, VALERIA_BODY[1]];
        let mut remove = vec![];
        let mut add = vec![];
        let profile = FemaleNudeProfile::lucia_default();
        register_companion_profile(ped, profile, 0x34AC_974D_6DDD_663E, None);
        sync_guest_skin(ped, StripLevel::Full, &worn, &mut remove, &mut add, |_| {
            true
        });
        assert!(remove.is_empty() && add.is_empty());
        register_companion_profile(ped, profile, 0x34AC_974D_6DDD_663E, Some(0x4727_7F21));
        sync_guest_skin(
            ped,
            StripLevel::Full,
            &worn[1..],
            &mut remove,
            &mut add,
            |_| true,
        );
        sync_guest_skin(ped, StripLevel::Full, &worn, &mut remove, &mut add, |it| {
            it != VALERIA_BODY[2].item
        });
        assert!(remove.is_empty() && add.is_empty());
        sync_guest_skin(ped, StripLevel::Full, &worn, &mut remove, &mut add, |_| {
            true
        });
        assert_eq!(remove, [old]);
        assert_eq!(add, [VALERIA_BODY[0], VALERIA_BODY[2]]);
        clear_ped_nude_profile(ped);
        assert!(guest_profile(ped).is_none());
    }

    #[test]
    fn valeria_refreshes_tone_after_streaming_without_polling_churn() {
        let ped = 0xCA11_FEED + 1;
        register_companion_profile(
            ped,
            FemaleNudeProfile::lucia_default(),
            0x34AC_974D_6DDD_663E,
            Some(0x4727_7F21),
        );
        let head = Piece {
            slot: 0x378A_D10C,
            item: VALERIA_HEAD,
            variant: BASE_VARIANT,
        };
        let worn = [head, VALERIA_BODY[0], VALERIA_BODY[1], VALERIA_BODY[2]];
        let mut remove = vec![];
        let mut add = vec![];
        sync_guest_skin(ped, StripLevel::Full, &worn, &mut remove, &mut add, |_| {
            true
        });
        assert!(remove.is_empty() && add.is_empty());
        let layer = Piece {
            slot: SLOT_BODYNIPPLES,
            item: 42,
            variant: BASE_VARIANT,
        };
        add.push(layer);
        sync_guest_skin(ped, StripLevel::Full, &worn, &mut remove, &mut add, |_| {
            true
        });
        assert_eq!(remove, [VALERIA_BODY[2]]);
        assert_eq!(add, [layer, VALERIA_BODY[2]]);
        clear_ped_nude_profile(ped);
    }

    #[test]
    fn stage_preloads_take_priority_without_losing_other_guests() {
        let mut queue = std::collections::VecDeque::new();
        let first = OutfitPreload {
            ped: 12,
            handle: 1,
            male: false,
            stage: false,
        };
        let second = OutfitPreload {
            ped: 24,
            handle: 2,
            male: false,
            stage: false,
        };
        let stage = OutfitPreload {
            stage: true,
            ..first
        };
        for job in [first, second, stage, first] {
            enqueue_outfit_preload(&mut queue, job);
        }
        assert_eq!(queue.into_iter().collect::<Vec<_>>(), vec![stage, second]);
    }

    #[test]
    fn preload_dedupe_yields_to_missing_residency() {
        assert!(should_submit_female_preload(7, 11, 11, true));
        assert!(!should_submit_female_preload(7, 11, 11, false));
        assert!(should_submit_female_preload(7, 10, 11, false));
        assert!(should_submit_female_preload(u32::MAX, 11, 11, false));
    }

    #[test]
    fn private_dance_snapshot_restore_removes_only_new_managed_pieces() {
        let stage_top = Piece {
            item: ITEM_STAGE_BIKINI_TOP,
            variant: BASE_VARIANT,
            slot: SLOT_BRAS,
        };
        let stage_bottom = Piece {
            item: ITEM_STAGE_GSTRING,
            variant: BASE_VARIANT,
            slot: SLOT_UNDIES,
        };
        let nude_chest = Piece {
            item: ITEM_FR1_NIPPLES,
            variant: BASE_VARIANT,
            slot: SLOT_BODYNIPPLES,
        };
        let steps = snapshot_restore_steps(
            &[nude_chest],
            &[stage_top, stage_bottom],
            &[stage_top, stage_bottom, nude_chest],
        );

        assert_eq!(
            steps,
            vec![
                (ITEM_FR1_NIPPLES, BASE_VARIANT, false),
                (ITEM_STAGE_BIKINI_TOP, BASE_VARIANT, true),
                (ITEM_STAGE_GSTRING, BASE_VARIANT, true),
            ]
        );
    }

    #[test]
    fn full_scope_baseline_restores_male_client_without_stripping_preexisting_clothes() {
        // Male street client with six managed-slot garments, only one of which was stripped.
        // The flow-entry baseline contains all six: restoring from it must only re-add the
        // missing piece, never remove the five garments that were already worn before our flow.
        let piece = |item: u32, slot: u32| Piece {
            item,
            variant: BASE_VARIANT,
            slot,
        };
        let baseline = [
            piece(0x6CC9_2564, 0x3F50_F104),
            piece(0x3E68_4426, 0x284F_1925),
            piece(0x51A0_14BC, 0x1D4C_528A),
            piece(0x91F2_8054, 0xD7C6_BADD),
            piece(0xE655_D83D, 0x7FE8_4E9E),
            piece(0x436F_3612, 0x7939_AA29),
        ];
        let current = [
            baseline[0],
            baseline[1],
            baseline[3],
            baseline[4],
            baseline[5],
        ];
        assert_eq!(
            snapshot_restore_steps(&current, &baseline, &[]),
            vec![(baseline[2].item, BASE_VARIANT, true)]
        );
    }

    #[test]
    fn single_ped_restore_snapshot_rebuilds_an_adopted_npc_outfit() {
        // Adopted flirt companion: original top/bottom were saved, nude pieces were injected.
        let original_top = Piece {
            item: 0xA0A0_1001,
            variant: BASE_VARIANT,
            slot: SLOT_BRAS,
        };
        let original_bottom = Piece {
            item: 0xA0A0_1002,
            variant: BASE_VARIANT,
            slot: SLOT_UNDIES,
        };
        let nude_chest = Piece {
            item: ITEM_FR1_NIPPLES,
            variant: BASE_VARIANT,
            slot: SLOT_BODYNIPPLES,
        };
        let nude_gen = Piece {
            item: 0xA0A0_1003,
            variant: BASE_VARIANT,
            slot: SLOT_FEMALE_GENITALS,
        };
        let saved = [original_top, original_bottom];
        let added = [nude_chest, nude_gen];
        let current = [nude_chest, nude_gen];
        let snapshot = original_outfit_snapshot(&current, &saved, &added);
        let steps = snapshot_restore_steps(&current, &snapshot, &added);
        assert!(steps.contains(&(nude_chest.item, BASE_VARIANT, false)));
        assert!(steps.contains(&(nude_gen.item, BASE_VARIANT, false)));
        assert!(steps.contains(&(original_top.item, BASE_VARIANT, true)));
        assert!(steps.contains(&(original_bottom.item, BASE_VARIANT, true)));
        // Once those steps land, the retry loop sees no work left.
        assert!(snapshot_restore_steps(&snapshot, &snapshot, &[]).is_empty());
    }

    #[test]
    fn matching_private_dance_snapshot_needs_no_restore_request() {
        let snapshot = [Piece {
            item: ITEM_STAGE_BOOTS,
            variant: BASE_VARIANT,
            slot: SLOT_BOOTS,
        }];

        assert!(snapshot_restore_steps(&snapshot, &snapshot, &snapshot).is_empty());
    }

    #[test]
    fn snapshot_accepts_zero_and_base_as_the_same_variant() {
        let snapshot = [Piece {
            item: ITEM_STAGE_BOOTS,
            variant: 0,
            slot: SLOT_BOOTS,
        }];
        let worn = [Piece {
            variant: BASE_VARIANT,
            ..snapshot[0]
        }];
        assert!(snapshot_restore_steps(&worn, &snapshot, &[]).is_empty());
        assert!(snapshot_restore_steps(&snapshot, &worn, &[]).is_empty());
    }

    #[test]
    fn terminal_restore_retargets_stage_and_nude_to_original_street_pieces() {
        let original_top = Piece {
            item: 0xA0A0_0001,
            variant: BASE_VARIANT,
            slot: SLOT_BRAS,
        };
        let original_bottom = Piece {
            item: 0xA0A0_0002,
            variant: BASE_VARIANT,
            slot: SLOT_UNDIES,
        };
        let stage_top = Piece {
            item: ITEM_STAGE_BIKINI_TOP,
            variant: BASE_VARIANT,
            slot: SLOT_BRAS,
        };
        let stage_bottom = Piece {
            item: ITEM_STAGE_GSTRING,
            variant: BASE_VARIANT,
            slot: SLOT_UNDIES,
        };
        let nude_chest = Piece {
            item: ITEM_FR1_NIPPLES,
            variant: BASE_VARIANT,
            slot: SLOT_BODYNIPPLES,
        };

        let snapshot = original_outfit_snapshot(
            &[stage_top, stage_bottom, nude_chest],
            &[original_top, original_bottom],
            &[stage_top, stage_bottom, nude_chest],
        );
        let steps = snapshot_restore_steps(
            &[stage_top, stage_bottom, nude_chest],
            &snapshot,
            &[stage_top, stage_bottom, nude_chest],
        );

        assert_eq!(snapshot, vec![original_top, original_bottom]);
        assert_eq!(
            steps,
            vec![
                (ITEM_STAGE_BIKINI_TOP, BASE_VARIANT, false),
                (ITEM_STAGE_GSTRING, BASE_VARIANT, false),
                (ITEM_FR1_NIPPLES, BASE_VARIANT, false),
                (0xA0A0_0001, BASE_VARIANT, true),
                (0xA0A0_0002, BASE_VARIANT, true),
            ]
        );
    }

    #[test]
    fn full_strip_does_not_readd_existing_pubic_hair() {
        let profile = FemaleNudeProfile::lucia_default();
        let worn = [Piece {
            item: profile.pubic_hair,
            variant: BASE_VARIANT,
            slot: SLOT_BODYHAIR_GENITALS,
        }];
        let required = required_female_pieces(profile, &worn, StripLevel::Full);
        assert!(
            !required
                .iter()
                .any(|piece| piece.slot == SLOT_BODYHAIR_GENITALS)
        );
    }

    #[test]
    fn female_nude_profiles_select_exact_streamed_genital_variants() {
        let mandy = FemaleNudeProfile::mandy();
        assert_eq!(mandy.genitals, ITEM_MANDY_GENITALS);
        assert_eq!(mandy.genitals_variant, BASE_VARIANT);

        let pricilla =
            FemaleNudeProfile::stripper(0x768F_20FB, 0x5B0D_65BE, 0, ITEM_GENITALS_LIGHT_CAU);
        assert_eq!(pricilla.genitals_variant, GENITAL_VARIANT_V2);

        let mona =
            FemaleNudeProfile::stripper(0x42D6_759A, 0xB3AC_D627, 0, ITEM_GENITALS_DEEP_BROWN);
        assert_eq!(mona.genitals_variant, GENITAL_VARIANT_V2);

        let malena =
            FemaleNudeProfile::stripper(0x1E03_60B1, 0x7998_A2D4, 0, ITEM_GENITALS_FAIR_ASIAN);
        assert_eq!(malena.genitals_variant, GENITAL_VARIANT_V2);

        let vanessa =
            FemaleNudeProfile::stripper(0xC132_81A0, 0x7998_A2D4, 0, ITEM_GENITALS_OLIVE_LATINA);
        assert_eq!(vanessa.genitals_variant, GENITAL_VARIANT_V4);

        let vicki = FemaleNudeProfile::stripper(
            0xC4F3_ABEA,
            0xB6EB_5CA8,
            0xCE4D_EE0E,
            ITEM_GENITALS_VICKI_TAN,
        );
        assert_eq!(vicki.genitals_variant, BASE_VARIANT);
    }

    #[test]
    fn swapped_female_body_selects_matched_mandy_or_vicki_profile() {
        let mandy_worn = [
            Piece {
                item: ITEM_MANDY_BODYUPPERS,
                variant: BASE_VARIANT,
                slot: 0,
            },
            Piece {
                item: ITEM_MANDY_BODYLOWERS,
                variant: BASE_VARIANT,
                slot: 0,
            },
        ];
        let mandy_prof =
            detect_swapped_female_profile(&mandy_worn).expect("Mandy body should be detected");
        assert_eq!(mandy_prof, FemaleNudeProfile::mandy());
        assert_eq!(mandy_prof.genitals, ITEM_MANDY_GENITALS);
        assert_eq!(mandy_prof.nipples, ITEM_MANDY_NIPPLES);

        // Even if Lucia's default genitals were left in SLOT_FEMALE_GENITALS, Mandy's profile overrides them.
        let stale_lucia_gen = [
            Piece {
                item: ITEM_MANDY_BODYLOWERS,
                variant: BASE_VARIANT,
                slot: 0,
            },
            Piece {
                item: ITEM_FR1_GENITALS,
                variant: BASE_VARIANT,
                slot: SLOT_FEMALE_GENITALS,
            },
        ];
        let req = required_female_pieces(mandy_prof, &stale_lucia_gen, StripLevel::Full);
        assert!(
            req.iter()
                .any(|p| p.item == ITEM_MANDY_GENITALS && p.variant == BASE_VARIANT)
        );

        let vicki_worn = [Piece {
            item: ITEM_VICKI_BODYLOWERS,
            variant: BASE_VARIANT,
            slot: 0,
        }];
        let vicki_prof =
            detect_swapped_female_profile(&vicki_worn).expect("Vicki body should be detected");
        assert_eq!(vicki_prof.genitals, ITEM_GENITALS_VICKI_TAN);
        assert_eq!(vicki_prof.genitals_variant, BASE_VARIANT);
        assert_eq!(vicki_prof.nipples, ITEM_VICKI_NIPPLES);
        assert_eq!(vicki_prof.areolas, ITEM_VICKI_AREOLAS);
        assert_eq!(vicki_prof.stage_skin, ITEM_VICKI_STAGE_SKIN);

        // Vanilla Lucia pieces return None -> caller falls back to FemaleNudeProfile::lucia_default().
        let vanilla_lucia = [Piece {
            item: 0xC370_5DC9,
            variant: BASE_VARIANT,
            slot: 0,
        }];
        assert_eq!(detect_swapped_female_profile(&vanilla_lucia), None);

        // Already-nude ambient beach woman keeps her native SLOT_FEMALE_GENITALS instead of stacking a second one.
        let beach_prof =
            FemaleNudeProfile::stripper(0x768F_20FB, 0x5B0D_65BE, 0, ITEM_GENITALS_LIGHT_CAU);
        let native_beach_worn = [
            Piece {
                item: 0x2DD2_4E78,
                variant: BASE_VARIANT,
                slot: SLOT_FEMALE_GENITALS,
            },
            Piece {
                item: 0xABCD_1234,
                variant: BASE_VARIANT,
                slot: SLOT_BODYNIPPLES,
            },
            Piece {
                item: 0xABCD_5678,
                variant: BASE_VARIANT,
                slot: SLOT_AREOLAS,
            },
        ];
        let beach_req = required_female_pieces(beach_prof, &native_beach_worn, StripLevel::Full);
        assert!(
            !beach_req.iter().any(|p| p.slot == SLOT_FEMALE_GENITALS),
            "already-nude ambient beach ped should keep her native genitals"
        );
    }

    #[test]
    fn male_nude_profiles_and_42_slot_strip_cover_all_non_jason_males() {
        // 42-slot VICBBE FULL_NAKED_STRIP coverage (25 top/fullbody + 17 bottoms/accessories = 42)
        assert_eq!(TOP_SLOTS.len() + FULL_EXTRA_SLOTS.len(), 42);
        // Jason uses native genitals -> no synthetic add required
        assert!(
            required_male_pieces(MaleNudeProfile::jason_native(), &[], StripLevel::Full).is_empty()
        );
        // All 4 non-Jason male genital profiles are whitelisted and required on Full / BottomsOnly
        for prof in [
            MaleNudeProfile::caucasian(),
            MaleNudeProfile::deep_brown(),
            MaleNudeProfile::tan_latino(),
            MaleNudeProfile::fair_asian(),
        ] {
            assert!(is_non_protag_genitals_item(prof.genitals));
            let full = required_male_pieces(prof, &[], StripLevel::Full);
            assert_eq!(full.len(), 1);
            assert_eq!(full[0].item, prof.genitals);
            assert_eq!(full[0].slot, SLOT_MALE_GENITALS);
            assert_eq!(full[0].variant, BASE_VARIANT);
            assert_eq!(
                required_male_pieces(prof, &[], StripLevel::BottomsOnly).len(),
                1
            );
            assert!(required_male_pieces(prof, &[], StripLevel::Top).is_empty());
        }
    }

    #[test]
    fn outfit_apply_guard_tracks_own_requests_and_nested_allow() {
        let ped_a = 0xDEAD_BEEF_0010usize;
        let ped_b = 0xDEAD_BEEF_0020usize;
        register_our_cloth_req(ped_a, 0x0001_0042, crate::now_ms());
        assert!(has_pending_our_cloth_req(ped_a));
        assert!(!has_pending_our_cloth_req(ped_b));
        // Wrong ped or wrong req_id must never match or consume the entry
        assert!(!take_our_cloth_req(ped_b, 0x0001_0042));
        assert!(!take_our_cloth_req(ped_a, 0x0001_0043));
        // Exact match succeeds once and consumes the entry
        assert!(take_our_cloth_req(ped_a, 0x0001_0042));
        assert!(!has_pending_our_cloth_req(ped_a));
        assert!(!take_our_cloth_req(ped_a, 0x0001_0042));
        // Drop-guarded nested allow always restores false on return
        assert!(!ALLOW_OUTFIT_APPLY.with(|c| c.get()));
        let inner = with_allowed_outfit_apply(|| {
            assert!(ALLOW_OUTFIT_APPLY.with(|c| c.get()));
            with_allowed_outfit_apply(|| ALLOW_OUTFIT_APPLY.with(|c| c.get()))
        });
        assert!(inner);
        assert!(!ALLOW_OUTFIT_APPLY.with(|c| c.get()));
    }

    #[test]
    fn stage_lingerie_replaces_default_lucia_and_mandy_street_clothes_with_full_stripper_outfit() {
        // Exact 5 pieces worn by default-spawned Lucia in live visf.log (jacket, pants, default bra, sneakers, socks)
        let default_lucia = [
            Piece {
                item: 0x7BFE_B245,
                variant: BASE_VARIANT,
                slot: 0xB82D_0DBA,
            }, // jacket
            Piece {
                item: 0xD88C_531C,
                variant: 0x0CA9_532A,
                slot: 0x1D4C_528A,
            }, // pants
            Piece {
                item: 0x28D0_0594,
                variant: BASE_VARIANT,
                slot: SLOT_BRAS,
            }, // default bra
            Piece {
                item: 0x3009_898D,
                variant: 0x1E2F_0834,
                slot: SLOT_SHOES,
            }, // sneakers
            Piece {
                item: 0x1251_0F45,
                variant: BASE_VARIANT,
                slot: 0x7B42_0F92,
            }, // socks
        ];
        // Every street piece (including default bra, sneakers, socks) is stripped cleanly for StageLingerie
        for &p in &default_lucia {
            assert!(
                piece_should_strip_for(p, StripLevel::StageLingerie, false),
                "default street piece {:#x} (slot {:#x}) must be stripped for StageLingerie",
                p.item,
                p.slot
            );
        }
        // Lucia gets Vicki's full 5-piece G-String Bikini + Thigh-High Stage Boots + Jewelry
        let req_lucia = required_female_pieces(
            FemaleNudeProfile::lucia_default(),
            &default_lucia,
            StripLevel::StageLingerie,
        );
        assert_eq!(req_lucia.len(), 5);
        assert!(
            req_lucia
                .iter()
                .any(|p| p.item == ITEM_STAGE_BIKINI_TOP && p.slot == SLOT_BRAS)
        );
        assert!(
            req_lucia
                .iter()
                .any(|p| p.item == ITEM_STAGE_GSTRING && p.slot == SLOT_UNDIES)
        );
        assert!(
            req_lucia
                .iter()
                .any(|p| p.item == ITEM_STAGE_BOOTS && p.slot == SLOT_BOOTS)
        );
        // Equipped StageLingerie pieces are NOT re-stripped by StageLingerie, and ARE stripped by Full (for VIP scenes)
        for &p in &req_lucia {
            assert!(!piece_should_strip_for(p, StripLevel::StageLingerie, false));
            assert!(piece_should_strip_for(p, StripLevel::Full, false));
        }

        // Mandy gets Mandy's 4-piece Bikini + Heels + Necklace
        let req_mandy = required_female_pieces(
            FemaleNudeProfile::mandy(),
            &default_lucia,
            StripLevel::StageLingerie,
        );
        assert_eq!(req_mandy.len(), 4);
        assert!(
            req_mandy
                .iter()
                .any(|p| p.item == ITEM_MANDY_BIKINI_TOP && p.slot == SLOT_BRAS)
        );
        assert!(
            req_mandy
                .iter()
                .any(|p| p.item == ITEM_MANDY_BIKINI_BOTTOM && p.slot == SLOT_UNDIES)
        );
        assert!(
            req_mandy
                .iter()
                .any(|p| p.item == ITEM_MANDY_HEELS && p.slot == SLOT_SHOES)
        );
        for &p in &req_mandy {
            assert!(!piece_should_strip_for(p, StripLevel::StageLingerie, true));
            assert!(piece_should_strip_for(p, StripLevel::Full, true));
        }
    }

    #[test]
    fn pov_upper_hide_slots_match_verified_joaat32() {
        use crate::util::math::joaat32;
        for name in [
            "bodyuppers",
            "bodynipples",
            "areolas",
            "armpithair",
            "bodyhair",
            "chesthair",
            "bodyhairchest",
            "bodyhairtorso",
            "bodyhairarms",
            "bodyhairback",
        ] {
            let h = joaat32(name);
            assert!(
                POV_UPPER_HIDE_SLOTS.contains(&h),
                "POV_UPPER_HIDE_SLOTS missing joaat32({name:?}) = {h:#010x}"
            );
        }
        // Must NEVER touch lower body or male genitals!
        assert!(!POV_UPPER_HIDE_SLOTS.contains(&joaat32("bodylowers")));
        assert!(!POV_UPPER_HIDE_SLOTS.contains(&joaat32("male_genitals")));
        assert!(!POV_UPPER_HIDE_SLOTS.contains(&joaat32("genitalhair")));
    }
}

#[cfg(test)]
mod guest_look_tests {
    use super::*;

    #[test]
    fn residency_results_are_matched_by_request_not_model() {
        let first = NEXT_PRELOAD_LOOK_ID.fetch_add(1, Ordering::Relaxed);
        let second = NEXT_PRELOAD_LOOK_ID.fetch_add(1, Ordering::Relaxed);
        {
            let mut done = PRELOAD_LOOK_DONE.lock().unwrap();
            done.push_back((first, 42, [1; 12], false));
            done.push_back((second, 42, [3; 12], true));
        }
        assert_eq!(take_preloaded_look(second), Some(([3; 12], true)));
        assert_eq!(take_preloaded_look(first), Some(([1; 12], false)));
    }

    #[test]
    fn active_look_loads_are_queued_with_explicit_flag() {
        let passive = queue_preload_look(2992, [0x11; 12], false);
        let active = queue_preload_look(2992, [0x22; 12], true);
        assert_ne!(passive, active);
        assert_eq!(
            PRELOAD_LOOK.lock().unwrap().pop_front(),
            Some((passive, 2992, [0x11; 12], false))
        );
        assert_eq!(
            PRELOAD_LOOK.lock().unwrap().pop_front(),
            Some((active, 2992, [0x22; 12], true))
        );
        PRELOAD_LOOK_PENDING.store(false, Ordering::Release);
    }
}
