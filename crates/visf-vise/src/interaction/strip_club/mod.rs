//! Native Strip Club Job System for Lucia (and Character-Swapped Mandy / Vicki).
//!
//! Launches first at **The Jack of Hearts** (`NM19_CLB_1_BESPOKE`, `CInteriorProxy` `arch_key =
//! 0xA759_5277_6FFE_DEE3`) using a data-driven `ClubVenue` table so additional venues plug in cleanly.
//!
//! ## Core Loop (100% Native In-Game UI, Clips, MLO Props, 3D Flying Cash PTFX & Real Wallet Cash)
//! 1. **Clock In & Shift Outfit:** Entering The Jack of Hearts as Lucia/Mandy/Vicki surfaces a
//!    native `CUiPrompt` (`[Y/E]` or `[X/G]` near a pole) opening the VISE choice alert page
//!    (`Clock In (Stage Lingerie)` / `Clock In (Keep Current Outfit)` / `Not Now`).
//! 2. **Stage Pole Shift, Live Club Patrons & Real Flying Dollar Bills (`anm_paper` PTFX):**
//!    Performing on any stage pole draws up to 4 real live male patrons inside the club (zero fake
//!    spawned stand-ins) to the stage edge playing `ambient@scenarios@lite@stand@joh@makeitrain`,
//!    throws real 3D dollar bills from each watching patron's `SKEL_R_Hand` bone toward Lucia via
//!    the verified `anm_paper` (`0x2F7E_8980`) PTFX asset (`anm_paper_cash_thrown`,
//!    `anm_paper_cash_make_it_rain`, `anm_paper_cash_falling`), and pays real persisted Green
//!    Wallet cash tips (`CInventory::AddItemAutoResolve` + `HUD_REFRESH_ALL_CASH`).
//! 3. **Targeted Floor Mingling & Fade-to-Black Private VIP Booth Teleport:** Locking onto a real live
//!    male patron while on shift shows `[Y/E] Offer Private Dance` -> VISE choice alert page (`Standard Lap Dance -
//!    $150` / `VIP Happy Ending - $400` / `Never Mind`). The exact locked ped is used as the customer.
//!    When accepted, Lucia's exact main-floor
//!    position & heading are saved, the screen smoothly fades to solid black (`camInterface::FadeOut`),
//!    both actors teleport directly into a verified 2nd-floor Jack of Hearts private VIP booth
//!    (`NM19_CLB_1_BESPOKE` `nm_19_jack_of_hearts_vip_purchase_antigrief`, `JACK_OF_HEARTS_VIP_BOOTHS`,
//!    `furniture::build_verified_club_booth_target`), and the screen fades back in
//!    (`camInterface::FadeIn`) right on the private session.
//! 4. **Native Paired `1m_1f` VIP Lap Dance, VISF Happy Ending & Leave Private Booth:**
//!    - Standard Lap Dance locks both Lucia (`ped_00`) and customer (`ped_01`) onto the private VIP
//!      chair and streams real paired `1m_1f` clips (`dancer_private_dance` Front/Rear/Top +
//!      `vip@hangout@handsy`), with `[Y/E] Next Lap Move`, `[X/G] VIP Happy Ending (+$250)` upsell /
//!      strip modal, and `[B] Finish Dance (+$150)`.
//!    - Choosing VIP Happy Ending (`$400` upfront OR `+$250` mid-dance upsell) hands off seamlessly
//!      into VISF right on that private VIP chair (`actor0 = customer`, `actor1 = Lucia`, skin-tone-
//!      matched `MaleNudeProfile`, VI CBBE + breast/butt jiggle, `lucia_01`/`lucia_02` VOFX audio)
//!      and pays real Wallet cash on exit.
//!    - Once done in the private booth, `[Y/E] Leave Private Booth` fades to black, teleports Lucia
//!      right back to her saved main-floor position & heading, dismisses the customer, and fades back
//!      in cleanly to the club floor.

use std::f32::consts::PI;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use crate::animation::pack::StripLevel;
use crate::people::undress;
use crate::runtime::rva::{
    DEFAULT_NAVMESH_FINAL_HEADING, LiveCashSnapshot, SavedPlayerTrespass, TASK_ID_CONTROL_MOVEMENT,
    TASK_ID_TURN_TO_FACE_ENTITY, WORLD_PROBE_FLAGS_MAP, WORLD_PROBE_FLAGS_MAP_AND_PROPS,
    active_scripted_anim_hashes_locked, add_player_cash_locked, add_scenario_blocking_area_native,
    cam_fade_in_locked, cam_fade_out_locked, cam_is_faded_out_locked, clear_cz_group_alert_native,
    clear_native_objective_text, clear_ped_tasks_primary_locked, clear_ped_tasks_real_locked,
    clear_player_jump_climb_ped_flags, configure_escort_client_ped_locked,
    current_anim_play_hashes_locked, disable_player_shift_authorization,
    dismiss_ambient_ped_native, does_anim_dict_exist_locked, enable_player_shift_authorization,
    entity_bone_world_pos, entity_handle, entity_world_pos, entity_yaw, for_each_live_ped,
    freeze_entity_locked, get_anim_clip_locked, get_interior_at_coords,
    has_anim_dict_loaded_locked, has_current_script_handler_locked,
    has_named_ptfx_asset_loaded_locked, interior_proxy_info, is_entity_playing_anim_locked,
    is_local_player_entity_id, is_lucia_ped, is_ped_dead_or_dying, is_ped_female_human,
    is_ped_live, is_ped_male_human, is_ped_task_active, is_script_task_active_locked,
    local_player_ped, ped_current_vehicle, ped_cz_staff_roster_hash_native, ped_model_key64,
    play_text_alert_sound, probe_floor_stand_pos, probe_world_ray, rd,
    refresh_native_hud_cash_locked, remove_ped_from_group_locked,
    remove_scenario_blocking_area_native, request_anim_dict_locked,
    request_named_ptfx_asset_locked, set_entity_collision_locked, set_entity_coords_locked,
    set_native_objective_text, set_ped_blocking_non_temp_events_locked, set_ped_visible_locked,
    snapshot_player_cash_locked, spawn_ptfx_at_coord_locked, stop_anim_task_locked,
    task_follow_nav_mesh_to_coord_locked, task_scripted_anim_locked,
    task_turn_ped_to_face_entity_locked, task_wander_standard_locked,
};
use crate::ui::native_ui::KitchenChoice;
use crate::util::math::{Vec3, joaat32};
use crate::world::furniture::{self, FurnitureTarget};

pub(crate) mod captured_dancers;
mod clips;
pub(crate) mod duet;
mod venues;
pub(crate) use clips::*;
pub(crate) use venues::*;

// ============================================================================
// State Machine Types
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShiftOutfit {
    KeepCurrent,
    StageLingerie,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClubPhase {
    OffShift,
    ClockInModal,
    OnShiftFloor,
    OfferModal,
    EnteringVipBooth,
    LapDancing,
    UpsellModal,
    InVisfVipScene,
    InVipBoothIdle,
    LeavingVipBooth,
    // NINE1NINE
    EnteringNine1NineStage,
    OnNine1NineStage,
    LeavingNine1NineStage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoothFadeStage {
    Done,
    NeedFadeOut,
    WaitingBlack,
    HoldingBlackBeforeFadeIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoothCancelAction {
    ExitThenClockOut,
    ClockOutNow,
}

fn booth_cancel_action(has_return_spot: bool) -> BoothCancelAction {
    if has_return_spot {
        BoothCancelAction::ExitThenClockOut
    } else {
        BoothCancelAction::ClockOutNow
    }
}

fn recover_booth_return(
    primary: Option<(Vec3, f32)>,
    backup: Option<(Vec3, f32)>,
) -> Option<(Vec3, f32)> {
    primary.or(backup)
}

#[inline]
fn nine1nine_phase_after_stage_recovery(
    phase: ClubPhase,
    teleport_completed: bool,
) -> Option<ClubPhase> {
    match phase {
        ClubPhase::EnteringNine1NineStage => Some(if teleport_completed {
            ClubPhase::OnNine1NineStage
        } else {
            ClubPhase::OnShiftFloor
        }),
        ClubPhase::LeavingNine1NineStage => Some(if teleport_completed {
            ClubPhase::OnShiftFloor
        } else {
            ClubPhase::OnNine1NineStage
        }),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LapStripStage {
    ShiftOutfit,
    TopOff,
    FullNude,
}

#[derive(Clone, Copy)]
struct CrowdPatron {
    ped: usize,
    slot_pos: Vec3,
    clip_idx: usize,
    configured: bool,
    arrived: bool,
    arrived_at_ms: u64,
    anim_dict_requested: bool,
    anim_playing: bool,
    last_cmd_ms: u64,
    next_clip_swap_ms: u64,
    next_bill_throw_ms: u64,
}

#[derive(Clone, Copy)]
struct CashPtfxBurst {
    effect_hash: u32,
    pos: Vec3,
    rot_deg: Vec3,
    scale: f32,
}

#[derive(Clone, Copy)]
struct PairedAnimReq {
    dict_hash: u32,
    clip_f_hash: u32,
    clip_m_hash: u32,
    label: &'static str,
    dict_name: &'static str,
    requested_ms: u64,
    dict_requested: bool,
    dispatched: bool,
    lock_warning_reported: bool,
    playback_check_at_ms: u64,
    retry_at_ms: u64,
    playback_retries_remaining: u8,
    attempts_remaining: usize,
    /// Once the first playback check confirmed both actors, `playback_check_at_ms` becomes a
    /// periodic watchdog so any mid-dance dropout is re-dispatched immediately.
    confirmed: bool,
    /// A short grace re-check before tearing down both actors on a first-check dropout.
    /// Seated paired clips sometimes report `false` on the male while he is still blending in;
    /// stopping and re-dispatching immediately makes the customer visibly jerk.
    initial_recheck_at_ms: u64,
}

#[derive(Debug, PartialEq, Eq)]
enum LapPlaybackResult {
    Confirmed,
    Retry,
    Failed,
    Unknown,
}

fn lap_playback_result(female: Option<bool>, male: Option<bool>, retries: u8) -> LapPlaybackResult {
    if female == Some(false) || male == Some(false) {
        if retries > 0 {
            LapPlaybackResult::Retry
        } else {
            LapPlaybackResult::Failed
        }
    } else if female == Some(true) && male == Some(true) {
        LapPlaybackResult::Confirmed
    } else {
        LapPlaybackResult::Unknown
    }
}

/// Periodic watchdog check: a confirmed paired clip is healthy only while BOTH actors are still
/// playing it. A `None` state (task interrupted / animation ended) counts as a dropout.
fn lap_watchdog_ok(female: Option<bool>, male: Option<bool>) -> bool {
    female == Some(true) && male == Some(true)
}

/// Picks a known-good paired move to fall back to when one actor cannot confirm a clip.
fn lap_fallback_move_idx(last_confirmed: Option<usize>, current: usize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    last_confirmed.unwrap_or_else(|| current + 1) % len
}

#[derive(Clone, Copy)]
struct PendingCashPayout {
    amount_usd: u32,
    toast_title: &'static str,
    is_tip: bool,
}

#[derive(Clone, Copy)]
struct PendingCashVerify {
    before: LiveCashSnapshot,
    added_usd: u32,
    op_id: u32,
    verify_at_ms: u64,
}

#[derive(Clone, Copy)]
struct AptPoleAudience {
    active: bool,
    is_floor_dance: bool,
    client_ped: usize,
    client_name: &'static str,
    rate_usd: u32,
    paid_base: bool,
    started_ms: u64,
    pole_pos: Vec3,
    floor_z: f32,
    watch_pos: Vec3,
    hype: u32,
    last_move_idx: usize,
    last_outfit_stage: u8,
    clip_idx: usize,
    detached_from_group: bool,
    arrived: bool,
    arrived_at_ms: u64,
    anim_dict_requested: bool,
    anim_playing: bool,
    last_cmd_ms: u64,
    next_clip_swap_ms: u64,
    next_bill_throw_ms: u64,
    next_tip_ms: u64,
}

impl AptPoleAudience {
    const fn inactive() -> Self {
        Self {
            active: false,
            is_floor_dance: false,
            client_ped: 0,
            client_name: "",
            rate_usd: 0,
            paid_base: false,
            started_ms: 0,
            pole_pos: Vec3::ZERO,
            floor_z: 0.0,
            watch_pos: Vec3::ZERO,
            hype: 25,
            last_move_idx: 0,
            last_outfit_stage: 0,
            clip_idx: 0,
            detached_from_group: false,
            arrived: false,
            arrived_at_ms: 0,
            anim_dict_requested: false,
            anim_playing: false,
            last_cmd_ms: 0,
            next_clip_swap_ms: 0,
            next_bill_throw_ms: 0,
            next_tip_ms: 0,
        }
    }
}

/// A locked dancer performing alongside Lucia in a confirmed "Dance Together" duet.
#[derive(Clone, Copy, Debug)]
struct DuetPartner {
    ped: usize,
    handle: u32,
    layout: duet::DuetLayout,
}

struct StripClubState {
    phase: ClubPhase,
    venue_idx: Option<usize>,
    shift_outfit: ShiftOutfit,
    outside_since_ms: u64,
    last_venue_scan_ms: u64,
    last_patron_scan_ms: u64,

    // Shift stats (shown on clock-out summary)
    shift_tips_usd: u32,
    shift_dances_usd: u32,
    shift_dances_count: u32,
    shift_vip_count: u32,

    // Stage pole crowd (real live club patrons only — zero fake spawns) & native `anm_paper` PTFX
    was_pole_dancing: bool,
    pole_started_ms: u64,
    last_pole_move_idx: usize,
    last_pole_outfit_stage: u8,
    stage_hype: u32,
    next_tip_ms: u64,
    rain_variant_counter: usize,
    ptfx_requested: bool,
    ptfx_loaded: bool,
    pending_ptfx: Vec<CashPtfxBurst>,
    crowd: Vec<CrowdPatron>,
    last_crowd_log_count: usize,
    pending_stop_crowd: Vec<(usize, u32, u32)>,

    // Nearby floor patron & active VIP customer
    target_lock_held: bool,
    target_ped: usize,
    target_handle: u32,
    target_prompt_visible: bool,
    client_ped: usize,
    client_configured: bool,
    client_agreed_vip_upfront: bool,
    client_entered_phase_ms: u64,
    last_client_cmd_ms: u64,
    pending_dismiss_clients: Vec<usize>,
    declined_patrons: Vec<(usize, u64)>,

    // VIP booth seats, fade-to-black transition, saved floor return spot & active lap dance state
    active_vip_seat: Option<FurnitureTarget>,
    active_vip_booth_label: &'static str,
    pre_booth_return: Option<(Vec3, f32)>,
    booth_return_backup: Option<(Vec3, f32)>,
    pre_stage_return: Option<(Vec3, f32)>,
    // Generic stage-dance entry (NINE1NINE platform / Delights cage stage): teleport
    // destination, opening toast title and first style of the non-pole stage rotation.
    stage_dance_dest: Option<(Vec3, f32)>,
    stage_dance_title: &'static str,
    stage_dance_start_idx: usize,
    booth_fade_stage: BoothFadeStage,
    booth_fade_stage_ms: u64,
    screen_faded_by_us: bool,
    screen_faded_since_ms: u64,
    pending_force_fade_in: bool,
    clock_out_after_booth_exit: bool,
    lap_move_idx: usize,
    lap_last_confirmed_idx: Option<usize>,
    lap_fallback_tries: u8,
    lap_strip: LapStripStage,
    /// Outfit cycle for stage / cage shift-swap & duet dances (`Strip / Restore Outfit`).
    dance_strip: LapStripStage,
    lap_started_ms: u64,
    lap_nudge_pos: Vec3,
    lap_nudge_yaw: f32,
    private_dance_outfit: Vec<crate::people::undress::Piece>,
    lap_anim_req: Option<PairedAnimReq>,
    lap_active_anim: Option<(u32, u32, u32)>,
    pending_stop_lap_anim: Option<(usize, usize, u32, u32, u32)>,
    pending_launch_visf: Option<(usize, FurnitureTarget)>,
    pending_reapply_shift_outfit_at_ms: u64,

    // Apartment Incall Client entertainment (private apartment pole audience + apartment couch lap dance)
    apt_pole: AptPoleAudience,
    apt_lap_mode: bool,
    apt_lap_client_name: &'static str,
    apt_lap_rate_usd: u32,
    apt_lap_already_paid_base: bool,

    // Native prompts, objective bar & real cash queue
    prompt_primary: Option<&'static str>,
    prompt_secondary: Option<&'static str>,
    prompt_cancel: Option<&'static str>,
    prompts_dirty: bool,
    desired_objective: Option<String>,
    last_objective_sent: String,
    last_objective_ms: u64,
    pending_payouts: Vec<PendingCashPayout>,
    pending_cash_verify: Option<PendingCashVerify>,

    // Native stage-stripper clearing, per-stage-cluster scenario blocking & trespass authorization
    // (ALL native entity/scenario/trespass mutations run strictly on the script thread inside
    // `pump_script_thread_locked` under `RVA_NATIVES_LOCK`!)
    saved_trespass: SavedPlayerTrespass,
    scenario_block_areas: Vec<(i32, Vec3, Vec3)>,
    pending_remove_block_handles: Vec<i32>,
    /// Entity handles (not raw ped pointers, which the game reuses) with their dedup deadline.
    dismissed_peds: Vec<(u32, u64)>,
    /// When false, leave the club's existing stage dancers alone (no sweep, no stage AABB blocking).
    clear_stage_dancers: bool,
    stage_mode_prompt_pending: bool,
    pending_shift_swap: Option<PendingShiftSwap>,
    swapped_out_dancer: Option<SwappedOutDancer>,
    pending_duet: Option<PendingShiftSwap>,
    duet_partner: Option<DuetPartner>,
    duet_move_idx: usize,
    duet_move_ms: u64,
    duet_loading: bool,
    pending_stage_sweep: bool,
    pending_stage_sweep_initial: bool,
    pending_enable_trespass: bool,
    pending_disable_trespass: bool,
    club_floor_z: f32,
    active_stage_floor_z: f32,
    active_crowd_floor_z: f32,
    logged_first_ptfx: bool,
    last_stage_sweep_ms: u64,
    last_trespass_refresh_ms: u64,
}

impl StripClubState {
    const fn new() -> Self {
        Self {
            phase: ClubPhase::OffShift,
            venue_idx: None,
            shift_outfit: ShiftOutfit::KeepCurrent,
            outside_since_ms: 0,
            last_venue_scan_ms: 0,
            last_patron_scan_ms: 0,
            shift_tips_usd: 0,
            shift_dances_usd: 0,
            shift_dances_count: 0,
            shift_vip_count: 0,
            was_pole_dancing: false,
            pole_started_ms: 0,
            last_pole_move_idx: 0,
            last_pole_outfit_stage: 0,
            stage_hype: 20,
            next_tip_ms: 0,
            rain_variant_counter: 0,
            ptfx_requested: false,
            ptfx_loaded: false,
            pending_ptfx: Vec::new(),
            crowd: Vec::new(),
            last_crowd_log_count: usize::MAX,
            pending_stop_crowd: Vec::new(),
            target_lock_held: false,
            target_ped: 0,
            target_handle: 0,
            target_prompt_visible: false,
            client_ped: 0,
            client_configured: false,
            client_agreed_vip_upfront: false,
            client_entered_phase_ms: 0,
            last_client_cmd_ms: 0,
            pending_dismiss_clients: Vec::new(),
            declined_patrons: Vec::new(),
            active_vip_seat: None,
            active_vip_booth_label: "",
            pre_booth_return: None,
            booth_return_backup: None,
            pre_stage_return: None,
            stage_dance_dest: None,
            stage_dance_title: "NINE1NINE STAGE",
            stage_dance_start_idx: 0,
            booth_fade_stage: BoothFadeStage::Done,
            booth_fade_stage_ms: 0,
            screen_faded_by_us: false,
            screen_faded_since_ms: 0,
            pending_force_fade_in: false,
            clock_out_after_booth_exit: false,
            lap_move_idx: 0,
            lap_last_confirmed_idx: None,
            lap_fallback_tries: 0,
            lap_strip: LapStripStage::ShiftOutfit,
            dance_strip: LapStripStage::ShiftOutfit,
            lap_started_ms: 0,
            lap_nudge_pos: Vec3::ZERO,
            lap_nudge_yaw: 0.0,
            private_dance_outfit: Vec::new(),
            lap_anim_req: None,
            lap_active_anim: None,
            pending_stop_lap_anim: None,
            pending_launch_visf: None,
            pending_reapply_shift_outfit_at_ms: 0,
            apt_pole: AptPoleAudience::inactive(),
            apt_lap_mode: false,
            apt_lap_client_name: "",
            apt_lap_rate_usd: 0,
            apt_lap_already_paid_base: false,
            prompt_primary: None,
            prompt_secondary: None,
            prompt_cancel: None,
            prompts_dirty: false,
            desired_objective: None,
            last_objective_sent: String::new(),
            last_objective_ms: 0,
            pending_payouts: Vec::new(),
            pending_cash_verify: None,
            saved_trespass: SavedPlayerTrespass {
                active: false,
                law_cfg: 0,
                orig_mask_18: 0,
                orig_mask_1c: 0,
            },
            scenario_block_areas: Vec::new(),
            pending_remove_block_handles: Vec::new(),
            dismissed_peds: Vec::new(),
            clear_stage_dancers: true,
            stage_mode_prompt_pending: false,
            pending_shift_swap: None,
            swapped_out_dancer: None,
            pending_duet: None,
            duet_partner: None,
            duet_move_idx: 0,
            duet_move_ms: 0,
            duet_loading: false,
            pending_stage_sweep: false,
            pending_stage_sweep_initial: false,
            pending_enable_trespass: false,
            pending_disable_trespass: false,
            club_floor_z: 0.0,
            active_stage_floor_z: f32::NAN,
            active_crowd_floor_z: 0.0,
            logged_first_ptfx: false,
            last_stage_sweep_ms: 0,
            last_trespass_refresh_ms: 0,
        }
    }
}

static ENABLED: AtomicBool = AtomicBool::new(true);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static RESTORE_SWAP_REQUESTED: AtomicBool = AtomicBool::new(false);
static OWNS_PROMPTS: AtomicBool = AtomicBool::new(false);
static PROMPT_CLEAR_PENDING: AtomicBool = AtomicBool::new(false);
static ON_SHIFT_FLAG: AtomicBool = AtomicBool::new(false);
static LAP_DANCING_FAST: AtomicBool = AtomicBool::new(false);
static TARGETED_INVITE_OWNED: AtomicBool = AtomicBool::new(false);

/// Called by `escort::stop_dance_inner` when Lucia's shift-swap dance ends (or is aborted).
/// The actual native restore of the swapped-out colleague runs on the script thread inside
/// `pump_script_thread_locked` under `RVA_NATIVES_LOCK`.
pub(crate) fn notify_shift_swap_dance_ended() {
    RESTORE_SWAP_REQUESTED.store(true, Ordering::Release);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

static NINE1NINE_STAGE_ACTIVE: AtomicBool = AtomicBool::new(false);
static NINE1NINE_STAGE_EXIT_PENDING: AtomicBool = AtomicBool::new(false);

fn set_owns_prompts(want: bool) {
    let prev = OWNS_PROMPTS.swap(want, Ordering::AcqRel);
    if prev && !want {
        PROMPT_CLEAR_PENDING.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    } else if want {
        PROMPT_CLEAR_PENDING.store(false, Ordering::Release);
    }
}
static STATE: Mutex<StripClubState> = Mutex::new(StripClubState::new());
/// Leaf-lock storage for real live stage-pole positions recorded from active stage dancers right
/// before clearing them on clock-in (zero lock-order overlap with `STATE` or `escort::STATE`).
pub(crate) static CAPTURED_STAGE_POLES: Mutex<Vec<Vec3>> = Mutex::new(Vec::new());

// ============================================================================
// Native Stage Jump/Climb Unlock Detours (Scoped Strictly to Local Player On Shift)
// ============================================================================

pub static ORIG_IS_JUMP_OR_CLIMB_BLOCKED: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_IS_POS_IN_RESTRICTED_CLIMB_ZONE: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_PROCESS_PED_BLOCKING_PUSH_OUT: AtomicUsize = AtomicUsize::new(0);
static LOGGED_CLIMB_UNLOCK: AtomicBool = AtomicBool::new(false);
static LOGGED_LEDGE_UNLOCK: AtomicBool = AtomicBool::new(false);
static LOGGED_PUSHOUT_UNLOCK: AtomicBool = AtomicBool::new(false);

/// Detour for `IsJumpOrClimbBlocked(climb_detector)` (`0x009F_5140`).
/// Lifts the interior SafeZone/CalmZone climb block (`[CPlayerInfo + 0x10C0]`) and
/// `JumpClimbVolumeLockMask` ONLY for the local player while clocked into a club shift.
pub unsafe extern "win64" fn hook_is_jump_or_climb_blocked(climb_detector: usize) -> u8 {
    if crate::vise::club_stage_unlock_active() && climb_detector != 0 {
        if let Some(ped) = unsafe { rd::<usize>(climb_detector + 0x450) } {
            if local_player_ped() == Some(ped) {
                if !LOGGED_CLIMB_UNLOCK.swap(true, Ordering::Relaxed) {
                    tracing::info!(
                        "intimacy[club]: IsJumpOrClimbBlocked lifted for local player on shift"
                    );
                }
                return 0;
            }
        }
    }
    let orig: unsafe extern "win64" fn(usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_IS_JUMP_OR_CLIMB_BLOCKED.load(Ordering::Acquire)) };
    unsafe { orig(climb_detector) }
}

/// Detour for `IsPosInRestrictedClimbZone(entity_id, pos, flag)` (`0x0541_4F10`).
/// Called inside `CanClimbHandHold` (`0x040D_F589`, `0x040D_F707`) on stage ledge & stand-up
/// coordinates; returns `0` ONLY for the local player while clocked into a club shift.
pub unsafe extern "win64" fn hook_is_pos_in_restricted_climb_zone(
    entity_id: u32,
    pos: usize,
    flag: u8,
) -> u8 {
    if crate::vise::club_stage_unlock_active() && is_local_player_entity_id(entity_id) {
        if !LOGGED_LEDGE_UNLOCK.swap(true, Ordering::Relaxed) {
            tracing::info!(
                "intimacy[club]: IsPosInRestrictedClimbZone lifted for local player on shift"
            );
        }
        return 0;
    }
    let orig: unsafe extern "win64" fn(u32, usize, u8) -> u8 = unsafe {
        std::mem::transmute(ORIG_IS_POS_IN_RESTRICTED_CLIMB_ZONE.load(Ordering::Acquire))
    };
    unsafe { orig(entity_id, pos, flag) }
}

/// Detour for `ProcessPedBlockingVolumePushOut(ped, a2, a3, a4)` (`0x00BF_8E50`).
/// Prevents stage blocking polygons (`[CPlayerInfo + 0x1068]`, e.g. `nm_19_jack_of_hearts_stage_blocking`)
/// from sliding/pushing the local player off the stage or re-setting `[CPlayerInfo+0x1080]+0x101 |= 0x80`
/// and `[CPedIntelligence+0x16D] |= 4` while clocked into a club shift.
pub unsafe extern "win64" fn hook_process_ped_blocking_push_out(
    ped: usize,
    a2: u32,
    a3: u8,
    a4: u8,
) {
    if crate::vise::club_stage_unlock_active() && ped != 0 && local_player_ped() == Some(ped) {
        if !LOGGED_PUSHOUT_UNLOCK.swap(true, Ordering::Relaxed) {
            tracing::info!(
                "intimacy[club]: ProcessPedBlockingVolumePushOut lifted for local player on shift"
            );
        }
        return;
    }
    let orig: unsafe extern "win64" fn(usize, u32, u8, u8) =
        unsafe { std::mem::transmute(ORIG_PROCESS_PED_BLOCKING_PUSH_OUT.load(Ordering::Acquire)) };
    unsafe { orig(ped, a2, a3, a4) }
}

/// Returns real stage-pole world positions captured from live stage dancers on clock-in
/// (empty when off shift). Used by `escort::scan_nearby_stripper_pole` only when a club's
/// stage poles are baked into the stage shell rather than separate `CObject`/`CBuilding` props.
pub fn captured_stage_poles() -> Vec<Vec3> {
    if !ON_SHIFT_FLAG.load(Ordering::Acquire) {
        return Vec::new();
    }
    CAPTURED_STAGE_POLES
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

/// Authoritative brass-pole coordinates of the 7 captured stage dancers in the current venue.
/// Unlike `CAPTURED_STAGE_POLES` (which is populated from live dancer positions at clock-in),
/// these are the calibrated cylinder axes and remain available even on a "keep colleagues" shift.
pub(crate) fn captured_dancer_pole_spots() -> Vec<Vec3> {
    if !ON_SHIFT_FLAG.load(Ordering::Acquire) {
        return Vec::new();
    }
    STATE
        .lock()
        .ok()
        .and_then(|st| st.venue_idx)
        .and_then(|idx| CLUB_VENUES.get(idx))
        .map(|venue| {
            captured_dancers::for_venue(venue.id)
                .filter_map(|d| d.pole)
                .collect()
        })
        .unwrap_or_default()
}

/// Computes the true main club floor ped-center Z using the MEDIAN of nearby standing male
/// patrons so a single stairwell or backstage outlier never drags `club_floor_z` down and causes
/// main-floor NPCs to be misclassified as stage dancers or blocks lower-floor patrons from tipping.
pub(crate) fn compute_club_floor_z(player_z: f32, nearby_male_z: &[f32]) -> f32 {
    if nearby_male_z.len() < 3 {
        return player_z;
    }
    let mut sorted = nearby_male_z.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    sorted[sorted.len() / 2]
}

/// Pure elevation check: returns `true` when `ped_z` sits on the elevated club stage deck
/// (above main floor `club_floor_z` by `+0.36..+1.75m`, strictly excluding main-floor patrons/steps
/// at `<= +0.25m` and 2nd-floor rooms at `+2.80m+`).
#[inline]
fn is_elevated_stage_z(ped_z: f32, club_floor_z: f32) -> bool {
    let dz = ped_z - club_floor_z;
    (0.36..=1.75).contains(&dz)
}

/// Returns `true` when a female indoor ped at `pos` (with optional `CControlledZone` staff hash
/// `cz_hash`) stands on a raised club stage — matching either a verified `ClubStageZone` (immune
/// to stepped floor heights and entryway clock-in) or the generic `club_floor_z` elevation band.
#[inline]
pub(crate) fn is_stage_dancer_pos(
    venue: &ClubVenue,
    pos: Vec3,
    club_floor_z: f32,
    cz_hash: u32,
) -> bool {
    if venue.stage_zones.iter().any(|z| z.contains_ped(pos)) {
        return true;
    }
    if is_elevated_stage_z(pos.z, club_floor_z) {
        return !venue.stage_zones.is_empty() || cz_hash != 0;
    }
    cz_hash != 0
        && venue.stage_zones.is_empty()
        && (pos.z - club_floor_z) >= 0.32
        && (pos.z - club_floor_z) <= 1.75
}

/// Max XY spread of one stage's dancers. Matches `compute_stage_block_aabb`'s cluster radius so
/// learned dancer clusters and their scenario-blocking volumes describe the same stage.
const STAGE_DANCER_CLUSTER_M: f32 = 7.5;
/// An elevated female ped this far above the main floor is already strong evidence of a stage
/// deck on her own (main-floor steps top out around `+0.25m`, 2nd-floor rooms start `+2.8m`).
const STAGE_DANCER_STRONG_DZ: f32 = 0.55;
/// Upper bound of the stage elevation band used by the learned pass.
const STAGE_DANCER_MAX_DZ: f32 = 1.80;

/// Venue-adaptive, two-pass stage-dancer classifier over all eligible indoor female peds.
///
/// Pass 1 is the exact `is_stage_dancer_pos` static logic that already works at The Jack of
/// Hearts: verified `ClubStageZone` boxes, the elevation band for zoned venues, and
/// `CControlledZone` staff-roster identity.
///
/// Pass 2 learns the stage at runtime: remaining elevated female peds are grouped into XY
/// clusters and a cluster is accepted when it has 2+ members, sits within 1.25m of a captured
/// stage pole / previously confirmed dancer spot, or is clearly above the main floor. This is
/// what makes clubs whose dancers are script-spawned with no staff-roster hash (Delights
/// Cabaret) or whose `club_floor_z` is estimated from patrons (NINE1NINE) clear reliably
/// without hard-coded per-venue stage coordinates.
pub(crate) fn classify_stage_dancers(
    venue: &ClubVenue,
    spots: &[(Vec3, u32)],
    club_floor_z: f32,
    anchors: &[Vec3],
) -> Vec<bool> {
    let mut flags = vec![false; spots.len()];
    for (i, &(pos, cz_hash)) in spots.iter().enumerate() {
        flags[i] = is_stage_dancer_pos(venue, pos, club_floor_z, cz_hash);
    }

    let mut pending: Vec<usize> = (0..spots.len())
        .filter(|&i| {
            !flags[i] && (0.32..=STAGE_DANCER_MAX_DZ).contains(&(spots[i].0.z - club_floor_z))
        })
        .collect();
    while !pending.is_empty() {
        let seed = pending.remove(0);
        let seed_pos = spots[seed].0;
        let mut cluster = vec![seed];
        let mut k = 0;
        while k < pending.len() {
            if spots[pending[k]].0.dist_2d(seed_pos) <= STAGE_DANCER_CLUSTER_M {
                cluster.push(pending.remove(k));
            } else {
                k += 1;
            }
        }
        let near_anchor = cluster
            .iter()
            .any(|&i| anchors.iter().any(|a| a.dist_2d(spots[i].0) < 1.25));
        let clearly_raised = cluster
            .iter()
            .any(|&i| spots[i].0.z - club_floor_z >= STAGE_DANCER_STRONG_DZ);
        if cluster.len() >= 2 || near_anchor || clearly_raised {
            for i in cluster {
                flags[i] = true;
            }
        }
    }
    flags
}

/// Single-ped stage-dancer check shared by both protagonists' target-lock "swap / duet" entries.
///
/// Delights Cabaret's cage dancers are script-spawned with no `CControlledZone` staff hash and
/// stand on a walk-in raised deck only ~0.4 m above the main floor, so the generic elevated-stage
/// classifier (which requires `cz_hash != 0` when `stage_zones` is empty, or a `+0.55 m` clear
/// raise) rejects them. Any female ped standing on the verified raised cage deck is a dancer;
/// every other venue keeps the generic classifier.
pub(crate) fn is_swap_stage_dancer(
    venue: &ClubVenue,
    pos: Vec3,
    cz_hash: u32,
    club_floor_z: f32,
    anchors: &[Vec3],
) -> bool {
    if venue.id == "delights_cabaret"
        && near_club_stage_dance(pos, &DELIGHTS_CAGE_STAGE_SPEC)
        && (-0.15..=0.35).contains(&(pos.z - DELIGHTS_CAGE_STAGE_POS.z))
    {
        return true;
    }
    classify_stage_dancers(venue, &[(pos, cz_hash)], club_floor_z, anchors)
        .first()
        .copied()
        .unwrap_or(false)
}

/// Authoritative swap / duet target check for a live ped: the 7 captured stage slots are the
/// exact valid targets, so both the originally captured colleagues and their rotation-shift
/// replacements are recognized on the calibrated raised deck (including a low pole pose), while
/// ordinary patrons on the lower floor are excluded. Venues that were not part of the capture
/// fall back to the generic classifier.
pub(crate) fn is_swap_stage_dancer_ped(
    venue: &ClubVenue,
    ped: usize,
    pos: Vec3,
    cz_hash: u32,
    club_floor_z: f32,
    anchors: &[Vec3],
) -> bool {
    if captured_dancers::identify_live(venue.id, ped, pos).is_some() {
        return true;
    }
    if captured_dancers::for_venue(venue.id).count() > 0 {
        return false;
    }
    is_swap_stage_dancer(venue, pos, cz_hash, club_floor_z, anchors)
}

/// Resolves the exact surrounding lower-floor ped-center Z for a stage spot (`pole_pos` or stage
/// cluster) using `venue.stage_zones` first so stepped 1st-floor rooms (e.g. `3.38 m` East Main
/// Stage vs `3.56 m` West Stage at The Jack of Hearts) never use the wrong floor reference.
#[inline]
pub(crate) fn surrounding_floor_z_for_stage_spot(
    venue: &ClubVenue,
    spot: Vec3,
    fallback_club_floor_z: f32,
) -> f32 {
    venue
        .stage_zones
        .iter()
        .find(|z| z.contains_xy_padded(spot, 1.5))
        .map_or(fallback_club_floor_z, |z| z.surrounding_floor_ped_z)
}

/// Returns `true` when a watching male patron's ped-center `ped_z` is standing on the lower main
/// club floor (strictly OFF the active raised stage deck and not on the 2nd floor).
#[inline]
pub(crate) fn is_patron_on_lower_floor(
    ped_z: f32,
    active_stage_floor_z: f32,
    club_floor_z: f32,
) -> bool {
    let stage_ped_cutoff = if active_stage_floor_z.is_finite() && active_stage_floor_z > -100.0 {
        active_stage_floor_z + PED_STANDING_HALF_HEIGHT - 0.22
    } else {
        club_floor_z + 0.30
    };
    ped_z <= stage_ped_cutoff && (ped_z - club_floor_z).abs() <= 0.70
}

/// Builds a tight stage-only `CScenarioBlockingAreas` AABB from cleared stage dancer/pole spots
/// so ambient stage dancers stop respawning while main-floor male patrons (`z ≈ club_floor_z`)
/// remain strictly outside the blocking volume.
pub(crate) fn compute_stage_block_aabb(spots: &[Vec3], club_floor_z: f32) -> Option<(Vec3, Vec3)> {
    if spots.is_empty() {
        return None;
    }
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut min_z = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    let mut max_z = f32::MIN;
    for &p in spots {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        min_z = min_z.min(p.z);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
        max_z = max_z.max(p.z);
    }
    let lo_z = (min_z - 0.50).max(club_floor_z + 0.15);
    let hi_z = (max_z + 2.40).max(lo_z + 1.50);
    Some((
        Vec3::new(min_x - 2.40, min_y - 2.40, lo_z),
        Vec3::new(max_x + 2.40, max_y + 2.40, hi_z),
    ))
}

/// Returns `true` when `pt` is already covered by any active stage scenario-blocking AABB.
#[inline]
fn point_in_any_block_area(areas: &[(i32, Vec3, Vec3)], pt: Vec3) -> bool {
    areas.iter().any(|&(_, bmin, bmax)| {
        pt.x >= bmin.x
            && pt.x <= bmax.x
            && pt.y >= bmin.y
            && pt.y <= bmax.y
            && pt.z >= bmin.z
            && pt.z <= bmax.z
    })
}

/// Returns `true` when `surface_z` lies on the lower main club floor (strictly OFF the raised
/// stage deck, and not up on the 2nd-floor balcony/VIP rooms).
#[inline]
fn is_off_stage_floor_z(surface_z: f32, stage_floor_z: f32, main_floor_surface_z: f32) -> bool {
    let stage_drop_cutoff = (stage_floor_z - 0.22).min(main_floor_surface_z + 0.30);
    surface_z <= stage_drop_cutoff && (surface_z - main_floor_surface_z).abs() <= 0.45
}

/// Cleanly dismisses female stage strippers inside the active club (`StopCurrentPlayingSpeech` +
/// `SafeDestroyPed_Core`), records their unshifted stage spots (running average per pole), and
/// registers tight per-stage-cluster `CScenarioBlockingAreas` AABBs (up to 4) so main-stage
/// dancers never respawn mid-shift.
///
/// MUST ONLY be called from `pump_script_thread_locked` (`tid == 0` under `RVA_NATIVES_LOCK`) so
/// `SafeDestroyPed_Core` never races with the entity teardown queue, and deduplicates dismissed
/// entity handles for 20 s so `SafeDestroyPed_Core` is NEVER called twice on the same ped!
unsafe fn clear_stage_strippers_and_block_locked(
    st: &mut StripClubState,
    player: usize,
    ppos: Vec3,
    now: u64,
    initial_clock_in: bool,
) {
    let club_int = get_interior_at_coords(ppos);
    let Some(venue) = st.venue_idx.and_then(|i| CLUB_VENUES.get(i)) else {
        return;
    };
    if club_int == 0 {
        return;
    }
    st.last_stage_sweep_ms = now;
    st.dismissed_peds.retain(|&(_, until)| now < until);
    // Exact-catalog venues (Delights 4 / Jack of Hearts 3): delete whoever currently occupies one
    // of the 7 calibrated stage slots (including rotation-shift replacements) and block their exact
    // scenario respawn spots. Never clears ordinary club NPCs.
    if captured_dancers::for_venue(venue.id).count() > 0 {
        let mut found: Vec<(u8, usize, Vec3, u32, u32)> = Vec::new();
        for_each_live_ped(player, |ped, pos, _| {
            if let Some(d) = captured_dancers::identify_live(venue.id, ped, pos)
                && let Some(handle) = entity_handle(ped)
                && !st.dismissed_peds.iter().any(|&(h, _)| h == handle)
                && st.swapped_out_dancer.as_ref().is_none_or(|s| s.ped != ped)
            {
                let cz = ped_cz_staff_roster_hash_native(ped).unwrap_or(0);
                found.push((d.id, ped, pos, handle, cz));
            }
        });
        found.sort_by_key(|&(id, ..)| id);
        for (id, ped, pos, handle, cz_hash) in found {
            if cz_hash != 0 {
                clear_cz_group_alert_native(cz_hash);
            }
            st.dismissed_peds.push((handle, now.saturating_add(20_000)));
            let ok = dismiss_ambient_ped_native(ped);
            tracing::debug!(
                "intimacy[club]: cleared captured stage dancer #{id} ped={ped:#x} handle={handle:#x} pos=({:.2},{:.2},{:.2}) cz={cz_hash:#x} ok={ok}",
                pos.x,
                pos.y,
                pos.z
            );
        }
        // Register stable respawn blockers on the captured home clusters (max 4).
        for (bmin, bmax) in captured_dancers::respawn_block_boxes(venue.id, st.club_floor_z) {
            if st.scenario_block_areas.len() >= 4
                || st
                    .scenario_block_areas
                    .iter()
                    .any(|&(_, lo, hi)| lo == bmin && hi == bmax)
            {
                continue;
            }
            let handle = add_scenario_blocking_area_native(bmin, bmax);
            if handle >= 0 {
                st.scenario_block_areas.push((handle, bmin, bmax));
                tracing::info!(
                    "intimacy[club]: registered captured-dancer respawn blocker handle={handle} min=({:.2},{:.2},{:.2}) max=({:.2},{:.2},{:.2})",
                    bmin.x,
                    bmin.y,
                    bmin.z,
                    bmax.x,
                    bmax.y,
                    bmax.z
                );
            }
        }
        return;
    }
    let companion = crate::interaction::companion::active_companion_ped().unwrap_or(0);
    // Learn the stage from verified poles / previously confirmed dancer spots before
    // collecting candidates: anchors also let a separately-streamed stage MLO contribute
    // dancers without relaxing the elevation / cluster evidence.
    let mut anchors = CAPTURED_STAGE_POLES
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    anchors.extend_from_slice(venue.stage_poles);
    let mut candidates: Vec<(usize, Vec3, u32, f32)> = Vec::new();
    let mut reject_dist = 0usize;
    let mut reject_interior = 0usize;
    let mut foreign_interior = 0usize;
    for_each_live_ped(player, |ped, pos, _| {
        if ped == st.client_ped
            || ped == companion
            || is_ped_dead_or_dying(ped)
            || ped_current_vehicle(ped).is_some()
            || is_lucia_ped(ped)
            || is_ped_male_human(ped)
            || entity_handle(ped).is_some_and(|h| st.dismissed_peds.iter().any(|&(p, _)| p == h))
            || st.swapped_out_dancer.as_ref().is_some_and(|d| d.ped == ped)
        {
            return;
        }
        let dist = pos.dist_2d(ppos);
        // 44 m covers the full interior from the front door (-698, 1194) to the far main stage (-676, 1222).
        if dist > 44.0 {
            reject_dist += 1;
            return;
        }
        let cz_hash = ped_cz_staff_roster_hash_native(ped).unwrap_or(0);
        let ped_int = get_interior_at_coords(pos);
        if ped_int != club_int {
            // Some venues stream their raised stage as a separate interior proxy. Accept
            // those peds only with hard evidence (staff roster identity or a confirmed
            // stage anchor nearby) so street / neighbouring-interior NPCs stay untouched.
            let strong = cz_hash != 0 || anchors.iter().any(|a| a.dist_2d(pos) < 1.25);
            if ped_int == 0 || dist > 30.0 || !strong {
                reject_interior += 1;
                return;
            }
            foreign_interior += 1;
        }
        candidates.push((ped, pos, cz_hash, dist));
    });
    let spots: Vec<(Vec3, u32)> = candidates.iter().map(|&(_, p, cz, _)| (p, cz)).collect();
    let flags = classify_stage_dancers(venue, &spots, st.club_floor_z, &anchors);
    let mut targets: Vec<(usize, Vec3, u32, f32)> = candidates
        .into_iter()
        .zip(flags)
        .filter(|(_, hit)| *hit)
        .map(|(c, _)| c)
        .collect();
    // Sort closest first and cap dismissals to at most 8 stage dancers per sweep so we can never
    // accidentally mass-clear normal club NPCs.
    targets.sort_by(|a, b| a.3.total_cmp(&b.3));
    targets.truncate(8);
    let elevated = spots
        .iter()
        .filter(|(p, _)| (0.32..=STAGE_DANCER_MAX_DZ).contains(&(p.z - st.club_floor_z)))
        .count();
    tracing::debug!(
        "intimacy[club]: stage sweep '{}' floor_z={:.2} anchors={} indoor_female={} elevated={} targets={} foreign_interior={} rejected(dist={}, interior={})",
        venue.name,
        st.club_floor_z,
        anchors.len(),
        spots.len(),
        elevated,
        targets.len(),
        foreign_interior,
        reject_dist,
        reject_interior
    );

    let mut unblocked_spots: Vec<Vec3> = Vec::new();
    if !targets.is_empty() {
        let mut poles_guard = CAPTURED_STAGE_POLES.lock().ok();
        for &(ped, pos, cz_hash, _) in &targets {
            if let Some(ref mut poles) = poles_guard {
                let near_verified = venue.stage_poles.iter().any(|p| p.dist_2d(pos) < 1.25);
                if !near_verified {
                    if let Some(existing) = poles.iter_mut().find(|p| p.dist_2d(pos) < 1.25) {
                        *existing = Vec3::new(
                            0.5 * (existing.x + pos.x),
                            0.5 * (existing.y + pos.y),
                            0.5 * (existing.z + pos.z),
                        );
                    } else if poles.len() < 12 {
                        poles.push(pos);
                    }
                }
            }
            if !point_in_any_block_area(&st.scenario_block_areas, pos) {
                unblocked_spots.push(pos);
            }
            if cz_hash != 0 {
                clear_cz_group_alert_native(cz_hash);
            }
            // Record dedup cooldown BEFORE calling SafeDestroyPed_Core so the same entity handle
            // can never be passed to SafeDestroyPed_Core twice while awaiting queue drain.
            let handle = entity_handle(ped).unwrap_or(0);
            st.dismissed_peds.push((handle, now.saturating_add(20_000)));
            let ok = dismiss_ambient_ped_native(ped);
            tracing::debug!(
                "intimacy[club]: cleared stage stripper ped={ped:#x} pos=({:.2},{:.2},{:.2}) dz={:+.2} cz={cz_hash:#x} ok={ok}",
                pos.x,
                pos.y,
                pos.z,
                pos.z - st.club_floor_z
            );
        }
    } else if initial_clock_in {
        let mut seen_f = 0usize;
        for_each_live_ped(player, |ped, pos, _| {
            if seen_f >= 16
                || is_ped_dead_or_dying(ped)
                || ped_current_vehicle(ped).is_some()
                || is_lucia_ped(ped)
                || is_ped_male_human(ped)
                || pos.dist_2d(ppos) > 44.0
                || get_interior_at_coords(pos) != club_int
            {
                return;
            }
            seen_f += 1;
            let cz = ped_cz_staff_roster_hash_native(ped).unwrap_or(0);
            tracing::info!(
                "intimacy[club]: diag female in club ped={ped:#x} pos=({:.2},{:.2},{:.2}) dz={:+.2} dist={:.1}m cz={cz:#x}",
                pos.x,
                pos.y,
                pos.z,
                pos.z - st.club_floor_z,
                pos.dist_2d(ppos)
            );
        });
        tracing::info!(
            "intimacy[club]: clock-in stage sweep found 0 elevated female stage dancers near floor_z={:.2} (logged {seen_f} indoor female peds; will re-sweep periodically)",
            st.club_floor_z
        );
    }

    // Register a tight stage-only scenario blocking AABB for each uncovered stage cluster (cap 4)
    // so main-stage dancers that stream in after clock-in stop respawning immediately while leaving
    // the lower patron floor between stages 100% open.
    while !unblocked_spots.is_empty() && st.scenario_block_areas.len() < 4 {
        let seed = unblocked_spots.remove(0);
        let mut cluster = vec![seed];
        let mut i = 0;
        while i < unblocked_spots.len() {
            if unblocked_spots[i].dist_2d(seed) <= 7.5 {
                cluster.push(unblocked_spots.remove(i));
            } else {
                i += 1;
            }
        }
        let local_floor_z = surrounding_floor_z_for_stage_spot(venue, seed, st.club_floor_z);
        if let Some((bmin, bmax)) = compute_stage_block_aabb(&cluster, local_floor_z) {
            let handle = add_scenario_blocking_area_native(bmin, bmax);
            if handle >= 0 {
                st.scenario_block_areas.push((handle, bmin, bmax));
                tracing::info!(
                    "intimacy[club]: registered stage-only scenario blocking AABB #{} handle={handle} min=({:.2},{:.2},{:.2}) max=({:.2},{:.2},{:.2}) ({} dancers)",
                    st.scenario_block_areas.len(),
                    bmin.x,
                    bmin.y,
                    bmin.z,
                    bmax.x,
                    bmax.y,
                    bmax.z,
                    cluster.len()
                );
            }
        }
    }
}

// ============================================================================
// Public Controls & Queries
// ============================================================================

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("switch off");
    }
}

pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

/// True when `strip_club` currently owns native `CUiPrompt` slots `[6..9]` (inside a supported
/// club while `escort.rs` is not running a pole dance, street twerk, or street escort).
pub fn owns_escort_prompts() -> bool {
    OWNS_PROMPTS.load(Ordering::Acquire) || crate::ambient::npc::lucia_stage::owns_prompts()
}

/// True while Lucia is clocked in for an active strip club shift.
pub fn is_on_shift() -> bool {
    ON_SHIFT_FLAG.load(Ordering::Acquire)
}

/// The supported club venue occupied by both protagonists, or `None` when they are not
/// together inside one of the three clubs. While this holds, the pair's generic
/// "Spend Time With ..." prompt stands down so the club's clock-in / stage-show prompts
/// own the context key with no conflict.
pub(crate) fn shared_club_venue(player_pos: Vec3, partner_pos: Vec3) -> Option<usize> {
    let player_venue = detect_current_club_venue(player_pos)?;
    let partner_venue = detect_current_club_venue(partner_pos)?;
    (player_venue == partner_venue).then_some(player_venue)
}

/// True when Lucia is working in a club — either through her own shift (`strip_club`) or
/// through Jason's stage-show flow (`lucia_stage`).
pub(crate) fn is_lucia_working() -> bool {
    ON_SHIFT_FLAG.load(Ordering::Acquire) || crate::ambient::npc::lucia_stage::is_show_active()
}

/// True while the local player is Lucia inside NINE1NINE (919).
/// Lucia clocks in at the entrance and then walks through the VIP / dance-floor corridor where
/// the vanilla club charges a $25 (sometimes $50) cover fee. Gating the waiver on
/// `ON_SHIFT_FLAG` was unreliable around that transition, so any local-player Lucia inside 919
/// is covered; Jason's patron visits (local player != Lucia) stay charged.
pub(crate) fn is_lucia_working_nine1nine() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_lucia_ped(player) || is_ped_dead_or_dying(player) {
        return false;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    detect_current_club_venue(ppos)
        .and_then(|idx| CLUB_VENUES.get(idx))
        .is_some_and(|venue| venue.id == "nine1nine")
}

fn should_preserve_scene_stop_outfit_baseline(
    phase: ClubPhase,
    apt_lap_mode: bool,
    private_snapshot_len: usize,
) -> bool {
    phase == ClubPhase::InVisfVipScene && !apt_lap_mode && private_snapshot_len != 0
}

/// The club's VIP VISF handoff restores the captured stage outfit after the generic scene restore.
/// Preserve the pre-shift baseline until the later real club clock-out.
pub(crate) fn scene_stop_preserve_player_outfit() -> Option<usize> {
    let Ok(st) = STATE.lock() else {
        return None;
    };
    if !should_preserve_scene_stop_outfit_baseline(
        st.phase,
        st.apt_lap_mode,
        st.private_dance_outfit.len(),
    ) {
        return None;
    }
    local_player_ped()
}

pub fn owns_targeted_private_dance_prompt() -> bool {
    TARGETED_INVITE_OWNED.load(Ordering::Acquire)
        && crate::interaction::target::is_owned_by(
            crate::interaction::target::TargetedOwner::ClubPrivateDance,
        )
}

pub fn request_leave_nine1nine_stage() {
    if NINE1NINE_STAGE_ACTIVE.load(Ordering::Acquire) {
        NINE1NINE_STAGE_EXIT_PENDING.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

/// Re-applies Lucia's chosen shift outfit (used when returning from Full Nude on a club pole
/// or mid-dance tease): restores stripped underwear/heels first, then re-strips outerwear cleanly.
pub fn reapply_shift_outfit(player: usize) {
    let Ok(mut st) = STATE.lock() else { return };
    if !phase_allows_shift_reapply(st.phase) {
        st.pending_reapply_shift_outfit_at_ms = 0;
        return;
    }
    match st.shift_outfit {
        ShiftOutfit::StageLingerie => {
            crate::people::outfit_scope::enter(
                player,
                crate::people::outfit_scope::OutfitScopeKind::ClubShift,
            );
            undress::request_strip(player, StripLevel::StageLingerie, true);
            st.pending_reapply_shift_outfit_at_ms = 0;
        }
        ShiftOutfit::KeepCurrent => {
            undress::request_restore_ped(player);
        }
    }
}

fn phase_allows_shift_reapply(phase: ClubPhase) -> bool {
    !matches!(phase, ClubPhase::OffShift | ClubPhase::ClockInModal)
}

// ============================================================================
// Pure Geometry, Venue, PTFX Aim & Economy Helpers (Unit-Tested)
// ============================================================================

/// Resolves which supported strip club `ppos` is currently inside using live `CInteriorProxy`
/// `arch_key` strictly (no 48m coordinate fallback that can bleed into nearby interiors).
pub(crate) fn match_venue_by_arch_or_pos(
    interior_handle: i32,
    arch_key: Option<u64>,
    _ppos: Vec3,
) -> Option<usize> {
    if interior_handle == 0 {
        return None;
    }
    let ak = arch_key?;
    CLUB_VENUES
        .iter()
        .position(|v| v.arch_key == ak || v.arch_key_aliases.contains(&ak))
}

pub(crate) fn detect_current_club_venue(ppos: Vec3) -> Option<usize> {
    let handle = get_interior_at_coords(ppos);
    if handle == 0 {
        return None;
    }
    let arch_key = interior_proxy_info(handle).map(|(k, _, _)| k);
    match_venue_by_arch_or_pos(handle, arch_key, ppos)
}

/// Computes stage tip amount (`$15..$75`) from current hype (`0..100`), live watching crowd count
/// (`1..4`), and Lucia's strip stage (`0` = shift/clothed, `1` = topless, `2` = full nude).
pub(crate) fn compute_stage_tip_usd(hype: u32, crowd_watching: usize, strip_stage: u8) -> u32 {
    let crowd = (crowd_watching as u32).clamp(1, MAX_STAGE_CROWD as u32);
    let base = 15 + (hype.min(100) * 35) / 100;
    let crowd_bonus = crowd.saturating_sub(1) * 6;
    let strip_bonus = match strip_stage {
        0 => 0,
        1 => 10,
        _ => 18,
    };
    (base + crowd_bonus + strip_bonus).clamp(15, 75)
}

/// Computes Euler rotation in degrees `(pitch_deg, 0.0, yaw_deg)` aiming a non-looped PTFX cash
/// throw from `from_pos` (patron's right hand) toward `to_pos` (Lucia on the stage pole).
pub(crate) fn compute_cash_throw_rot_deg(from_pos: Vec3, to_pos: Vec3) -> Vec3 {
    let dx = to_pos.x - from_pos.x;
    let dy = to_pos.y - from_pos.y;
    let yaw_deg = (-dx).atan2(dy).to_degrees();
    Vec3::new(12.0, 0.0, yaw_deg)
}

#[inline]
fn wrap_pi(mut a: f32) -> f32 {
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    a
}

/// Computes the shared world `(anchor_pos, lap_yaw)` for native `1m_1f` paired lap-dance clips
/// (`dancer_private_dance` & `vip@hangout@handsy`) on a real `FurnitureTarget` chair/sofa.
///
/// `furniture.rs` orients `Chair`/`Couch` `anchor_yaw` with `local -Y = outward` (for VISF `.panim`),
/// while native `dancer_private_dance` sits `ped_01` at `root.y = -0.157` facing `+Y` with `ped_00`
/// dancing in front of his knees (`+Y`). Adding `PI` flips `local +Y = outward` so the customer sits
/// cleanly against the backrest facing out into the VIP booth.
pub(crate) fn compute_native_lap_dance_anchor(seat: &FurnitureTarget) -> (Vec3, f32) {
    let lap_yaw = wrap_pi(seat.anchor_yaw + PI);
    let anchor = Vec3::new(
        seat.anchor_pos.x,
        seat.anchor_pos.y,
        seat.floor_z + PED_STANDING_HALF_HEIGHT,
    );
    (anchor, lap_yaw)
}

/// Computes Lucia's (`ped_00`) exact world `(pos, yaw)` relative to the seated male customer
/// (`ped_01`) at `(male_pos, male_yaw)` for `mv` using the verified `anim.rpf` synchronized-scene
/// mover transform (`fwd = (-sin(yaw), cos(yaw))`, `right = (cos(yaw), sin(yaw))`).
pub(crate) fn compute_lap_female_transform(
    male_pos: Vec3,
    male_yaw: f32,
    mv: &PairedLapMove,
) -> (Vec3, f32) {
    let (sy, cy) = male_yaw.sin_cos();
    let right = Vec3::new(cy, sy, 0.0);
    let fwd = Vec3::new(-sy, cy, 0.0);
    let pos = Vec3::new(
        male_pos.x + right.x * mv.female_right + fwd.x * mv.female_fwd,
        male_pos.y + right.y * mv.female_right + fwd.y * mv.female_fwd,
        male_pos.z + mv.female_dz,
    );
    let yaw = wrap_pi(male_yaw + mv.female_dyaw_deg.to_radians());
    (pos, yaw)
}

/// Computes `((male_pos, male_yaw), (female_pos, female_yaw))` for the active VIP booth seat,
/// move index, and any live user position/rotation nudge offset.
fn compute_lap_pair_transforms(
    seat: &FurnitureTarget,
    move_idx: usize,
    nudge_pos: Vec3,
    nudge_yaw: f32,
) -> ((Vec3, f32), (Vec3, f32)) {
    let (base_anchor, base_yaw) = compute_native_lap_dance_anchor(seat);
    let male_pos = base_anchor.add(nudge_pos);
    let male_yaw = wrap_pi(base_yaw + nudge_yaw);
    let mv = &LAP_DANCE_MOVES[move_idx % LAP_DANCE_MOVES.len()];
    let (female_pos, female_yaw) = compute_lap_female_transform(male_pos, male_yaw, mv);
    ((male_pos, male_yaw), (female_pos, female_yaw))
}

/// Live gamepad/KB positioning nudge for an active Private VIP Lap Dance (`RB + Sticks/D-Pad`,
/// `RB + L3` to reset). Returns `true` while a lap dance is active and accepted the nudge.
pub fn nudge_active_lap_dance(dxyz_world: Vec3, dyaw: f32, reset: bool) -> bool {
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.phase != ClubPhase::LapDancing {
        return false;
    }
    let Some(seat) = st.active_vip_seat else {
        return false;
    };
    let Some(player) = local_player_ped() else {
        return false;
    };
    let cped = st.client_ped;
    if cped == 0 || !is_ped_live(cped) {
        return false;
    }
    if reset {
        st.lap_nudge_pos = Vec3::ZERO;
        st.lap_nudge_yaw = 0.0;
    } else {
        st.lap_nudge_pos = Vec3::new(
            (st.lap_nudge_pos.x + dxyz_world.x).clamp(-1.5, 1.5),
            (st.lap_nudge_pos.y + dxyz_world.y).clamp(-1.5, 1.5),
            (st.lap_nudge_pos.z + dxyz_world.z).clamp(-0.85, 0.85),
        );
        st.lap_nudge_yaw = wrap_pi(st.lap_nudge_yaw + dyaw);
    }
    let ((m_pos, m_yaw), (f_pos, f_yaw)) =
        compute_lap_pair_transforms(&seat, st.lap_move_idx, st.lap_nudge_pos, st.lap_nudge_yaw);
    undress::request_pole_move(cped, m_pos, m_yaw);
    undress::request_pole_move(player, f_pos, f_yaw);
    true
}

/// True while Lucia is actively performing a native Private VIP Lap Dance (used for gamepad move).
pub fn is_lap_dancing() -> bool {
    STATE
        .lock()
        .is_ok_and(|st| st.phase == ClubPhase::LapDancing)
}

/// Lock-free check for whether a native Private Lap Dance (club booth OR apartment couch) is active.
#[inline]
pub fn is_lap_dancing_fast() -> bool {
    LAP_DANCING_FAST.load(Ordering::Acquire)
}

/// True while an incall paying client was intentionally detached from `CPedGroup` so his
/// apartment pole/floor-show `makeitrain` audience clip is not interrupted by follower AI.
/// `bootycall`'s `rejoin_follow` self-heal must defer for this ped until the show ends.
pub fn is_apt_pole_audience_detached(ped: usize) -> bool {
    if ped == 0 {
        return false;
    }
    STATE.lock().is_ok_and(|st| {
        st.apt_pole.active && st.apt_pole.detached_from_group && st.apt_pole.client_ped == ped
    })
}

/// Starts a native paired `1m_1f` Private Lap Dance directly on an apartment Couch/Chair for an
/// active paying incall client (no Jack of Hearts shift or fade-to-black required).
pub fn start_apartment_lap_dance(
    client_ped: usize,
    client_name: &'static str,
    rate_usd: u32,
    already_paid_base: bool,
    seat: FurnitureTarget,
) -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_lucia_ped(player)
        || is_ped_dead_or_dying(player)
        || ped_current_vehicle(player).is_some()
        || client_ped == 0
        || !is_ped_live(client_ped)
        || is_ped_dead_or_dying(client_ped)
    {
        return false;
    }
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.phase != ClubPhase::OffShift {
        return false;
    }
    st.apt_lap_mode = true;
    st.apt_lap_client_name = client_name;
    st.apt_lap_rate_usd = rate_usd;
    st.apt_lap_already_paid_base = already_paid_base;
    st.client_ped = client_ped;
    st.client_configured = true;
    st.client_agreed_vip_upfront = false;
    st.active_vip_seat = Some(seat);
    st.active_vip_booth_label = "Apartment Couch";
    st.pre_booth_return = None;
    st.booth_return_backup = None;
    st.booth_fade_stage = BoothFadeStage::Done;
    st.lap_move_idx = 0;
    st.lap_last_confirmed_idx = None;
    st.lap_fallback_tries = 0;
    st.lap_strip = LapStripStage::ShiftOutfit;
    st.lap_started_ms = now;
    st.lap_nudge_pos = Vec3::ZERO;
    st.lap_nudge_yaw = 0.0;
    st.private_dance_outfit = undress::worn_pieces(player);
    st.shift_outfit = ShiftOutfit::KeepCurrent;
    st.phase = ClubPhase::LapDancing;
    LAP_DANCING_FAST.store(true, Ordering::Release);

    let ((m_pos, m_yaw), (f_pos, f_yaw)) = compute_lap_pair_transforms(&seat, 0, Vec3::ZERO, 0.0);
    undress::clear_all_locked_pos_peds();
    undress::request_pole_lock(player, f_pos, f_yaw);
    undress::request_lap_customer_lock(client_ped, m_pos, m_yaw);
    queue_lap_move_anim(&mut st, now);
    set_owns_prompts(true);
    set_desired_prompts(
        &mut st,
        Some("Next Lap Move"),
        Some("VIP Happy Ending / Strip"),
        Some(if already_paid_base {
            "Finish Dance"
        } else {
            "Finish Dance (Collect Cash)"
        }),
    );
    set_desired_objective(
        &mut st,
        Some(
            "Give your ~COLOR_MISSION_SIDE~client~s~ a private lap dance — or upsell a ~COLOR_MONEY~VIP Happy Ending~s~.",
        ),
    );
    undress::request_toast(
        "PRIVATE LAP DANCE",
        &format!("Dancing for {client_name}!"),
        4.5,
    );
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[incall-lap]: started apartment paired 1m_1f lap dance for '{client_name}' (ped={client_ped:#x}, rate=${rate_usd}, paid_base={already_paid_base}) on {:?} anchor=({:.2},{:.2},{:.2}) floor_z={:.2}",
        seat.kind,
        seat.anchor_pos.x,
        seat.anchor_pos.y,
        seat.anchor_pos.z,
        seat.floor_z
    );
    true
}

/// Computes a `WorldProbe`-validated open viewing spot inside the same apartment interior (`1.45..2.35m`
/// from `pole_pos`, clear line of sight to the pole, preferring the direction closest to `client_pos`).
fn compute_apt_pole_watch_spot(pole_pos: Vec3, floor_z: f32, client_pos: Vec3) -> Vec3 {
    let pole_int = get_interior_at_coords(pole_pos);
    let pole_chest = Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.15);
    let pref_ang = (client_pos.y - pole_pos.y).atan2(client_pos.x - pole_pos.x);
    let mut best: Option<(f32, Vec3)> = None;
    for &r in &[1.75f32, 2.05, 1.45, 2.35] {
        for k in 0..16 {
            let ang = pref_ang + (k as f32) * (std::f32::consts::TAU / 16.0);
            let cx = pole_pos.x + ang.cos() * r;
            let cy = pole_pos.y + ang.sin() * r;
            let probe_in = Vec3::new(cx, cy, floor_z + 0.95);
            if pole_int != 0 && get_interior_at_coords(probe_in) != pole_int {
                continue;
            }
            let Some(stand) = crate::runtime::rva::probe_floor_stand_pos(cx, cy, floor_z + 0.95)
            else {
                continue;
            };
            if (stand.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() > 0.55 {
                continue;
            }
            if pole_int != 0 && get_interior_at_coords(stand) != pole_int {
                continue;
            }
            // Reject candidates blocked by walls/columns between client and pole.
            let eye = Vec3::new(stand.x, stand.y, floor_z + 1.15);
            if probe_world_ray(eye, pole_chest, WORLD_PROBE_FLAGS_MAP).is_some() {
                continue;
            }
            let score = stand.dist_2d(client_pos) + (r - 1.80).abs() * 0.6;
            if best.map_or(true, |(b_sc, _)| score < b_sc) {
                best = Some((score, stand));
            }
        }
        if best.is_some() {
            break;
        }
    }
    if let Some((_, stand)) = best {
        return stand;
    }
    if (client_pos.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() <= 0.75
        && (1.1..=3.2).contains(&client_pos.dist_2d(pole_pos))
    {
        return client_pos;
    }
    Vec3::new(
        pole_pos.x + pref_ang.cos() * 1.75,
        pole_pos.y + pref_ang.sin() * 1.75,
        floor_z + PED_STANDING_HALF_HEIGHT,
    )
}

/// Picks the best secluded private VIP booth seat from `seats` using:
/// 1. `furniture::vip_seat_priority_tier` (2nd-floor VIP booth plush chairs first),
/// 2. Fewest nearby ambient NPCs (`nearby_ped_counts[i]`), preferring an empty private booth,
/// 3. Preference for `prop_am_chair_club_01a` (Jack of Hearts private VIP booth chairs in Rooms 20/09),
/// 4. Shorter horizontal distance as a deterministic tie-breaker.
pub(crate) fn pick_best_private_vip_booth_seat(
    seats: &[FurnitureTarget],
    club_floor_z: f32,
    nearby_ped_counts: &[usize],
) -> Option<FurnitureTarget> {
    seats
        .iter()
        .enumerate()
        .min_by(|&(ia, a), &(ib, b)| {
            let ta = furniture::vip_seat_priority_tier(a.key64, a.kind, a.floor_z, club_floor_z);
            let tb = furniture::vip_seat_priority_tier(b.key64, b.kind, b.floor_z, club_floor_z);
            let ca = nearby_ped_counts.get(ia).copied().unwrap_or(0);
            let cb = nearby_ped_counts.get(ib).copied().unwrap_or(0);
            let ka = u8::from(a.key64 != furniture::KEY_CLUB_CHAIR_01A);
            let kb = u8::from(b.key64 != furniture::KEY_CLUB_CHAIR_01A);
            ta.cmp(&tb)
                .then_with(|| ca.cmp(&cb))
                .then_with(|| ka.cmp(&kb))
                .then_with(|| a.dist_to_player.total_cmp(&b.dist_to_player))
        })
        .map(|(_, &s)| s)
}

/// Returns `true` when the screen has faded to black long enough to safely teleport behind the curtain.
pub(crate) fn should_complete_fade_out_wait(is_faded_out: bool, elapsed_ms: u64) -> bool {
    (is_faded_out && elapsed_ms >= BOOTH_FADE_MIN_WAIT_MS)
        || elapsed_ms >= BOOTH_FADE_OUT_TIMEOUT_MS
}

/// Returns `true` when the post-teleport black hold is ready to fade back in cleanly.
pub(crate) fn should_begin_fade_in(
    ready_signal: bool,
    elapsed_ms: u64,
    min_ms: u64,
    max_ms: u64,
) -> bool {
    (ready_signal && elapsed_ms >= min_ms) || elapsed_ms >= max_ms
}

/// Returns the horizontal center of the U-shaped VIP booth (`1.40 m` outward in front of the
/// banquette seat, along `FurnitureKind::Couch` outward direction `(sin(yaw), -cos(yaw))`) for
/// ambient NPC counting and booth privacy clearing.
pub(crate) fn booth_clear_center_from_seat(seat: &FurnitureTarget) -> Vec3 {
    let outward = Vec3::new(seat.anchor_yaw.sin(), -seat.anchor_yaw.cos(), 0.0);
    Vec3::new(
        seat.anchor_pos.x + outward.x * 1.40,
        seat.anchor_pos.y + outward.y * 1.40,
        seat.floor_z + PED_STANDING_HALF_HEIGHT,
    )
}

/// Picks the quietest verified venue VIP booth from `candidates` (fewest ambient NPCs inside the
/// booth, deterministic shorter-distance tie-breaker).
pub(crate) fn pick_best_venue_vip_booth(
    candidates: &[(&'static str, FurnitureTarget)],
    nearby_ped_counts: &[usize],
) -> Option<(&'static str, FurnitureTarget)> {
    candidates
        .iter()
        .enumerate()
        .min_by(|&(ia, (_, a)), &(ib, (_, b))| {
            let ca = nearby_ped_counts.get(ia).copied().unwrap_or(0);
            let cb = nearby_ped_counts.get(ib).copied().unwrap_or(0);
            ca.cmp(&cb)
                .then_with(|| a.dist_to_player.total_cmp(&b.dist_to_player))
        })
        .map(|(_, &pair)| pair)
}

/// Radius around `booth_clear_center_from_seat` covering all three sides of a U-shaped 2nd-floor
/// VIP booth (`~6.5 m` center-to-center between Booth #1 and Booth #2, so `3.50 m` clears the
/// entire chosen booth without touching the adjacent booth).
const VIP_BOOTH_PRIVACY_RADIUS_M: f32 = 3.50;

/// Counts live ambient peds inside a candidate VIP booth (excluding Lucia and her customer).
fn count_ambient_peds_near_seat(player: usize, client: usize, seat: &FurnitureTarget) -> usize {
    let center = booth_clear_center_from_seat(seat);
    let mut count = 0usize;
    for_each_live_ped(player, |ped, pos, _| {
        if ped == client || is_ped_dead_or_dying(ped) {
            return;
        }
        if (pos.z - center.z).abs() <= 1.40 && pos.dist_2d(center) <= VIP_BOOTH_PRIVACY_RADIUS_M {
            count += 1;
        }
    });
    count
}

/// Clears any ambient NPCs sitting or standing inside the selected 2nd-floor private VIP booth
/// while the screen is black (`RVA_NATIVES_LOCK` script thread only, capped & deduped).
unsafe fn clear_booth_seat_ambient_peds_locked(
    st: &mut StripClubState,
    player: usize,
    client: usize,
    seat: &FurnitureTarget,
    now_ms: u64,
) {
    let center = booth_clear_center_from_seat(seat);
    st.dismissed_peds
        .retain(|&(_, ts)| now_ms.saturating_sub(ts) < 20_000);
    let mut to_clear: Vec<usize> = Vec::new();
    for_each_live_ped(player, |ped, pos, _| {
        if ped == client || is_ped_dead_or_dying(ped) || ped_current_vehicle(ped).is_some() {
            return;
        }
        if entity_handle(ped).is_some_and(|h| st.dismissed_peds.iter().any(|&(p, _)| p == h)) {
            return;
        }
        if (pos.z - center.z).abs() <= 1.40 && pos.dist_2d(center) <= VIP_BOOTH_PRIVACY_RADIUS_M {
            to_clear.push(ped);
        }
    });
    let booth_label = if st.active_vip_booth_label.is_empty() {
        "VIP Booth"
    } else {
        st.active_vip_booth_label
    };
    for ped in to_clear.into_iter().take(8) {
        if is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
            let handle = entity_handle(ped).unwrap_or(0);
            st.dismissed_peds.push((handle, now_ms));
            let _ = dismiss_ambient_ped_native(ped);
            tracing::info!(
                "intimacy[club]: cleared ambient ped={ped:#x} occupying selected {booth_label} (floor_z={:.2})",
                seat.floor_z
            );
        }
    }
}

/// Probes outward from `pole_pos` across 16 radial directions via `WorldProbe` to find the real
/// stage drop-off edge onto the lower main club floor (`main_floor_surface_z`), placing all crowd
/// watch slots STRICTLY OFF THE STAGE so male patrons stand around the stage edge and throw cash
/// up onto the stage instead of climbing onto it.
pub(crate) fn compute_crowd_watch_slots(
    pole_pos: Vec3,
    stage_floor_z: f32,
    club_floor_z: f32,
) -> [Vec3; MAX_STAGE_CROWD] {
    let main_surface_z =
        if club_floor_z.is_finite() && club_floor_z > -100.0 && club_floor_z < stage_floor_z + 0.80
        {
            club_floor_z - PED_STANDING_HALF_HEIGHT
        } else {
            stage_floor_z - 0.45
        };
    const RADII: &[f32] = &[1.6, 2.1, 2.6, 3.1, 3.6, 4.1, 4.6, 5.2, 5.8];
    let mut candidates: Vec<(f32, Vec3)> = Vec::new();

    for i in 0..16usize {
        let ang = (i as f32) * (std::f32::consts::TAU / 16.0);
        let dx = ang.cos();
        let dy = ang.sin();
        for &r in RADII {
            let ex = pole_pos.x + dx * r;
            let ey = pole_pos.y + dy * r;
            let Some(edge_hit) = probe_world_ray(
                Vec3::new(ex, ey, stage_floor_z + 0.80),
                Vec3::new(ex, ey, main_surface_z - 0.85),
                WORLD_PROBE_FLAGS_MAP,
            ) else {
                continue;
            };
            if !is_off_stage_floor_z(edge_hit.z, stage_floor_z, main_surface_z) {
                continue;
            }
            // Step 0.55m further off the stage lip so the patron stands cleanly beside the stage
            // edge on the lower floor without clipping the stage or climbing up onto it.
            let r_stand = r + 0.55;
            let sx = pole_pos.x + dx * r_stand;
            let sy = pole_pos.y + dy * r_stand;
            let Some(stand_hit) = probe_world_ray(
                Vec3::new(sx, sy, stage_floor_z + 0.60),
                Vec3::new(sx, sy, main_surface_z - 0.85),
                WORLD_PROBE_FLAGS_MAP,
            ) else {
                break;
            };
            if !is_off_stage_floor_z(stand_hit.z, stage_floor_z, main_surface_z) {
                break;
            }
            // Reject spots blocked by a wall or solid column between the stage lip and stand spot.
            let clear = probe_world_ray(
                Vec3::new(ex, ey, stand_hit.z + 1.05),
                Vec3::new(sx, sy, stand_hit.z + 1.05),
                WORLD_PROBE_FLAGS_MAP_AND_PROPS,
            )
            .is_none();
            if clear {
                candidates.push((
                    r_stand,
                    Vec3::new(sx, sy, stand_hit.z + PED_STANDING_HALF_HEIGHT),
                ));
            }
            break;
        }
    }

    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut chosen: Vec<Vec3> = Vec::with_capacity(MAX_STAGE_CROWD);
    for &(_, pt) in &candidates {
        if chosen.len() >= MAX_STAGE_CROWD {
            break;
        }
        if chosen.iter().all(|c| c.dist_2d(pt) >= 1.10) {
            chosen.push(pt);
        }
    }
    if chosen.len() < MAX_STAGE_CROWD {
        // Fill remaining slots with lower-floor fallback ring outside typical stage radius (4.2m).
        const FALLBACK_ANGLES: [f32; MAX_STAGE_CROWD] = [0.25, 1.35, -0.85, 2.45];
        for &ang in &FALLBACK_ANGLES {
            if chosen.len() >= MAX_STAGE_CROWD {
                break;
            }
            let cx = pole_pos.x + ang.cos() * 4.20;
            let cy = pole_pos.y + ang.sin() * 4.20;
            let pt = probe_floor_stand_pos(cx, cy, main_surface_z + 0.45)
                .filter(|p| p.z <= stage_floor_z + PED_STANDING_HALF_HEIGHT - 0.15)
                .unwrap_or(Vec3::new(cx, cy, main_surface_z + PED_STANDING_HALF_HEIGHT));
            if chosen.iter().all(|c| c.dist_2d(pt) >= 0.85) {
                chosen.push(pt);
            }
        }
    }
    let mut out = [Vec3::new(
        pole_pos.x,
        pole_pos.y,
        main_surface_z + PED_STANDING_HALF_HEIGHT,
    ); MAX_STAGE_CROWD];
    for (i, pt) in chosen.into_iter().take(MAX_STAGE_CROWD).enumerate() {
        out[i] = pt;
    }
    out
}

/// Returns a patron's right-hand world position (`SKEL_R_Hand`) for throwing 3D dollar bills,
/// falling back to a chest-forward offset if the bone read is momentarily unavailable.
pub(crate) fn patron_hand_throw_origin(ped: usize, target_pos: Vec3) -> Option<Vec3> {
    if let Some(hand) = entity_bone_world_pos(ped, joaat32("SKEL_R_Hand")) {
        return Some(hand);
    }
    let pos = entity_world_pos(ped)?;
    let dx = target_pos.x - pos.x;
    let dy = target_pos.y - pos.y;
    let len = (dx * dx + dy * dy).sqrt().max(0.01);
    Some(Vec3::new(
        pos.x + (dx / len) * 0.35,
        pos.y + (dy / len) * 0.35,
        pos.z + 0.35,
    ))
}

fn queue_ptfx_burst(
    st: &mut StripClubState,
    effect_hash: u32,
    pos: Vec3,
    rot_deg: Vec3,
    scale: f32,
) {
    if st.pending_ptfx.len() >= 12 {
        st.pending_ptfx.remove(0);
    }
    st.pending_ptfx.push(CashPtfxBurst {
        effect_hash,
        pos,
        rot_deg,
        scale,
    });
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn queue_stage_make_it_rain_burst(st: &mut StripClubState, pole_pos: Vec3, floor_z: f32) {
    let stage_top = Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.55);
    let rain_fx = FX_CASH_RAIN_VARIANTS[st.rain_variant_counter % FX_CASH_RAIN_VARIANTS.len()];
    st.rain_variant_counter = st.rain_variant_counter.wrapping_add(1);

    // Fire full Make-It-Rain bill shower from up to 2 watching patrons' right hands toward Lucia,
    // plus fluttering falling bills directly above the stage!
    let mut throwers = [0usize; 2];
    let mut n_throwers = 0usize;
    for patron in st.crowd.iter().filter(|c| c.arrived).take(2) {
        throwers[n_throwers] = patron.ped;
        n_throwers += 1;
    }
    let mut fired_from_patron = false;
    for &ped in &throwers[..n_throwers] {
        if let Some(hand) = patron_hand_throw_origin(ped, stage_top) {
            let rot = compute_cash_throw_rot_deg(hand, stage_top);
            queue_ptfx_burst(st, rain_fx, hand, rot, 1.15);
            fired_from_patron = true;
        }
    }
    if fired_from_patron {
        queue_ptfx_burst(
            st,
            FX_CASH_FALLING,
            Vec3::new(pole_pos.x, pole_pos.y, floor_z + 2.10),
            Vec3::ZERO,
            1.10,
        );
    }
}

fn set_desired_prompts(
    st: &mut StripClubState,
    p: Option<&'static str>,
    s: Option<&'static str>,
    c: Option<&'static str>,
) {
    if st.prompt_primary != p || st.prompt_secondary != s || st.prompt_cancel != c {
        st.prompt_primary = p;
        st.prompt_secondary = s;
        st.prompt_cancel = c;
        st.prompts_dirty = true;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn set_desired_objective(st: &mut StripClubState, text: Option<&str>) {
    let next = text.map(|s| crate::vise::i18n::translate(s).to_owned());
    if st.desired_objective != next {
        st.desired_objective = next;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn queue_payout(st: &mut StripClubState, amount_usd: u32, toast_title: &'static str, is_tip: bool) {
    if amount_usd == 0 {
        return;
    }
    st.pending_payouts.push(PendingCashPayout {
        amount_usd,
        toast_title,
        is_tip,
    });
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn queue_lap_move_anim(st: &mut StripClubState, now_ms: u64) {
    let mv = LAP_DANCE_MOVES[st.lap_move_idx % LAP_DANCE_MOVES.len()];
    st.lap_anim_req = Some(PairedAnimReq {
        dict_hash: joaat32(mv.dict),
        clip_f_hash: joaat32(mv.clip_female),
        clip_m_hash: joaat32(mv.clip_male),
        label: mv.label,
        dict_name: mv.dict,
        requested_ms: now_ms,
        dict_requested: false,
        dispatched: false,
        lock_warning_reported: false,
        playback_check_at_ms: 0,
        retry_at_ms: 0,
        playback_retries_remaining: 2,
        attempts_remaining: LAP_DANCE_MOVES.len(),
        confirmed: false,
        initial_recheck_at_ms: 0,
    });
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn can_invite_private_dance_target(
    target_live: bool,
    target_dying: bool,
    target_male: bool,
    target_in_vehicle: bool,
    distance_2d: f32,
    height_delta: f32,
    declined: bool,
) -> bool {
    target_live
        && !target_dying
        && target_male
        && !target_in_vehicle
        && distance_2d >= 0.35
        && distance_2d <= PATRON_OFFER_RANGE_M
        && height_delta.abs() <= 1.8
        && !declined
}

fn should_show_private_dance_invite(
    target_lock_held: bool,
    on_shift_floor: bool,
    target_valid: bool,
    native_prompt_occupied: bool,
) -> bool {
    // A vanilla hold prompt on the shared context key wins over our targeted entry.
    target_lock_held && on_shift_floor && target_valid && !native_prompt_occupied
}

fn can_swap_shift_target(
    target_live: bool,
    target_dying: bool,
    target_female: bool,
    target_in_vehicle: bool,
    distance_2d: f32,
    height_delta: f32,
    is_stage_dancer: bool,
) -> bool {
    target_live
        && !target_dying
        && target_female
        && !target_in_vehicle
        && is_stage_dancer
        && distance_2d >= 0.35
        && distance_2d <= PATRON_OFFER_RANGE_M
        && height_delta.abs() <= 1.8
}

fn is_private_booth_lifecycle(phase: ClubPhase, has_return_spot: bool) -> bool {
    has_return_spot
        && matches!(
            phase,
            ClubPhase::EnteringVipBooth
                | ClubPhase::LapDancing
                | ClubPhase::UpsellModal
                | ClubPhase::InVisfVipScene
                | ClubPhase::InVipBoothIdle
                | ClubPhase::LeavingVipBooth
        )
}

fn release_crowd_inner(st: &mut StripClubState) {
    for c in st.crowd.drain(..) {
        if c.ped != 0 && is_ped_live(c.ped) {
            let clip = CROWD_RAIN_CLIPS[c.clip_idx % CROWD_RAIN_CLIPS.len()];
            st.pending_stop_crowd
                .push((c.ped, joaat32(clip.dict), joaat32(clip.clip)));
        }
    }
    st.pending_ptfx.clear();
    st.last_crowd_log_count = usize::MAX;
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn release_client_inner(st: &mut StripClubState, add_cooldown: bool, now_ms: u64) {
    let ped = st.client_ped;
    st.client_ped = 0;
    st.client_configured = false;
    st.client_agreed_vip_upfront = false;
    st.active_vip_seat = None;
    st.active_vip_booth_label = "";
    st.pending_launch_visf = None;
    undress::clear_protected_escort_entities();
    if ped != 0 {
        undress::clear_ped_nude_profile(ped);
        if add_cooldown {
            st.declined_patrons.retain(|&(_, until)| now_ms < until);
            st.declined_patrons
                .push((ped, now_ms.saturating_add(45_000)));
        }
        st.pending_dismiss_clients.push(ped);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn stop_lap_dance_locks_inner(st: &mut StripClubState, player: usize, teleport_to_exit: bool) {
    let client = st.client_ped;
    if let Some((dh, cf, cm)) = st.lap_active_anim.take() {
        st.pending_stop_lap_anim = Some((player, client, dh, cf, cm));
    }
    st.lap_anim_req = None;
    if teleport_to_exit {
        if let Some(seat) = st.active_vip_seat {
            let ((e0, y0), (e1, y1)) = seat.exit_spots.unwrap_or_else(|| {
                let fallback = Vec3::new(
                    seat.anchor_pos.x,
                    seat.anchor_pos.y,
                    seat.floor_z + PED_STANDING_HALF_HEIGHT,
                );
                ((fallback, seat.anchor_yaw), (fallback, seat.anchor_yaw))
            });
            undress::request_pole_unlock(player, e1, y1);
            if client != 0 && is_ped_live(client) {
                undress::request_pole_unlock(client, e0, y0);
            }
        } else {
            let ppos = entity_world_pos(player).unwrap_or(Vec3::ZERO);
            undress::request_pole_unlock(player, ppos, entity_yaw(player));
            if client != 0 && is_ped_live(client) {
                let cpos = entity_world_pos(client).unwrap_or(ppos);
                undress::request_pole_unlock(client, cpos, entity_yaw(client));
            }
        }
        // STOP_ANIM_TASK blends out the paired clip but can leave the male customer in the last
        // seated pose; force MOTIONSTATE_IDLE at the same tid==0 barrier so he stands back up.
        if client != 0 {
            undress::request_force_idle_motion(client);
        }
    } else {
        // Seamless VISF handoff: clear position locks cleanly without teleporting away so
        // `start_escort_scene` locks both peds directly onto the VIP booth chair/sofa.
        undress::clear_locked_pos_ped(player);
        if client != 0 {
            undress::clear_locked_pos_ped(client);
        }
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn restore_private_dance_outfit_inner(st: &mut StripClubState, player: usize) {
    let snapshot = std::mem::take(&mut st.private_dance_outfit);
    if !snapshot.is_empty() {
        undress::request_restore_outfit_snapshot(player, &snapshot);
    }
}

fn begin_booth_exit(st: &mut StripClubState, now_ms: u64, clock_out_after_exit: bool) {
    if st.pre_booth_return.is_none() {
        st.pre_booth_return = recover_booth_return(st.pre_booth_return, st.booth_return_backup);
        if st.pre_booth_return.is_some() {
            tracing::warn!(
                "intimacy[club]: recovered missing VIP booth return spot from persistent backup"
            );
        }
    }
    st.clock_out_after_booth_exit = clock_out_after_exit;
    st.phase = ClubPhase::LeavingVipBooth;
    st.booth_fade_stage = BoothFadeStage::NeedFadeOut;
    st.booth_fade_stage_ms = now_ms;
    set_desired_prompts(st, None, None, None);
    set_desired_objective(st, None);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn clock_out_inner(
    st: &mut StripClubState,
    player: Option<usize>,
    reason: &str,
    show_summary: bool,
    now_ms: u64,
) {
    let was_on_shift =
        !matches!(st.phase, ClubPhase::OffShift | ClubPhase::ClockInModal) && !st.apt_lap_mode;
    if st.phase == ClubPhase::LapDancing || st.phase == ClubPhase::UpsellModal {
        if let Some(p) = player {
            stop_lap_dance_locks_inner(st, p, true);
        }
    }
    if st.apt_pole.active {
        if st.apt_pole.client_ped != 0 && is_ped_live(st.apt_pole.client_ped) {
            let clip = CROWD_RAIN_CLIPS[st.apt_pole.clip_idx % CROWD_RAIN_CLIPS.len()];
            st.pending_stop_crowd.push((
                st.apt_pole.client_ped,
                joaat32(clip.dict),
                joaat32(clip.clip),
            ));
        }
        st.apt_pole = AptPoleAudience::inactive();
    }
    release_crowd_inner(st);
    if st.apt_lap_mode {
        st.client_ped = 0;
        st.client_configured = false;
        st.client_agreed_vip_upfront = false;
        st.active_vip_seat = None;
        st.active_vip_booth_label = "";
        st.pending_launch_visf = None;
        st.apt_lap_mode = false;
        st.apt_lap_client_name = "";
        st.apt_lap_rate_usd = 0;
        st.apt_lap_already_paid_base = false;
    } else {
        release_client_inner(st, false, now_ms);
    }
    LAP_DANCING_FAST.store(false, Ordering::Release);
    if was_on_shift {
        let total = st.shift_tips_usd + st.shift_dances_usd;
        if show_summary {
            undress::request_toast(
                "SHIFT COMPLETE",
                &crate::vise::i18n::translate(
                    "Clocked out! Earned ${total} (${tips} tips, {dances} dances, {vip} VIP)",
                )
                .replace("{total}", &total.to_string())
                .replace("{tips}", &st.shift_tips_usd.to_string())
                .replace("{dances}", &st.shift_dances_count.to_string())
                .replace("{vip}", &st.shift_vip_count.to_string()),
                4.5,
            );
        }
        tracing::info!(
            "intimacy[club]: clocked out ({reason}) — tips=${} dances=${} ({}) vip={} total=${total}",
            st.shift_tips_usd,
            st.shift_dances_usd,
            st.shift_dances_count,
            st.shift_vip_count
        );
        // Restore original street outfit cleanly on clock-out.
        undress::request_restore_all();
        // Final exit point of the club shift clothing flow: restore the entry baseline captured
        // before the shift and hand ownership back to Modmee.
        if let Some(player) = player {
            crate::people::outfit_scope::exit(
                player,
                crate::people::outfit_scope::OutfitScopeKind::ClubShift,
            );
        }
    }
    st.phase = ClubPhase::OffShift;
    st.shift_outfit = ShiftOutfit::KeepCurrent;
    st.outside_since_ms = 0;
    st.was_pole_dancing = false;
    st.stage_hype = 20;
    st.shift_tips_usd = 0;
    st.shift_dances_usd = 0;
    st.shift_dances_count = 0;
    st.shift_vip_count = 0;
    st.lap_strip = LapStripStage::ShiftOutfit;
    st.private_dance_outfit.clear();
    st.pre_booth_return = None;
    st.booth_return_backup = None;
    st.pre_stage_return = None;
    st.booth_fade_stage = BoothFadeStage::Done;
    st.booth_fade_stage_ms = 0;
    st.clock_out_after_booth_exit = false;
    st.dance_strip = LapStripStage::ShiftOutfit;
    if st.screen_faded_by_us {
        st.pending_force_fade_in = true;
    }
    st.pending_reapply_shift_outfit_at_ms = 0;
    crate::vise::set_club_stage_unlock(false);
    for (h, _, _) in st.scenario_block_areas.drain(..) {
        if h >= 0 {
            st.pending_remove_block_handles.push(h);
        }
    }
    st.clear_stage_dancers = true;
    st.stage_mode_prompt_pending = false;
    st.pending_shift_swap = None;
    st.pending_duet = None;
    // Never leave a swapped-out colleague hidden or a duet partner locked when the shift ends;
    // restore her on the next script-thread pump (this function may itself run inside the pump).
    if st.swapped_out_dancer.is_some() || st.duet_partner.is_some() {
        RESTORE_SWAP_REQUESTED.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
    st.pending_stage_sweep = false;
    st.pending_stage_sweep_initial = false;
    st.pending_enable_trespass = false;
    st.pending_disable_trespass = true;
    st.dismissed_peds.clear();
    st.club_floor_z = 0.0;
    st.active_stage_floor_z = f32::NAN;
    st.active_crowd_floor_z = 0.0;
    st.logged_first_ptfx = false;
    st.last_stage_sweep_ms = 0;
    st.last_trespass_refresh_ms = 0;
    if let Ok(mut poles) = CAPTURED_STAGE_POLES.lock() {
        poles.clear();
    }
    set_desired_objective(st, None);
    set_desired_prompts(st, None, None, None);
    ON_SHIFT_FLAG.store(false, Ordering::Release);
    TARGETED_INVITE_OWNED.store(false, Ordering::Release);
    st.target_lock_held = false;
    st.target_ped = 0;
    st.target_handle = 0;
    st.target_prompt_visible = false;
    crate::interaction::target::release_entry(
        crate::interaction::target::TargetedOwner::ClubPrivateDance,
    );
    NINE1NINE_STAGE_ACTIVE.store(false, Ordering::Release);
    NINE1NINE_STAGE_EXIT_PENDING.store(false, Ordering::Release);
    st.stage_dance_dest = None;
    st.stage_dance_title = "NINE1NINE STAGE";
    st.stage_dance_start_idx = 0;
    set_owns_prompts(false);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

/// Aborts any active strip club shift cleanly (switch toggled off or protagonist switched).
pub fn request_abort(reason: &str) {
    let now = crate::now_ms();
    let player = local_player_ped();
    let Ok(mut st) = STATE.lock() else { return };
    let had_prompts =
        st.prompt_primary.is_some() || st.prompt_secondary.is_some() || st.prompt_cancel.is_some();
    if st.phase == ClubPhase::OffShift
        && st.venue_idx.is_none()
        && !OWNS_PROMPTS.load(Ordering::Acquire)
        && !had_prompts
        && !crate::ui::prompt::has_visible_escort_prompts()
    {
        return;
    }
    clock_out_inner(&mut st, player, reason, false, now);
    st.venue_idx = None;
    PROMPT_CLEAR_PENDING.store(true, Ordering::Release);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

/// Called by `lib.rs::stop_scene` when a VISF scene ends. If Lucia was running a VIP Booth Happy
/// Ending session, credits the full VIP payout (`$400`), keeps her in the private VIP booth with
/// `[Y/E] Leave Private Booth` (or returns to floor if no booth return spot was saved), and
/// re-applies her shift outfit after unlock settles!
pub fn on_scene_stopped(user_exit: bool) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    if st.phase != ClubPhase::InVisfVipScene {
        return;
    }
    if st.apt_lap_mode {
        // Apartment incall client VIP Happy Ending finished — `bootycall::on_scene_stopped`
        // handles the real Green Wallet credit and CPedGroup rejoin automatically!
        st.apt_lap_mode = false;
        st.apt_lap_client_name = "";
        st.apt_lap_rate_usd = 0;
        st.apt_lap_already_paid_base = false;
        st.client_ped = 0;
        st.active_vip_seat = None;
        st.active_vip_booth_label = "";
        st.lap_strip = LapStripStage::ShiftOutfit;
        st.private_dance_outfit.clear();
        st.phase = ClubPhase::OffShift;
        LAP_DANCING_FAST.store(false, Ordering::Release);
        set_desired_objective(&mut st, None);
        set_desired_prompts(&mut st, None, None, None);
        set_owns_prompts(false);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
        tracing::info!(
            "intimacy[incall-lap]: apartment VIP Happy Ending VISF scene finished (user_exit={user_exit}) -> OffShift"
        );
        return;
    }
    let elapsed_ms = now.saturating_sub(st.client_entered_phase_ms);
    let venue = st
        .venue_idx
        .and_then(|i| CLUB_VENUES.get(i))
        .unwrap_or(&CLUB_VENUES[0]);
    if !user_exit && elapsed_ms < 1_500 {
        tracing::warn!(
            "intimacy[club]: VIP VISF scene aborted early after {elapsed_ms}ms -> returning without payout"
        );
    } else {
        let rate = venue.vip_happy_ending_usd;
        st.shift_dances_usd = st.shift_dances_usd.saturating_add(rate);
        st.shift_vip_count = st.shift_vip_count.saturating_add(1);
        queue_payout(&mut st, rate, "VIP PAYOUT", false);
        tracing::info!(
            "intimacy[club]: VIP Happy Ending finished (user_exit={user_exit}, elapsed={elapsed_ms}ms) -> crediting +${rate} real Wallet cash"
        );
    }
    if st.screen_faded_by_us {
        st.pending_force_fade_in = true;
    }
    st.lap_strip = LapStripStage::ShiftOutfit;
    if let Some(player) = local_player_ped() {
        restore_private_dance_outfit_inner(&mut st, player);
    }
    st.pending_reapply_shift_outfit_at_ms = 0;
    if st.pre_booth_return.is_some() {
        st.phase = ClubPhase::InVipBoothIdle;
        st.client_agreed_vip_upfront = false;
        st.outside_since_ms = 0;
        st.target_lock_held = false;
        st.target_ped = 0;
        st.target_handle = 0;
        st.target_prompt_visible = false;
        TARGETED_INVITE_OWNED.store(false, Ordering::Release);
        crate::interaction::target::release_entry(
            crate::interaction::target::TargetedOwner::ClubPrivateDance,
        );
        crate::ui::prompt::reset_escort_latches();
        set_desired_objective(
            &mut st,
            Some(
                "You're in the ~COLOR_MISSION_SIDE~private VIP booth~s~. ~COLOR_MISSION_SIDE~Leave the booth~s~ and return to the club floor.",
            ),
        );
        let can_repeat = st.client_ped != 0
            && is_ped_live(st.client_ped)
            && !is_ped_dead_or_dying(st.client_ped)
            && st.active_vip_seat.is_some();
        set_desired_prompts(
            &mut st,
            Some("Leave Private Booth"),
            can_repeat.then_some("Another Private Dance"),
            Some("Clock Out"),
        );
        set_owns_prompts(true);
    } else {
        release_client_inner(&mut st, true, now);
        st.phase = ClubPhase::OnShiftFloor;
        set_desired_objective(
            &mut st,
            Some(
                "Work the ~COLOR_MISSION_SIDE~stage pole~s~ for tips or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
            ),
        );
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

// ============================================================================
// Frame Tick (Called From `lib.rs::tick_frame` Before `escort::tick_frame`)
// ============================================================================

pub fn tick_frame(
    game_foreground: bool,
    game_paused: bool,
    scene_active: bool,
    target_lock_held: bool,
) {
    let now = crate::now_ms();
    let previously_owned_targeted_prompt = TARGETED_INVITE_OWNED.load(Ordering::Acquire);
    let target_input_active = game_foreground && !game_paused && !scene_active && target_lock_held;
    let targeted_invite_owned = target_input_active
        && ON_SHIFT_FLAG.load(Ordering::Acquire)
        && STATE
            .lock()
            .is_ok_and(|st| st.phase == ClubPhase::OnShiftFloor);
    TARGETED_INVITE_OWNED.store(targeted_invite_owned, Ordering::Release);
    if let Ok(mut st) = STATE.lock() {
        st.target_lock_held = target_input_active;
        if (previously_owned_targeted_prompt || st.target_prompt_visible) && !targeted_invite_owned
        {
            st.target_ped = 0;
            st.target_handle = 0;
            st.target_prompt_visible = false;
            crate::interaction::target::release_entry(
                crate::interaction::target::TargetedOwner::ClubPrivateDance,
            );
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }
    if targeted_invite_owned {
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }

    if !ENABLED.load(Ordering::Relaxed) {
        request_abort("disabled");
        return;
    }

    if scene_active {
        set_owns_prompts(false);
        if let Ok(mut st) = STATE.lock() {
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    let Some(player) = local_player_ped() else {
        set_owns_prompts(false);
        return;
    };
    if !is_lucia_ped(player) || is_ped_dead_or_dying(player) {
        request_abort("protagonist changed or dead");
        return;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return;
    };
    let in_veh = ped_current_vehicle(player);
    let companion_ped = crate::interaction::companion::active_companion_ped();
    let companion_active = companion_ped.is_some();
    // Both protagonists in the same club: the companion's generic "Spend Time" prompt stands
    // down by design, so strip_club must keep ownership of the clock-in prompt instead of
    // leaving neither system with a visible prompt.
    let companion_in_club = companion_ped
        .and_then(|ped| entity_world_pos(ped))
        .is_some_and(|pos| shared_club_venue(ppos, pos).is_some());

    // Handle completed VISE choice answers first (even while modal closes).
    handle_club_clockin_choice(now, player, ppos);

    // After the outfit choice at Jack of Hearts / Delights Cabaret, ask whether Lucia wants the
    // stage to herself (clearing the other dancers) or wants to work alongside her colleagues.
    // NINE1NINE skips this prompt and always keeps its dancers.
    handle_club_stage_mode_prompt();

    handle_club_shift_swap_choice();

    // Defensive recovery: if the VISE shift-swap modal disappeared without delivering a choice
    // (failed to open / closed externally), never leave `phase == OfferModal` with all prompts
    // cleared — that would strand Lucia on shift with neither Clock Out nor a dance prompt.
    if let Ok(mut st) = STATE.lock()
        && st.phase == ClubPhase::OfferModal
        && st.pending_shift_swap.is_some()
        && !crate::ui::native_ui::is_modal_open()
    {
        st.pending_shift_swap = None;
        st.phase = ClubPhase::OnShiftFloor;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
        tracing::info!(
            "intimacy[club]: shift-swap modal closed without a choice; returned to OnShiftFloor"
        );
    }

    handle_club_offer_choice(now, player, ppos);

    handle_club_upsell_choice(now, player);

    // Launch pending seamless VISF VIP booth scene outside the mutex lock!
    if launch_pending_visf_vip_scene(now) {
        return;
    }

    // Re-apply shift lingerie cleanly after VISF scene exit or mid-shift restore settles.
    if let Ok(mut st) = STATE.lock() {
        if st.pending_reapply_shift_outfit_at_ms != 0
            && now >= st.pending_reapply_shift_outfit_at_ms
        {
            st.pending_reapply_shift_outfit_at_ms = 0;
            if matches!(
                st.phase,
                ClubPhase::OnShiftFloor
                    | ClubPhase::LapDancing
                    | ClubPhase::InVipBoothIdle
                    | ClubPhase::OnNine1NineStage
            ) && st.shift_outfit == ShiftOutfit::StageLingerie
            {
                crate::people::outfit_scope::enter(
                    player,
                    crate::people::outfit_scope::OutfitScopeKind::ClubShift,
                );
                undress::request_strip(player, StripLevel::StageLingerie, true);
            }
        }
    }

    if !game_foreground || game_paused || crate::ui::native_ui::is_modal_open() {
        return;
    }

    let escort_active = crate::interaction::escort::is_active_dance_or_solicit();
    let pole_state = crate::interaction::escort::is_pole_dancing();
    let non_pole_stage_state = crate::interaction::escort::is_club_stage_dancing();
    let floor_dance_state = crate::interaction::escort::is_floor_dancing();
    let near_pole = crate::interaction::escort::is_near_pole();
    // Snapshot paying incall client BEFORE locking `strip_club::STATE` to preserve acyclic lock order.

    // 0) Private Apartment Dance Audience (paying incall client watches Lucia perform either on her
    // apartment stripper pole OR a private floor/twerk & strip dance in ANY house/apartment without
    // a pole — plays `makeitrain`, tosses live 3D `anm_paper` flying dollar bills, tips live Wallet
    // cash, and pays his full booking rate on completion!).
    // Run in its own short lock scope so bootycall cash credits & group rejoins ALWAYS execute on
    // every return path without holding `strip_club::STATE`.
    tick_apartment_incall_audience(pole_state, floor_dance_state, ppos, now);

    let Ok(mut st) = STATE.lock() else { return };

    if st.phase == ClubPhase::OnNine1NineStage
        && NINE1NINE_STAGE_EXIT_PENDING.swap(false, Ordering::AcqRel)
    {
        st.phase = ClubPhase::LeavingNine1NineStage;
        st.booth_fade_stage = BoothFadeStage::NeedFadeOut;
        st.booth_fade_stage_ms = now;
        NINE1NINE_STAGE_ACTIVE.store(false, Ordering::Release);
        set_desired_prompts(&mut st, None, None, None);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }

    // 1) Detect whether Lucia is inside a supported strip club (every 300ms)
    if now.saturating_sub(st.last_venue_scan_ms) >= 300 {
        st.last_venue_scan_ms = now;
        let in_private_booth_lifecycle =
            is_private_booth_lifecycle(st.phase, st.pre_booth_return.is_some());
        let detected = if in_private_booth_lifecycle {
            st.venue_idx
        } else if in_veh.is_none() {
            detect_current_club_venue(ppos)
        } else {
            None
        };
        if let Some(vidx) = detected {
            if st.venue_idx != Some(vidx) {
                if let Some(previous) = st.venue_idx {
                    let previous_name = CLUB_VENUES[previous].name;
                    clock_out_inner(&mut st, Some(player), "switched club venue", false, now);
                    tracing::info!(
                        "intimacy[club]: reset shift state after switching from '{previous_name}' to '{}'",
                        CLUB_VENUES[vidx].name
                    );
                }
                undress::request_preload_stage_lingerie(player);
                tracing::info!(
                    "intimacy[club]: entered '{}' (arch_key={:#018x}, pos=({:.1},{:.1},{:.1}))",
                    CLUB_VENUES[vidx].name,
                    CLUB_VENUES[vidx].arch_key,
                    ppos.x,
                    ppos.y,
                    ppos.z
                );
            }
            st.venue_idx = Some(vidx);
            st.outside_since_ms = 0;
        } else if st.phase == ClubPhase::OffShift || st.apt_lap_mode {
            if let Some(prev) = st.venue_idx.take() {
                tracing::info!(
                    "intimacy[club]: exited '{}' (in_veh={}, pos=({:.1},{:.1},{:.1})) -> clearing club prompts",
                    CLUB_VENUES[prev].name,
                    in_veh.is_some(),
                    ppos.x,
                    ppos.y,
                    ppos.z
                );
            }
        } else {
            if st.outside_since_ms == 0 {
                st.outside_since_ms = now;
            } else if now.saturating_sub(st.outside_since_ms) >= LEAVE_CLUB_GRACE_MS {
                clock_out_inner(&mut st, Some(player), "left club interior", true, now);
                st.venue_idx = None;
                return;
            }
        }
    }

    // Determine if `strip_club` owns `CUiPrompt` slots [6..9] this frame.
    let inside_club = st.venue_idx.is_some();
    let in_club_owned_state = matches!(
        st.phase,
        ClubPhase::EnteringVipBooth
            | ClubPhase::LapDancing
            | ClubPhase::UpsellModal
            | ClubPhase::InVipBoothIdle
            | ClubPhase::LeavingVipBooth
    );
    // While Lucia is performing a shift-swap or cage duet, club owns the shared Escort prompt
    // slots so "Strip / Restore Outfit" / "Stop Dancing" are never replaced by escort labels.
    let swap_performing = st.phase != ClubPhase::OffShift
        && (st.duet_partner.is_some() || st.swapped_out_dancer.is_some());
    let want_own_prompts = in_veh.is_none()
        && (swap_performing
            || ((!companion_active || companion_in_club || st.apt_lap_mode)
                && (in_club_owned_state || (inside_club && !escort_active))));
    set_owns_prompts(want_own_prompts);

    if !inside_club && st.phase == ClubPhase::OffShift {
        set_desired_prompts(&mut st, None, None, None);
        return;
    }

    // 1b) While on shift inside the club, keep jump/climb stage locks lifted, and queue script-thread
    // trespass refresh + stage dancer sweeps (never mutating entity pools from the render thread!).
    if !matches!(st.phase, ClubPhase::OffShift | ClubPhase::ClockInModal) && !st.apt_lap_mode {
        clear_player_jump_climb_ped_flags(player);
        if now.saturating_sub(st.last_trespass_refresh_ms) >= 500 {
            st.last_trespass_refresh_ms = now;
            st.pending_enable_trespass = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        if inside_club
            && st.clear_stage_dancers
            && now.saturating_sub(st.last_stage_sweep_ms) >= 2_500
        {
            st.last_stage_sweep_ms = now;
            st.pending_stage_sweep = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    tick_stage_pole_crowd_locked(&mut st, player, pole_state, non_pole_stage_state, ppos, now);

    // If `escort` currently owns prompts (e.g. pole dancing), do NOT poll prompts or overwrite them.
    if !want_own_prompts {
        st.prompt_primary = None;
        st.prompt_secondary = None;
        st.prompt_cancel = None;
        st.prompts_dirty = false;
        return;
    }

    // 3) Poll native `CUiPrompt` slots [6..9]
    let (p_primary, p_secondary, p_cancel) = crate::ui::prompt::poll_escort_triggered();
    let venue = st
        .venue_idx
        .and_then(|i| CLUB_VENUES.get(i))
        .unwrap_or(&CLUB_VENUES[0]);

    // Resolve the venue's non-pole stage-dance entry from static coordinates:
    // NINE1NINE's verified platform (fade teleport) or Delights' walk-in cage area.
    // Checked BEFORE `near_pole` so the cage can never be offered as a pole routine.
    let stage_spec = club_stage_dance_spec(venue);
    let near_stage_dance_ground = stage_spec.is_some_and(|spec| near_club_stage_dance(ppos, spec));
    // Rate-limited diagnostic so the cage center/radius can be calibrated from a real session:
    // logs the player's actual spot and distance to the configured center while the prompt is up.
    static CAGE_PROMPT_DIAG_MS: AtomicU64 = AtomicU64::new(0);
    if let Some(spec) = stage_spec.filter(|s| s.walk_in && near_stage_dance_ground) {
        let last = CAGE_PROMPT_DIAG_MS.load(Ordering::Relaxed);
        if crate::util::logging::verbose() && now.saturating_sub(last) >= 2_000 {
            CAGE_PROMPT_DIAG_MS.store(now, Ordering::Relaxed);
            tracing::debug!(
                "intimacy[club]: cage stage area ppos=({:.2},{:.2},{:.2}) center=({:.2},{:.2},{:.2}) dist={:.2}m radius={:.2}m",
                ppos.x,
                ppos.y,
                ppos.z,
                spec.fixed_pos.x,
                spec.fixed_pos.y,
                spec.fixed_pos.z,
                ppos.dist_2d(spec.fixed_pos),
                spec.prompt_radius_m
            );
        }
    }

    // 4) Club Shift State Machine
    let action = match st.phase {
        ClubPhase::EnteringNine1NineStage | ClubPhase::LeavingNine1NineStage => {
            tick_club_entering_nine1_nine_stage(&mut st)
        }
        ClubPhase::OnNine1NineStage => {
            tick_club_on_nine1_nine_stage(&mut st, now, player, p_cancel, escort_active)
        }
        ClubPhase::OffShift => {
            tick_club_off_shift(&mut st, p_primary, p_secondary, near_pole, venue)
        }
        ClubPhase::ClockInModal
        | ClubPhase::OfferModal
        | ClubPhase::EnteringVipBooth
        | ClubPhase::UpsellModal
        | ClubPhase::InVisfVipScene
        | ClubPhase::LeavingVipBooth => tick_club_clock_in_modal(&mut st),
        ClubPhase::OnShiftFloor => tick_club_on_shift_floor(
            &mut st,
            now,
            player,
            ppos,
            p_primary,
            p_secondary,
            p_cancel,
            near_pole,
            venue,
            stage_spec,
            near_stage_dance_ground,
        ),
        ClubPhase::InVipBoothIdle => tick_club_in_vip_booth_idle(
            &mut st,
            now,
            player,
            p_primary,
            p_secondary,
            p_cancel,
            venue,
        ),
        ClubPhase::LapDancing => tick_club_lap_dancing(
            &mut st,
            now,
            player,
            p_primary,
            p_secondary,
            p_cancel,
            venue,
        ),
    };
    if !matches!(action, ClubTickAction::None) {
        drop(st);
        run_club_tick_action(action);
        return;
    }

    if st.prompts_dirty
        || st
            .lap_anim_req
            .is_some_and(|r| !r.dispatched || r.playback_check_at_ms != 0)
        || st.pending_stop_lap_anim.is_some()
        || !st.pending_payouts.is_empty()
        || st.pending_cash_verify.is_some()
        || !st.pending_dismiss_clients.is_empty()
        || !st.pending_stop_crowd.is_empty()
        || !st.pending_ptfx.is_empty()
        || st.pending_stage_sweep
        || !st.pending_remove_block_handles.is_empty()
        || st.pending_enable_trespass
        || st.pending_disable_trespass
        || st.pending_force_fade_in
        || st.screen_faded_by_us
        || matches!(
            st.phase,
            ClubPhase::EnteringVipBooth | ClubPhase::LeavingVipBooth
        )
        || matches!(
            st.phase,
            ClubPhase::EnteringNine1NineStage | ClubPhase::LeavingNine1NineStage
        )
    {
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn tick_apartment_incall_audience(
    pole_state: Option<(Vec3, f32, usize, u8)>,
    floor_dance_state: Option<(Vec3, f32, usize, u8)>,
    ppos: Vec3,
    now: u64,
) {
    let paying_client = crate::interaction::companion::active_paying_client();
    let mut deferred_client_credit: Option<(u32, &'static str, bool, bool, bool)> = None;
    let mut deferred_rejoin_client = false;
    let apt_dance_state = pole_state
        .map(|(p, fz, mv, os)| (p, fz, mv, os, false))
        .or_else(|| floor_dance_state.map(|(p, fz, mv, os)| (p, fz, mv, os, true)));
    if let Ok(mut st) = STATE.lock() {
        if st.phase == ClubPhase::OffShift {
            if let (
                Some((dance_pos, floor_z, move_idx, outfit_stage, is_floor)),
                Some((cped, cname, rate_usd, req_kind, paid_base)),
            ) = (apt_dance_state, paying_client)
            {
                if !st.apt_pole.active
                    || st.apt_pole.client_ped != cped
                    || st.apt_pole.is_floor_dance != is_floor
                {
                    let cpos = entity_world_pos(cped).unwrap_or(ppos);
                    let watch_pos = compute_apt_pole_watch_spot(dance_pos, floor_z, cpos);
                    st.apt_pole = AptPoleAudience {
                        active: true,
                        is_floor_dance: is_floor,
                        client_ped: cped,
                        client_name: cname,
                        rate_usd,
                        paid_base,
                        started_ms: now,
                        pole_pos: dance_pos,
                        floor_z,
                        watch_pos,
                        hype: 30,
                        last_move_idx: move_idx,
                        last_outfit_stage: outfit_stage,
                        clip_idx: 0,
                        detached_from_group: false,
                        arrived: false,
                        arrived_at_ms: 0,
                        anim_dict_requested: false,
                        anim_playing: false,
                        last_cmd_ms: 0,
                        next_clip_swap_ms: now.saturating_add(7_500),
                        next_bill_throw_ms: now.saturating_add(1_100),
                        next_tip_ms: now.saturating_add(6_000),
                    };
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    tracing::info!(
                        "intimacy[incall-dance]: '{}' (ped={cped:#x}) watching Lucia's {} from ({:.2},{:.2},{:.2}) (req={req_kind:?}, rate=${rate_usd}, paid_base={paid_base})",
                        cname,
                        if is_floor {
                            "private floor/twerk show"
                        } else {
                            "apartment pole show"
                        },
                        watch_pos.x,
                        watch_pos.y,
                        watch_pos.z
                    );
                } else {
                    st.apt_pole.pole_pos = dance_pos;
                    st.apt_pole.floor_z = floor_z;
                    st.apt_pole.paid_base = paid_base;
                    let mut hype_spike = false;
                    if move_idx != st.apt_pole.last_move_idx {
                        st.apt_pole.last_move_idx = move_idx;
                        st.apt_pole.hype = (st.apt_pole.hype + 14).min(100);
                        hype_spike = true;
                    }
                    if outfit_stage > st.apt_pole.last_outfit_stage {
                        st.apt_pole.hype = (st.apt_pole.hype + 24).min(100);
                        hype_spike = true;
                    }
                    st.apt_pole.last_outfit_stage = outfit_stage;
                    if hype_spike && st.apt_pole.arrived {
                        queue_stage_make_it_rain_burst(&mut st, dance_pos, floor_z);
                    }
                    // Live 3D `anm_paper` flying dollar bill throw from client's right hand toward Lucia!
                    let dance_target = Vec3::new(dance_pos.x, dance_pos.y, floor_z + 1.35);
                    if st.apt_pole.arrived && now >= st.apt_pole.next_bill_throw_ms {
                        st.apt_pole.next_bill_throw_ms = now.saturating_add(2_100);
                        if let Some(hand) = patron_hand_throw_origin(cped, dance_target) {
                            let rot = compute_cash_throw_rot_deg(hand, dance_target);
                            queue_ptfx_burst(&mut st, FX_CASH_THROWN, hand, rot, 1.0);
                        }
                    }
                    // Live real Green Wallet cash tips every ~6.5s while watching!
                    if st.apt_pole.arrived && now >= st.apt_pole.next_tip_ms {
                        st.apt_pole.next_tip_ms = now.saturating_add(6_500);
                        st.apt_pole.hype = (st.apt_pole.hype + 6).min(100);
                        let tip = compute_stage_tip_usd(st.apt_pole.hype, 1, outfit_stage)
                            .saturating_add(8)
                            .min(75);
                        queue_stage_make_it_rain_burst(&mut st, dance_pos, floor_z);
                        let tip_title = if is_floor { "DANCE TIP" } else { "POLE TIP" };
                        deferred_client_credit = Some((tip, tip_title, true, false, false));
                    }
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            } else if st.apt_pole.active {
                let ap = st.apt_pole;
                st.apt_pole = AptPoleAudience::inactive();
                if ap.client_ped != 0 && is_ped_live(ap.client_ped) {
                    let clip = CROWD_RAIN_CLIPS[ap.clip_idx % CROWD_RAIN_CLIPS.len()];
                    st.pending_stop_crowd.push((
                        ap.client_ped,
                        joaat32(clip.dict),
                        joaat32(clip.clip),
                    ));
                }
                st.pending_ptfx.clear();
                deferred_rejoin_client = true;
                let danced_ms = now.saturating_sub(ap.started_ms);
                if danced_ms >= 8_000 && !ap.paid_base {
                    let title = if ap.is_floor_dance {
                        "PRIVATE DANCE PAYOUT"
                    } else {
                        "POLE SHOW PAYOUT"
                    };
                    deferred_client_credit = Some((ap.rate_usd, title, false, true, false));
                    tracing::info!(
                        "intimacy[incall-dance]: Lucia finished {} for '{}' ({danced_ms}ms) -> crediting +${}",
                        if ap.is_floor_dance {
                            "private floor/twerk show"
                        } else {
                            "private pole show"
                        },
                        ap.client_name,
                        ap.rate_usd
                    );
                } else {
                    tracing::info!(
                        "intimacy[incall-dance]: stopped apartment dance audience for '{}' ({danced_ms}ms, floor={}, paid_base={})",
                        ap.client_name,
                        ap.is_floor_dance,
                        ap.paid_base
                    );
                }
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
    }
    if let Some((amt, title, is_tip, mark_base, mark_upsell)) = deferred_client_credit {
        crate::interaction::companion::credit_paying_client_cash(
            amt,
            title,
            is_tip,
            mark_base,
            mark_upsell,
        );
    }
    if deferred_rejoin_client {
        crate::interaction::companion::request_rejoin_paying_client_group();
    }
}

/// Resolves Lucia's active on-shift club stage performance for crowd tipping.
/// Historically only `DanceMode::Pole` earned tips; non-pole club stage dances
/// (`DanceMode::Nine1NineStage`: 919 platform, Delights cage and JOH floor shift-swaps) and
/// paired cage/stage duets were skipped entirely. All Lucia-owned stage performances share
/// the same `(anchor, stage_floor_z, move_idx, outfit_stage)` contract.
fn active_stage_performance(
    st: &StripClubState,
    player: usize,
    ppos: Vec3,
    pole_state: Option<(Vec3, f32, usize, u8)>,
    non_pole_stage_state: Option<(Vec3, f32, usize, u8)>,
    restore_requested: bool,
) -> Option<(&'static str, Vec3, f32, usize, u8)> {
    if let Some((anchor, floor_z, move_idx, outfit_stage)) = pole_state {
        return Some(("pole", anchor, floor_z, move_idx, outfit_stage));
    }
    if let Some((anchor, floor_z, move_idx, outfit_stage)) = non_pole_stage_state {
        return Some(("stage", anchor, floor_z, move_idx, outfit_stage));
    }
    let d = st.duet_partner?;
    if restore_requested || player == 0 || d.ped == 0 {
        return None;
    }
    let outfit_stage = match st.dance_strip {
        LapStripStage::ShiftOutfit => 0,
        LapStripStage::TopOff => 1,
        LapStripStage::FullNude => 2,
    };
    Some((
        "duet",
        ppos,
        ppos.z - PED_STANDING_HALF_HEIGHT,
        st.duet_move_idx,
        outfit_stage,
    ))
}

fn tick_stage_pole_crowd_locked(
    mut st: &mut StripClubState,
    player: usize,
    pole_state: Option<(Vec3, f32, usize, u8)>,
    non_pole_stage_state: Option<(Vec3, f32, usize, u8)>,
    ppos: Vec3,
    now: u64,
) {
    // 2) Live Stage Crowd (Real Club Patrons Only) & Native `anm_paper` Flying Cash Tipping!
    // `OnNine1NineStage` is Lucia's own 919 platform dance (teleport phase); it earns the same
    // crowd tips as `OnShiftFloor` pole / non-pole / duet performances.
    if matches!(
        st.phase,
        ClubPhase::OnShiftFloor | ClubPhase::OnNine1NineStage
    ) {
        if let Some((source, pole_pos, floor_z, move_idx, outfit_stage)) = active_stage_performance(
            &st,
            player,
            ppos,
            pole_state,
            non_pole_stage_state,
            RESTORE_SWAP_REQUESTED.load(Ordering::Acquire),
        ) {
            let active_venue = st
                .venue_idx
                .and_then(|i| CLUB_VENUES.get(i))
                .unwrap_or(&CLUB_VENUES[0]);
            let stage_crowd_floor_z =
                surrounding_floor_z_for_stage_spot(active_venue, pole_pos, st.club_floor_z);
            st.active_stage_floor_z = floor_z;
            st.active_crowd_floor_z = stage_crowd_floor_z;
            if !st.was_pole_dancing {
                st.was_pole_dancing = true;
                st.pole_started_ms = now;
                st.last_pole_move_idx = move_idx;
                st.last_pole_outfit_stage = outfit_stage;
                st.next_tip_ms = now.saturating_add(5_000);
                set_desired_objective(
                    &mut st,
                    Some(
                        "Perform on the ~COLOR_MISSION_SIDE~stage pole~s~ to hype the crowd and earn ~COLOR_MONEY~cash tips~s~.",
                    ),
                );
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                tracing::info!(
                    "intimacy[club]: started stage performance source={source} phase={:?} at ({:.1},{:.1},{:.1}) crowd_floor_z={:.2}",
                    st.phase,
                    pole_pos.x,
                    pole_pos.y,
                    floor_z,
                    stage_crowd_floor_z
                );
            } else {
                let mut hype_spike = false;
                if move_idx != st.last_pole_move_idx {
                    st.last_pole_move_idx = move_idx;
                    st.stage_hype = (st.stage_hype + 14).min(100);
                    hype_spike = true;
                }
                if outfit_stage > st.last_pole_outfit_stage {
                    st.stage_hype = (st.stage_hype + 24).min(100);
                    hype_spike = true;
                }
                st.last_pole_outfit_stage = outfit_stage;
                if hype_spike && st.crowd.iter().any(|c| c.arrived) {
                    queue_stage_make_it_rain_burst(&mut st, pole_pos, floor_z);
                }
            }

            // Maintain up to 4 real live male patrons on the lower club floor around the stage edge
            // (never climbing onto the stage!).
            st.crowd
                .retain(|c| c.ped != 0 && is_ped_live(c.ped) && !is_ped_dead_or_dying(c.ped));
            if st.crowd.len() < MAX_STAGE_CROWD && now.saturating_sub(st.last_patron_scan_ms) >= 900
            {
                st.last_patron_scan_ms = now;
                let watch_slots = compute_crowd_watch_slots(pole_pos, floor_z, stage_crowd_floor_z);
                if st.crowd.is_empty() {
                    tracing::info!(
                        "intimacy[club]: off-stage floor crowd slots (stage_z={:.2}, club_z={:.2}): ({:.1},{:.1},{:.2}) ({:.1},{:.1},{:.2}) ({:.1},{:.1},{:.2}) ({:.1},{:.1},{:.2})",
                        floor_z,
                        stage_crowd_floor_z,
                        watch_slots[0].x,
                        watch_slots[0].y,
                        watch_slots[0].z,
                        watch_slots[1].x,
                        watch_slots[1].y,
                        watch_slots[1].z,
                        watch_slots[2].x,
                        watch_slots[2].y,
                        watch_slots[2].z,
                        watch_slots[3].x,
                        watch_slots[3].y,
                        watch_slots[3].z,
                    );
                }
                let club_int = get_interior_at_coords(ppos);
                let mut found_new: Vec<(f32, usize)> = Vec::new();
                for_each_live_ped(player, |ped, pos, _| {
                    if ped == st.client_ped || is_ped_dead_or_dying(ped) {
                        return;
                    }
                    if ped_current_vehicle(ped).is_some() {
                        return;
                    }
                    if club_int != 0 && get_interior_at_coords(pos) != club_int {
                        return;
                    }
                    // Strictly lower main club floor patrons (never recruit peds on stage or 2nd floor).
                    if !is_patron_on_lower_floor(
                        pos.z,
                        st.active_stage_floor_z,
                        stage_crowd_floor_z,
                    ) {
                        return;
                    }
                    let d = pos.dist_2d(pole_pos);
                    if d > STAGE_CROWD_SCAN_RADIUS_M {
                        return;
                    }
                    if st.crowd.iter().any(|c| c.ped == ped)
                        || found_new.iter().any(|&(_, p)| p == ped)
                    {
                        return;
                    }
                    if is_ped_male_human(ped) {
                        found_new.push((d, ped));
                    }
                });
                found_new.sort_by(|a, b| a.0.total_cmp(&b.0));
                for &(_, ped) in &found_new {
                    let idx = st.crowd.len();
                    if idx >= MAX_STAGE_CROWD {
                        break;
                    }
                    st.crowd.push(CrowdPatron {
                        ped,
                        slot_pos: watch_slots[idx],
                        clip_idx: idx % CROWD_RAIN_CLIPS.len(),
                        configured: false,
                        arrived: false,
                        arrived_at_ms: 0,
                        anim_dict_requested: false,
                        anim_playing: false,
                        last_cmd_ms: 0,
                        next_clip_swap_ms: now.saturating_add(7_500 + (idx as u64) * 1_800),
                        next_bill_throw_ms: now.saturating_add(900 + (idx as u64) * 550),
                    });
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
                if st.crowd.len() != st.last_crowd_log_count {
                    st.last_crowd_log_count = st.crowd.len();
                    tracing::info!(
                        "intimacy[club]: live stage crowd count={} (real club patrons within {:.0}m)",
                        st.crowd.len(),
                        STAGE_CROWD_SCAN_RADIUS_M
                    );
                }
            }

            // Periodic individual thrown 3D dollar bills from each watching patron's right hand!
            let stage_target = Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.35);
            let mut throws_to_queue = Vec::new();
            for (idx, patron) in st.crowd.iter_mut().enumerate() {
                if patron.arrived && now >= patron.next_bill_throw_ms {
                    patron.next_bill_throw_ms = now.saturating_add(1_900 + ((idx as u64) * 350));
                    if let Some(hand) = patron_hand_throw_origin(patron.ped, stage_target) {
                        let rot = compute_cash_throw_rot_deg(hand, stage_target);
                        throws_to_queue.push((hand, rot));
                    }
                }
            }
            for (hand, rot) in throws_to_queue {
                queue_ptfx_burst(&mut st, FX_CASH_THROWN, hand, rot, 1.0);
            }

            // Periodic real Green Wallet cash tips ONLY when at least 1 real patron is watching!
            let watching = st.crowd.iter().filter(|c| c.arrived).count();
            if now >= st.next_tip_ms {
                st.next_tip_ms = now.saturating_add(5_500);
                if watching > 0 {
                    st.stage_hype = (st.stage_hype + 6).min(100);
                    let tip = compute_stage_tip_usd(st.stage_hype, watching, outfit_stage);
                    st.shift_tips_usd = st.shift_tips_usd.saturating_add(tip);
                    queue_stage_make_it_rain_burst(&mut st, pole_pos, floor_z);
                    queue_payout(&mut st, tip, "STAGE TIP", true);
                }
            }
            if !st.crowd.is_empty() || !st.ptfx_loaded {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        } else if st.was_pole_dancing {
            // Lucia stepped off the pole -> release crowd Make-It-Rain clips so real club patrons
            // remain on the floor ready to be invited for a Private Dance!
            st.was_pole_dancing = false;
            st.active_stage_floor_z = f32::NAN;
            release_crowd_inner(&mut st);
            set_desired_objective(
                &mut st,
                Some(
                    "Work the ~COLOR_MISSION_SIDE~stage pole~s~ for tips or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
                ),
            );
        }
    }
}

// ============================================================================
// Script-Thread Pump (Called Under `RVA_NATIVES_LOCK` Inside `undress::pump_under_natives_lock`)
// ============================================================================

fn handle_club_clockin_choice(now: u64, player: usize, ppos: Vec3) {
    if let Some(choice) = crate::ui::native_ui::take_club_clockin_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.phase == ClubPhase::ClockInModal {
                match choice {
                    KitchenChoice::Bikini | KitchenChoice::Nude => {
                        let outfit = if choice == KitchenChoice::Bikini {
                            ShiftOutfit::StageLingerie
                        } else {
                            ShiftOutfit::KeepCurrent
                        };
                        st.shift_outfit = outfit;
                        st.phase = ClubPhase::OnShiftFloor;
                        st.outside_since_ms = 0;
                        st.stage_hype = 25;
                        st.shift_tips_usd = 0;
                        st.shift_dances_usd = 0;
                        st.shift_dances_count = 0;
                        st.shift_vip_count = 0;
                        // Establish true baseline main club floor Z: use the venue's verified
                        // main-floor ped height when known (so clocking in on an elevated entryway
                        // step can NEVER poison `club_floor_z`), otherwise sample indoor male
                        // patrons broadly across the lower floor.
                        let venue_ref = st
                            .venue_idx
                            .and_then(|i| CLUB_VENUES.get(i))
                            .unwrap_or(&CLUB_VENUES[0]);
                        let mut male_zs: Vec<f32> = Vec::new();
                        if let Some(known_z) = venue_ref.main_floor_ped_z {
                            st.club_floor_z = known_z;
                        } else {
                            let club_int = get_interior_at_coords(ppos);
                            if club_int != 0 {
                                // Venues without a verified `main_floor_ped_z` must be able to see
                                // the whole main floor even when Lucia clocks in from a 2nd-floor
                                // VIP room or an elevated entryway; otherwise the median is taken
                                // from upper-floor patrons only and every stage dancer's `dz`
                                // falls out of the elevation band (NINE1NINE / Delights).
                                for_each_live_ped(player, |ped, pos, _| {
                                    let dz = pos.z - ppos.z;
                                    if !is_ped_dead_or_dying(ped)
                                        && ped_current_vehicle(ped).is_none()
                                        && is_ped_male_human(ped)
                                        && pos.dist_2d(ppos) <= 36.0
                                        && get_interior_at_coords(pos) == club_int
                                        && (-4.00..=1.50).contains(&dz)
                                    {
                                        male_zs.push(pos.z);
                                    }
                                });
                            }
                            st.club_floor_z = compute_club_floor_z(ppos.z, &male_zs);
                        }
                        st.active_stage_floor_z = f32::NAN;
                        st.active_crowd_floor_z = st.club_floor_z;
                        LOGGED_CLIMB_UNLOCK.store(false, Ordering::Relaxed);
                        LOGGED_LEDGE_UNLOCK.store(false, Ordering::Relaxed);
                        LOGGED_PUSHOUT_UNLOCK.store(false, Ordering::Relaxed);
                        st.logged_first_ptfx = false;
                        st.dismissed_peds.clear();
                        st.last_stage_sweep_ms = 0;
                        st.last_trespass_refresh_ms = now;
                        st.pending_disable_trespass = false;
                        st.pending_enable_trespass = true;
                        let venue_id = st
                            .venue_idx
                            .and_then(|i| CLUB_VENUES.get(i))
                            .map_or("jack_of_hearts", |v| v.id);
                        st.stage_mode_prompt_pending = false;
                        match venue_stage_mode(venue_id) {
                            VenueStageMode::AskPlayer => {
                                // Defer the sweep until she picks "My Stage (Clear Stage)".
                                st.clear_stage_dancers = false;
                                st.stage_mode_prompt_pending = true;
                            }
                            VenueStageMode::AlwaysWithColleagues => {
                                st.clear_stage_dancers = false;
                            }
                            VenueStageMode::AlwaysSolo => {
                                st.clear_stage_dancers = true;
                                st.pending_stage_sweep = true;
                                st.pending_stage_sweep_initial = true;
                            }
                        }
                        if let Ok(mut poles) = CAPTURED_STAGE_POLES.lock() {
                            poles.clear();
                            if let Some(venue) = st.venue_idx.and_then(|i| CLUB_VENUES.get(i)) {
                                poles.extend_from_slice(venue.stage_poles);
                            }
                        }
                        ON_SHIFT_FLAG.store(true, Ordering::Release);
                        // Entry point of the club shift clothing flow: capture Lucia's current
                        // Modmee outfit before any stage/strip changes take place.
                        crate::people::outfit_scope::enter(
                            player,
                            crate::people::outfit_scope::OutfitScopeKind::ClubShift,
                        );
                        crate::vise::set_club_stage_unlock(true);
                        clear_player_jump_climb_ped_flags(player);
                        if outfit == ShiftOutfit::StageLingerie {
                            undress::request_preload_mandy_files(player);
                            undress::request_strip(player, StripLevel::StageLingerie, true);
                        }
                        let vname = st
                            .venue_idx
                            .and_then(|i| CLUB_VENUES.get(i))
                            .map_or("The Jack of Hearts", |v| v.name);
                        set_desired_objective(
                            &mut st,
                            Some(
                                "Jump onto the ~COLOR_MISSION_SIDE~stage~s~ to work the pole for tips, or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
                            ),
                        );
                        undress::request_toast(
                        "SHIFT STARTED",
                        &crate::vise::i18n::translate("Clocked in at {venue}! Jump up on stage to work the poles, or approach a guy for a private dance.")
                            .replace("{venue}", crate::vise::i18n::translate(vname)),
                        4.5,
                    );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                        tracing::info!(
                            "intimacy[club]: clocked in at '{vname}' (outfit={outfit:?}, floor_z={:.2} from {} male samples, ppos_z={:.2}, stage_unlock=ON)",
                            st.club_floor_z,
                            male_zs.len(),
                            ppos.z
                        );
                    }
                    KitchenChoice::Decline => {
                        st.phase = ClubPhase::OffShift;
                        tracing::info!("intimacy[club]: declined clock-in modal");
                    }
                }
            }
        }
    }
}

fn handle_club_stage_mode_prompt() {
    if STATE.lock().is_ok_and(|st| st.stage_mode_prompt_pending)
        && !crate::ui::native_ui::is_modal_open()
    {
        crate::ui::native_ui::open_club_stage_mode_modal(true);
    }
    if let Some(choice) = crate::ui::native_ui::take_club_stage_mode_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.stage_mode_prompt_pending {
                st.stage_mode_prompt_pending = false;
                match choice {
                    KitchenChoice::Bikini => {
                        st.clear_stage_dancers = true;
                        st.pending_stage_sweep = true;
                        st.pending_stage_sweep_initial = true;
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                        tracing::info!(
                            "intimacy[club]: stage mode = my stage (clear stage), venue={:?}",
                            st.venue_idx
                        );
                    }
                    KitchenChoice::Decline => {
                        st.clear_stage_dancers = false;
                        tracing::info!(
                            "intimacy[club]: stage mode = with colleagues (keep stage dancers), venue={:?}",
                            st.venue_idx
                        );
                    }
                    KitchenChoice::Nude => {}
                }
            }
        }
    }
}

fn handle_club_shift_swap_choice() {
    if let Some(choice) = crate::ui::native_ui::take_club_shift_swap_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.phase == ClubPhase::OfferModal {
                if let Some(swap) = st.pending_shift_swap.take() {
                    match choice {
                        KitchenChoice::Bikini => {
                            st.pending_shift_swap = Some(swap);
                            st.phase = ClubPhase::OnShiftFloor;
                            HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            tracing::info!(
                                "intimacy[club]: confirmed shift swap with ped={:#x} dance={:?}",
                                swap.ped,
                                swap.dance
                            );
                        }
                        KitchenChoice::Nude => {
                            let duet_ok = st
                                .venue_idx
                                .and_then(|i| CLUB_VENUES.get(i))
                                .is_some_and(|v| duet::has_duet_routine(v.id, swap.spot));
                            if duet_ok {
                                st.pending_duet = Some(swap);
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                                tracing::info!(
                                    "intimacy[club]: confirmed dance together with ped={:#x} dance={:?}",
                                    swap.ped,
                                    swap.dance
                                );
                            } else {
                                tracing::info!(
                                    "intimacy[club]: ignored unavailable duet choice for ped={:#x} dance={:?}",
                                    swap.ped,
                                    swap.dance
                                );
                            }
                            st.phase = ClubPhase::OnShiftFloor;
                        }
                        KitchenChoice::Decline => {
                            st.pending_shift_swap = None;
                            st.phase = ClubPhase::OnShiftFloor;
                            tracing::info!(
                                "intimacy[club]: declined shift swap with ped={:#x}",
                                swap.ped
                            );
                        }
                    }
                }
            }
        }
    }
}

fn handle_club_offer_choice(now: u64, player: usize, ppos: Vec3) {
    if let Some(choice) = crate::ui::native_ui::take_club_offer_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.phase == ClubPhase::OfferModal {
                let venue = st
                    .venue_idx
                    .and_then(|i| CLUB_VENUES.get(i))
                    .unwrap_or(&CLUB_VENUES[0]);
                match choice {
                    KitchenChoice::Bikini | KitchenChoice::Nude => {
                        let vip_upfront = choice == KitchenChoice::Nude;
                        let ped = st.client_ped;
                        if ped != 0 && is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
                            let already_in_booth = st.pre_booth_return.is_some();
                            let chosen: Option<(&'static str, FurnitureTarget)> =
                                if already_in_booth {
                                    st.active_vip_seat.map(|s| {
                                        let lbl = if st.active_vip_booth_label.is_empty() {
                                            "VIP Booth"
                                        } else {
                                            st.active_vip_booth_label
                                        };
                                        (lbl, s)
                                    })
                                } else if !venue.vip_booths.is_empty() {
                                    // Strictly use verified MLO private VIP booths for this venue
                                    // (zero fallback to random ground-floor or backstage couches).
                                    let candidates: Vec<(&'static str, FurnitureTarget)> = venue
                                        .vip_booths
                                        .iter()
                                        .map(|b| {
                                            (
                                                b.label,
                                                furniture::build_verified_club_booth_target(
                                                    b.seat_pos,
                                                    b.floor_z,
                                                    b.surface_z,
                                                    b.heading_rad,
                                                    ppos,
                                                ),
                                            )
                                        })
                                        .collect();
                                    let counts: Vec<usize> = candidates
                                        .iter()
                                        .map(|(_, s)| count_ambient_peds_near_seat(player, ped, s))
                                        .collect();
                                    pick_best_venue_vip_booth(&candidates, &counts)
                                } else {
                                    let seats = furniture::scan_club_vip_seats(
                                        ppos,
                                        VIP_BOOTH_SCAN_RADIUS_M,
                                        st.club_floor_z,
                                    );
                                    let counts: Vec<usize> = seats
                                        .iter()
                                        .map(|s| count_ambient_peds_near_seat(player, ped, s))
                                        .collect();
                                    pick_best_private_vip_booth_seat(
                                        &seats,
                                        st.club_floor_z,
                                        &counts,
                                    )
                                    .map(|s| ("Scanned VIP Seat", s))
                                };
                            if let Some((booth_label, seat)) = chosen {
                                if !already_in_booth {
                                    let return_spot = (ppos, entity_yaw(player));
                                    st.pre_booth_return = Some(return_spot);
                                    st.booth_return_backup = Some(return_spot);
                                }
                                st.active_vip_seat = Some(seat);
                                st.active_vip_booth_label = booth_label;
                                st.client_agreed_vip_upfront = vip_upfront;
                                st.client_configured = false;
                                st.client_entered_phase_ms = now;
                                st.private_dance_outfit = undress::worn_pieces(player);
                                st.last_client_cmd_ms = 0;
                                st.phase = ClubPhase::EnteringVipBooth;
                                st.booth_fade_stage = BoothFadeStage::NeedFadeOut;
                                st.booth_fade_stage_ms = now;
                                set_desired_prompts(&mut st, None, None, None);
                                set_desired_objective(&mut st, None);
                                undress::set_protected_escort_entities(ped, 0);
                                undress::clear_ped_nude_profile(ped);
                                undress::request_preload_male_files(ped);

                                let offer_desc = if vip_upfront {
                                    format!("VIP Happy Ending (${})", venue.vip_happy_ending_usd)
                                } else {
                                    format!("Lap Dance (${})", venue.lap_dance_usd)
                                };
                                tracing::info!(
                                    "intimacy[club]: patron ped={ped:#x} accepted '{offer_desc}' -> EnteringVipBooth (fade-to-black) booth='{booth_label}' kind={:?} anchor=({:.2},{:.2},{:.2}) floor_z={:.2} surf_z={:.2} yaw={:.2} return={:?}",
                                    seat.kind,
                                    seat.anchor_pos.x,
                                    seat.anchor_pos.y,
                                    seat.anchor_pos.z,
                                    seat.floor_z,
                                    seat.surface_z,
                                    seat.anchor_yaw,
                                    st.pre_booth_return
                                );
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            } else {
                                tracing::warn!(
                                    "intimacy[club]: no real private VIP booth seat found within {:.0}m -> aborting offer cleanly",
                                    VIP_BOOTH_SCAN_RADIUS_M
                                );
                                undress::request_toast(
                                    "VIP BOOTH",
                                    "No private VIP booth seat found nearby right now.",
                                    3.5,
                                );
                                release_client_inner(&mut st, false, now);
                                st.phase = ClubPhase::OnShiftFloor;
                            }
                        } else if st.pre_booth_return.is_some() {
                            st.client_ped = 0;
                            st.phase = ClubPhase::InVipBoothIdle;
                        } else {
                            release_client_inner(&mut st, false, now);
                            st.phase = ClubPhase::OnShiftFloor;
                        }
                    }
                    KitchenChoice::Decline => {
                        if st.pre_booth_return.is_some() {
                            st.phase = ClubPhase::InVipBoothIdle;
                            tracing::info!(
                                "intimacy[club]: cancelled repeat private dance offer (staying in booth)"
                            );
                        } else {
                            release_client_inner(&mut st, true, now);
                            st.phase = ClubPhase::OnShiftFloor;
                            tracing::info!("intimacy[club]: cancelled private dance offer");
                        }
                    }
                }
            }
        }
    }
}

fn handle_club_upsell_choice(now: u64, player: usize) {
    if let Some(choice) = crate::ui::native_ui::take_club_upsell_choice() {
        let mut mark_apt_upsell = false;
        let mut rejoin_apt_client = false;
        if let Ok(mut st) = STATE.lock() {
            if st.phase == ClubPhase::UpsellModal {
                match choice {
                    KitchenChoice::Bikini => {
                        // Accept: Seamless VISF VIP Happy Ending right on this chair/sofa!
                        if let Some(seat) = st.active_vip_seat {
                            let cped = st.client_ped;
                            if cped != 0 && is_ped_live(cped) {
                                stop_lap_dance_locks_inner(&mut st, player, false);
                                st.pending_launch_visf = Some((cped, seat));
                                if st.apt_lap_mode {
                                    mark_apt_upsell = true;
                                }
                                tracing::info!(
                                    "intimacy[club]: mid-dance VIP Happy Ending accepted (apt_lap={}) -> queuing seamless VISF handoff on {:?} ent={:#x}",
                                    st.apt_lap_mode,
                                    seat.kind,
                                    seat.entity
                                );
                            } else {
                                stop_lap_dance_locks_inner(&mut st, player, true);
                                if st.apt_lap_mode {
                                    st.apt_lap_mode = false;
                                    st.client_ped = 0;
                                    st.active_vip_seat = None;
                                    st.phase = ClubPhase::OffShift;
                                    LAP_DANCING_FAST.store(false, Ordering::Release);
                                    set_desired_objective(&mut st, None);
                                    set_desired_prompts(&mut st, None, None, None);
                                    set_owns_prompts(false);
                                    rejoin_apt_client = true;
                                } else if st.pre_booth_return.is_some() {
                                    st.client_ped = 0;
                                    st.phase = ClubPhase::InVipBoothIdle;
                                    LAP_DANCING_FAST.store(false, Ordering::Release);
                                    set_desired_objective(
                                        &mut st,
                                        Some(
                                            "You're in the ~COLOR_MISSION_SIDE~private VIP booth~s~. ~COLOR_MISSION_SIDE~Leave the booth~s~ and return to the club floor.",
                                        ),
                                    );
                                } else {
                                    release_client_inner(&mut st, false, now);
                                    st.phase = ClubPhase::OnShiftFloor;
                                    LAP_DANCING_FAST.store(false, Ordering::Release);
                                }
                            }
                        } else {
                            st.phase = ClubPhase::LapDancing;
                        }
                    }
                    KitchenChoice::Nude => {
                        if undress::outfit_transition_busy(player) {
                            tracing::info!(
                                "intimacy[club]: ignored outfit transition while clothing request is pending ped={player:#x}"
                            );
                            st.phase = ClubPhase::LapDancing;
                        } else {
                            // Option: Strip / Tease layer mid-dance!
                            st.lap_strip = match st.lap_strip {
                                LapStripStage::ShiftOutfit => LapStripStage::TopOff,
                                LapStripStage::TopOff => LapStripStage::FullNude,
                                LapStripStage::FullNude => LapStripStage::ShiftOutfit,
                            };
                            match st.lap_strip {
                                LapStripStage::TopOff => {
                                    undress::request_strip(player, StripLevel::Top, true);
                                    undress::request_toast("VIP TEASE", "Top removed!", 2.5);
                                }
                                LapStripStage::FullNude => {
                                    undress::request_strip(player, StripLevel::Full, true);
                                    undress::request_toast("VIP TEASE", "Fully nude!", 2.5);
                                }
                                LapStripStage::ShiftOutfit => {
                                    if !st.private_dance_outfit.is_empty() {
                                        undress::request_restore_outfit_snapshot(
                                            player,
                                            &st.private_dance_outfit,
                                        );
                                    } else if st.shift_outfit == ShiftOutfit::StageLingerie {
                                        undress::request_strip(
                                            player,
                                            StripLevel::StageLingerie,
                                            true,
                                        );
                                    } else {
                                        undress::request_restore_ped(player);
                                    }
                                    st.pending_reapply_shift_outfit_at_ms = 0;
                                    undress::request_toast(
                                        "VIP TEASE",
                                        if st.apt_lap_mode {
                                            "Outfit restored"
                                        } else {
                                            "Stage outfit restored"
                                        },
                                        2.5,
                                    );
                                }
                            }
                            st.phase = ClubPhase::LapDancing;
                        }
                    }
                    KitchenChoice::Decline => {
                        st.phase = ClubPhase::LapDancing;
                    }
                }
            }
        }
        if mark_apt_upsell {
            crate::interaction::companion::mark_apt_lap_upsell_scene_pending();
        }
        if rejoin_apt_client {
            crate::interaction::companion::request_rejoin_paying_client_group();
        }
    }
}

fn launch_pending_visf_vip_scene(now: u64) -> bool {
    let visf_req = STATE
        .lock()
        .ok()
        .and_then(|mut s| s.pending_launch_visf.take());
    if let Some((cped, seat)) = visf_req {
        if crate::start_escort_scene(cped, 0, true, Some(seat)) {
            if let Ok(mut st) = STATE.lock() {
                st.phase = ClubPhase::InVisfVipScene;
                LAP_DANCING_FAST.store(false, Ordering::Release);
                st.client_entered_phase_ms = now;
                set_desired_objective(&mut st, None);
                set_desired_prompts(&mut st, None, None, None);
                set_owns_prompts(false);
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            return true;
        } else {
            tracing::warn!(
                "intimacy[club]: start_escort_scene failed on VIP booth seat -> restoring visibility"
            );
            let mut rejoin_apt = false;
            if let Ok(mut st) = STATE.lock() {
                if st.screen_faded_by_us {
                    st.pending_force_fade_in = true;
                }
                st.booth_fade_stage = BoothFadeStage::Done;
                LAP_DANCING_FAST.store(false, Ordering::Release);
                if st.apt_lap_mode {
                    st.apt_lap_mode = false;
                    st.client_ped = 0;
                    st.active_vip_seat = None;
                    st.phase = ClubPhase::OffShift;
                    set_desired_objective(&mut st, None);
                    set_desired_prompts(&mut st, None, None, None);
                    set_owns_prompts(false);
                    rejoin_apt = true;
                } else {
                    st.phase = if st.pre_booth_return.is_some() {
                        ClubPhase::InVipBoothIdle
                    } else {
                        ClubPhase::OnShiftFloor
                    };
                }
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            if rejoin_apt {
                crate::interaction::companion::request_rejoin_paying_client_group();
            }
        }
    }
    false
}

enum ClubTickAction {
    None,
    Return,
    StartStageDance {
        player: usize,
        title: &'static str,
        start_idx: usize,
        log_walk_in: Option<Vec3>,
    },
    StartNearbyPoleDance,
    NextSwapDance,
    StopSwapDance,
    RejoinPayingClientGroup,
    FinishAptLapDance {
        rate: u32,
        already_paid: bool,
        cname: &'static str,
        elapsed: u64,
    },
}

fn run_club_tick_action(action: ClubTickAction) {
    match action {
        ClubTickAction::None | ClubTickAction::Return => {}
        ClubTickAction::StartStageDance {
            player,
            title,
            start_idx,
            log_walk_in,
        } => {
            let ok = crate::interaction::escort::request_start_club_stage_dance(
                player, title, start_idx,
            );
            if let Some(ppos) = log_walk_in {
                tracing::info!(
                    "intimacy[club]: started walk-in '{}' stage dance at ({:.2},{:.2},{:.2}) style_idx={} ok={}",
                    title,
                    ppos.x,
                    ppos.y,
                    ppos.z,
                    start_idx,
                    ok
                );
            }
        }
        ClubTickAction::StartNearbyPoleDance => {
            let _ = crate::interaction::escort::request_start_nearby_pole_dance();
        }
        ClubTickAction::NextSwapDance => {
            let _ = crate::interaction::escort::request_next_dance_move();
        }
        ClubTickAction::StopSwapDance => {
            crate::interaction::escort::request_abort("club shift-swap dance stopped");
        }
        ClubTickAction::RejoinPayingClientGroup => {
            crate::interaction::companion::request_rejoin_paying_client_group();
        }
        ClubTickAction::FinishAptLapDance {
            rate,
            already_paid,
            cname,
            elapsed,
        } => {
            if elapsed >= 2_000 && !already_paid {
                crate::interaction::companion::credit_paying_client_cash(
                    rate,
                    "LAP DANCE PAYOUT",
                    false,
                    true,
                    false,
                );
                tracing::info!(
                    "intimacy[incall-lap]: finished apartment lap dance for '{cname}' ({elapsed}ms) -> crediting +${rate}"
                );
            } else {
                tracing::info!(
                    "intimacy[incall-lap]: finished apartment lap dance for '{cname}' ({elapsed}ms, already_paid={already_paid})"
                );
            }
            crate::interaction::companion::request_rejoin_paying_client_group();
        }
    }
}

fn tick_club_entering_nine1_nine_stage(mut st: &mut StripClubState) -> ClubTickAction {
    set_desired_prompts(&mut st, None, None, None);
    ClubTickAction::None
}

fn tick_club_on_nine1_nine_stage(
    mut st: &mut StripClubState,
    now: u64,
    player: usize,
    p_cancel: bool,
    escort_active: bool,
) -> ClubTickAction {
    if !escort_active {
        set_owns_prompts(false);
        crate::ui::prompt::reset_escort_latches();
        let title = st.stage_dance_title;
        let start_idx = st.stage_dance_start_idx;
        return ClubTickAction::StartStageDance {
            player,
            title,
            start_idx,
            log_walk_in: None,
        };
    } else if p_cancel {
        st.phase = ClubPhase::LeavingNine1NineStage;
        st.booth_fade_stage = BoothFadeStage::NeedFadeOut;
        st.booth_fade_stage_ms = now;

        set_desired_prompts(&mut st, None, None, None);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    } else {
        set_desired_prompts(&mut st, None, None, Some("Return to Floor"));
    }
    ClubTickAction::None
}

fn tick_club_off_shift(
    mut st: &mut StripClubState,
    p_primary: bool,
    p_secondary: bool,
    near_pole: bool,
    venue: &ClubVenue,
) -> ClubTickAction {
    if near_pole {
        // Clock in is always the primary F/Y action, even at a pole; pole dancing is X/G.
        if p_primary {
            st.phase = ClubPhase::ClockInModal;
            crate::ui::native_ui::open_club_clockin_modal(venue.name);
        } else if p_secondary {
            set_owns_prompts(false);
            crate::ui::prompt::reset_escort_latches();
            return ClubTickAction::StartNearbyPoleDance;
        }
        set_desired_prompts(
            &mut st,
            Some("Clock In (Strip Club)"),
            Some("Dance on Pole"),
            None,
        );
    } else {
        if p_primary {
            st.phase = ClubPhase::ClockInModal;
            crate::ui::native_ui::open_club_clockin_modal(venue.name);
        }
        let clockin_prompt = match venue.id {
            "delights_cabaret" => "Clock In at Delights Cabaret",
            "nine1nine" => "Clock In at NINE1NINE",
            _ => "Clock In at Jack of Hearts",
        };

        set_desired_prompts(&mut st, Some(clockin_prompt), None, None);
    }
    ClubTickAction::None
}

fn tick_club_clock_in_modal(mut st: &mut StripClubState) -> ClubTickAction {
    set_desired_prompts(&mut st, None, None, None);
    ClubTickAction::None
}

/// Native strip-club dance control layout (Jack of Hearts / Delights), matching the vanilla
/// dance prompt: `Y` next routine, `X` strip / restore outfit, `B` stop dancing.
/// `Clock Out` is NOT offered mid-dance — Lucia must stop dancing first, then clock out
/// from the on-shift floor (same two-stage design as `lucia_stage::on_stage`).
fn dance_prompt_labels(next_label: &'static str) -> (&'static str, &'static str, &'static str) {
    (next_label, "Strip / Restore Outfit", "Stop Dancing")
}

fn next_dance_strip_stage(stage: LapStripStage) -> LapStripStage {
    match stage {
        LapStripStage::ShiftOutfit => LapStripStage::TopOff,
        LapStripStage::TopOff => LapStripStage::FullNude,
        LapStripStage::FullNude => LapStripStage::ShiftOutfit,
    }
}

/// `Strip / Restore Outfit` during a shift-swap or cage duet dance. Cycles the stage outfit
/// -> topless -> fully nude -> stage outfit, mirroring `lucia_stage::cycle_outfit`.
fn cycle_dance_outfit(st: &mut StripClubState, player: usize) {
    if undress::outfit_transition_busy(player) {
        tracing::info!(
            "intimacy[club]: ignored dance outfit transition while clothing request is pending ped={player:#x}"
        );
        return;
    }
    // A deferred scene-exit / shift-outfit re-apply must never overwrite the state we are about
    // to strip into; cancel it before dispatching the new clothing request.
    st.pending_reapply_shift_outfit_at_ms = 0;
    st.dance_strip = next_dance_strip_stage(st.dance_strip);
    match st.dance_strip {
        LapStripStage::TopOff => {
            undress::request_strip(player, StripLevel::Top, true);
            undress::request_toast("OUTFIT", "Top removed", 2.5);
        }
        LapStripStage::FullNude => {
            undress::request_strip(player, StripLevel::Full, true);
            undress::request_toast("OUTFIT", "Full nude", 2.5);
        }
        LapStripStage::ShiftOutfit => {
            if st.shift_outfit == ShiftOutfit::StageLingerie {
                crate::people::outfit_scope::enter(
                    player,
                    crate::people::outfit_scope::OutfitScopeKind::ClubShift,
                );
                undress::request_strip(player, StripLevel::StageLingerie, true);
                undress::request_toast("OUTFIT", "Stage outfit restored", 2.5);
            } else {
                undress::request_restore_ped(player);
                undress::request_toast("OUTFIT", "Outfit restored", 2.5);
            }
        }
    }
}

fn tick_club_on_shift_floor(
    mut st: &mut StripClubState,
    now: u64,
    player: usize,
    ppos: Vec3,
    p_primary: bool,
    p_secondary: bool,
    p_cancel: bool,
    near_pole: bool,
    venue: &ClubVenue,
    stage_spec: Option<&'static ClubStageDanceSpec>,
    near_stage_dance_ground: bool,
) -> ClubTickAction {
    // During a paired "Dance Together" routine, expose the native dance prompts:
    // "Next Dance" / "Next Cage Dance", "Strip / Restore Outfit" and "Stop Dancing".
    // "Clock Out" only appears after stopping, on the idle on-shift floor.
    // The actual teardown runs on the script thread under RVA_NATIVES_LOCK via
    // `RESTORE_SWAP_REQUESTED` -> `pump_restore_swapped_dancer_locked` -> `end_duet_locked`.
    if let Some(d) = st
        .duet_partner
        .filter(|_| !RESTORE_SWAP_REQUESTED.load(Ordering::Acquire))
    {
        let next_label = if d.layout.kind == duet::DuetKind::Cage {
            "Next Cage Dance"
        } else {
            "Next Dance"
        };
        let (primary, secondary, cancel) = dance_prompt_labels(next_label);
        set_desired_prompts(&mut st, Some(primary), Some(secondary), Some(cancel));
        if p_primary {
            let count = duet::duet_moves(d.layout);
            if !st.duet_loading {
                let (dict_a, dict_b, clip, _, _) = duet::duet_move(d.layout, st.duet_move_idx);
                unsafe {
                    stop_anim_task_locked(player, dict_a, clip, 0.35);
                    stop_anim_task_locked(d.ped, dict_b, clip, 0.35);
                }
            }
            st.duet_move_idx = (st.duet_move_idx + 1) % count;
            st.duet_loading = true;
            st.duet_move_ms = now;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        if p_secondary {
            cycle_dance_outfit(&mut st, player);
            return ClubTickAction::None;
        }
        if p_cancel {
            set_desired_prompts(&mut st, None, None, None);
            RESTORE_SWAP_REQUESTED.store(true, Ordering::Release);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::info!(
                "intimacy[club]: stopped duet with ped={:#x} (staying on shift)",
                d.ped
            );
            return ClubTickAction::Return;
        }
        return ClubTickAction::None;
    }
    // A solo shift-swap dance (pole / stage floor / cage) uses the exact same two-stage
    // controls as the duet: `Strip / Restore Outfit` + `Stop Dancing` while dancing,
    // and only after stopping does the idle floor offer `Clock Out`.
    if st.swapped_out_dancer.is_some() && !RESTORE_SWAP_REQUESTED.load(Ordering::Acquire) {
        let (primary, secondary, cancel) = dance_prompt_labels("Next Dance");
        set_desired_prompts(&mut st, Some(primary), Some(secondary), Some(cancel));
        if p_primary {
            return ClubTickAction::NextSwapDance;
        }
        if p_secondary {
            cycle_dance_outfit(&mut st, player);
            return ClubTickAction::None;
        }
        if p_cancel {
            set_desired_prompts(&mut st, None, None, None);
            RESTORE_SWAP_REQUESTED.store(true, Ordering::Release);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::info!("intimacy[club]: stopped shift-swap dance (staying on shift)");
            return ClubTickAction::StopSwapDance;
        }
        return ClubTickAction::None;
    }
    let invite_trigger = crate::interaction::target::consume_entry(
        crate::interaction::target::TargetedOwner::ClubPrivateDance,
    );
    if st.target_prompt_visible
        && st.target_lock_held
        && !crate::ui::native_ui::is_modal_open()
        && invite_trigger
        && is_ped_live(st.target_ped)
        && !is_ped_dead_or_dying(st.target_ped)
        && entity_handle(st.target_ped) == Some(st.target_handle)
        && entity_world_pos(st.target_ped)
            .zip(entity_world_pos(player))
            .is_some_and(|(target_pos, player_pos)| {
                let dist = player_pos.dist_2d(target_pos);
                dist >= 0.35
                    && dist <= PATRON_OFFER_RANGE_M
                    && (player_pos.z - target_pos.z).abs() <= 1.8
                    && !st
                        .declined_patrons
                        .iter()
                        .any(|&(ped, until)| ped == st.target_ped && now < until)
            })
    {
        if is_ped_female_human(st.target_ped) && !st.clear_stage_dancers {
            let tpos = entity_world_pos(st.target_ped).unwrap_or(ppos);
            let captured = captured_dancers::identify_live(venue.id, st.target_ped, tpos);
            let swap = PendingShiftSwap {
                ped: st.target_ped,
                handle: st.target_handle,
                spot: captured.map_or(tpos, |d| d.stage_stand),
                yaw: captured.map_or_else(|| entity_yaw(st.target_ped), |d| d.stage_yaw),
                dance: captured.map_or_else(|| shift_swap_dance_for(venue.id, tpos), |d| d.dance()),
                pole: captured.and_then(|d| d.pole),
            };
            let duet = duet::has_duet_routine(venue.id, swap.spot);
            st.pending_shift_swap = Some(swap);
            st.target_ped = 0;
            st.target_handle = 0;
            st.target_prompt_visible = false;
            TARGETED_INVITE_OWNED.store(false, Ordering::Release);
            crate::interaction::target::release_entry(
                crate::interaction::target::TargetedOwner::ClubPrivateDance,
            );
            crate::ui::prompt::reset_escort_latches();
            if duet {
                // Only slots with an authored paired routine need the secondary "Dance Together /
                // Swap Shift" choice. Otherwise Y already means "Swap Shift with Her", so execute
                // the swap directly with no follow-up menu.
                st.phase = ClubPhase::OfferModal;
                crate::ui::native_ui::open_club_shift_swap_modal();
            } else {
                st.phase = ClubPhase::OnShiftFloor;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            set_desired_prompts(&mut st, None, None, None);
            tracing::info!(
                "intimacy[club]: locked female colleague ped={:#x} pos=({:.2},{:.2},{:.2}) slot={:?} offered shift swap (dance={:?} duet={} direct={})",
                swap.ped,
                tpos.x,
                tpos.y,
                tpos.z,
                captured.map(|d| d.id),
                swap.dance,
                duet,
                !duet
            );
            return ClubTickAction::Return;
        }
        if is_ped_male_human(st.target_ped) && ped_current_vehicle(st.target_ped).is_none() {
            st.client_ped = st.target_ped;
            st.client_configured = false;
            st.phase = ClubPhase::OfferModal;
            st.target_ped = 0;
            st.target_handle = 0;
            st.target_prompt_visible = false;
            TARGETED_INVITE_OWNED.store(false, Ordering::Release);
            crate::interaction::target::release_entry(
                crate::interaction::target::TargetedOwner::ClubPrivateDance,
            );
            crate::ui::prompt::reset_escort_latches();
            crate::ui::native_ui::open_club_offer_modal(
                venue.lap_dance_usd,
                venue.vip_happy_ending_usd,
            );
            set_desired_prompts(&mut st, None, None, None);
            tracing::info!(
                "intimacy[club]: locked male target ped={:#x} invited for a private dance",
                st.client_ped
            );
            return ClubTickAction::Return;
        }
    }

    if p_cancel {
        clock_out_inner(&mut st, Some(player), "player clocked out", true, now);
        return ClubTickAction::Return;
    }
    // Stage Dance Prompt (non-pole stage rotation): the verified NINE1NINE platform
    // or Delights' walk-in cage area, both resolved from static coordinates.
    // NINE1NINE keeps its central elevated-stage teleport entry even in with-colleagues
    // mode, since that platform is unreachable on foot.
    if let Some(spec) = stage_spec.filter(|spec| {
        near_stage_dance_ground
            && stage_dance_prompt_allowed(venue.id, spec, st.clear_stage_dancers)
    }) {
        if p_primary
            && st.pre_stage_return.is_none()
            && st.pre_booth_return.is_none()
            && st.booth_fade_stage == BoothFadeStage::Done
            && !st.screen_faded_by_us
        {
            let start_idx = spec
                .start_style
                .and_then(crate::interaction::escort::stage_dance_style_index)
                .unwrap_or(0);

            if spec.walk_in {
                // The cage is a normal walk-in area: no fade, no teleport, no phase
                // change. Lucia simply starts the stage rotation where she stands.
                set_owns_prompts(false);
                crate::ui::prompt::reset_escort_latches();
                return ClubTickAction::StartStageDance {
                    player,
                    title: spec.toast_title,
                    start_idx,
                    log_walk_in: Some(ppos),
                };
            }

            st.pre_stage_return = Some((ppos, entity_yaw(player)));
            st.stage_dance_dest = Some((spec.fixed_pos, spec.fixed_yaw_rad));
            st.stage_dance_title = spec.toast_title;
            st.stage_dance_start_idx = start_idx;
            st.phase = ClubPhase::EnteringNine1NineStage;
            st.booth_fade_stage = BoothFadeStage::NeedFadeOut;
            st.booth_fade_stage_ms = now;

            crate::ui::prompt::reset_escort_latches();
            set_desired_prompts(&mut st, None, None, None);
            tracing::info!(
                "intimacy[club]: entering '{}' stage dance dest={:?} style_idx={}",
                spec.toast_title,
                st.stage_dance_dest,
                st.stage_dance_start_idx
            );
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            return ClubTickAction::Return;
        }

        set_desired_prompts(&mut st, Some(spec.prompt_label), None, Some("Clock Out"));
    } else if st.clear_stage_dancers && near_pole {
        if p_primary {
            set_owns_prompts(false);
            crate::ui::prompt::reset_escort_latches();
            return ClubTickAction::StartNearbyPoleDance;
        }
        set_desired_prompts(
            &mut st,
            Some("Perform on Stage Pole"),
            None,
            Some("Clock Out"),
        );
    } else {
        set_desired_prompts(&mut st, None, None, Some("Clock Out"));
    }
    ClubTickAction::None
}

fn tick_club_in_vip_booth_idle(
    mut st: &mut StripClubState,
    now: u64,
    player: usize,
    p_primary: bool,
    p_secondary: bool,
    p_cancel: bool,
    venue: &ClubVenue,
) -> ClubTickAction {
    if p_cancel {
        match booth_cancel_action(st.pre_booth_return.is_some() || st.booth_return_backup.is_some())
        {
            BoothCancelAction::ExitThenClockOut => {
                begin_booth_exit(&mut st, now, true);
                tracing::info!(
                    "intimacy[club]: Lucia chose Clock Out from VIP booth -> LeavingVipBooth before clock-out"
                );
            }
            BoothCancelAction::ClockOutNow => {
                clock_out_inner(
                    &mut st,
                    Some(player),
                    "player clocked out from VIP booth",
                    true,
                    now,
                );
            }
        }
        return ClubTickAction::Return;
    }
    if p_primary {
        if st.pre_booth_return.is_some() {
            begin_booth_exit(&mut st, now, false);
            tracing::info!(
                "intimacy[club]: Lucia chose Leave Private Booth -> LeavingVipBooth (fade-to-black)"
            );
        } else {
            release_client_inner(&mut st, true, now);
            st.phase = ClubPhase::OnShiftFloor;
            set_desired_objective(
                &mut st,
                Some(
                    "Work the ~COLOR_MISSION_SIDE~stage pole~s~ for tips or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
                ),
            );
        }
        return ClubTickAction::Return;
    }
    let can_repeat = st.client_ped != 0
        && is_ped_live(st.client_ped)
        && !is_ped_dead_or_dying(st.client_ped)
        && st.active_vip_seat.is_some();
    if can_repeat && p_secondary {
        st.phase = ClubPhase::OfferModal;
        crate::ui::native_ui::open_club_offer_modal(
            venue.lap_dance_usd,
            venue.vip_happy_ending_usd,
        );
        set_desired_prompts(&mut st, None, None, None);
        return ClubTickAction::Return;
    }
    set_desired_prompts(
        &mut st,
        Some("Leave Private Booth"),
        can_repeat.then_some("Another Private Dance"),
        Some("Clock Out"),
    );
    ClubTickAction::None
}

fn tick_club_lap_dancing(
    mut st: &mut StripClubState,
    now: u64,
    player: usize,
    p_primary: bool,
    p_secondary: bool,
    p_cancel: bool,
    venue: &ClubVenue,
) -> ClubTickAction {
    let cped = st.client_ped;
    if cped == 0 || !is_ped_live(cped) || is_ped_dead_or_dying(cped) {
        stop_lap_dance_locks_inner(&mut st, player, true);
        restore_private_dance_outfit_inner(&mut st, player);
        LAP_DANCING_FAST.store(false, Ordering::Release);
        if st.apt_lap_mode {
            st.apt_lap_mode = false;
            st.client_ped = 0;
            st.active_vip_seat = None;
            st.phase = ClubPhase::OffShift;
            set_desired_objective(&mut st, None);
            set_desired_prompts(&mut st, None, None, None);
            set_owns_prompts(false);
            return ClubTickAction::RejoinPayingClientGroup;
        } else if st.pre_booth_return.is_some() {
            st.client_ped = 0;
            st.phase = ClubPhase::InVipBoothIdle;
            set_desired_objective(
                &mut st,
                Some(
                    "You're in the ~COLOR_MISSION_SIDE~private VIP booth~s~. ~COLOR_MISSION_SIDE~Leave the booth~s~ and return to the club floor.",
                ),
            );
        } else {
            release_client_inner(&mut st, false, now);
            st.phase = ClubPhase::OnShiftFloor;
            set_desired_objective(
                &mut st,
                Some(
                    "Work the ~COLOR_MISSION_SIDE~stage pole~s~ for tips or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
                ),
            );
        }
        return ClubTickAction::Return;
    }

    if p_primary {
        // Cycle paired native 1m_1f lap-dance move & update Lucia's relative mover transform!
        if let Some((dh, cf, cm)) = st.lap_active_anim.take() {
            st.pending_stop_lap_anim = Some((player, cped, dh, cf, cm));
        }
        st.lap_move_idx = (st.lap_move_idx + 1) % LAP_DANCE_MOVES.len();
        if let Some(seat) = st.active_vip_seat {
            let ((m_pos, m_yaw), (f_pos, f_yaw)) = compute_lap_pair_transforms(
                &seat,
                st.lap_move_idx,
                st.lap_nudge_pos,
                st.lap_nudge_yaw,
            );
            undress::request_pole_move(cped, m_pos, m_yaw);
            undress::request_pole_move(player, f_pos, f_yaw);
        }
        queue_lap_move_anim(&mut st, now);
    } else if p_secondary {
        // Open native VIP Upsell / Strip modal!
        st.phase = ClubPhase::UpsellModal;
        let strip_lbl = match st.lap_strip {
            LapStripStage::ShiftOutfit => "Strip Top (Topless)",
            LapStripStage::TopOff => "Strip Completely Nude",
            LapStripStage::FullNude => {
                if st.apt_lap_mode {
                    "Restore Outfit"
                } else {
                    "Restore Stage Outfit"
                }
            }
        };
        let upsell_usd = if st.apt_lap_mode {
            250
        } else {
            venue.upsell_bonus_usd
        };
        crate::ui::native_ui::open_club_upsell_modal(upsell_usd, strip_lbl);
    } else if p_cancel {
        let elapsed = now.saturating_sub(st.lap_started_ms);
        stop_lap_dance_locks_inner(&mut st, player, true);
        LAP_DANCING_FAST.store(false, Ordering::Release);
        restore_private_dance_outfit_inner(&mut st, player);
        st.lap_strip = LapStripStage::ShiftOutfit;
        st.pending_reapply_shift_outfit_at_ms = 0;
        if st.apt_lap_mode {
            let rate = st.apt_lap_rate_usd;
            let already_paid = st.apt_lap_already_paid_base;
            let cname = st.apt_lap_client_name;
            st.apt_lap_mode = false;
            st.apt_lap_client_name = "";
            st.apt_lap_rate_usd = 0;
            st.apt_lap_already_paid_base = false;
            st.client_ped = 0;
            st.active_vip_seat = None;
            st.active_vip_booth_label = "";
            st.phase = ClubPhase::OffShift;
            set_desired_objective(&mut st, None);
            set_desired_prompts(&mut st, None, None, None);
            set_owns_prompts(false);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            return ClubTickAction::FinishAptLapDance {
                rate,
                already_paid,
                cname,
                elapsed,
            };
        }
        // Club shift VIP booth lap dance: collect real Wallet cash and stay in booth until `[Y/E] Leave`.
        if elapsed >= 2_000 {
            let rate = venue.lap_dance_usd;
            st.shift_dances_usd = st.shift_dances_usd.saturating_add(rate);
            st.shift_dances_count = st.shift_dances_count.saturating_add(1);
            queue_payout(&mut st, rate, "LAP DANCE PAYOUT", false);
        }
        if st.pre_booth_return.is_some() {
            st.phase = ClubPhase::InVipBoothIdle;
            set_desired_objective(
                &mut st,
                Some(
                    "You're in the ~COLOR_MISSION_SIDE~private VIP booth~s~. ~COLOR_MISSION_SIDE~Leave the booth~s~ and return to the club floor.",
                ),
            );
        } else {
            release_client_inner(&mut st, true, now);
            st.phase = ClubPhase::OnShiftFloor;
            set_desired_objective(
                &mut st,
                Some(
                    "Work the ~COLOR_MISSION_SIDE~stage pole~s~ for tips or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
                ),
            );
        }
        return ClubTickAction::Return;
    }

    let cancel_lbl = if st.apt_lap_mode {
        if st.apt_lap_already_paid_base {
            "Finish Dance"
        } else {
            "Finish Dance (Collect Cash)"
        }
    } else {
        "Finish Dance (+$150)"
    };
    set_desired_prompts(
        &mut st,
        Some("Next Lap Move"),
        Some("VIP Happy Ending / Strip"),
        Some(cancel_lbl),
    );
    ClubTickAction::None
}

/// Consumes a pending shift-swap / duet only after the player's choice has been confirmed
/// (`OfferModal -> OnShiftFloor`). Returns `(duet, swap)`.
fn take_confirmed_dancer_choice(
    st: &mut StripClubState,
) -> (Option<PendingShiftSwap>, Option<PendingShiftSwap>) {
    if st.phase != ClubPhase::OnShiftFloor {
        return (None, None);
    }
    (st.pending_duet.take(), st.pending_shift_swap.take())
}

pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    // Snapshot `escort` state BEFORE locking `strip_club::STATE` so we maintain a strict
    // acyclic lock order (`escort::STATE` never acquired while holding `strip_club::STATE`).
    let escort_active = crate::interaction::escort::is_active_dance_or_solicit();
    let escort_near_pole = crate::interaction::escort::is_near_pole();

    let Ok(mut st) = STATE.lock() else { return };

    // Never let an expired dismiss entry block a later shift swap / rotation replacement.
    st.dismissed_peds.retain(|&(_, until)| now_ms < until);

    unsafe { pump_targeted_invite_locked(&mut st, now_ms) };

    if unsafe { pump_fade_failsafe_locked(&mut st, now_ms) } {
        return;
    }

    unsafe { pump_pending_native_ops_locked(&mut st, now_ms) };
    unsafe { pump_duet_locked(&mut st, now_ms) };
    unsafe { pump_native_prompt_sync(&mut st, escort_active, escort_near_pole) };
    unsafe { pump_native_objective_sync(&mut st, escort_active, now_ms) };
    unsafe { pump_stage_fade_transitions_locked(&mut st, now_ms) };
    unsafe { pump_booth_fade_transitions_locked(&mut st, now_ms) };
    unsafe { pump_cash_ptfx_locked(&mut st) };
    unsafe { pump_stop_crowd_clips_locked(&mut st) };
    unsafe { pump_stage_crowd_locked(&mut st, now_ms) };
    unsafe { pump_apt_pole_audience_locked(&mut st, now_ms) };
    unsafe { pump_stop_lap_anim_locked(&mut st) };
    unsafe { pump_lap_anim_dispatch_locked(&mut st, now_ms) };
    unsafe { pump_offer_modal_facing_locked(&mut st, now_ms) };
    unsafe { pump_dismiss_clients_locked(&mut st) };
    unsafe { pump_payout_credit_locked(&mut st, now_ms) };
    unsafe { pump_cash_verify_locked(&mut st, now_ms) };

    let still_busy = st.prompts_dirty
        || PROMPT_CLEAR_PENDING.load(Ordering::Acquire)
        || st
            .lap_anim_req
            .is_some_and(|r| !r.dispatched || r.playback_check_at_ms != 0)
        || st.pending_stop_lap_anim.is_some()
        || !st.pending_payouts.is_empty()
        || st.pending_cash_verify.is_some()
        || !st.pending_dismiss_clients.is_empty()
        || !st.pending_stop_crowd.is_empty()
        || !st.pending_ptfx.is_empty()
        || st.pending_stage_sweep
        || !st.pending_remove_block_handles.is_empty()
        || st.pending_enable_trespass
        || st.pending_disable_trespass
        || !st.crowd.is_empty()
        || st.apt_pole.active
        || (st.phase != ClubPhase::OffShift && !st.ptfx_loaded)
        || st.phase == ClubPhase::EnteringVipBooth
        || st.phase == ClubPhase::LeavingVipBooth
        || st.phase == ClubPhase::OfferModal
        || st.screen_faded_by_us
        || st.pending_force_fade_in
        || st.booth_fade_stage != BoothFadeStage::Done
        || st.duet_partner.is_some()
        || st.pending_duet.is_some();

    unsafe { pump_restore_swapped_dancer_locked(&mut st) };
    unsafe { pump_shift_swap_rotation_guard_locked(&mut st, now_ms) };

    // Only consume a pending shift swap / duet after `handle_club_shift_swap_choice` has moved
    // `OfferModal -> OnShiftFloor`. Otherwise the script pump fires on `HAS_SCRIPT_WORK` the instant
    // the choice modal opens (before the player picks a slot) and leaves `phase == OfferModal`,
    // which disables every club prompt — including Clock Out — after the dance stops.
    let (duet, swap) = take_confirmed_dancer_choice(&mut st);

    // Execute a confirmed "Dance Together" on the script thread under `RVA_NATIVES_LOCK`:
    // keep the dancer on stage, place Lucia opposite/beside her, and play a paired routine.
    if let Some(swap) = duet {
        let player = local_player_ped().unwrap_or(0);
        if crate::interaction::escort::is_active_dance_or_solicit() {
            // Drop club state before touching escort state (strict acyclic lock order).
            drop(st);
            crate::interaction::escort::request_abort("duet with club dancer");
            if let Ok(mut st) = STATE.lock() {
                unsafe { begin_duet_locked(&mut st, swap, player, now_ms) };
            }
            return;
        }
        unsafe { begin_duet_locked(&mut st, swap, player, now_ms) };
    }

    // Execute a confirmed shift swap on the script thread under `RVA_NATIVES_LOCK`: temporarily
    // stash the colleague off-stage (hidden/frozen), put Lucia in her exact stage spot, and take
    // over that spot's routine. The colleague is restored when Lucia's dance finishes.
    if let Some(swap) = swap {
        let player = local_player_ped().unwrap_or(0);
        unsafe { stash_shift_swap_dancer_locked(&mut st, swap, player, now_ms) };
        drop(st);
        let started = unsafe { start_shift_swap_dance(player, swap) };
        if !started {
            // No dance to end later: put the colleague back right away.
            notify_shift_swap_dance_ended();
        }
        return;
    }
    HAS_SCRIPT_WORK.store(still_busy, Ordering::Release);
}

unsafe fn pump_targeted_invite_locked(st: &mut StripClubState, now_ms: u64) {
    let venue = st.venue_idx.and_then(|i| CLUB_VENUES.get(i));
    let mut stage_anchors: Vec<Vec3> = Vec::new();
    if st.phase == ClubPhase::OnShiftFloor && st.target_lock_held {
        if let Some(v) = venue {
            stage_anchors = CAPTURED_STAGE_POLES
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            stage_anchors.extend_from_slice(v.stage_poles);
        }
        let native_pair = local_player_ped()
            .filter(|&player| is_lucia_ped(player) && is_ped_live(player))
            .zip(unsafe { crate::interaction::target::resolve_native_target_locked() });
        let candidate = native_pair.and_then(|(player, target)| {
            let ppos = entity_world_pos(player)?;
            let tpos = entity_world_pos(target.ped)?;
            let declined = st
                .declined_patrons
                .iter()
                .any(|&(ped, until)| ped == target.ped && now_ms < until);
            if declined
                || st
                    .swapped_out_dancer
                    .as_ref()
                    .is_some_and(|d| d.ped == target.ped)
            {
                return None;
            }
            let dist = ppos.dist_2d(tpos);
            let dz = ppos.z - tpos.z;
            let female = is_ped_female_human(target.ped);
            let is_dancer = !st.clear_stage_dancers
                && female
                && venue.is_some_and(|v| {
                    let cz = ped_cz_staff_roster_hash_native(target.ped).unwrap_or(0);
                    is_swap_stage_dancer_ped(
                        v,
                        target.ped,
                        tpos,
                        cz,
                        st.club_floor_z,
                        &stage_anchors,
                    )
                });
            if female && !is_dancer {
                static SWAP_SLOT_DIAG_MS: AtomicU64 = AtomicU64::new(0);
                if now_ms.saturating_sub(SWAP_SLOT_DIAG_MS.load(Ordering::Relaxed)) >= 2_000 {
                    SWAP_SLOT_DIAG_MS.store(now_ms, Ordering::Relaxed);
                    let nearest = venue.and_then(|v| {
                        captured_dancers::for_venue(v.id)
                            .map(|d| (d.id, d.slot_distance(tpos), (tpos.z - d.stage_stand.z).abs()))
                            .min_by(|a, b| a.1.total_cmp(&b.1))
                    });
                    tracing::info!(
                        "intimacy[club]: swap target rejected ped={:#x} model={:#x} pos=({:.2},{:.2},{:.2}) floor_z={:.2} nearest_slot={nearest:?}",
                        target.ped,
                        ped_model_key64(target.ped).unwrap_or(0),
                        tpos.x,
                        tpos.y,
                        tpos.z,
                        st.club_floor_z
                    );
                }
            }
            if is_dancer {
                can_swap_shift_target(
                    is_ped_live(target.ped),
                    is_ped_dead_or_dying(target.ped),
                    female,
                    ped_current_vehicle(target.ped).is_some(),
                    dist,
                    dz,
                    true,
                )
                .then_some((target.ped, target.handle))
            } else {
                can_invite_private_dance_target(
                    is_ped_live(target.ped),
                    is_ped_dead_or_dying(target.ped),
                    is_ped_male_human(target.ped),
                    ped_current_vehicle(target.ped).is_some(),
                    dist,
                    dz,
                    false,
                )
                .then_some((target.ped, target.handle))
            }
        });
        if native_pair.is_some() {
            if let Some((ped, handle)) = candidate {
                st.target_ped = ped;
                st.target_handle = handle;
            } else {
                st.target_ped = 0;
                st.target_handle = 0;
            }
        } else {
            st.target_ped = 0;
            st.target_handle = 0;
        }
    }

    let target_is_female = st.target_ped != 0 && is_ped_female_human(st.target_ped);
    let target_valid = st.target_ped != 0
        && is_ped_live(st.target_ped)
        && !is_ped_dead_or_dying(st.target_ped)
        && entity_handle(st.target_ped) == Some(st.target_handle)
        && entity_world_pos(st.target_ped)
            .zip(entity_world_pos(local_player_ped().unwrap_or(0)))
            .is_some_and(|(target_pos, player_pos)| {
                let declined = st
                    .declined_patrons
                    .iter()
                    .any(|&(ped, until)| ped == st.target_ped && now_ms < until);
                if declined {
                    return false;
                }
                if target_is_female {
                    let cz = ped_cz_staff_roster_hash_native(st.target_ped).unwrap_or(0);
                    let is_dancer = !st.clear_stage_dancers
                        && venue.is_some_and(|v| {
                            is_swap_stage_dancer_ped(
                                v,
                                st.target_ped,
                                target_pos,
                                cz,
                                st.club_floor_z,
                                &stage_anchors,
                            )
                        });
                    can_swap_shift_target(
                        true,
                        false,
                        true,
                        ped_current_vehicle(st.target_ped).is_some(),
                        player_pos.dist_2d(target_pos),
                        player_pos.z - target_pos.z,
                        is_dancer,
                    )
                } else {
                    can_invite_private_dance_target(
                        true,
                        false,
                        is_ped_male_human(st.target_ped),
                        ped_current_vehicle(st.target_ped).is_some(),
                        player_pos.dist_2d(target_pos),
                        player_pos.z - target_pos.z,
                        false,
                    )
                }
            });
    let show_targeted_invite = should_show_private_dance_invite(
        st.target_lock_held && st.duet_partner.is_none(),
        st.phase == ClubPhase::OnShiftFloor,
        target_valid,
        crate::ui::prompt::native_context_prompt_occupied(),
    );
    let prompt_label = if target_is_female && target_valid {
        let duet = entity_world_pos(st.target_ped).is_some_and(|tpos| {
            venue.is_some_and(|v| {
                let spot = captured_dancers::identify_live(v.id, st.target_ped, tpos)
                    .map_or(tpos, |d| d.stage_stand);
                duet::has_duet_routine(v.id, spot)
            })
        });
        if duet {
            Some("Dance with Her or Swap Shift")
        } else {
            Some("Swap Shift with Her")
        }
    } else {
        Some("Offer Private Dance")
    };
    if st.target_prompt_visible != show_targeted_invite {
        st.target_prompt_visible = false;
        if show_targeted_invite {
            st.target_prompt_visible = crate::interaction::target::show_entry(
                crate::interaction::target::TargetedOwner::ClubPrivateDance,
                prompt_label,
            );
        } else {
            crate::interaction::target::release_entry(
                crate::interaction::target::TargetedOwner::ClubPrivateDance,
            );
        }
    } else if show_targeted_invite {
        st.target_prompt_visible = crate::interaction::target::show_entry(
            crate::interaction::target::TargetedOwner::ClubPrivateDance,
            prompt_label,
        );
    }
}

unsafe fn pump_pending_native_ops_locked(mut st: &mut StripClubState, now_ms: u64) {
    // 0) Execute ALL native stage-blocking, trespass-auth, and stage-stripper clearing strictly
    // on the script thread under `RVA_NATIVES_LOCK` (zero render-thread entity/pool races!).
    for h in st.pending_remove_block_handles.drain(..) {
        if h >= 0 {
            remove_scenario_blocking_area_native(h);
            tracing::info!("intimacy[club]: removed stage scenario blocking AABB handle={h}");
        }
    }
    if st.pending_disable_trespass {
        st.pending_disable_trespass = false;
        disable_player_shift_authorization(local_player_ped().unwrap_or(0), &mut st.saved_trespass);
    }
    if st.pending_enable_trespass {
        st.pending_enable_trespass = false;
        if let Some(player) = local_player_ped() {
            if !matches!(st.phase, ClubPhase::OffShift | ClubPhase::ClockInModal) {
                enable_player_shift_authorization(player, &mut st.saved_trespass);
            }
        }
    }
    if st.pending_stage_sweep {
        st.pending_stage_sweep = false;
        let initial = st.pending_stage_sweep_initial;
        st.pending_stage_sweep_initial = false;
        if st.clear_stage_dancers
            && !matches!(st.phase, ClubPhase::OffShift | ClubPhase::ClockInModal)
        {
            if let Some(player) = local_player_ped() {
                if let Some(ppos) = entity_world_pos(player) {
                    unsafe {
                        clear_stage_strippers_and_block_locked(
                            &mut st, player, ppos, now_ms, initial,
                        )
                    };
                }
            }
        }
    }
}

unsafe fn pump_native_prompt_sync(
    st: &mut StripClubState,
    escort_active: bool,
    escort_near_pole: bool,
) {
    // 1) Sync native `CUiPrompt` slots [6..9] when owned by `strip_club`, OR clear them on
    // ownership release / protagonist switch to Jason so `[Y] Clock In at Jack of Hearts` never sticks.
    let is_lucia_live =
        local_player_ped().is_some_and(|p| is_lucia_ped(p) && !is_ped_dead_or_dying(p));
    // While Jason is driving Lucia's stage-show clock-in prompt, strip_club's pending-clear
    // flag from her last shift must not wipe EscortPrimary (the VISE prompt manager owns it).
    if !is_lucia_live && crate::ambient::npc::lucia_stage::owns_prompts() {
        PROMPT_CLEAR_PENDING.store(false, Ordering::Release);
        return;
    }
    if OWNS_PROMPTS.load(Ordering::Acquire) && is_lucia_live {
        PROMPT_CLEAR_PENDING.store(false, Ordering::Release);
        // Re-assert the desired labels every frame: Escort* managed prompts are shared with
        // lucia_stage / companion / escort, and a one-shot clear from another subsystem would
        // otherwise keep Lucia's club clock-in prompt invisible until the next state change.
        // `set_managed_prompt` is a no-op when the desired label is unchanged.
        if crate::ui::prompt::set_escort_prompts(
            st.prompt_primary,
            st.prompt_secondary,
            st.prompt_cancel,
        ) {
            st.prompts_dirty = false;
        } else {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    } else if PROMPT_CLEAR_PENDING.swap(false, Ordering::AcqRel)
        || (!is_lucia_live && crate::ui::prompt::has_visible_escort_prompts())
    {
        st.prompts_dirty = false;
        if !is_lucia_live || (!escort_active && !escort_near_pole) {
            if !crate::ui::prompt::set_escort_prompts(None, None, None) {
                PROMPT_CLEAR_PENDING.store(true, Ordering::Release);
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
    }
}

unsafe fn pump_native_objective_sync(st: &mut StripClubState, escort_active: bool, now_ms: u64) {
    // 2) Sync native bottom-center objective bar (`uiObjectivesDataProvider`)
    // Only touch the objective bar when `escort.rs` is not actively soliciting outdoors.
    if !escort_active || st.was_pole_dancing {
        match st.desired_objective.as_deref() {
            Some(text) => {
                let changed = text != st.last_objective_sent;
                let refresh = now_ms.saturating_sub(st.last_objective_ms) >= 45_000;
                if (changed || refresh) && set_native_objective_text(text, 90_000) {
                    st.last_objective_sent = text.to_owned();
                    st.last_objective_ms = now_ms;
                }
            }
            None => {
                if !st.last_objective_sent.is_empty() {
                    clear_native_objective_text();
                    st.last_objective_sent.clear();
                    st.last_objective_ms = 0;
                }
            }
        }
    }
}

unsafe fn pump_stage_fade_transitions_locked(st: &mut StripClubState, now_ms: u64) {
    // 3) Drive immersive Fade-to-Black Private VIP Booth entry & return transitions!

    // Generic elevated stage entry and return (NINE1NINE platform / Delights cage stage).
    if matches!(
        st.phase,
        ClubPhase::EnteringNine1NineStage | ClubPhase::LeavingNine1NineStage
    ) && st.booth_fade_stage != BoothFadeStage::Done
    {
        let entering = st.phase == ClubPhase::EnteringNine1NineStage;
        let elapsed = now_ms.saturating_sub(st.booth_fade_stage_ms);

        match st.booth_fade_stage {
            BoothFadeStage::NeedFadeOut => {
                unsafe { cam_fade_out_locked(BOOTH_FADE_OUT_MS, true) };
                st.screen_faded_by_us = true;
                st.screen_faded_since_ms = now_ms;
                st.booth_fade_stage = BoothFadeStage::WaitingBlack;
                st.booth_fade_stage_ms = now_ms;
            }

            BoothFadeStage::WaitingBlack => {
                let is_black = unsafe { cam_is_faded_out_locked() };

                if should_complete_fade_out_wait(is_black, elapsed) {
                    let player = local_player_ped().unwrap_or(0);

                    // Verified NINE1NINE platform (walk-in stages never enter this state).
                    let destination = if entering {
                        st.stage_dance_dest
                    } else {
                        st.pre_stage_return
                    };

                    if player != 0
                        && is_lucia_ped(player)
                        && !is_ped_dead_or_dying(player)
                        && let Some((pos, yaw)) = destination
                    {
                        unsafe {
                            let _ = clear_ped_tasks_primary_locked(player, true, true, true, true);
                            set_entity_coords_locked(player, pos, yaw);
                        }

                        if !entering {
                            st.pre_stage_return = None;
                        }

                        st.booth_fade_stage = BoothFadeStage::HoldingBlackBeforeFadeIn;
                        st.booth_fade_stage_ms = now_ms;
                    } else {
                        unsafe { cam_fade_in_locked(400) };
                        st.screen_faded_by_us = false;
                        st.booth_fade_stage = BoothFadeStage::Done;

                        if entering {
                            st.pre_stage_return = None;
                            st.phase = ClubPhase::OnShiftFloor;
                        } else {
                            st.phase = ClubPhase::OnNine1NineStage;
                        }
                        if st.phase == ClubPhase::OnNine1NineStage {
                            NINE1NINE_STAGE_ACTIVE.store(true, Ordering::Release);
                        } else {
                            NINE1NINE_STAGE_ACTIVE.store(false, Ordering::Release);
                        }
                    }
                }
            }

            BoothFadeStage::HoldingBlackBeforeFadeIn => {
                if elapsed >= BOOTH_HOLD_RETURN_MS {
                    unsafe { cam_fade_in_locked(BOOTH_FADE_IN_MS) };

                    st.screen_faded_by_us = false;
                    st.booth_fade_stage = BoothFadeStage::Done;

                    if entering {
                        st.phase = ClubPhase::OnNine1NineStage;
                        NINE1NINE_STAGE_ACTIVE.store(true, Ordering::Release);
                        tracing::info!(
                            "intimacy[club]: Lucia teleported onto '{}' stage (pos={:?})",
                            st.stage_dance_title,
                            st.stage_dance_dest
                        );
                    } else {
                        st.phase = ClubPhase::OnShiftFloor;
                        NINE1NINE_STAGE_ACTIVE.store(false, Ordering::Release);
                        st.stage_dance_dest = None;
                        st.stage_dance_title = "NINE1NINE STAGE";
                        st.stage_dance_start_idx = 0;
                        tracing::info!("intimacy[club]: Lucia returned from club dance stage");
                    }
                }
            }

            BoothFadeStage::Done => {}
        }
    }
}

unsafe fn pump_booth_fade_transitions_locked(mut st: &mut StripClubState, now_ms: u64) {
    // Runs on the script thread under `RVA_NATIVES_LOCK` (including `HoldingBlackBeforeFadeIn`
    // while `InVisfVipScene` is starting up so upfront VISF Happy Endings fade in seamlessly).
    if matches!(
        st.phase,
        ClubPhase::EnteringVipBooth | ClubPhase::InVisfVipScene
    ) && st.booth_fade_stage != BoothFadeStage::Done
    {
        let elapsed = now_ms.saturating_sub(st.booth_fade_stage_ms);
        match st.booth_fade_stage {
            BoothFadeStage::NeedFadeOut => {
                unsafe { cam_fade_out_locked(BOOTH_FADE_OUT_MS, true) };
                st.screen_faded_by_us = true;
                st.screen_faded_since_ms = now_ms;
                st.booth_fade_stage = BoothFadeStage::WaitingBlack;
                st.booth_fade_stage_ms = now_ms;
                tracing::info!(
                    "intimacy[club]: booth entry fade-out started ({BOOTH_FADE_OUT_MS}ms)"
                );
            }
            BoothFadeStage::WaitingBlack => {
                let is_black = unsafe { cam_is_faded_out_locked() };
                if should_complete_fade_out_wait(is_black, elapsed) {
                    let player = local_player_ped().unwrap_or(0);
                    let cped = st.client_ped;
                    let seat_opt = st.active_vip_seat;
                    if player != 0
                        && cped != 0
                        && is_ped_live(cped)
                        && !is_ped_dead_or_dying(cped)
                        && let Some(seat) = seat_opt
                    {
                        unsafe {
                            clear_booth_seat_ambient_peds_locked(
                                &mut st, player, cped, &seat, now_ms,
                            );
                            let _ = configure_escort_client_ped_locked(cped, false);
                            let _ = remove_ped_from_group_locked(cped);
                            let _ = clear_ped_tasks_primary_locked(player, true, true, true, true);
                            let _ = clear_ped_tasks_primary_locked(cped, true, true, true, true);
                        }
                        st.lap_nudge_pos = Vec3::ZERO;
                        st.lap_nudge_yaw = 0.0;
                        let ((lap_anchor, lap_yaw), (f_anchor, f_yaw)) =
                            compute_lap_pair_transforms(&seat, 0, Vec3::ZERO, 0.0);
                        unsafe {
                            set_entity_coords_locked(player, f_anchor, f_yaw);
                            set_entity_coords_locked(cped, lap_anchor, lap_yaw);
                        }
                        st.client_configured = true;
                        st.booth_fade_stage = BoothFadeStage::HoldingBlackBeforeFadeIn;
                        st.booth_fade_stage_ms = now_ms;

                        let booth_label = if st.active_vip_booth_label.is_empty() {
                            "VIP Booth"
                        } else {
                            st.active_vip_booth_label
                        };
                        if st.client_agreed_vip_upfront {
                            st.pending_launch_visf = Some((cped, seat));
                            tracing::info!(
                                "intimacy[club]: teleported Lucia + client={cped:#x} into '{booth_label}' anchor=({:.2},{:.2},{:.2}) floor_z={:.2} surf_z={:.2} yaw={:.2} while black -> queuing upfront VISF Happy Ending",
                                seat.anchor_pos.x,
                                seat.anchor_pos.y,
                                seat.anchor_pos.z,
                                seat.floor_z,
                                seat.surface_z,
                                seat.anchor_yaw
                            );
                        } else {
                            st.lap_move_idx = 0;
                            st.lap_strip = LapStripStage::ShiftOutfit;
                            st.lap_started_ms = now_ms;
                            undress::clear_all_locked_pos_peds();
                            undress::request_pole_lock(player, f_anchor, f_yaw);
                            undress::request_lap_customer_lock(cped, lap_anchor, lap_yaw);
                            queue_lap_move_anim(&mut st, now_ms);
                            tracing::info!(
                                "intimacy[club]: teleported Lucia + client={cped:#x} into '{booth_label}' male=({:.2},{:.2},{:.2},yaw={:.2}) female=({:.2},{:.2},{:.2},yaw={:.2}) floor_z={:.2} while black -> starting paired 1m_1f Lap Dance",
                                lap_anchor.x,
                                lap_anchor.y,
                                lap_anchor.z,
                                lap_yaw,
                                f_anchor.x,
                                f_anchor.y,
                                f_anchor.z,
                                f_yaw,
                                seat.floor_z
                            );
                        }
                    } else {
                        tracing::warn!(
                            "intimacy[club]: booth entry aborted (player/client/seat lost) -> fading back in"
                        );
                        unsafe { cam_fade_in_locked(400) };
                        st.screen_faded_by_us = false;
                        st.booth_fade_stage = BoothFadeStage::Done;
                        st.pre_booth_return = None;
                        release_client_inner(&mut st, false, now_ms);
                        st.phase = ClubPhase::OnShiftFloor;
                    }
                }
            }
            BoothFadeStage::HoldingBlackBeforeFadeIn => {
                let (ready, min_ms, max_ms) = if st.client_agreed_vip_upfront {
                    (
                        st.phase == ClubPhase::InVisfVipScene,
                        BOOTH_HOLD_VISF_MIN_MS,
                        BOOTH_HOLD_VISF_MAX_MS,
                    )
                } else {
                    (
                        st.lap_anim_req.is_none_or(|r| r.dispatched),
                        BOOTH_HOLD_LAP_MIN_MS,
                        BOOTH_HOLD_LAP_MAX_MS,
                    )
                };
                if should_begin_fade_in(ready, elapsed, min_ms, max_ms) {
                    unsafe { cam_fade_in_locked(BOOTH_FADE_IN_MS) };
                    st.screen_faded_by_us = false;
                    st.booth_fade_stage = BoothFadeStage::Done;
                    if st.phase == ClubPhase::EnteringVipBooth {
                        st.phase = ClubPhase::LapDancing;
                        LAP_DANCING_FAST.store(true, Ordering::Release);
                        set_desired_objective(
                            &mut st,
                            Some(
                                "Enjoy the ~COLOR_MISSION_SIDE~private lap dance~s~ — or offer a ~COLOR_MONEY~VIP Happy Ending~s~.",
                            ),
                        );
                        undress::request_toast(
                            "PRIVATE VIP BOOTH",
                            "Next Move  |  VIP Happy Ending (+$250)  |  Finish",
                            4.5,
                        );
                    }
                    tracing::info!(
                        "intimacy[club]: booth entry fade-in started ({BOOTH_FADE_IN_MS}ms, phase={:?}, ready={ready}, hold={elapsed}ms)",
                        st.phase
                    );
                }
            }
            BoothFadeStage::Done => {}
        }
    } else if st.phase == ClubPhase::LeavingVipBooth {
        let elapsed = now_ms.saturating_sub(st.booth_fade_stage_ms);
        match st.booth_fade_stage {
            BoothFadeStage::NeedFadeOut => {
                unsafe { cam_fade_out_locked(BOOTH_FADE_OUT_MS, true) };
                st.screen_faded_by_us = true;
                st.screen_faded_since_ms = now_ms;
                st.booth_fade_stage = BoothFadeStage::WaitingBlack;
                st.booth_fade_stage_ms = now_ms;
                tracing::info!(
                    "intimacy[club]: booth exit fade-out started ({BOOTH_FADE_OUT_MS}ms)"
                );
            }
            BoothFadeStage::WaitingBlack => {
                let is_black = unsafe { cam_is_faded_out_locked() };
                if should_complete_fade_out_wait(is_black, elapsed) {
                    if let (Some(player), Some((ret_pos, ret_yaw))) =
                        (local_player_ped(), st.pre_booth_return.take())
                    {
                        unsafe {
                            let _ = clear_ped_tasks_real_locked(player);
                            set_entity_coords_locked(player, ret_pos, ret_yaw);
                        }
                        tracing::info!(
                            "intimacy[club]: teleported Lucia back to saved floor spot ({:.2},{:.2},{:.2}) yaw={:.2} while black",
                            ret_pos.x,
                            ret_pos.y,
                            ret_pos.z,
                            ret_yaw
                        );
                        st.booth_return_backup = None;
                    } else if st.booth_return_backup.is_some() {
                        st.pre_booth_return = st.booth_return_backup;
                        tracing::warn!(
                            "intimacy[club]: booth exit return teleport not ready; preserving return spot for retry"
                        );
                    }
                    release_client_inner(&mut st, true, now_ms);
                    st.booth_fade_stage = BoothFadeStage::HoldingBlackBeforeFadeIn;
                    st.booth_fade_stage_ms = now_ms;
                }
            }
            BoothFadeStage::HoldingBlackBeforeFadeIn => {
                if elapsed >= BOOTH_HOLD_RETURN_MS {
                    unsafe { cam_fade_in_locked(BOOTH_FADE_IN_MS) };
                    st.screen_faded_by_us = false;
                    st.booth_fade_stage = BoothFadeStage::Done;
                    st.phase = ClubPhase::OnShiftFloor;
                    if std::mem::take(&mut st.clock_out_after_booth_exit) {
                        let player = local_player_ped();
                        clock_out_inner(
                            &mut st,
                            player,
                            "player clocked out after leaving VIP booth",
                            true,
                            now_ms,
                        );
                        tracing::info!(
                            "intimacy[club]: booth exit fade-in started ({BOOTH_FADE_IN_MS}ms) -> OffShift"
                        );
                    } else {
                        set_desired_objective(
                            &mut st,
                            Some(
                                "Work the ~COLOR_MISSION_SIDE~stage pole~s~ for tips or invite a patron to a ~COLOR_MISSION_SIDE~private dance~s~.",
                            ),
                        );
                        undress::request_toast(
                            "BACK ON THE FLOOR",
                            "Returned to the main club floor.",
                            3.0,
                        );
                        tracing::info!(
                            "intimacy[club]: booth exit fade-in started ({BOOTH_FADE_IN_MS}ms) -> OnShiftFloor"
                        );
                    }
                }
            }
            BoothFadeStage::Done => {
                st.phase = ClubPhase::OnShiftFloor;
            }
        }
    }
}

unsafe fn pump_cash_ptfx_locked(st: &mut StripClubState) {
    // 4) Stream & fire native `anm_paper` (`0x2F7E_8980`) flying 3D dollar-bill PTFX!
    if (st.phase != ClubPhase::OffShift || st.apt_pole.active || !st.pending_ptfx.is_empty())
        && unsafe { has_current_script_handler_locked() }
    {
        if !st.ptfx_requested {
            unsafe { request_named_ptfx_asset_locked(PTFX_ASSET_ANM_PAPER) };
            st.ptfx_requested = true;
            tracing::info!(
                "intimacy[club]: requested native PTFX asset 'anm_paper' ({:#010x}) for flying cash bills",
                PTFX_ASSET_ANM_PAPER
            );
        }
        if !st.ptfx_loaded && unsafe { has_named_ptfx_asset_loaded_locked(PTFX_ASSET_ANM_PAPER) } {
            st.ptfx_loaded = true;
            tracing::info!("intimacy[club]: native PTFX asset 'anm_paper' LOADED");
        }
        if st.ptfx_loaded && !st.pending_ptfx.is_empty() {
            let mut logged_first = st.logged_first_ptfx;
            for fx in st.pending_ptfx.drain(..) {
                let ok = unsafe {
                    spawn_ptfx_at_coord_locked(
                        PTFX_ASSET_ANM_PAPER,
                        fx.effect_hash,
                        fx.pos,
                        fx.rot_deg,
                        fx.scale,
                    )
                };
                if ok && !logged_first {
                    logged_first = true;
                    tracing::info!(
                        "intimacy[club]: spawned first native 3D cash PTFX fx={:#010x} at ({:.2},{:.2},{:.2}) yaw={:.1}deg",
                        fx.effect_hash,
                        fx.pos.x,
                        fx.pos.y,
                        fx.pos.z,
                        fx.rot_deg.z
                    );
                }
            }
            st.logged_first_ptfx = logged_first;
        } else if !st.ptfx_loaded && st.pending_ptfx.len() > 6 {
            st.pending_ptfx.clear();
        }
    }
}

unsafe fn pump_stop_crowd_clips_locked(st: &mut StripClubState) {
    // 5) Stop released crowd Make-It-Rain clips cleanly
    for (ped, dh, ch) in st.pending_stop_crowd.drain(..) {
        if is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
            unsafe {
                let _ = stop_anim_task_locked(ped, dh, ch, -4.0);
                let _ = clear_ped_tasks_real_locked(ped);
            }
        }
    }
}

unsafe fn pump_stage_crowd_locked(st: &mut StripClubState, now_ms: u64) {
    // 6) Drive real live Stage Crowd patrons (walk to stage edge -> face Lucia -> Make-It-Rain!)
    if let Some(player) = local_player_ped() {
        let ppos = entity_world_pos(player).unwrap_or(Vec3::ZERO);
        let has_script_handler = unsafe { has_current_script_handler_locked() };
        let club_floor_z = if st.active_crowd_floor_z > 0.0 {
            st.active_crowd_floor_z
        } else {
            st.club_floor_z
        };
        let active_stage_floor_z = st.active_stage_floor_z;
        for patron in &mut st.crowd {
            if !is_ped_live(patron.ped) || is_ped_dead_or_dying(patron.ped) {
                continue;
            }
            if !patron.configured {
                patron.configured = true;
                unsafe {
                    let _ = configure_escort_client_ped_locked(patron.ped, false);
                    let _ = clear_ped_tasks_real_locked(patron.ped);
                }
            }
            let cpos = entity_world_pos(patron.ped).unwrap_or(patron.slot_pos);
            let dist_slot = cpos.dist_2d(patron.slot_pos);
            let on_lower_floor =
                is_patron_on_lower_floor(cpos.z, active_stage_floor_z, club_floor_z);
            if !patron.arrived {
                if dist_slot <= 1.55 && on_lower_floor {
                    patron.arrived = true;
                    patron.arrived_at_ms = now_ms;
                    patron.last_cmd_ms = 0;
                    patron.next_bill_throw_ms = now_ms.saturating_add(850);
                    unsafe {
                        let _ = task_turn_ped_to_face_entity_locked(patron.ped, player, 4_000);
                    }
                    tracing::info!(
                        "intimacy[club]: crowd patron ped={:#x} arrived off-stage at ({:.2},{:.2},{:.2}) dist_slot={:.2}m (stage_z={:.2}, club_z={:.2})",
                        patron.ped,
                        cpos.x,
                        cpos.y,
                        cpos.z,
                        dist_slot,
                        active_stage_floor_z,
                        club_floor_z
                    );
                } else {
                    let moving = is_ped_task_active(patron.ped, TASK_ID_CONTROL_MOVEMENT);
                    if patron.last_cmd_ms == 0
                        || (!moving && now_ms.saturating_sub(patron.last_cmd_ms) >= 1_200)
                        || now_ms.saturating_sub(patron.last_cmd_ms) >= 3_500
                    {
                        patron.last_cmd_ms = now_ms;
                        let face_yaw =
                            (-(ppos.x - patron.slot_pos.x)).atan2(ppos.y - patron.slot_pos.y);
                        unsafe {
                            let _ = task_follow_nav_mesh_to_coord_locked(
                                patron.ped,
                                patron.slot_pos,
                                1.15,
                                -1,
                                0.85,
                                face_yaw,
                            );
                        }
                    }
                }
            } else if !on_lower_floor {
                // Guard: if a patron ever got nudged up onto stage height, walk him back to his
                // off-stage floor spot before resuming Make-It-Rain.
                patron.arrived = false;
                patron.anim_playing = false;
                patron.last_cmd_ms = 0;
            } else if has_script_handler {
                // Let the patron finish turning toward Lucia (~0.65s or within 30 deg) before
                // starting his Make-It-Rain clip so he throws cash straight at the stage.
                let desired_yaw = (-(ppos.x - cpos.x)).atan2(ppos.y - cpos.y);
                let yaw_err = wrap_pi(desired_yaw - entity_yaw(patron.ped)).abs();
                let facing_ready =
                    yaw_err <= 0.55 || now_ms.saturating_sub(patron.arrived_at_ms) >= 750;
                // Periodically cycle Make-It-Rain idle clips (throwing cash -> base -> cheering).
                if patron.anim_playing && now_ms >= patron.next_clip_swap_ms {
                    let prev = CROWD_RAIN_CLIPS[patron.clip_idx % CROWD_RAIN_CLIPS.len()];
                    unsafe {
                        let _ = stop_anim_task_locked(
                            patron.ped,
                            joaat32(prev.dict),
                            joaat32(prev.clip),
                            -4.0,
                        );
                    }
                    patron.clip_idx = (patron.clip_idx + 1) % CROWD_RAIN_CLIPS.len();
                    patron.anim_dict_requested = false;
                    patron.anim_playing = false;
                    patron.next_clip_swap_ms = now_ms.saturating_add(7_500);
                }
                if !patron.anim_playing && facing_ready {
                    let clip = CROWD_RAIN_CLIPS[patron.clip_idx % CROWD_RAIN_CLIPS.len()];
                    let dh = joaat32(clip.dict);
                    let ch = joaat32(clip.clip);
                    if !patron.anim_dict_requested {
                        if unsafe { does_anim_dict_exist_locked(dh) } {
                            unsafe { request_anim_dict_locked(dh) };
                            patron.anim_dict_requested = true;
                            patron.last_cmd_ms = now_ms;
                        } else {
                            patron.clip_idx = (patron.clip_idx + 1) % CROWD_RAIN_CLIPS.len();
                        }
                    } else if unsafe { has_anim_dict_loaded_locked(dh) } {
                        if unsafe { get_anim_clip_locked(dh, ch) } != 0 {
                            let ok = unsafe {
                                task_scripted_anim_locked(patron.ped, dh, ch, -1, 1, 0, 0.28, 0.35)
                            };
                            if ok.is_some() {
                                patron.anim_playing = true;
                                tracing::debug!(
                                    "intimacy[club]: crowd patron ped={:#x} playing makeitrain '{}/{}'",
                                    patron.ped,
                                    clip.dict,
                                    clip.clip
                                );
                            }
                        } else {
                            patron.clip_idx = (patron.clip_idx + 1) % CROWD_RAIN_CLIPS.len();
                            patron.anim_dict_requested = false;
                        }
                    }
                }
            }
        }
    }
}

unsafe fn pump_apt_pole_audience_locked(st: &mut StripClubState, now_ms: u64) {
    // 6b) Drive Apartment Incall Pole Audience (paying client stands at open viewing spot, faces
    // Lucia on her apartment pole, plays `makeitrain`, and tosses live 3D `anm_paper` bills!)
    if st.apt_pole.active {
        if let Some(player) = local_player_ped() {
            let ppos = entity_world_pos(player).unwrap_or(st.apt_pole.pole_pos);
            let has_script_handler = unsafe { has_current_script_handler_locked() };
            let cped = st.apt_pole.client_ped;
            if cped != 0 && is_ped_live(cped) && !is_ped_dead_or_dying(cped) {
                if !st.apt_pole.detached_from_group {
                    st.apt_pole.detached_from_group = true;
                    unsafe {
                        let _ = remove_ped_from_group_locked(cped);
                        let _ = clear_ped_tasks_real_locked(cped);
                    }
                }
                let cpos = entity_world_pos(cped).unwrap_or(st.apt_pole.watch_pos);
                let dist_slot = cpos.dist_2d(st.apt_pole.watch_pos);
                if !st.apt_pole.arrived {
                    let close_enough = dist_slot <= 1.25
                        || (cpos.dist_2d(st.apt_pole.pole_pos) <= 2.9
                            && now_ms.saturating_sub(st.apt_pole.started_ms) >= 3_500);
                    if close_enough {
                        st.apt_pole.arrived = true;
                        st.apt_pole.arrived_at_ms = now_ms;
                        st.apt_pole.last_cmd_ms = 0;
                        st.apt_pole.next_bill_throw_ms = now_ms.saturating_add(750);
                        unsafe {
                            let _ = task_turn_ped_to_face_entity_locked(cped, player, 4_000);
                        }
                        tracing::info!(
                            "intimacy[incall-pole]: '{}' arrived at viewing spot ({:.2},{:.2},{:.2}) dist_slot={:.2}m",
                            st.apt_pole.client_name,
                            cpos.x,
                            cpos.y,
                            cpos.z,
                            dist_slot
                        );
                    } else {
                        let moving = is_ped_task_active(cped, TASK_ID_CONTROL_MOVEMENT);
                        if st.apt_pole.last_cmd_ms == 0
                            || (!moving && now_ms.saturating_sub(st.apt_pole.last_cmd_ms) >= 1_200)
                            || now_ms.saturating_sub(st.apt_pole.last_cmd_ms) >= 3_500
                        {
                            st.apt_pole.last_cmd_ms = now_ms;
                            let face_yaw = (-(ppos.x - st.apt_pole.watch_pos.x))
                                .atan2(ppos.y - st.apt_pole.watch_pos.y);
                            unsafe {
                                let _ = task_follow_nav_mesh_to_coord_locked(
                                    cped,
                                    st.apt_pole.watch_pos,
                                    1.10,
                                    -1,
                                    0.75,
                                    face_yaw,
                                );
                            }
                        }
                    }
                } else if has_script_handler {
                    let desired_yaw = (-(ppos.x - cpos.x)).atan2(ppos.y - cpos.y);
                    let yaw_err = wrap_pi(desired_yaw - entity_yaw(cped)).abs();
                    let facing_ready =
                        yaw_err <= 0.60 || now_ms.saturating_sub(st.apt_pole.arrived_at_ms) >= 850;
                    if st.apt_pole.anim_playing && now_ms >= st.apt_pole.next_clip_swap_ms {
                        let prev = CROWD_RAIN_CLIPS[st.apt_pole.clip_idx % CROWD_RAIN_CLIPS.len()];
                        unsafe {
                            let _ = stop_anim_task_locked(
                                cped,
                                joaat32(prev.dict),
                                joaat32(prev.clip),
                                -4.0,
                            );
                        }
                        st.apt_pole.clip_idx = (st.apt_pole.clip_idx + 1) % CROWD_RAIN_CLIPS.len();
                        st.apt_pole.anim_dict_requested = false;
                        st.apt_pole.anim_playing = false;
                        st.apt_pole.next_clip_swap_ms = now_ms.saturating_add(7_500);
                    }
                    if !st.apt_pole.anim_playing && facing_ready {
                        let clip = CROWD_RAIN_CLIPS[st.apt_pole.clip_idx % CROWD_RAIN_CLIPS.len()];
                        let dh = joaat32(clip.dict);
                        let ch = joaat32(clip.clip);
                        if !st.apt_pole.anim_dict_requested {
                            if unsafe { does_anim_dict_exist_locked(dh) } {
                                unsafe { request_anim_dict_locked(dh) };
                                st.apt_pole.anim_dict_requested = true;
                                st.apt_pole.last_cmd_ms = now_ms;
                            } else {
                                st.apt_pole.clip_idx =
                                    (st.apt_pole.clip_idx + 1) % CROWD_RAIN_CLIPS.len();
                            }
                        } else if unsafe { has_anim_dict_loaded_locked(dh) } {
                            if unsafe { get_anim_clip_locked(dh, ch) } != 0 {
                                let ok = unsafe {
                                    task_scripted_anim_locked(cped, dh, ch, -1, 1, 0, 0.28, 0.35)
                                };
                                if ok.is_some() {
                                    st.apt_pole.anim_playing = true;
                                    tracing::info!(
                                        "intimacy[incall-pole]: '{}' playing makeitrain '{}/{}'",
                                        st.apt_pole.client_name,
                                        clip.dict,
                                        clip.clip
                                    );
                                }
                            } else {
                                st.apt_pole.clip_idx =
                                    (st.apt_pole.clip_idx + 1) % CROWD_RAIN_CLIPS.len();
                                st.apt_pole.anim_dict_requested = false;
                            }
                        }
                    }
                }
            }
        }
    }
}

unsafe fn pump_stop_lap_anim_locked(st: &mut StripClubState) {
    // 7) Stop previous paired lap-dance clip cleanly on both peds
    if let Some((p_ped, c_ped, dh, cf, cm)) = st.pending_stop_lap_anim.take() {
        let in_visf = st.phase == ClubPhase::InVisfVipScene;
        if is_ped_live(p_ped) {
            unsafe {
                let _ = stop_anim_task_locked(p_ped, dh, cf, -4.0);
                if !in_visf {
                    let _ = clear_ped_tasks_real_locked(p_ped);
                }
            }
        }
        if c_ped != 0 && is_ped_live(c_ped) {
            unsafe {
                let _ = stop_anim_task_locked(c_ped, dh, cm, -4.0);
                if !in_visf {
                    let _ = clear_ped_tasks_primary_locked(c_ped, true, true, true, true);
                }
            }
        }
    }
}

unsafe fn pump_lap_anim_dispatch_locked(mut st: &mut StripClubState, now_ms: u64) {
    // 8) Stream & dispatch synchronized paired `1m_1f` native VIP lap dance clips on BOTH peds!
    if let Some(mut req) = st.lap_anim_req {
        if req.retry_at_ms != 0 {
            // Give the engine time to flush the previous clip's task tree before re-dispatching;
            // a 22ms immediate retry cannot clear a seated male root-motion task.
            if now_ms < req.retry_at_ms {
                st.lap_anim_req = Some(req);
            } else {
                req.retry_at_ms = 0;
                req.dispatched = false;
                req.requested_ms = now_ms;
                let player = local_player_ped().unwrap_or(0);
                let client = st.client_ped;
                if let Some(seat) = st.active_vip_seat {
                    let ((m_pos, m_yaw), (f_pos, f_yaw)) = compute_lap_pair_transforms(
                        &seat,
                        st.lap_move_idx,
                        st.lap_nudge_pos,
                        st.lap_nudge_yaw,
                    );
                    if client != 0 {
                        undress::request_pole_move(client, m_pos, m_yaw);
                    }
                    if player != 0 {
                        undress::request_pole_move(player, f_pos, f_yaw);
                    }
                }
                unsafe {
                    if is_ped_live(player) {
                        let _ = clear_ped_tasks_primary_locked(player, true, true, true, true);
                    }
                    if is_ped_live(client) {
                        let _ = clear_ped_tasks_primary_locked(client, true, true, true, true);
                    }
                }
                st.lap_anim_req = Some(req);
            }
        } else if !req.dispatched {
            let player = local_player_ped().unwrap_or(0);
            let client = st.client_ped;
            let locks_ready =
                undress::is_ped_pos_locked(player) && undress::is_ped_pos_locked(client);
            let mut advance_next = false;

            if !locks_ready
                && !req.lock_warning_reported
                && now_ms.saturating_sub(req.requested_ms) >= 2_500
            {
                tracing::warn!(
                    "intimacy[club]: lap dance waiting for actor locks (player={player:#x}, client={client:#x}); cancel the dance if it does not start"
                );
                undress::request_toast(
                    "PRIVATE DANCE",
                    "Unable to position both actors. Cancel the dance and try again.",
                    4.5,
                );
                req.lock_warning_reported = true;
            }
            if locks_ready
                && player != 0
                && client != 0
                && unsafe { has_current_script_handler_locked() }
            {
                if !req.dict_requested {
                    if !unsafe { does_anim_dict_exist_locked(req.dict_hash) } {
                        tracing::warn!(
                            "intimacy[club]: lap dance dict '{}' ({:#010x}) not found -> skipping",
                            req.dict_name,
                            req.dict_hash
                        );
                        advance_next = true;
                    } else {
                        unsafe { request_anim_dict_locked(req.dict_hash) };
                        req.dict_requested = true;
                        req.requested_ms = now_ms;
                    }
                } else if unsafe { has_anim_dict_loaded_locked(req.dict_hash) } {
                    let cf_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_f_hash) };
                    let cm_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_m_hash) };
                    if cf_ptr == 0 || cm_ptr == 0 {
                        tracing::warn!(
                            "intimacy[club]: paired lap clip missing in '{}' (f={cf_ptr:#x}, m={cm_ptr:#x}) -> skipping",
                            req.dict_name
                        );
                        advance_next = true;
                    } else {
                        // Detach customer from Lucia's `CPedGroup` & flush ambient navmesh tasks so
                        // follower AI never interrupts his seated `ped_01` lap-dance clip!
                        unsafe {
                            let _ = remove_ped_from_group_locked(client);
                            let _ = clear_ped_tasks_primary_locked(player, true, true, true, true);
                            let _ = clear_ped_tasks_primary_locked(client, true, true, true, true);
                        }
                        let ok_f = unsafe {
                            task_scripted_anim_locked(
                                player,
                                req.dict_hash,
                                req.clip_f_hash,
                                -1,
                                1,
                                0,
                                0.28,
                                0.35,
                            )
                        };
                        let ok_m = unsafe {
                            task_scripted_anim_locked(
                                client,
                                req.dict_hash,
                                req.clip_m_hash,
                                -1,
                                1,
                                0,
                                0.28,
                                0.35,
                            )
                        };
                        if ok_f.is_some() && ok_m.is_some() {
                            req.dispatched = true;
                            req.playback_check_at_ms = now_ms.saturating_add(1_000);
                            st.lap_active_anim =
                                Some((req.dict_hash, req.clip_f_hash, req.clip_m_hash));
                            tracing::info!(
                                "intimacy[club]: submitted paired 1m_1f clip '{}' ({})",
                                req.label,
                                req.dict_name
                            );
                        } else {
                            tracing::warn!(
                                "intimacy[club]: unable to submit paired lap clip '{}' (player={}, client={})",
                                req.label,
                                ok_f.is_some(),
                                ok_m.is_some()
                            );
                            unsafe {
                                if ok_f.is_some() {
                                    let _ = stop_anim_task_locked(
                                        player,
                                        req.dict_hash,
                                        req.clip_f_hash,
                                        -4.0,
                                    );
                                }
                                if ok_m.is_some() {
                                    let _ = stop_anim_task_locked(
                                        client,
                                        req.dict_hash,
                                        req.clip_m_hash,
                                        -4.0,
                                    );
                                }
                            }
                            advance_next = true;
                        }
                    }
                } else if now_ms.saturating_sub(req.requested_ms) >= 2_500 {
                    tracing::warn!(
                        "intimacy[club]: timed out streaming '{}' -> skipping",
                        req.dict_name
                    );
                    advance_next = true;
                }
            }

            if advance_next {
                let rem = req.attempts_remaining.saturating_sub(1);
                if rem > 0 {
                    st.lap_move_idx = (st.lap_move_idx + 1) % LAP_DANCE_MOVES.len();
                    let mv = LAP_DANCE_MOVES[st.lap_move_idx];
                    if let Some(seat) = st.active_vip_seat {
                        let ((m_pos, m_yaw), (f_pos, f_yaw)) = compute_lap_pair_transforms(
                            &seat,
                            st.lap_move_idx,
                            st.lap_nudge_pos,
                            st.lap_nudge_yaw,
                        );
                        if client != 0 {
                            undress::request_pole_move(client, m_pos, m_yaw);
                        }
                        if player != 0 {
                            undress::request_pole_move(player, f_pos, f_yaw);
                        }
                    }
                    st.lap_anim_req = Some(PairedAnimReq {
                        dict_hash: joaat32(mv.dict),
                        clip_f_hash: joaat32(mv.clip_female),
                        clip_m_hash: joaat32(mv.clip_male),
                        label: mv.label,
                        dict_name: mv.dict,
                        requested_ms: now_ms,
                        dict_requested: false,
                        dispatched: false,
                        lock_warning_reported: false,
                        playback_check_at_ms: 0,
                        retry_at_ms: 0,
                        playback_retries_remaining: 2,
                        attempts_remaining: rem,
                        confirmed: false,
                        initial_recheck_at_ms: 0,
                    });
                } else {
                    tracing::warn!("intimacy[club]: no paired lap dance clip could be started");
                    undress::request_toast(
                        "PRIVATE DANCE",
                        "No private dance animation could be started. Cancel the dance and try again.",
                        4.5,
                    );
                    st.lap_anim_req = None;
                }
            } else {
                st.lap_anim_req = Some(req);
            }
        } else if req.playback_check_at_ms != 0 && now_ms >= req.playback_check_at_ms {
            let player = local_player_ped().unwrap_or(0);
            let female_playing =
                unsafe { is_entity_playing_anim_locked(player, req.dict_hash, req.clip_f_hash) };
            let male_playing = unsafe {
                is_entity_playing_anim_locked(st.client_ped, req.dict_hash, req.clip_m_hash)
            };
            tracing::debug!(
                "intimacy[club-lap-diag]: '{}' dict={:#010x} female_clip={:#010x} male_clip={:#010x} player={player:#x} client={:#x} client_model={:?} female_playing={female_playing:?} male_playing={male_playing:?}",
                req.label,
                req.dict_hash,
                req.clip_f_hash,
                req.clip_m_hash,
                st.client_ped,
                ped_model_key64(st.client_ped)
            );
            if req.confirmed {
                // Watchdog: after a clip was confirmed, a clothing request, ambient task or
                // physics tick can still interrupt one actor mid-move. Re-dispatch the same clip
                // immediately rather than leaving the customer visibly fidgeting until the next move.
                if lap_watchdog_ok(female_playing, male_playing) {
                    req.playback_check_at_ms = now_ms.saturating_add(700);
                    st.lap_anim_req = Some(req);
                } else {
                    tracing::debug!(
                        "intimacy[club-lap-diag]: mid-dance animation dropout on '{}' (female={female_playing:?}, male={male_playing:?}) -> re-dispatching",
                        req.label
                    );
                    unsafe {
                        if is_ped_live(player) {
                            let _ =
                                stop_anim_task_locked(player, req.dict_hash, req.clip_f_hash, -4.0);
                        }
                        if is_ped_live(st.client_ped) {
                            let _ = stop_anim_task_locked(
                                st.client_ped,
                                req.dict_hash,
                                req.clip_m_hash,
                                -4.0,
                            );
                        }
                    }
                    req.confirmed = false;
                    req.playback_retries_remaining = 2;
                    req.retry_at_ms = now_ms.saturating_add(350);
                    req.dispatched = false;
                    req.playback_check_at_ms = 0;
                    st.lap_anim_req = Some(req);
                }
            } else {
                let result = lap_playback_result(
                    female_playing,
                    male_playing,
                    req.playback_retries_remaining,
                );
                // The seated male clip can lag one blend-in behind the female clip on the first
                // check. Re-check after 300ms instead of stopping both actors and re-dispatching,
                // which is what made the customer visibly jerk mid-song.
                if result == LapPlaybackResult::Retry && req.initial_recheck_at_ms == 0 {
                    req.initial_recheck_at_ms = now_ms.saturating_add(300);
                    req.playback_check_at_ms = req.initial_recheck_at_ms;
                    tracing::debug!(
                        "intimacy[club-lap-diag]: '{}' transient first-check dropout (female={female_playing:?}, male={male_playing:?}) -> rechecking in 300ms without stopping",
                        req.label
                    );
                    st.lap_anim_req = Some(req);
                } else {
                    req.initial_recheck_at_ms = 0;
                    match result {
                        LapPlaybackResult::Confirmed => {
                            undress::request_toast("LAP DANCE", req.label, 2.5);
                            st.lap_last_confirmed_idx = Some(st.lap_move_idx);
                            st.lap_fallback_tries = 0;
                            req.confirmed = true;
                            req.playback_check_at_ms = now_ms.saturating_add(700);
                            st.lap_anim_req = Some(req);
                        }
                        LapPlaybackResult::Retry | LapPlaybackResult::Failed => {
                            let retry = req.playback_retries_remaining > 0;
                            unsafe {
                                if is_ped_live(player) {
                                    let _ = stop_anim_task_locked(
                                        player,
                                        req.dict_hash,
                                        req.clip_f_hash,
                                        -4.0,
                                    );
                                }
                                if is_ped_live(st.client_ped) {
                                    let _ = stop_anim_task_locked(
                                        st.client_ped,
                                        req.dict_hash,
                                        req.clip_m_hash,
                                        -4.0,
                                    );
                                }
                            }
                            st.lap_active_anim = None;
                            if retry {
                                tracing::warn!(
                                    "intimacy[club]: paired lap animation missing on an actor; stopping both and scheduling retry ({} left)",
                                    req.playback_retries_remaining - 1
                                );
                                req.playback_retries_remaining -= 1;
                                req.retry_at_ms = now_ms.saturating_add(350);
                                req.dispatched = false;
                                req.playback_check_at_ms = 0;
                                st.lap_anim_req = Some(req);
                            } else if st.lap_fallback_tries < 2 {
                                // Never leave the customer un-animated mid-dance: fall back to the last
                                // confirmed paired move (or skip the broken move) with a clean re-seat.
                                let fallback = lap_fallback_move_idx(
                                    st.lap_last_confirmed_idx,
                                    st.lap_move_idx,
                                    LAP_DANCE_MOVES.len(),
                                );
                                tracing::warn!(
                                    "intimacy[club]: paired lap animation '{}' failed after retry; falling back to move #{}",
                                    req.label,
                                    fallback
                                );
                                st.lap_fallback_tries = st.lap_fallback_tries.saturating_add(1);
                                st.lap_move_idx = fallback;
                                if let Some(seat) = st.active_vip_seat {
                                    let ((m_pos, m_yaw), (f_pos, f_yaw)) =
                                        compute_lap_pair_transforms(
                                            &seat,
                                            fallback,
                                            st.lap_nudge_pos,
                                            st.lap_nudge_yaw,
                                        );
                                    if st.client_ped != 0 {
                                        undress::request_pole_move(st.client_ped, m_pos, m_yaw);
                                    }
                                    if player != 0 {
                                        undress::request_pole_move(player, f_pos, f_yaw);
                                    }
                                }
                                queue_lap_move_anim(&mut st, now_ms);
                            } else {
                                tracing::warn!(
                                    "intimacy[club]: paired lap animation failed after retry; stopped both actors"
                                );
                                undress::request_toast(
                                    "PRIVATE DANCE",
                                    "Private dance animation was not confirmed on both actors.",
                                    4.5,
                                );
                                st.lap_anim_req = None;
                            }
                        }
                        LapPlaybackResult::Unknown => {
                            tracing::warn!(
                                "intimacy[club]: paired lap animation playback state unavailable"
                            );
                            undress::request_toast(
                                "PRIVATE DANCE",
                                "Private dance animation was not confirmed on both actors.",
                                4.5,
                            );
                            req.playback_check_at_ms = 0;
                            st.lap_anim_req = Some(req);
                        }
                    }
                }
            }
        }
    }
}

unsafe fn pump_offer_modal_facing_locked(st: &mut StripClubState, now_ms: u64) {
    // 9) Keep patron facing Lucia while the private dance offer modal is open
    if st.phase == ClubPhase::OfferModal {
        let cped = st.client_ped;
        if cped != 0 && is_ped_live(cped) && !is_ped_dead_or_dying(cped) {
            if !st.client_configured {
                st.client_configured = true;
                unsafe {
                    let _ = configure_escort_client_ped_locked(cped, false);
                    let _ = clear_ped_tasks_real_locked(cped);
                }
            }
            if let Some(player) = local_player_ped() {
                let facing =
                    unsafe { is_script_task_active_locked(cped, TASK_ID_TURN_TO_FACE_ENTITY) };
                if st.last_client_cmd_ms == 0
                    || (!facing && now_ms.saturating_sub(st.last_client_cmd_ms) >= 1_500)
                {
                    st.last_client_cmd_ms = now_ms;
                    unsafe {
                        let _ = task_turn_ped_to_face_entity_locked(cped, player, 20_000);
                    }
                }
            }
        }
    }
}

unsafe fn pump_dismiss_clients_locked(st: &mut StripClubState) {
    // 10) Dismiss released VIP customers cleanly back to ambient wander
    for ped in st.pending_dismiss_clients.drain(..) {
        if ped != 0 && is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
            unsafe {
                let _ = remove_ped_from_group_locked(ped);
                let _ = clear_ped_tasks_real_locked(ped);
                task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
            }
        }
    }
}

unsafe fn pump_payout_credit_locked(st: &mut StripClubState, now_ms: u64) {
    // 11) Credit real persisted Green Wallet cash payouts (`CInventory::AddItemAutoResolve`)
    if let Some(payout) = st.pending_payouts.pop() {
        let res = unsafe { add_player_cash_locked(payout.amount_usd) };
        play_text_alert_sound();
        if let Some(r) = res {
            st.pending_cash_verify = Some(PendingCashVerify {
                before: r.before,
                added_usd: payout.amount_usd,
                op_id: r.op_id,
                verify_at_ms: now_ms.saturating_add(450),
            });
            let display_bal = if r.before.is_sp_inv {
                r.after_immediate
                    .sp_96f2
                    .max(r.before.sp_96f2 + payout.amount_usd as i64)
            } else {
                r.after_immediate
                    .total
                    .max(r.before.total + payout.amount_usd as i64)
            };
            let body = if payout.is_tip {
                crate::vise::i18n::translate(
                    "+${amount} tip from the crowd! (Shift Tips: ${tips} | Cash: ${balance})",
                )
                .replace("{amount}", &payout.amount_usd.to_string())
                .replace("{tips}", &st.shift_tips_usd.to_string())
                .replace("{balance}", &display_bal.to_string())
            } else {
                crate::vise::i18n::translate("Earned +${amount} (Cash: ${balance})")
                    .replace("{amount}", &payout.amount_usd.to_string())
                    .replace("{balance}", &display_bal.to_string())
            };
            undress::request_toast(payout.toast_title, &body, 3.8);
        } else {
            tracing::warn!(
                "intimacy[club]: add_player_cash_locked(+${}) returned None",
                payout.amount_usd
            );
        }
    }
}

unsafe fn pump_cash_verify_locked(st: &mut StripClubState, now_ms: u64) {
    // 12) Deferred post-commit cash verification & native HUD cash refresh (~450ms)
    if let Some(pv) = st.pending_cash_verify {
        if now_ms >= pv.verify_at_ms {
            st.pending_cash_verify = None;
            if local_player_ped().is_some_and(is_ped_live) {
                unsafe { refresh_native_hud_cash_locked() };
                if let Some(after) = unsafe { snapshot_player_cash_locked() } {
                    let d_wallet = after.sp_96f2 - pv.before.sp_96f2;
                    tracing::debug!(
                        "intimacy[club-cash]: verified +${} (op_id=0x{:08X}): Wallet {} -> {} (delta={:+})",
                        pv.added_usd,
                        pv.op_id,
                        pv.before.sp_96f2,
                        after.sp_96f2,
                        d_wallet
                    );
                }
            }
        }
    }
}

/// While Lucia works a swapped stage slot, the game's native stripper rotation can spawn a
/// different colleague on the same slot. Hide/freeze that replacement too so the stage stays
/// exclusive, and restore her when Lucia's dance ends.
unsafe fn pump_shift_swap_rotation_guard_locked(st: &mut StripClubState, now_ms: u64) {
    let Some(swapped) = st.swapped_out_dancer.as_ref() else {
        return;
    };
    let Some(v) = st.venue_idx.and_then(|i| CLUB_VENUES.get(i)) else {
        return;
    };
    if captured_dancers::for_venue(v.id).count() == 0 {
        return;
    }
    let player = local_player_ped().unwrap_or(0);
    let slot_id = swapped.slot_id;
    let original_ped = swapped.ped;
    let spot = swapped.spot;
    let mut replacements = Vec::new();
    for_each_live_ped(player, |ped, pos, _| {
        if ped == player || ped == original_ped || !is_ped_female_human(ped) || is_lucia_ped(ped) {
            return;
        }
        let Some(d) = captured_dancers::identify_live(v.id, ped, pos) else {
            return;
        };
        if slot_id.is_some_and(|id| id != d.id) || d.slot_distance(spot) >= 1.0 {
            return;
        }
        let Some(handle) = entity_handle(ped) else {
            return;
        };
        if st.dismissed_peds.iter().any(|&(h, _)| h == handle) {
            return;
        }
        replacements.push((ped, handle, pos, entity_yaw(ped), d.id));
    });
    for (ped, handle, pos, yaw, id) in replacements {
        unsafe {
            freeze_entity_locked(ped, true);
            set_entity_collision_locked(ped, false);
            set_ped_visible_locked(ped, false);
        }
        st.dismissed_peds
            .push((handle, now_ms.saturating_add(20_000)));
        if let Some(swapped) = st.swapped_out_dancer.as_mut() {
            swapped.replacements.push((ped, handle, pos, yaw));
        }
        tracing::info!(
            "intimacy[club]: stashed rotation replacement ped={:#x} handle={:#x} slot=#{id} at ({:.2},{:.2},{:.2})",
            ped,
            handle,
            pos.x,
            pos.y,
            pos.z
        );
    }
}

unsafe fn pump_restore_swapped_dancer_locked(st: &mut StripClubState) {
    // Release a paired duet partner only when the shift finishes/aborts or a duet stop was
    // requested — never unconditionally every script tick, which tore down a freshly started
    // duet on the frame right after `begin_duet_locked`.
    if st.phase == ClubPhase::OffShift || RESTORE_SWAP_REQUESTED.load(Ordering::Acquire) {
        unsafe { end_duet_locked(st) };
    }
    // Restore the swapped-out colleague once Lucia's dance ends (or aborts / shift finishes).
    if RESTORE_SWAP_REQUESTED.swap(false, Ordering::AcqRel) {
        if let Some(d) = st.swapped_out_dancer.take() {
            // Clear the stash dismiss entries immediately so the same slot can be swapped again
            // without waiting 20 s or being blocked by a stale handle.
            st.dismissed_peds.retain(|&(h, _)| h != d.handle);
            for &(_, h, _, _) in &d.replacements {
                st.dismissed_peds.retain(|&(p, _)| p != h);
            }
            for (rped, rhandle, rspot, ryaw) in &d.replacements {
                if is_ped_live(*rped) && entity_handle(*rped) == Some(*rhandle) {
                    unsafe {
                        freeze_entity_locked(*rped, false);
                        set_entity_coords_locked(*rped, *rspot, *ryaw);
                        set_entity_collision_locked(*rped, true);
                        set_ped_visible_locked(*rped, true);
                        task_wander_standard_locked(*rped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                    }
                }
            }
            if is_ped_live(d.ped) && entity_handle(d.ped) == Some(d.handle) {
                unsafe {
                    // Unfreeze first so SET_ENTITY_COORDS is guaranteed to apply; all of this
                    // runs in one script tick under RVA_NATIVES_LOCK so CZ tasks cannot race.
                    freeze_entity_locked(d.ped, false);
                    set_entity_coords_locked(d.ped, d.spot, d.yaw);
                    set_entity_collision_locked(d.ped, true);
                    set_ped_visible_locked(d.ped, true);
                    let mut resumed = false;
                    for (dict, clip) in d.restore_anims.iter().copied().take(2) {
                        if does_anim_dict_exist_locked(dict) {
                            request_anim_dict_locked(dict);
                            if has_anim_dict_loaded_locked(dict)
                                && task_scripted_anim_locked(
                                    d.ped, dict, clip, -1, 1, 0, 0.28, 0.35,
                                )
                                .is_some()
                            {
                                resumed = true;
                                break;
                            }
                        }
                    }
                    if !resumed {
                        task_wander_standard_locked(d.ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                    }
                }
                tracing::info!(
                    "intimacy[club]: swapped-out dancer ped={:#x} restored at ({:.2},{:.2},{:.2}) anims={}",
                    d.ped,
                    d.spot.x,
                    d.spot.y,
                    d.spot.z,
                    d.restore_anims.len()
                );
            } else {
                tracing::warn!(
                    "intimacy[club]: swapped-out dancer ped={:#x} no longer live; cannot restore",
                    d.ped
                );
            }
        }
    }
}

unsafe fn pump_fade_failsafe_locked(mut st: &mut StripClubState, now_ms: u64) -> bool {
    // 0a) Guaranteed fail-safe screen fade-in so a booth transition can NEVER leave the screen black.
    let fade_failsafe_expired = st.screen_faded_by_us
        && now_ms.saturating_sub(st.screen_faded_since_ms) >= BOOTH_FADE_FAILSAFE_MS;
    if st.pending_force_fade_in || fade_failsafe_expired {
        if fade_failsafe_expired && !st.pending_force_fade_in {
            tracing::warn!(
                "intimacy[club]: booth fade fail-safe triggered after {}ms -> forcing cam_fade_in",
                now_ms.saturating_sub(st.screen_faded_since_ms)
            );
        }
        unsafe { cam_fade_in_locked(400) };
        st.pending_force_fade_in = false;
        st.screen_faded_by_us = false;
        // Remember whether the teleport completed before resetting the fade state.
        let stage_teleport_completed = matches!(
            st.booth_fade_stage,
            BoothFadeStage::HoldingBlackBeforeFadeIn
        );

        st.booth_fade_stage = BoothFadeStage::Done;

        if st.clock_out_after_booth_exit && st.phase == ClubPhase::LeavingVipBooth {
            if let (Some(player), Some((ret_pos, ret_yaw))) =
                (local_player_ped(), st.pre_booth_return.take())
            {
                unsafe {
                    let _ = clear_ped_tasks_real_locked(player);
                    set_entity_coords_locked(player, ret_pos, ret_yaw);
                }
                tracing::warn!(
                    "intimacy[club]: booth exit fail-safe teleported Lucia to saved floor spot before clock-out"
                );
            }
            let player = local_player_ped();
            clock_out_inner(
                &mut st,
                player,
                "player clocked out after booth exit fade fail-safe",
                true,
                now_ms,
            );
            return true;
        }

        // Preserve existing VIP recovery.
        if matches!(
            st.phase,
            ClubPhase::EnteringVipBooth | ClubPhase::LeavingVipBooth
        ) {
            st.phase = if st.pre_booth_return.is_some() {
                ClubPhase::InVipBoothIdle
            } else {
                ClubPhase::OnShiftFloor
            };
        }

        if let Some(recovery_phase) =
            nine1nine_phase_after_stage_recovery(st.phase, stage_teleport_completed)
        {
            st.phase = recovery_phase;
            NINE1NINE_STAGE_ACTIVE.store(
                recovery_phase == ClubPhase::OnNine1NineStage,
                Ordering::Release,
            );
            if recovery_phase == ClubPhase::OnShiftFloor {
                st.pre_stage_return = None;
            }
        }
    }
    false
}

/// How long a synced stage-twerk duet move plays before switching to the next one.
const DUET_MOVE_HOLD_MS: u64 = 3_200;
/// How long a looping cage pose plays before switching to the next paired pose.
const DUET_CAGE_POSE_HOLD_MS: u64 = 7_500;
/// Abandon a duet move if its dictionaries do not load in time.
const DUET_DICT_TIMEOUT_MS: u64 = 4_000;

/// Place Lucia beside/opposite the locked dancer and enter the paired "Dance Together" routine.
/// Unlike a shift swap, the dancer stays on stage and performs alongside Lucia.
unsafe fn begin_duet_locked(
    st: &mut StripClubState,
    swap: PendingShiftSwap,
    player: usize,
    now_ms: u64,
) {
    if player == 0
        || st.phase == ClubPhase::OffShift
        || !is_ped_live(swap.ped)
        || entity_handle(swap.ped) != Some(swap.handle)
        || st.dismissed_peds.iter().any(|&(p, _)| p == swap.handle)
    {
        return;
    }
    let Some(venue) = st.venue_idx.and_then(|i| CLUB_VENUES.get(i)) else {
        return;
    };
    let layout = duet::duet_layout(venue.id, swap.spot, swap.yaw);
    unsafe {
        set_entity_coords_locked(swap.ped, swap.spot, swap.yaw);
        set_ped_blocking_non_temp_events_locked(swap.ped, true);
        if layout.kind == duet::DuetKind::Stage {
            // Our synced twerk task replaces her native scenario animation.
            clear_ped_tasks_real_locked(swap.ped);
        }
        clear_ped_tasks_real_locked(player);
        set_entity_coords_locked(player, layout.stand, layout.yaw);
    }
    st.duet_partner = Some(DuetPartner {
        ped: swap.ped,
        handle: swap.handle,
        layout,
    });
    st.duet_move_idx = 0;
    st.duet_move_ms = now_ms;
    st.duet_loading = true;
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[club]: dance together ped={:#x} kind={:?} Lucia=({:.2},{:.2},{:.2}) dancer=({:.2},{:.2},{:.2})",
        swap.ped,
        layout.kind,
        layout.stand.x,
        layout.stand.y,
        layout.stand.z,
        swap.spot.x,
        swap.spot.y,
        swap.spot.z
    );
}

/// Advance the paired routine: stream/load dictionaries, dispatch synchronized clips to both
/// actors, and rotate moves (cage poses loop, synced stage twerk plays once per move).
unsafe fn pump_duet_locked(st: &mut StripClubState, now_ms: u64) {
    let Some(d) = st.duet_partner else {
        return;
    };
    let player = local_player_ped().unwrap_or(0);
    if st.phase == ClubPhase::OffShift
        || player == 0
        || !is_ped_live(player)
        || !is_ped_live(d.ped)
        || entity_handle(d.ped) != Some(d.handle)
    {
        tracing::info!(
            "intimacy[club]: duet guard ended ped={:#x} phase={:?} player={:#x} partner_live={} handle_match={}",
            d.ped,
            st.phase,
            player,
            is_ped_live(d.ped),
            entity_handle(d.ped) == Some(d.handle)
        );
        unsafe { end_duet_locked(st) };
        return;
    }
    let count = duet::duet_moves(d.layout);
    let (dict_a, dict_b, clip, label, looping) = duet::duet_move(d.layout, st.duet_move_idx);
    if st.duet_loading {
        unsafe {
            if !does_anim_dict_exist_locked(dict_a) || !does_anim_dict_exist_locked(dict_b) {
                if now_ms.saturating_sub(st.duet_move_ms) > DUET_DICT_TIMEOUT_MS {
                    st.duet_move_idx = (st.duet_move_idx + 1) % count;
                    st.duet_move_ms = now_ms;
                }
                return;
            }
            request_anim_dict_locked(dict_a);
            if dict_b != dict_a {
                request_anim_dict_locked(dict_b);
            }
            if !has_anim_dict_loaded_locked(dict_a) || !has_anim_dict_loaded_locked(dict_b) {
                if now_ms.saturating_sub(st.duet_move_ms) > DUET_DICT_TIMEOUT_MS {
                    st.duet_move_idx = (st.duet_move_idx + 1) % count;
                    st.duet_move_ms = now_ms;
                }
                return;
            }
            if get_anim_clip_locked(dict_a, clip) == 0 || get_anim_clip_locked(dict_b, clip) == 0 {
                st.duet_move_idx = (st.duet_move_idx + 1) % count;
                st.duet_move_ms = now_ms;
                return;
            }
            let flags = if looping { 1 } else { 0 };
            let lucia_ok =
                task_scripted_anim_locked(player, dict_a, clip, -1, flags, 0, 0.28, 0.35).is_some();
            let partner_ok =
                task_scripted_anim_locked(d.ped, dict_b, clip, -1, flags, 0, 0.28, 0.35).is_some();
            if lucia_ok && partner_ok {
                st.duet_loading = false;
                st.duet_move_ms = now_ms;
                tracing::info!(
                    "intimacy[club]: duet move {} '{label}' (Lucia + {:#x})",
                    st.duet_move_idx,
                    d.ped
                );
            } else {
                if lucia_ok {
                    stop_anim_task_locked(player, dict_a, clip, 0.35);
                }
                if partner_ok {
                    stop_anim_task_locked(d.ped, dict_b, clip, 0.35);
                }
                st.duet_move_idx = (st.duet_move_idx + 1) % count;
                st.duet_move_ms = now_ms;
            }
        }
        return;
    }
    let hold_ms = if looping {
        DUET_CAGE_POSE_HOLD_MS
    } else {
        DUET_MOVE_HOLD_MS
    };
    if now_ms.saturating_sub(st.duet_move_ms) >= hold_ms {
        unsafe {
            stop_anim_task_locked(player, dict_a, clip, 0.35);
            stop_anim_task_locked(d.ped, dict_b, clip, 0.35);
        }
        st.duet_move_idx = (st.duet_move_idx + 1) % count;
        st.duet_move_ms = now_ms;
        st.duet_loading = true;
    }
}

/// Stop the paired routine and hand the dancer back to the club scenario.
unsafe fn end_duet_locked(st: &mut StripClubState) {
    let Some(d) = st.duet_partner.take() else {
        return;
    };
    let player = local_player_ped().unwrap_or(0);
    if !st.duet_loading {
        let (dict_a, dict_b, clip, _, _) = duet::duet_move(d.layout, st.duet_move_idx);
        unsafe {
            if player != 0 && is_ped_live(player) {
                stop_anim_task_locked(player, dict_a, clip, 0.35);
            }
            if is_ped_live(d.ped) && entity_handle(d.ped) == Some(d.handle) {
                stop_anim_task_locked(d.ped, dict_b, clip, 0.35);
            }
        }
    }
    if player != 0 && is_ped_live(player) {
        // Clear both task trees: `task_scripted_anim_locked` can sit in the primary tree, and
        // `clear_ped_tasks_real_locked` (CLEAR_PED_SECONDARY_TASK) leaves it playing forever.
        let _ = unsafe { clear_ped_tasks_primary_locked(player, true, true, true, true) };
    }
    duet::release_partner(d.ped, d.handle, d.layout.kind);
    st.duet_loading = false;
    tracing::info!("intimacy[club]: duet with ped={:#x} ended", d.ped);
}

unsafe fn stash_shift_swap_dancer_locked(
    st: &mut StripClubState,
    swap: PendingShiftSwap,
    player: usize,
    now_ms: u64,
) {
    let mut ped = swap.ped;
    let mut handle = swap.handle;
    let venue = st.venue_idx.and_then(|i| CLUB_VENUES.get(i));
    let mut slot_id = venue.and_then(|v| {
        let pos = entity_world_pos(ped).unwrap_or(swap.spot);
        captured_dancers::identify_live(v.id, ped, pos).map(|d| d.id)
    });
    let mut target_valid = player != 0 && is_ped_live(ped) && entity_handle(ped) == Some(handle);
    // The game's native stripper rotation can replace the ped during the 2 s choice modal.
    // Re-resolve the current occupant of this exact stage slot so the new colleague is the one
    // hidden off-stage instead of leaving her on the pole beside Lucia.
    if !target_valid {
        if let Some(v) = venue {
            let mut found = None;
            for_each_live_ped(player, |cand, pos, _| {
                if found.is_some() || cand == player || !is_ped_female_human(cand) {
                    return;
                }
                if let Some(d) = captured_dancers::identify_live(v.id, cand, pos)
                    && slot_id.is_none_or(|id| d.id == id)
                    && let Some(h) = entity_handle(cand)
                    && !st.dismissed_peds.iter().any(|&(p, _)| p == h)
                {
                    found = Some((cand, h, d.id));
                }
            });
            if let Some((cand, h, id)) = found {
                tracing::info!(
                    "intimacy[club]: shift swap target rotated ped={:#x}->{:#x} slot=#{id}",
                    swap.ped,
                    cand
                );
                ped = cand;
                handle = h;
                slot_id = Some(id);
                target_valid = true;
            }
        }
    }
    let already_dismissed = st.dismissed_peds.iter().any(|&(p, _)| p == handle);
    if target_valid && !already_dismissed {
        let stash_pos = shift_swap_stash_pos(swap.spot, swap.yaw);
        let mut restore_anims = Vec::new();
        unsafe {
            if let Some(anims) = active_scripted_anim_hashes_locked(ped) {
                restore_anims.extend(anims);
            }
            if let Some(pair) = current_anim_play_hashes_locked(ped)
                && !restore_anims.contains(&pair)
            {
                restore_anims.push(pair);
            }
            set_entity_coords_locked(ped, stash_pos, swap.yaw);
            set_entity_collision_locked(ped, false);
            set_ped_visible_locked(ped, false);
            freeze_entity_locked(ped, true);
        }
        st.dismissed_peds
            .push((handle, now_ms.saturating_add(20_000)));
        st.swapped_out_dancer = Some(SwappedOutDancer {
            ped,
            handle,
            spot: swap.spot,
            yaw: swap.yaw,
            restore_anims,
            slot_id,
            replacements: Vec::new(),
        });
        // A captured brass-pole dancer's probed cylinder is authoritative for Lucia's grip.
        let lucia_spot = swap.pole.unwrap_or(swap.spot);
        unsafe { set_entity_coords_locked(player, lucia_spot, swap.yaw) };
        tracing::info!(
            "intimacy[club]: shift swap ped={:#x} stashed at ({:.2},{:.2},{:.2}) -> Lucia at ({:.2},{:.2},{:.2}) dance={:?}",
            ped,
            stash_pos.x,
            stash_pos.y,
            stash_pos.z,
            lucia_spot.x,
            lucia_spot.y,
            lucia_spot.z,
            swap.dance
        );
    } else {
        tracing::warn!(
            "intimacy[club]: shift swap stash skipped ped={:#x} handle={:#x} valid={target_valid} dismissed={already_dismissed}",
            ped,
            handle
        );
    }
}

unsafe fn start_shift_swap_dance(player: usize, swap: PendingShiftSwap) -> bool {
    let started = match swap.dance {
        ShiftSwapDance::Pole => {
            let pole_spot = swap.pole.unwrap_or(swap.spot);
            if crate::interaction::escort::rescan_nearby_pole(pole_spot) {
                crate::interaction::escort::request_start_nearby_pole_dance()
            } else {
                tracing::warn!(
                    "intimacy[club]: shift swap pole not found at ({:.2},{:.2},{:.2}) (spot=({:.2},{:.2},{:.2}))",
                    pole_spot.x,
                    pole_spot.y,
                    pole_spot.z,
                    swap.spot.x,
                    swap.spot.y,
                    swap.spot.z
                );
                false
            }
        }
        ShiftSwapDance::StageFloor => {
            crate::interaction::escort::request_start_club_stage_dance(player, "STAGE DANCE", 0)
        }
        ShiftSwapDance::CageStage | ShiftSwapDance::Nine1NineStage => {
            let spec = if swap.dance == ShiftSwapDance::CageStage {
                &DELIGHTS_CAGE_STAGE_SPEC
            } else {
                &NINE1NINE_STAGE_DANCE_SPEC
            };
            let start_idx = spec
                .start_style
                .and_then(crate::interaction::escort::stage_dance_style_index)
                .unwrap_or(0);
            crate::interaction::escort::request_start_club_stage_dance(
                player,
                spec.toast_title,
                start_idx,
            )
        }
    };
    if !started {
        // No dance to end later: put the colleague back right away.
        notify_shift_swap_dance_ended();
    }
    started
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dancer_choice_is_consumed_only_after_confirmation() {
        let swap = PendingShiftSwap {
            ped: 0x1234,
            handle: 0x56,
            spot: Vec3::new(-684.7, 1218.5, 4.05),
            yaw: -0.4,
            dance: ShiftSwapDance::Pole,
            pole: None,
        };
        let mut st = StripClubState::new();
        st.phase = ClubPhase::OfferModal;
        st.pending_shift_swap = Some(swap);
        // The script pump must not fire before the player picks a slot from the VISE modal.
        let (duet, swap) = take_confirmed_dancer_choice(&mut st);
        assert!(duet.is_none() && swap.is_none());
        assert!(st.pending_shift_swap.is_some());
        assert_eq!(st.phase, ClubPhase::OfferModal);
        // Once the choice handler moves to OnShiftFloor, the swap is consumed exactly once.
        st.phase = ClubPhase::OnShiftFloor;
        let (duet, swap) = take_confirmed_dancer_choice(&mut st);
        assert!(duet.is_none());
        assert_eq!(swap.map(|s| s.handle), Some(0x56));
        let (duet, swap) = take_confirmed_dancer_choice(&mut st);
        assert!(duet.is_none() && swap.is_none());
    }

    #[test]
    fn swap_only_slot_needs_no_secondary_choice_modal() {
        // JOH #6 brass pole has no authored paired routine, so Y executes the swap directly from
        // OnShiftFloor: no modal phase, no PENDING_CHOICE, consumed once by the script pump.
        let pole = captured_dancers::CAPTURED_DANCERS
            .iter()
            .find(|d| d.id == 6)
            .unwrap();
        assert!(!duet::has_duet_routine(pole.venue, pole.stage_stand));
        let mut st = StripClubState::new();
        st.phase = ClubPhase::OnShiftFloor;
        st.pending_shift_swap = Some(PendingShiftSwap {
            ped: 0x1234,
            handle: 0x56,
            spot: pole.stage_stand,
            yaw: pole.stage_yaw,
            dance: ShiftSwapDance::Pole,
            pole: pole.pole,
        });
        assert_eq!(
            take_confirmed_dancer_choice(&mut st).1.map(|s| s.handle),
            Some(0x56)
        );
        assert!(st.pending_shift_swap.is_none());
    }

    #[test]
    fn lap_playback_retries_confirmed_failure_but_not_unknown_state() {
        assert_eq!(
            lap_playback_result(Some(true), Some(true), 1),
            LapPlaybackResult::Confirmed
        );
        assert_eq!(
            lap_playback_result(Some(true), Some(false), 1),
            LapPlaybackResult::Retry
        );
        assert_eq!(
            lap_playback_result(Some(true), Some(false), 0),
            LapPlaybackResult::Failed
        );
        assert_eq!(
            lap_playback_result(None, Some(true), 1),
            LapPlaybackResult::Unknown
        );
        assert_eq!(
            lap_playback_result(None, Some(false), 1),
            LapPlaybackResult::Retry
        );
        assert_eq!(
            lap_fallback_move_idx(Some(0), 2, LAP_DANCE_MOVES.len()),
            0,
            "failed rear move falls back to the last confirmed front move"
        );
        assert_eq!(
            lap_fallback_move_idx(None, 2, LAP_DANCE_MOVES.len()),
            3,
            "without a confirmed move, skip the broken one"
        );
        assert!(lap_watchdog_ok(Some(true), Some(true)));
        assert!(!lap_watchdog_ok(Some(true), None));
        assert!(!lap_watchdog_ok(None, Some(true)));
        assert!(!lap_watchdog_ok(Some(false), Some(true)));
    }

    #[test]
    fn private_dance_invite_requires_a_live_targeted_male_on_foot() {
        assert!(can_invite_private_dance_target(
            true, false, true, false, 2.0, 1.0, false
        ));
        assert!(!can_invite_private_dance_target(
            true, false, false, false, 2.0, 1.0, false
        ));
        assert!(!can_invite_private_dance_target(
            true, false, true, true, 2.0, 1.0, false
        ));
        assert!(!can_invite_private_dance_target(
            true, true, true, false, 2.0, 1.0, false
        ));
        assert!(!can_invite_private_dance_target(
            true,
            false,
            true,
            false,
            PATRON_OFFER_RANGE_M + 0.1,
            1.0,
            false
        ));
        assert!(!can_invite_private_dance_target(
            true, false, true, false, 2.0, 2.0, false
        ));
        assert!(!can_invite_private_dance_target(
            true, false, true, false, 2.0, 1.0, true
        ));
        assert!(should_show_private_dance_invite(true, true, true, false));
        assert!(!should_show_private_dance_invite(false, true, true, false));
        assert!(!should_show_private_dance_invite(true, false, true, false));
        assert!(!should_show_private_dance_invite(true, true, false, false));
        // Vanilla hold prompt on the shared key: yield instead of showing our entry.
        assert!(!should_show_private_dance_invite(true, true, true, true));
    }

    #[test]
    fn private_booth_lifecycle_retains_the_active_shift_venue() {
        for phase in [
            ClubPhase::EnteringVipBooth,
            ClubPhase::LapDancing,
            ClubPhase::UpsellModal,
            ClubPhase::InVisfVipScene,
            ClubPhase::InVipBoothIdle,
            ClubPhase::LeavingVipBooth,
        ] {
            assert!(is_private_booth_lifecycle(phase, true), "{phase:?}");
        }
        assert!(!is_private_booth_lifecycle(
            ClubPhase::InVipBoothIdle,
            false
        ));
        assert!(!is_private_booth_lifecycle(ClubPhase::OnShiftFloor, true));
    }

    #[test]
    fn booth_fade_wait_and_fade_in_timing_guards() {
        // Never teleport prematurely before min black duration even if IsFadedOut flips early
        assert!(!should_complete_fade_out_wait(true, 100));
        assert!(should_complete_fade_out_wait(true, BOOTH_FADE_MIN_WAIT_MS));
        // Always advance on timeout even if IsFadedOut never reports true
        assert!(!should_complete_fade_out_wait(
            false,
            BOOTH_FADE_MIN_WAIT_MS
        ));
        assert!(should_complete_fade_out_wait(
            false,
            BOOTH_FADE_OUT_TIMEOUT_MS
        ));

        // Fade-in waits for min settle when ready, or max timeout as safety net
        assert!(!should_begin_fade_in(
            true,
            100,
            BOOTH_HOLD_LAP_MIN_MS,
            BOOTH_HOLD_LAP_MAX_MS
        ));
        assert!(should_begin_fade_in(
            true,
            BOOTH_HOLD_LAP_MIN_MS,
            BOOTH_HOLD_LAP_MIN_MS,
            BOOTH_HOLD_LAP_MAX_MS
        ));
        assert!(!should_begin_fade_in(
            false,
            BOOTH_HOLD_LAP_MIN_MS,
            BOOTH_HOLD_LAP_MIN_MS,
            BOOTH_HOLD_LAP_MAX_MS
        ));
        assert!(should_begin_fade_in(
            false,
            BOOTH_HOLD_LAP_MAX_MS,
            BOOTH_HOLD_LAP_MIN_MS,
            BOOTH_HOLD_LAP_MAX_MS
        ));
    }

    #[test]
    fn dance_prompts_use_strip_toggle_and_stop_only_clock_out_after_stop() {
        assert_eq!(
            dance_prompt_labels("Next Dance"),
            ("Next Dance", "Strip / Restore Outfit", "Stop Dancing")
        );
        assert_eq!(
            dance_prompt_labels("Next Cage Dance"),
            ("Next Cage Dance", "Strip / Restore Outfit", "Stop Dancing")
        );
        for (_, secondary, cancel) in [
            dance_prompt_labels("Next Dance"),
            dance_prompt_labels("Next Cage Dance"),
        ] {
            assert_eq!(secondary, "Strip / Restore Outfit");
            assert_eq!(cancel, "Stop Dancing");
            assert_ne!(cancel, "Clock Out");
        }
    }
}
