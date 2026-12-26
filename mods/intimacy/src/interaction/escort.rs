//! Female-Side VISF Stripper Pole Dancing, Street Twerking & Street Escort Solicitation Loop.
//!
//! Works for **Lucia** (`LUCIA_MODEL_KEY`) and all Character-Swapped playable female cast members
//! (**Mandy**, **Vicki**, etc. — detected natively on Lucia's ped via `undress::detect_swapped_female_profile`).
//!
//! ## Features
//! 1. **Apartment & Club Stripper Pole Dancing (100% Real native in-game Clips):**
//!    - Detects the real stripper pole in the 50% save apartment (`nm16_apt1b_lounge_pole_tidy`,
//!      `key64 = 0x3224_D252_8650_0794` inside `nm16_apt_1_gfa_bespoke`) plus real strip-club stage
//!      poles via `CObjectPool` / `CBuildingPool` + `WorldProbe` floor snap.
//!    - Shows native bottom-right `CUiPrompt` `[X / G] Dance on Pole` and streams/plays the game's real
//!      `joh@pole_dancer`, `delights@single_pole_dancer`, `delights@pole_dancer@counterclockwise`, and
//!      `ambient@scenarios@prop@stripperpole` animations via `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`).
//!    - In-dance native `CUiPrompt` controls: `[Y/E] Next Pole Move`, `[X/G] Strip / Restore Outfit`,
//!      `[B] Stop Dancing` (KB+M & Controller).
//! 2. **Twerk Anywhere (On Foot):**
//!    - While aiming / holding target lock, press **`F`** (KB) or **`Y`** (Controller) to start street twerking;
//!      no NPC needs to be targeted.
//!    - Streams/plays the game's real `scripted@non_interactive_events@ped_twerk@showoff_twerk` (standing &
//!      hands-on-ground twerk loops) and `ambient@scenarios@stand@dance@twerk@female_a/b` clips.
//! 3. **Street Solicitation -> Client Pulls Up -> Drives & Parks -> VISF Car Sex -> Real Cash Payout:**
//!    - Twerking outdoors near a road enters native mission state (`uiObjectivesDataProvider` bottom-center
//!      objective bar + `CBlipManager` blip + `MAP::SET_BLIP_ROUTE` GPS).
//!    - Attracts a real passing male NPC driver (`CVehiclePool` + `CSeatManager::GetPedInSeat` + `is_ped_male_human` + empty passenger seat),
//!      records the exact player/client/vehicle binding, and tasks him to pull up and follow Lucia
//!      on foot until the price is confirmed (`TASK_VEHICLE_DRIVE_TO_COORD_LONGRANGE` `0x044D_A330`
//!      + `TASK_VEHICLE_PARK` `0x044D_8670`).
//!    - Stopping before negotiation releases that binding and returns the client to his original
//!      vehicle/state. After negotiation, cancelling switches to the hostile/calm client reaction
//!      flow before returning him to the recorded vehicle.
//!    - Native `CUiPrompt` `[Y/E] Negotiate with Client` opens the VISE choice alert page
//!      choice dialog (`$200` Keep Outfit / `$350` Naked / Wave Off).
//!    - Lucia boards the front passenger seat (`TASK_ENTER_VEHICLE` seat `0`), client drives to a quiet
//!      secluded spot & parks (or pulls over early anytime via `[X/G] Tell Client to Park Here`, or Lucia
//!      can take the wheel herself), VISF launches its native `car_front` / `car_rear` car sex scene with
//!      skin-tone-matched male genitals + VI CBBE + breast/butt jiggle, and on exit credits real persisted
//!      Green Wallet cash (`CInventory::AddItemAutoResolve` `0x02EC_47E0` + `HUD_REFRESH_ALL_CASH`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::audio::{CTX_GENERIC_CURSE_HIGH, CTX_GENERIC_SHOCKED, CTX_GET_LOST};
use crate::furniture::{self, FurnitureTarget};
use crate::furniture_catalog::FurnitureKind;
use crate::math::{Vec3, joaat32};
use crate::native_ui::KitchenChoice;
use crate::pack::StripLevel;
use crate::rva::{
    ANIM_FLAG_EXTRACT_INITIAL_OFFSET, ANIM_FLAG_LOOPING, ANIM_FLAG_NOT_INTERRUPTABLE,
    ANIM_FLAG_OVERRIDE_PHYSICS, ANIM_FLAG_USE_KINEMATIC_PHYSICS, DEFAULT_NAVMESH_FINAL_HEADING,
    DRIVING_MODE_TAXI, LiveCashSnapshot, PinnedPedModelReq, TASK_ID_CONTROL_MOVEMENT,
    TASK_ID_ENTER_VEHICLE, TASK_ID_LEAVE_VEHICLE, TASK_ID_SCRIPTED_ANIM,
    TASK_ID_TURN_TO_FACE_ENTITY, TASK_ID_VEHICLE_DRIVE_TO_COORD, TASK_TYPE_ENTER_VEHICLE, WORLD_PROBE_FLAGS_MAP,
    WORLD_PROBE_FLAGS_MAP_AND_PROPS, add_native_blip_modifier_locked, add_player_cash_locked,
    clear_native_blip_route_locked, clear_native_objective_text,
    clear_ped_tasks_immediately_real_locked, clear_ped_tasks_primary_locked,
    clear_ped_tasks_real_locked, clip_initial_mover_pos_locked, configure_escort_client_ped_locked,
    create_native_blip_at_coords_locked, default_model_look, does_anim_dict_exist_locked,
    entity_basis_and_pos, entity_bone_world_pos, entity_handle, entity_is_visible,
    entity_model_key64_and_aabb, entity_world_pos, entity_yaw, find_model_look_by_outfit,
    find_vehicle_front_occupants, for_each_live_building, for_each_live_object, for_each_live_ped,
    for_each_live_vehicle, gameplay_cam_frame, get_anim_clip_locked, get_interior_at_coords,
    get_script_task_status_locked, has_anim_dict_loaded_locked, has_current_script_handler_locked,
    has_look_loaded, is_cellphone_active, is_first_person_view_active, is_lucia_ped,
    is_ped_dead_or_dying, is_ped_in_group_of_locked, is_ped_live, is_ped_male_human,
    is_ped_task_active,
    is_ped_task_active_in_primary_tree,
    is_script_task_active_locked, is_vehicle_live, local_player_ped, ped_current_vehicle,
    ped_gender_debug, play_text_alert_sound, probe_world_ray, queue_destroy_entity_locked,
    refresh_native_hud_cash_locked, remove_native_blip_locked, remove_ped_from_group_locked,
    request_anim_dict_locked,
    script_cam_configure_locked, script_cam_create_locked, script_cam_destroy_locked,
    script_cam_exists_locked, script_cam_render_locked, script_cam_set_active_locked,
    set_entity_coords_locked, set_group_formation_locked, set_group_separation_range_locked,
    set_native_blip_coords_locked, set_native_blip_route_locked, set_native_gps_blip_locked,
    set_native_objective_text, set_ped_as_group_member_locked,
    set_ped_blocking_non_temp_events_locked, set_ped_config_flag_locked,
    set_ped_into_vehicle_locked, set_ped_never_leaves_group_locked, set_ped_passenger_opt_locked,
    set_ped_visible_locked,
    set_vehicle_exclusive_driver_locked, set_vehicle_individual_door_lock_locked,
    set_vehicle_lock_flag_locked, snapshot_player_cash_locked, spawn_world_ped_stock_locked,
    stop_anim_task_locked, task_combat_ped_locked, task_enter_vehicle_locked,
    task_follow_nav_mesh_to_coord_locked, task_leave_vehicle_locked,
    task_scripted_anim_at_origin_locked, task_scripted_anim_locked,
    task_turn_ped_to_face_entity_locked, task_vehicle_drive_to_coord_taxi_locked,
    task_vehicle_drive_wander_locked, task_vehicle_park_locked, task_wander_standard_locked,
    unlock_vehicle_doors_locked, vehicle_door_lock_state, vehicle_num_seats,
};
use crate::undress::{self, MaleNudeProfile};

// ============================================================================
// Constants & Verified Native Catalogs
// ============================================================================

const RATE_KEEP_OUTFIT_USD: u32 = 200;
const RATE_NAKED_USD: u32 = 350;
const CLIENT_NEGOTIATION_HOLD_MS: u64 = 300_000;
const CLIENT_LEAVE_VEHICLE_WARP_FLAG: u32 = 0x10;

/// Verified native in-game companion blip style, sprite & GPS modifier hashes
/// (identical to `bootycall.rs` & `mod-burglary/src/burglary.rs`, live-verified on radar + map).
const BLIP_STYLE_OBJECTIVE: u32 = 0x1857_A152;
const BLIP_MODIFIER_GPS_WAYPOINT: u32 = 0x17A6_64B2;

/// Verified adult male street client archetypes (reused from live-verified `pester.rs` male cast,
/// spawned via `bootycall.rs`'s `POPTYPE_MISSION` pipeline so clients never despawn mid-encounter).
#[derive(Clone, Copy)]
struct StreetClientArchetype {
    name: &'static str,
    model_key: u64,
    outfit_id: u32,
    nude_profile: MaleNudeProfile,
}

fn client_dismiss_needs_combat_cleanup(phase: SolicitPhase) -> bool {
    phase == SolicitPhase::ClientAttacking
}

fn client_must_stay_on_foot(phase: SolicitPhase, now_ms: u64, hold_until_ms: u64) -> bool {
    let _ = (now_ms, hold_until_ms);
    matches!(
        phase,
        SolicitPhase::ClientWaiting | SolicitPhase::Negotiating
    )
}

/// True once the client has stepped out for a street encounter and must stay on foot until we
/// explicitly board him for the drive to the secluded spot. Covers the period right after
/// `TASK_LEAVE_VEHICLE` in `ClientWalkingToPlayer`, where the taxi script still re-attaches a
/// native `TASK_ENTER_VEHICLE` and otherwise drags him back into the car.
fn client_on_foot_guard_active(
    phase: SolicitPhase,
    in_original_vehicle: bool,
    now_ms: u64,
    hold_until_ms: u64,
) -> bool {
    client_must_stay_on_foot(phase, now_ms, hold_until_ms)
        || (phase == SolicitPhase::ClientWalkingToPlayer && !in_original_vehicle)
}

/// In `FollowToCar`, only a boarding command issued by us (`client_boarding_seat.is_some()`) may
/// put the client into the car; a leftover native `TASK_ENTER_VEHICLE` must be aborted instead.
fn native_entry_premature_in_follow_to_car(
    in_original_vehicle: bool,
    native_entering: bool,
    our_boarding_pending: bool,
) -> bool {
    !in_original_vehicle && native_entering && !our_boarding_pending
}

fn client_entry_needs_abort(
    must_stay_on_foot: bool,
    in_original_vehicle: bool,
    script_entering: bool,
    native_entering: bool,
) -> bool {
    must_stay_on_foot && !in_original_vehicle && (script_entering || native_entering)
}

/// True once a client vehicle has pulled up / parked close enough for him to step out.
/// The 48 m stopped-car branch matches `scan_nearby_parked_client_car`'s spawn radius: a
/// companion spawned into an already-parked car whose `TASK_VEHICLE_DRIVE_TO_COORD` never
/// moves the car must still reach `ClientWalkingToPlayer` instead of timing out in-car.
fn client_approaching_pulled_over(
    d2: f32,
    elapsed_ms: u64,
    still_ms: u64,
    now_ms: u64,
) -> bool {
    if d2 <= 15.0 || (d2 <= 32.0 && elapsed_ms >= 4_000) {
        return true;
    }
    let stopped = still_ms != 0 && now_ms.saturating_sub(still_ms) >= 1_000;
    d2 <= 48.0 && stopped && elapsed_ms >= 2_500
}

/// `TASK_LEAVE_VEHICLE` status 0/1 means pending/running. Only honor it as an in-flight
/// exit for a short grace window after our own command: a stuck leave task must never
/// permanently suppress retries and trap the client inside his car.
fn client_leave_should_retry(
    elapsed_ms: u64,
    since_last_cmd_ms: u64,
    cmd_sent: bool,
    leaving_task_active: bool,
) -> bool {
    if !cmd_sent {
        return true;
    }
    if leaving_task_active && since_last_cmd_ms < 2_500 {
        return false;
    }
    let min_interval = if elapsed_ms >= 3_000 { 1_800 } else { 2_800 };
    since_last_cmd_ms >= min_interval
}

/// Escalate to the warp exit flag quickly if the normal door exit hangs.
fn client_leave_warp_flag(elapsed_ms: u64) -> u32 {
    if elapsed_ms >= 3_000 {
        CLIENT_LEAVE_VEHICLE_WARP_FLAG
    } else {
        0
    }
}

fn client_boarding_seat(
    driver: Option<usize>,
    passenger: Option<usize>,
    player: Option<usize>,
    player_entering: bool,
) -> Option<i32> {
    let player = player?;
    if player_entering {
        None
    } else if driver.is_none() {
        Some(-1)
    } else if driver == Some(player) && passenger.is_none() {
        Some(0)
    } else {
        None
    }
}

fn client_driver_entry_conflicts(
    client_entering: bool,
    client_seat: Option<i32>,
    player_entering: bool,
    player_driving: bool,
) -> bool {
    client_entering && client_seat == Some(-1) && (player_entering || player_driving)
}

fn both_ride_participants_seated(
    player_in_car: bool,
    client_in_car: bool,
    player_entering: bool,
    client_entering: bool,
    driver: Option<usize>,
    player: usize,
    client: usize,
) -> bool {
    player_in_car
        && client_in_car
        && !player_entering
        && !client_entering
        && (driver == Some(player) || driver == Some(client))
}

/// The client may board the driver seat first, but the car must never pull away before Lucia is
/// inside. The game's Taxi script keeps re-attaching `TASK_VEHICLE_DRIVE_TO_COORD` (and can roll
/// the car) even after our one-shot `TASK_VEHICLE_PARK`; while Lucia is still outside we must keep
/// clearing native drive tasks and re-asserting the park hold.
fn client_preboard_hold_needed(
    phase: SolicitPhase,
    client_in_original_vehicle: bool,
    player_in_original_vehicle: bool,
    driver: Option<usize>,
    client: usize,
    drive_active: bool,
    speed_mps: f32,
) -> bool {
    phase == SolicitPhase::FollowToCar
        && client_in_original_vehicle
        && !player_in_original_vehicle
        && driver == Some(client)
        && (drive_active || speed_mps > 0.45)
}

const STREET_CLIENT_ROSTER: &[StreetClientArchetype] = &[
    StreetClientArchetype {
        name: "Mateo",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: 0x78E3_6BA3,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Devon",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x1F9D_7095,
        nude_profile: MaleNudeProfile::deep_brown(),
    },
    StreetClientArchetype {
        name: "Luke",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: 0xF5A1_57D8,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Rafa",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0xA2A7_F6AC,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Nico",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: 0xA3C1_5B42,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Tariq",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x7C45_A9E8,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
];

/// Ped world Z offset above physical floor (`SKEL_L_Toe0 ~ -0.966 m`).
const PED_STANDING_HALF_HEIGHT: f32 = 0.965;
/// Distance from the true pole cylinder axis where Lucia anchors while dancing (`0.0m`:
/// Native pole clips orbit around the local `(0, 0)` pole axis; collision is disabled + root
/// frozen at `tid == 0` so Havok cannot push her off the solid `CBuilding` pole).
const POLE_EXIT_STANDOFF_M: f32 = 0.72;
/// Maximum distance from a stripper pole to show `[X / G] Dance on Pole`.
const POLE_PROMPT_MAX_DIST_M: f32 = 1.95;

/// Verified 64-bit `mm3_64` archetype keys for the composite apartment lounge+pole props (`levels.rpf`).
const APT_LOUNGE_POLE_TIDY_KEY: u64 = 0x3224_D252_8650_0794;
const APT_LOUNGE_POLE_KEY: u64 = 0x3A92_0115_7BB4_83B5;

/// Verified 64-bit `mm3_64` archetype keys for real the Xbox title stripper poles (`levels.rpf`).
const STRIPPER_POLE_KEYS: &[u64] = &[
    0x3224_D252_8650_0794, // nm16_apt1b_lounge_pole_tidy (50% save Crosstown Story Apartment!)
    0x3A92_0115_7BB4_83B5, // nm16_apt1b_lounge_pole
    0xCCDB_E5B7_CA57_D115, // prop_am_stripper_pole_01a
    0x643F_6283_3B9F_C25D, // prop_am_strip_pole_01a
    0xDADD_9F56_1770_556B, // prop_strip_pole_01
];

/// Verified native in-game animation move definition (`dict_name` + `clip_name` from `anim.rpf` / `story000.rpf`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct NativeDanceMove {
    label: &'static str,
    dict: &'static str,
    /// Optional pre-resolved 32-bit `fwAnimManager` dictionary hash (`0` = compute `joaat32(dict)`).
    dict_hash_override: u32,
    clip: &'static str,
    /// Optional pre-resolved clip name hash for captured clips whose exact `crClip` name has not
    /// been recovered yet (`0` = compute `joaat32(clip)`). `FindClip` / `TASK_SCRIPTED_ANIMATION`
    /// only ever consume the hash, so a descriptive placeholder `clip` stays safe for logging
    /// while the observed hash dispatches the real animation.
    clip_hash_override: u32,
    looping: bool,
    /// Optional pole cylinder base `(x, y, floor_z)` in this clip's authored scene space when the
    /// scene origin is offset from the pole (e.g. `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`
    /// in Crosstown Story Apartment `nm16_apt_1_gfa_bespoke`, where `S_world = (-468.140, 1237.740, 8.850)`
    /// at `0°` yaw and the pole base sits at `(-469.003, 1240.586, 7.097)` -> `(-0.863, +2.846, -1.753)`).
    /// When `Some([px, py, pz])`, `compute_native_pole_origin` places `origin_pos = pole_pos - R(scene_yaw) * P_local`
    /// with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` so the authored pole maps dead-center onto any pole in the world.
    scene_pole_local: Option<[f32; 3]>,
    /// Measured local `(right, fwd)` coordinates in Lucia's frame where this clip's gripping
    /// hand(s) hold the virtual pole; used only when a clip lacks a pole-local authored mover.
    grip_right: f32,
    grip_fwd: f32,
    /// Measured vertical Z offset applied on top of `floor_z + PED_STANDING_HALF_HEIGHT` on frame 0
    /// so each clip lands flush on the stage deck without mid-air spawning.
    base_z_offset: f32,
    /// Marks a multi-pole vignette anchor (Delights big stage) whose clips are authored around
    /// different poles, so no single `scene_pole_local` can serve them all. For these anchors the
    /// dispatch path looks up `clip_pole_grips` by the live clip name and derives a per-clip
    /// `scene_pole_local` from the clip's own `clip_init_mover`.
    scene_pole_from_clip_init: bool,
    /// Per-clip `(grip_hand_local_x, grip_hand_local_y)`: the gripping hand's offset from the
    /// clip's authored initial origin `m` in local scene space. Used only for
    /// `scene_pole_from_clip_init` anchors: `P_local = m + grip_local` puts the gripping hand
    /// dead-center on the world pole via the verified `scene_pole_local` branch. Measured from
    /// `intimacy[pole-align]` `rhand_d` (right hand at ~floor+1.50m) over two live sessions.
    clip_pole_grips: &'static [(&'static str, f32, f32)],
    /// Extra vertical offset applied to the scene origin (extract path AND grip-anchor path).
    /// Authored "high" hangs (`a_high_base_ped_00`) otherwise start with the pelvis ~1.36m
    /// below the stage deck, i.e. clipping straight through the floor.
    origin_z_offset: f32,
}

impl NativeDanceMove {
    #[inline]
    fn resolved_dict_hash(self) -> u32 {
        if self.dict_hash_override != 0 {
            self.dict_hash_override
        } else {
            joaat32(self.dict)
        }
    }

    #[inline]
    fn resolved_clip_hash(self) -> u32 {
        if self.clip_hash_override != 0 {
            self.clip_hash_override
        } else {
            joaat32(self.clip)
        }
    }
}

/// Real native stripper pole dance, Lucia's own apartment pole practice, and Jack of Hearts VIP
/// spinning moves verified in `anim.rpf` & `story000.rpf`. Dispatched natively via
/// `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`) with world scene origin (`initial_pos` +
/// `initial_rot` in degrees) + kinematic physics + `AF_EXTRACT_INITIAL_OFFSET`.
/// Non-looping spin clips automatically advance to the next looping pose on completion.
/// Native pole moves. `(grip_right, grip_fwd)` is the frame-0 gripping hand's XY relative to
/// `SKEL_ROOT`, calibrated from RPF-decoded `.zcd` bone tracks via
/// `tools/intimacy/pole_grip_from_rpf.py`. Anchors verified within 2..5cm in-game (pose A/C/B-low,
/// VIP low/CCW/high-C spins) are preserved; Lucia's apartment practice uses its 1mm-verified
/// `scene_pole_local` and is never altered by grip calibration.
const POLE_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Pole Pose B (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "b_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.054,
        grip_fwd: -0.071,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Lucia Pole Practice",
        dict: "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "pole_dance_practice_lucia",
        looping: true,
        // Verified to 1mm in `story000.rpf sub=371 #24` (`0x3059_5318`) + `nm16_apt_1_gfa_bespoke`:
        // scene origin `S = (-468.140, 1237.740, 8.850)` @ 0deg; pole base `(-469.003, 1240.586, 7.097)`.
        scene_pole_local: Some([-0.863, 2.846, -1.753]),
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.059,
        grip_fwd: -0.058,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Pose B (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "b_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.01,
        grip_fwd: 0.33,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Spin CCW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_b",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "low_b_pole_main_trans_low_d_pole_ccw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Pose A (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "a_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.149,
        grip_fwd: 0.264,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Spin 180 (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_180_long_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.059,
        grip_fwd: -0.058,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Delights Pole Spin",
        dict: "scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "cc_idle_00_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.306,
        grip_fwd: -0.108,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Spin CW (High)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "high_c_pole_main_trans_high_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Pose C (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "c_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.10,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low D)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "low_d_pole_main_trans_low_a_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: -0.105,
        grip_fwd: 0.427,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Twerk (Front)",
        dict: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.38,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Pole Pose A (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "a_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.07,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    // --- Captured Jack of Hearts pole-dancer pose clips (live 1.0.2.1 club capture) ----------
    // Recovered dictionary names: `0x3dd61ed6` = `...joh@pole_dancer@pose_c_and_d`,
    // `0x66b95c0b` = `...joh@pole_dancer@pose_e_and_f` (both joaat32(dict) verified).
    // All five clip names were recovered from the `anim.rpf` / `story000.rpf` name tables via
    // standard joaat32 (`d_low_idle_o1_ped_00`, `d_low_base_ped_00`, `e_low_idle_02_ped_00`,
    // `e_low_base_ped_00`, `f_low_idle_02_ped_00`); joaat32(clip) equals each observed hash, so
    // no `clip_hash_override` is needed. Grips are derived per clip from the RPF frame-0
    // gripping hand (see `tools/intimacy/pole_grip_from_rpf.py`): `d_low_*` shares the `low_d`
    // family left-hand grip `(-0.105, +0.427)`; `e/f_low_*` shares `e_low_base_ped_00`'s
    // two-handed grip `(-0.003, +0.184)` rather than the lowered idle hands.
    NativeDanceMove {
        label: "Captured Pole Dance 1",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "d_low_idle_o1_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.105,
        grip_fwd: 0.427,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Captured Pole Dance 2",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "d_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.105,
        grip_fwd: 0.427,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Jack of Hearts Stripper Dance 1",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "e_low_idle_02_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.003,
        grip_fwd: 0.184,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Jack of Hearts Stripper Dance 2",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "e_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.003,
        grip_fwd: 0.184,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Jack of Hearts Stripper Dance 3",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "f_low_idle_02_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.003,
        grip_fwd: 0.184,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    // --- Calibration anchors (never dispatched as standalone dances) ----------------------
    // `scripted@businesses@strip_club@delights@big_stage` is authored in a multi-pole stage
    // scene whose origin is 2.96m from its pole: live `clip_init=(-2.342, 1.818, 1.026)` on
    // `polea_flourish_1_ped_00` / `polea_to_poleb_ped_00`. Anchoring those clips with the
    // generic `Delights Pole Spin` grip put the hands ~0.4m off the cylinder. Map the authored
    // pole centre onto the world pole instead (see `compute_native_pole_origin`).
    NativeDanceMove {
        label: "Delights Big Stage Pole Anchor",
        dict: "scripted@businesses@strip_club@delights@big_stage",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "polea_flourish_1_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.09,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: true,
        origin_z_offset: 0.0,
        // Three poles (polea / poleb / poled1), each with its own authored scene origin. Values
        // are the gripping (right) hand's offset from `clip_init` in local scene space, recovered
        // by inverse-rotating live `rhand_d` over two yaw-different sessions (agreement <0.02m).
        // `pole_grip_scene_local` turns them into a per-clip `scene_pole_local` so the hand lands
        // dead-center on the world pole instead of orbiting it by 0.32..0.47m.
        clip_pole_grips: &[
            ("polea_flourish_1_ped_00", 0.3181, 0.0730),
            ("polea_to_poleb_ped_00", 0.3291, 0.1081),
            ("poleb_flourish_1_ped_00", -0.2905, 0.1946),
            ("poleb_to_poled1_ped_00", -0.3173, 0.1646),
            ("poled1_flourish_1_ped_00", 0.3546, -0.3137),
            ("poled1_to_polea_ped_00", 0.3550, -0.3143),
        ],
    },
    // `a_high_base_ped_00` / `a_high_trans_a_low_ped_00` start as an inverted pole hang: at the
    // deck-relative scene origin the pelvis reads ~1.36m BELOW the stage deck while the feet sit
    // only ~0.70m above it (live `pole-align` telemetry). Lifting the scene origin by 1.30m puts
    // the hang above the deck without changing the grounded `a_low_*` clips of the same routine.
    NativeDanceMove {
        label: "Pole Pose A (High, Raised)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "a_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.07,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 1.30,
        clip_pole_grips: &[],
    },
];

/// Exact frame-0 gripping-hand XY for native authored transitions, derived from the `.zcd`
/// bone tracks (`tools/intimacy/pole_grip_from_rpf.py`). Each entry starts in one VIP pole
/// state (`low_a/b/d`, `high_b/c`, `pose_x`) and ends in the next, so consecutive entries in a
/// native state-cycle carry continuous root motion and a pole-centred hand instead of snapping
/// between unrelated pose families. Applied as a per-clip override on the step's `pole_move`.
const NATIVE_CLIP_GRIPS: &[(&str, f32, f32)] = &[
    ("high_b_pole_main_trans_high_c_pole_cw_long_ped_00", -0.068, 0.408),
    ("high_b_pole_main_trans_high_c_pole_main_long_ped_00", 0.148, 0.345),
    ("high_b_pole_main_trans_pose_x_pole_main_short_ped_00", -0.068, 0.408),
    ("high_c_pole_main_trans_high_b_pole_cw_ped_00", 0.032, 0.395),
    ("high_c_pole_main_trans_pose_x_pole_main_ped_00", 0.140, 0.333),
    ("low_a_pole_main_trans_low_b_pole_180_long_ped_00", 0.059, -0.058),
    ("low_a_pole_main_trans_low_b_pole_cw_ped_00", 0.059, -0.058),
    ("low_b_pole_main_trans_low_d_pole_ccw_ped_00", -0.022, 0.371),
    ("low_b_pole_main_trans_low_d_pole_cw_ped_00", -0.022, 0.371),
    ("low_d_pole_main_trans_low_a_pole_cw_ped_00", -0.105, 0.427),
    ("low_d_pole_main_trans_low_a_pole_main_long_ped_00", -0.052, 0.368),
    ("pose_x_base_ped_00", -0.045, 0.616),
    ("pose_x_flourish_01_ped_00", -0.045, 0.616),
    ("pose_x_pole_main_trans_high_b_pole_cw_ped_00", -0.045, 0.617),
    ("pose_x_pole_main_trans_high_b_pole_main_short_ped_00", 0.006, 0.639),
    ("pose_x_pole_main_trans_low_d_pole_main_long_ped_00", -0.045, 0.616),
    ("low_a_pole_main_trans_pose_x_pole_main_short_ped_00", 0.059, -0.058),
    ("pose_x_pole_main_trans_low_b_pole_cw_ped_00", -0.045, 0.617),
    ("low_b_pole_cw_trans_pose_x_pole_main_ped_00", -0.022, 0.371),
    ("pose_x_pole_main_trans_low_a_pole_ccw_ped_00", -0.045, 0.616),
    ("low_a_pole_ccw_trans_low_d_pole_main_ped_00", 0.059, -0.058),
    ("low_d_pole_main_trans_low_a_pole_cw_ped_00", -0.105, 0.427),
    ("low_a_pole_cw_trans_pose_x_pole_main_ped_00", 0.059, -0.058),
    ("pose_x_no_contact_04_ped_00", -0.045, 0.616),
    ("pose_x_pole_main_trans_low_d_pole_cw_ped_00", -0.045, 0.616),
    ("low_d_pole_cw_trans_low_a_pole_main_ped_00", -0.105, 0.427),
    ("high_b_pole_ccw_trans_pose_x_pole_main_ped_00", -0.068, 0.408),
    ("pose_x_pole_main_trans_high_b_pole_ccw_ped_00", 0.006, 0.638),
    ("high_b_pole_ccw_trans_high_c_pole_main_ped_00", -0.068, 0.408),
    ("high_c_pole_180_trans_high_b_pole_main_ped_00", 0.140, 0.333),
    ("high_b_pole_180_trans_high_c_pole_main_ped_00", -0.068, 0.408),
    ("high_c_pole_main_trans_high_b_pole_ccw_ped_00", 0.140, 0.333),
    ("pose_x_pole_main_trans_low_a_pole_main_long_ped_00", -0.045, 0.616),
    ("pose_x_flourish_02_ped_00", -0.045, 0.617),
];

fn native_grip_for_clip(mv: NativeDanceMove, clip_name: &str) -> NativeDanceMove {
    if let Some(&(_, grip_right, grip_fwd)) =
        NATIVE_CLIP_GRIPS.iter().find(|entry| entry.0 == clip_name)
    {
        let mut mv = mv;
        mv.grip_right = grip_right;
        mv.grip_fwd = grip_fwd;
        mv
    } else {
        mv
    }
}

/// Real native street / free-roam standing & floor twerk moves verified in `anim.rpf`.
const TWERK_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Standing Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "1f_standing_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Hands-on-Ground Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "1f_hands_on_ground_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Street Twerk (Style A)",
        dict: "ambient@scenarios@stand@dance@twerk@female_a@average@base",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
    NativeDanceMove {
        label: "Street Twerk (Style B)",
        dict: "ambient@scenarios@stand@dance@twerk@female_b@average@base",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: false,
        origin_z_offset: 0.0,
        clip_pole_grips: &[],
    },
];

#[derive(Clone, Copy)]
struct FixedDanceMove {
    label: &'static str,
    dict_hash: u32,
    clip_hash: u32,
}

/// Delights Cabaret (快感歌舞) stage / pole dictionaries recovered from the RPF9 name tables
/// with standard `joaat32`. These are **anchors only** (no clip hash): `findclip_candidates()`
/// uses their dict hashes to keep unconfirmed `crClipDict::FindClip` pairs seen at Delights,
/// so a capture there can surface brand-new stage / pole clips that no known move references yet.
/// The private-dance dict `0xCDF5_8064` is already covered by `NINE1NINE_STAGE_MOVES` below.
const DELIGHTS_DANCE_DICT_ANCHORS: &[&str] = &[
    "scripted@businesses@strip_club@delights@big_stage",
    "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
    "scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise",
];

/// Full decoded-name-table expansion of club / stage / scene / story dance dictionaries that
/// are not yet wired into a routine. All 255 names come from the 1.0.2.1 `names.txt` and carry
/// `joaat32`-verified dict hashes; `clip_hash = 0` dictionary-only anchors let
/// `findclip_candidates()` surface their real `pack:/<clip>.clip` names during live capture so
/// future routines can be authored from confirmed clip hashes instead of guesses.
const EXPANDED_CLUB_DANCE_DICT_ANCHORS: &[&str] = &[
    "ambient@scenarios@lean@bar@front@dance@rock@med@female_a@average@base",
    "ambient@scenarios@lean@bar@front@dance@rock@med@male_a@average@base",
    "ambient@scenarios@lean@bar@onback@dance@drink@rock@med@female_a@average@base",
    "ambient@scenarios@lean@bar@onback@dance@drink@rock@med@male_a@average@base",
    "ambient@scenarios@lean@railing@dance@twerk@female_a@average@base",
    "ambient@scenarios@lean@railing@dance@twerk@female_b@average@base",
    "ambient@scenarios@lean@railing@front@dance@hiphop@med@female_a@average@base",
    "ambient@scenarios@lean@railing@front@dance@hiphop@med@male_a@average@base",
    "ambient@scenarios@lean@railing@front@dance@hiphop@withproprhand@low@female_a@average@base",
    "ambient@scenarios@lean@railing@front@dance@sexy@female_a@average@base",
    "ambient@scenarios@lean@railing@front@dance@techno@med@female_a@average@base",
    "ambient@scenarios@lean@railing@front@dance@techno@med@male_a@average@base",
    "ambient@scenarios@lean@railing@onback@dance@drink@rock@med@female_a@average@base",
    "ambient@scenarios@lean@railing@onback@dance@drink@rock@med@male_a@average@base",
    "ambient@scenarios@lean@railing@onback@dance@hiphop@withproprhand@low@female_a@average@base",
    "ambient@scenarios@lean@railing@onback@dance@hiphop@withproprhand@low@male_a@average@base",
    "ambient@scenarios@lean@railing@onback@dance@techno@low@female_a@average@base",
    "ambient@scenarios@lean@railing@onback@dance@techno@low@male_a@average@base",
    "ambient@scenarios@lean@railing@onright@dance@hiphop@med@female_a@average@base",
    "ambient@scenarios@lite@lean@railing@front@joh@makeitrain@far@female_a@average@base",
    "ambient@scenarios@lite@lean@railing@front@joh@makeitrain@far@male_a@average@base",
    "ambient@scenarios@lite@lean@railing@front@joh@makeitrain@far@male_b@average@base",
    "ambient@scenarios@lite@lean@railing@front@joh@makeitrain@near@smoke@weed@female_a@average@base",
    "ambient@scenarios@lite@lean@railing@onback@joh@makeitrain@near@female_a@average@base",
    "ambient@scenarios@lite@lean@railing@onback@joh@makeitrain@near@male_a@average@base",
    "ambient@scenarios@lite@lean@railing@onback@joh@makeitrain@near@male_b@average@base",
    "ambient@scenarios@lite@lean@railing@onleft@joh@makeitrain@near@female_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanback@joh@makeitrain@near@drink@female_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanback@joh@makeitrain@near@female_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanback@joh@makeitrain@near@female_b@average@base",
    "ambient@scenarios@lite@sit@chair@leanback@joh@makeitrain@near@male_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanback@joh@makeitrain@near@male_b@average@base",
    "ambient@scenarios@lite@sit@chair@leanback@joh@makeitrain@near@smoke@weed@male_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanforward@joh@makeitrain@far@female_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanforward@joh@makeitrain@far@male_a@average@base",
    "ambient@scenarios@lite@sit@chair@leanforward@joh@makeitrain@far@male_b@average@base",
    "ambient@scenarios@lite@sit@sofa@leanback@joh@makeitrain@near@drink@male_a@average@base",
    "ambient@scenarios@lite@sit@sofa@leanback@joh@makeitrain@near@female_a@average@base",
    "ambient@scenarios@lite@sit@sofa@leanback@joh@makeitrain@near@female_b@average@base",
    "ambient@scenarios@lite@sit@sofa@leanback@joh@makeitrain@near@male_a@average@base",
    "ambient@scenarios@lite@sit@sofa@leanback@joh@makeitrain@near@male_b@average@base",
    "ambient@scenarios@lite@sit@sofa@leanforward@joh@makeitrain@near@cellphone@female_a@average@base",
    "ambient@scenarios@lite@sit@sofa@leanforward@joh@makeitrain@near@female_a@average@base",
    "ambient@scenarios@lite@sit@sofa@leanforward@joh@makeitrain@near@male_a@average@base",
    "ambient@scenarios@lite@sit@stage@joh@makeitrain@near@male_a@average@base",
    "ambient@scenarios@lite@sit@stage@joh@makeitrain@near@male_b@average@base",
    "ambient@scenarios@lite@stand@joh@makeitrain@far@female_a@average@base",
    "ambient@scenarios@lite@stand@joh@makeitrain@far@male_a@average@base",
    "ambient@scenarios@lite@stand@joh@makeitrain@far@male_b@average@base",
    "ambient@scenarios@lite@stand@joh@makeitrain@near@drink@champagne@male_a@average@base",
    "ambient@scenarios@lite@stand@joh@makeitrain@near@female_a@average@base",
    "ambient@scenarios@lite@stand@railing@onback@joh@makeitrain@near@cellphone@male_a@average@base",
    "ambient@scenarios@prop@stripperpole@onback@dance@twerk@dancer@female_a@average@base",
    "ambient@scenarios@stand@dance@drunk@med@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@cringe@med@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@high@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@high@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@low@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@low@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@med@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@med@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@sexy@high@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@sexy@low@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@sexy@low@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@sexy@max@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@sexy@med@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@smoke@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@smoke@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@withproprhand@low@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@withproprhand@low@male_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@withproprhand@med@female_a@average@base",
    "ambient@scenarios@stand@dance@hiphop@withproprhand@med@male_a@average@base",
    "ambient@scenarios@stand@dance@latin@cellphone@low@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@drink@low@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@drink@med@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@high@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@low@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@low@male_a@average@base",
    "ambient@scenarios@stand@dance@latin@med@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@med@male_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@cellphone@high@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@cellphone@low@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@drink@low@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@handsinair@high@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@high@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@high@male_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@low@female_a@average@base",
    "ambient@scenarios@stand@dance@latin@sexy@low@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@high@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@high@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@low@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@low@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@max@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@max@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@med@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@drink@med@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@high@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@high@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@low@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@low@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@max@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@max@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@med@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@med@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@high@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@high@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@low@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@low@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@max@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@max@male_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@med@female_a@average@base",
    "ambient@scenarios@stand@dance@rock@sexy@med@male_a@average@base",
    "ambient@scenarios@stand@dance@sexy@waiting@dancer@female_a@average@base",
    "ambient@scenarios@stand@dance@sexy@waiting@dancer@female_b@average@base",
    "ambient@scenarios@stand@dance@sexy@waiting@dancer@female_c@average@base",
    "ambient@scenarios@stand@dance@techno@cringe@high@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@cringe@max@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@cringe@med@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@high@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@high@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@low@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@low@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@max@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@max@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@med@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@handsinair@med@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@high@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@high@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@low@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@low@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@max@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@max@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@med@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@med@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@sexy@high@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@sexy@low@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@sexy@low@male_a@average@base",
    "ambient@scenarios@stand@dance@techno@sexy@max@female_a@average@base",
    "ambient@scenarios@stand@dance@techno@sexy@med@female_a@average@base",
    "scripted@businesses@strip_club@delights@big_stage@clothing_removal",
    "scripted@businesses@strip_club@delights@big_stage@player_interaction",
    "scripted@businesses@strip_club@delights@big_stage@player_interaction@rev2_placemoney",
    "scripted@businesses@strip_club@delights@big_stage@player_interaction@sitting",
    "scripted@businesses@strip_club@delights@big_stage@vikki",
    "scripted@businesses@strip_club@delights@dancer_solicit@cage_dance",
    "scripted@businesses@strip_club@delights@small_stage@player_interaction@placemoney_sitting",
    "scripted@businesses@strip_club@delights@small_stage@player_interaction@rev2_placemoney",
    "scripted@businesses@strip_club@delights@small_stage@pole_dancer@club_del_pole_dancer_small_stage_enters",
    "scripted@businesses@strip_club@joh@club_joh_dancer_solicit_private_dance_bar@jason",
    "scripted@businesses@strip_club@joh@club_joh_dancer_solicit_private_dance_bar@lucia",
    "scripted@businesses@strip_club@joh@club_joh_floor_dancer_player_interaction_exit",
    "scripted@businesses@strip_club@joh@club_joh_pole_dancer_pose_b",
    "scripted@businesses@strip_club@joh@club_joh_vip_entrance",
    "scripted@businesses@strip_club@joh@club_joh_vip_entrance@club_joh_vip_entrance",
    "scripted@businesses@strip_club@joh@club_joh_vip_entrance_buddy@club_joh_vip_entrance_buddy",
    "scripted@businesses@strip_club@joh@club_joh_vip_exit",
    "scripted@businesses@strip_club@joh@club_joh_vip_exit@club_joh_vip_exit",
    "scripted@businesses@strip_club@joh@club_joh_vip_exit@club_joh_vip_player_interaction_exit",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_a_high",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_a_low",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_b_low",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_bottle",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_c_low",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_front",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@jason_rear",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_a_high",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_a_low",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_b_low",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_bottle",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_c_low",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_front",
    "scripted@businesses@strip_club@joh@club_joh_vip_floor_to_private_trans@lucia_rear",
    "scripted@businesses@strip_club@joh@club_joh_vip_player_private_dance@jason",
    "scripted@businesses@strip_club@joh@club_joh_vip_player_private_dance@lucia",
    "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@club_joh_vip_pole_dancer",
    "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_b",
    "scripted@businesses@strip_club@joh@club_joh_vip_stage_to_floor_trans",
    "scripted@businesses@strip_club@joh@floor_dancers@floor",
    "scripted@businesses@strip_club@joh@pole_dancer@club_joh_pole_dancer_enters_exits",
    "scripted@businesses@strip_club@joh@solicit_private_dance@jason@p1",
    "scripted@businesses@strip_club@joh@solicit_private_dance@lucia@p1",
    "scripted@businesses@strip_club@joh@solicit_private_dance@lucia@p2",
    "scripted@businesses@strip_club@n1n@player_private_dance",
    "scripted@businesses@strip_club@player_private_dance@delights@club_del_dancer_player_private_dance_accept@jason",
    "scripted@businesses@strip_club@player_private_dance@delights@club_del_dancer_player_private_dance_accept@lucia",
    "scripted@businesses@strip_club@player_private_dance@delights@club_del_dancer_player_private_dance_enter_buddy",
    "scripted@businesses@strip_club@player_private_dance@delights@jason@exit_room",
    "scripted@businesses@strip_club@player_private_dance@delights@jason@pose_stand",
    "scripted@businesses@strip_club@player_private_dance@delights@jason@pose_straddle",
    "scripted@businesses@strip_club@player_private_dance@delights@jason@pose_twerk",
    "scripted@businesses@strip_club@player_private_dance@delights@lucia@exit_room",
    "scripted@businesses@strip_club@player_private_dance@delights@lucia@pose_sit",
    "scripted@businesses@strip_club@player_private_dance@delights@lucia@pose_stand",
    "scripted@businesses@strip_club@player_private_dance@delights@lucia@pose_straddle",
    "scripted@interactive_events@ie_viscow@ig7_happy_cow_dance",
    "scripted@interactive_events@ie_viscow@ig7_happy_cow_dance@ig7_happy_cow_dance",
    "scripted@non_interactive_events@club@dance_table_interaction",
    "scripted@non_interactive_events@club@dancers_hangout@stand",
    "scripted@non_interactive_events@club@delights@dance_interactions@high",
    "scripted@non_interactive_events@club@delights@dance_interactions@low",
    "scripted@non_interactive_events@club@delights@dance_interactions@mid",
    "scripted@non_interactive_events@club@delights@pole_dancer@clockwise",
    "scripted@non_interactive_events@club@delights@single_pole_dancer",
    "scripted@non_interactive_events@club@delights@single_pole_dancer_player_interaction",
    "scripted@non_interactive_events@club@delights@table_interaction",
    "scripted@non_interactive_events@club@vip@dancer_give_massage",
    "scripted@non_interactive_events@club@vip@hangout@engaged",
    "scripted@non_interactive_events@club@vip@money_cleanup@2f",
    "scripted@non_interactive_events@club@vip@money_flexin@1m_1f",
    "scripted@non_interactive_events@club@vip@reactions",
    "scripted@non_interactive_events@club@vip@share_drinks@2m_2f",
    "scripted@non_interactive_events@ped_twerk@showoff_twerk_duo",
    "scripted@non_interactive_events@ped_twerk@showoff_twerk_group",
    "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction@ig1_stripper_pole_interaction",
    "scripted@story@ant_intro@ig1_retrieve_statue_igsc@ant_intro_ig1_retrieve_statue_igsc_stripper_apartment",
    "scripted@story@ant_intro@ig1_retrieve_statue_igsc@ant_intro_ig1_retrieve_statue_igsc_stripper_apartment_min",
    "scripted@story@bil_fun@ig15_club_dj_and_gogo_dancers",
    "scripted@story@bil_fun@ig15_club_dj_and_gogo_dancers@ig15_club_dj_and_gogo_dancers",
    "scripted@story@clb_meet@ig4_stripper_chat",
    "scripted@story@clb_meet@ig4_stripper_chat@ig4_stripper_chat",
    "scripted@story@clb_scuff@clb_scuff_ig6_twerk",
    "scripted@story@clb_video@clb_video_ig1_artists_dance_on_cars",
    "scripted@story@clb_video@ig3_group_dance",
    "scripted@story@clb_video@ig3_group_dance@ig3_group_dance_p1",
    "scripted@story@clb_video@ig3_group_dance@ig3_group_dance_p2",
    "scripted@story@int_priso@ig62_group_enters_dance_floor",
    "scripted@story@int_priso@ig62_group_enters_dance_floor@ig62_group_enters_dance_floor",
    "scripted@story@mny_escort@ig44_vip_down_dancefloor",
    "scripted@story@mtl_cont@ig10_choreographed_dance",
    "scripted@story@mtl_cont@ig10_choreographed_dance@ig10_choreographed_dance",
    "scripted@story@mtl_cont@ig10_choreographed_dance@ig10_choreographed_dance_p1bl1",
    "scripted@story@mtl_cont@ig10_choreographed_dance@ig10_choreographed_dance_p1bl2",
    "scripted@story@mtl_cont@ig10_choreographed_dance@ig10_choreographed_dance_p1bl3",
    "scripted@story@mtl_cont@ig10_choreographed_dance@ig10_choreographed_dance_p1bl4",
    "scripted@story@mtl_cont@ig10_choreographed_dance@mario_and_audience",
    "scripted@story@mtl_cont@ig11_dance_moves",
    "scripted@story@mtl_cont@ig12_lap_dance",
    "scripted@story@mtl_cont@ig12_lap_dance@ig12_lap_dance",
    "scripted@story@mtl_cont@ig14_backup_performer_dance",
    "scripted@story@mtl_cont@ig14_backup_performer_dance@ig14_backup_performer_dance",
    "scripted@story@mtl_cont@ig15_bachelorette_dance",
    "scripted@story@mtl_cont@ig15_bachelorette_dance@ig15_bachelorette_dance",
    "scripted@story@mtl_cont@ig16_dance_on_stage",
    "scripted@story@mtl_cont@ig16_dance_on_stage@ig16_dance_on_stage",
    "scripted@story@mtl_cont@ig16_dance_on_stage@ig16_dance_on_stage_p1l1",
    "scripted@story@mtl_cont@ig16_dance_on_stage@ig16_dance_on_stage_p1l2",
    "scripted@story@mtl_cont@ig16_dance_on_stage@ig16_dance_on_stage_p1l3",
    "scripted@story@mtl_cont@ig16_dance_on_stage@ig16_dance_on_stage_p1l4",
    "scripted@story@mtl_cont@ig2_stripper_moves",
    "scripted@story@mtl_cont@ig8_start_show@choreographed_dance_p1bl1",
    "scripted@story@mtl_cont@ig8_start_show@choreographed_dance_p1bl2",
    "scripted@story@mtl_cont@ig8_start_show@choreographed_dance_p1bl3",
    "scripted@story@mtl_cont@ig8_start_show@choreographed_dance_p1bl4",
    "scripted@story@sfh_taxi@ig10_dance_baby",
    "scripted@story@sfh_taxi@ig10_dance_baby@ig10_dance_baby",
];

/// Stage-bank hash-only moves. Dictionary names verified against the decoded 1.0.2.1
/// `vicerpf` name table (`names.txt`, 878,998 entries) with standard `joaat32`:
/// - `0xCDF5_8064` = `scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance`
/// - `0x953C_842F` = `scripted@non_interactive_events@club@dancers_solicit_patron`
///
/// Both are club interaction dictionaries, **not** NINE1NINE stage dictionaries; labels
/// follow the resolved dictionary family. Both clip hashes on `dancers_solicit_patron`
/// were recovered from `scripted@non_interactive_events@club@dancers_solicit_patron.zcd`.
const NINE1NINE_STAGE_MOVES: &[FixedDanceMove] = &[
    FixedDanceMove {
        // `0xCDF5_8064` is joaat32("scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance"),
        // i.e. the Delights Cabaret private-dance dictionary, not a NINE1NINE stage dict.
        label: "Delights Private Dance",
        dict_hash: 0xCDF5_8064,
        clip_hash: 0x643B_D9CC,
    },
    FixedDanceMove {
        // `0x953C_842F` = joaat32("scripted@non_interactive_events@club@dancers_solicit_patron")
        // `0xE97B_711D` = joaat32("base_friday_1_ped_01"); `0xF7BF_8DA5` = joaat32("base_friday_1_ped_00")
        label: "Dancers Solicit Patron 1",
        dict_hash: 0x953C_842F,
        clip_hash: 0xE97B_711D,
    },
    FixedDanceMove {
        label: "Dancers Solicit Patron 2",
        dict_hash: 0x953C_842F,
        clip_hash: 0xF7BF_8DA5,
    },
];

/// One authored animation inside a continuous club-dance routine.
/// `looping` steps play for `hold_ms` (a pose/idle loop); `!looping` steps are authored
/// transitions / flourishes whose `hold_ms` is a safety cap while we wait for the
/// `TASK_SCRIPTED_ANIMATION` to finish natively.
#[derive(Clone, Copy)]
struct DanceStep {
    dict_hash: u32,
    clip_hash: u32,
    dict_name: &'static str,
    clip_name: &'static str,
    looping: bool,
    hold_ms: u64,
    /// Pole routines only: the calibrated `NativeDanceMove` whose grip / authored pole origin
    /// `compute_native_pole_origin` uses for this clip (`None` for street/stage routines).
    pole_move: Option<NativeDanceMove>,
}

#[derive(Clone, Copy)]
struct DanceSequence {
    label: &'static str,
    steps: &'static [DanceStep],
}

/// Club-dancer groups recovered from `anim.rpf` name tables: instead of one independent
/// dance per clip, each entry is a *continuous routine* that chains same-family poses
/// through the authored `*_to_*` / `*_trans_*` transition clips and the dedicated
/// `@pole_dancer@transitions_and_positionloops` dictionary. Every clip name and hash was
/// verified against the dict's own name-table block (see reverse-lookup/dict-clip-map.tsv).
const CLUB_DANCE_SEQUENCES: &[DanceSequence] = &[


    DanceSequence {
        label: "Stage And Booth Twerk Set",
        steps: &[
            DanceStep {
                dict_hash: 0xAB3118E5,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@lean@stage@dance@twerk@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x5CBB8A0D,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@lean@stage@dance@twerk@female_b@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xCDD5D05C,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@lean@booth@dance@twerk@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x2E2D6F93,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@lean@booth@dance@twerk@female_b@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: None,
            },
        ],
    },


    DanceSequence {
        label: "Club Floor Dancer H/G Routine",
        steps: &[
            DanceStep {
                dict_hash: 0x4C4B0DE0,
                clip_hash: 0xB5A27AC8,
                dict_name: "scripted@non_interactive_events@club@floor_dancer@pose_h_and_g",
                clip_name: "pose_h_base_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x4C4B0DE0,
                clip_hash: 0xA3094463,
                dict_name: "scripted@non_interactive_events@club@floor_dancer@pose_h_and_g",
                clip_name: "pose_h_trans_pose_f_low_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x4C4B0DE0,
                clip_hash: 0x33AF4B81,
                dict_name: "scripted@non_interactive_events@club@floor_dancer@pose_h_and_g",
                clip_name: "pose_g_base_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x4C4B0DE0,
                clip_hash: 0xE0809B9E,
                dict_name: "scripted@non_interactive_events@club@floor_dancer@pose_h_and_g",
                clip_name: "pose_g_react_ped_00",
                looping: false,
                hold_ms: 2600,
                pole_move: None,
            },
        ],
    },
    DanceSequence {
        label: "Delights Cage Dancers Set",
        steps: &[
            DanceStep {
                dict_hash: 0x19A0C51F,
                clip_hash: 0x526A4891,
                dict_name: "scripted@businesses@strip_club@delights@cage_dancers@dancer_a",
                clip_name: "pose_a_idle_v1_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x19A0C51F,
                clip_hash: 0x2305379D,
                dict_name: "scripted@businesses@strip_club@delights@cage_dancers@dancer_a",
                clip_name: "pose_b_idle_v1_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x0B56A88B,
                clip_hash: 0x2BEC8165,
                dict_name: "scripted@businesses@strip_club@delights@cage_dancers@dancer_b",
                clip_name: "pose_c_idle_v1_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x0B56A88B,
                clip_hash: 0x526A4891,
                dict_name: "scripted@businesses@strip_club@delights@cage_dancers@dancer_b",
                clip_name: "pose_a_idle_v1_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
        ],
    },
    DanceSequence {
        label: "Dancers Hangout Stand Set",
        steps: &[
            DanceStep {
                dict_hash: 0xE22F888E,
                clip_hash: 0x9BC1590C,
                dict_name: "scripted@non_interactive_events@club@dancers_hangout@stand",
                clip_name: "stand_idle_01_ped_00",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xE22F888E,
                clip_hash: 0x56179F64,
                dict_name: "scripted@non_interactive_events@club@dancers_hangout@stand",
                clip_name: "stand_loop_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xE22F888E,
                clip_hash: 0x639E61C2,
                dict_name: "scripted@non_interactive_events@club@dancers_hangout@stand",
                clip_name: "stand_idle_02_ped_00",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xE22F888E,
                clip_hash: 0x731EBA21,
                dict_name: "scripted@non_interactive_events@club@dancers_hangout@stand",
                clip_name: "stand_idle_03_ped_00",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xE22F888E,
                clip_hash: 0x56179F64,
                dict_name: "scripted@non_interactive_events@club@dancers_hangout@stand",
                clip_name: "stand_loop_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xE22F888E,
                clip_hash: 0x1F969FC3,
                dict_name: "scripted@non_interactive_events@club@dancers_hangout@stand",
                clip_name: "stand_idle_04_ped_00",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
        ],
    },
    DanceSequence {
        label: "Sexy Waiting Dancer Set",
        steps: &[
            DanceStep {
                dict_hash: 0x3B33B1BF,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@stand@dance@sexy@waiting@dancer@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x82CDB9ED,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@stand@dance@sexy@waiting@dancer@female_b@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0x71B424E3,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@stand@dance@sexy@waiting@dancer@female_c@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 3600,
                pole_move: None,
            },
        ],
    },
    DanceSequence {
        label: "Showoff Twerk Duo Loop",
        steps: &[
            DanceStep {
                dict_hash: 0xA3C4C1F3,
                clip_hash: 0xA45AD9A3,
                dict_name: "scripted@non_interactive_events@ped_twerk@showoff_twerk_duo",
                clip_name: "loop_1m1f_ped_00",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xA3C4C1F3,
                clip_hash: 0xB1BDF469,
                dict_name: "scripted@non_interactive_events@ped_twerk@showoff_twerk_duo",
                clip_name: "loop_1m1f_ped_01",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xA3C4C1F3,
                clip_hash: 0x16D2DA3E,
                dict_name: "scripted@non_interactive_events@ped_twerk@showoff_twerk_duo",
                clip_name: "loop_2m_ped_01",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xA3C4C1F3,
                clip_hash: 0x27DD7C53,
                dict_name: "scripted@non_interactive_events@ped_twerk@showoff_twerk_duo",
                clip_name: "loop_2m_ped_02",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
            DanceStep {
                dict_hash: 0xA3C4C1F3,
                clip_hash: 0xA45AD9A3,
                dict_name: "scripted@non_interactive_events@ped_twerk@showoff_twerk_duo",
                clip_name: "loop_1m1f_ped_00",
                looping: true,
                hold_ms: 3200,
                pole_move: None,
            },
        ],
    },
];

/// Continuous pole-dance routines. Instead of treating each of the 18 `POLE_MOVES` as an
/// independent style, same-family poses are chained into authored routines using the game's own
/// `*_trans_*` / `*_to_*` transition clips recovered from the dictionaries' `anim.rpf` name-table
/// blocks. Every step carries the calibrated `NativeDanceMove` (`pole_move`) used by
/// `compute_native_pole_origin` for grip / authored-pole alignment, so switching steps inside a
/// routine keeps Lucia on the pole. The `~INPUT_CONTEXT_Y~` cycle now chooses a routine; steps
/// advance automatically (loop steps by `hold_ms`, transitions when the native task finishes).
const POLE_ROUTINES: &[DanceSequence] = &[
    DanceSequence {
        label: "JOH Pole Pose Flow",
        steps: &[
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x20867511,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_base_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x1FD00061,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_idle_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x1DA494CD,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_small_react_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x68314E22,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_big_react_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x2D8F99BC,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_idle_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x3E139D84,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_small_react_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x2826A75E,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_low_big_react_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[5]),
            },
        ],
    },
    // Dedicated inverted-hang routine: `a_high_base_ped_00` is authored head-down (head z=-0.72,
    // toe z=-0.24), so it needs `POLE_MOVES[19]`'s +1.30 m `origin_z_offset` to clear the deck.
    // Keeping it separate from the grounded pose flow avoids the 1.30 m mid-routine height cliff
    // that `a_high_trans_a_low_ped_00` caused when forced to a single fixed origin Z.
    DanceSequence {
        label: "JOH A-High Inverted Hang",
        steps: &[
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x3EAD0955,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "a_high_base_ped_00",
                looping: true,
                hold_ms: 2770,
                pole_move: Some(POLE_MOVES[19]),
            },
        ],
    },
    DanceSequence {
        label: "JOH VIP Pole Spin Circuit",
        steps: &[
            // Endpoint-matched native cycle from `club_joh_vip_pole_dancer.zas` (117 authored
            // states). Every transition's end hand + mover matches the next clip's frame 0 within
            // 0.021 m (verified from `.zcd` bone tracks); mover.z stays ~0.90 and toe0 ~-0.85 on
            // every step for uniform height. 10 clips / 64.8 s.
            DanceStep {
                dict_hash: 0x4A231C56,
                clip_hash: 0xC1F0B890,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
                clip_name: "low_a_pole_main_trans_pose_x_pole_main_short_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[2]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x257880AA,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_pole_main_trans_low_b_pole_cw_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xB7D0F7B0,
                clip_hash: 0x03A67C52,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_b",
                clip_name: "low_b_pole_cw_trans_pose_x_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[4]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x206CDDFF,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_pole_main_trans_low_a_pole_ccw_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0x4A231C56,
                clip_hash: 0x671066B1,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
                clip_name: "low_a_pole_ccw_trans_low_d_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[2]),
            },
            DanceStep {
                dict_hash: 0x2A95DD1C,
                clip_hash: 0x154DC592,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d",
                clip_name: "low_d_pole_main_trans_low_a_pole_cw_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[10]),
            },
            DanceStep {
                dict_hash: 0x4A231C56,
                clip_hash: 0xC56D9EFC,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
                clip_name: "low_a_pole_cw_trans_pose_x_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[2]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x6AEEFCED,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_no_contact_04_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0xE04BB461,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_pole_main_trans_low_d_pole_cw_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0x2A95DD1C,
                clip_hash: 0x0231CAB5,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d",
                clip_name: "low_d_pole_cw_trans_low_a_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[10]),
            },
        ],
    },
    DanceSequence {
        label: "JOH Pose C/D Idle Set",
        steps: &[
            DanceStep {
                dict_hash: 0x3DD61ED6,
                clip_hash: 0xC9E20006,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
                clip_name: "d_low_idle_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[14]),
            },
            DanceStep {
                dict_hash: 0x3DD61ED6,
                clip_hash: 0x792628C4,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
                clip_name: "d_low_idle_o1_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[13]),
            },
            DanceStep {
                dict_hash: 0x3DD61ED6,
                clip_hash: 0xD045DEC3,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
                clip_name: "d_low_base_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[14]),
            },
            DanceStep {
                dict_hash: 0x3DD61ED6,
                clip_hash: 0x4E1DCEE7,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
                clip_name: "d_low_react_small_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[14]),
            },
        ],
    },
    DanceSequence {
        label: "JOH Pose E/F Idle Set",
        steps: &[
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0x41C3B50A,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "e_low_idle_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[15]),
            },
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0x881888B0,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "e_low_base_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[16]),
            },
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0x30333683,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "e_low_idle_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[16]),
            },
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0xF6A7BB00,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "e_low_react_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[16]),
            },
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0x3394642D,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "e_low_react_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[16]),
            },
        ],
    },
    DanceSequence {
        label: "JOH Pose F Low Idle Set",
        steps: &[
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0x53E5C9FA,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "f_low_idle_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[17]),
            },
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0xD2EFA40C,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "f_low_base_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[17]),
            },
            DanceStep {
                dict_hash: 0x66B95C0B,
                clip_hash: 0x77A37DDA,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f",
                clip_name: "f_low_react_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[17]),
            },
        ],
    },
    DanceSequence {
        label: "Delights CCW Pole Flow",
        steps: &[
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x64CBDF13,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "base_idle_00_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x9936979B,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "base_c_to_cc_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xFD6CB65A,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "cc_idle_00_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x4FC5A9C1,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "cc_base_to_p0_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x095F918D,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p0_a_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x4BE2E26E,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p0_a_to_p1_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x256B241D,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p1_b_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xC4BC5C26,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p1_b_to_p2_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x2C9247E5,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p2_a_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xAC739CA0,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p2_a_to_p3_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x00CD508B,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p3_b_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xB6438106,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p3_b_to_p4_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xA93FCFE7,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p4_a_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x19FCF17E,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "base_to_p4_exit_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
        ],
    },
    DanceSequence {
        label: "Lucia Apartment Pole Practice",
        steps: &[
            DanceStep {
                dict_hash: 0x30595318,
                clip_hash: 0x9411FEF2,
                dict_name: "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction",
                clip_name: "pole_dance_practice_lucia",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[1]),
            },
        ],
    },
    DanceSequence {
        label: "Stripper Pole Front Twerk",
        steps: &[
            DanceStep {
                dict_hash: 0x1AF750EA,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[11]),
            },
        ],
    },
    DanceSequence {
        label: "JOH Pole Pose Idle Set",
        steps: &[
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0xA95DC545,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "b_low_idle_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[3]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0xA862D0D7,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "b_low_small_react_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[3]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x95000E1D,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "b_low_big_react_01_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[3]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0x3897F85D,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "b_low_small_react_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[3]),
            },
            DanceStep {
                dict_hash: 0xF606B268,
                clip_hash: 0xA8670591,
                dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
                clip_name: "b_low_big_react_02_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[3]),
            },
        ],
    },
    DanceSequence {
        label: "JOH VIP Pose X Routine",
        steps: &[
            // Exact pose_x-family loop from the native state graph: base -> low_a transition ->
            // flourish_02 -> flourish_01 -> base, all transitions <= 0.002 m with a uniform
            // grip (-0.045, +0.616) and grounded toe0 = -0.84.
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x093D826B,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_base_ped_00",
                looping: true,
                hold_ms: 3600,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x044DD276,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_pole_main_trans_low_a_pole_main_long_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x5F5712F7,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_flourish_02_ped_00",
                looping: true,
                hold_ms: 4000,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0xD0A026A4,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_flourish_01_ped_00",
                looping: true,
                hold_ms: 4000,
                pole_move: Some(POLE_MOVES[8]),
            },
        ],
    },
    DanceSequence {
        label: "Delights Big Stage Pole Routine",
        steps: &[
            DanceStep {
                dict_hash: 0xDD9C7F84,
                clip_hash: 0xF68CA7FA,
                dict_name: "scripted@businesses@strip_club@delights@big_stage",
                clip_name: "polea_flourish_1_ped_00",
                looping: true,
                hold_ms: 26333,
                pole_move: Some(POLE_MOVES[18]),
            },
            DanceStep {
                dict_hash: 0xDD9C7F84,
                clip_hash: 0x63B0C32E,
                dict_name: "scripted@businesses@strip_club@delights@big_stage",
                clip_name: "polea_to_poleb_ped_00",
                looping: false,
                hold_ms: 6567,
                pole_move: Some(POLE_MOVES[18]),
            },
            DanceStep {
                dict_hash: 0xDD9C7F84,
                clip_hash: 0x7B9891C8,
                dict_name: "scripted@businesses@strip_club@delights@big_stage",
                clip_name: "poleb_flourish_1_ped_00",
                looping: true,
                hold_ms: 15733,
                pole_move: Some(POLE_MOVES[18]),
            },
            DanceStep {
                dict_hash: 0xDD9C7F84,
                clip_hash: 0xE050B763,
                dict_name: "scripted@businesses@strip_club@delights@big_stage",
                clip_name: "poleb_to_poled1_ped_00",
                looping: false,
                hold_ms: 15133,
                pole_move: Some(POLE_MOVES[18]),
            },
            DanceStep {
                dict_hash: 0xDD9C7F84,
                clip_hash: 0xECB610C9,
                dict_name: "scripted@businesses@strip_club@delights@big_stage",
                clip_name: "poled1_flourish_1_ped_00",
                looping: true,
                hold_ms: 12933,
                pole_move: Some(POLE_MOVES[18]),
            },
            DanceStep {
                dict_hash: 0xDD9C7F84,
                clip_hash: 0x61F2298F,
                dict_name: "scripted@businesses@strip_club@delights@big_stage",
                clip_name: "poled1_to_polea_ped_00",
                looping: false,
                hold_ms: 18133,
                pole_move: Some(POLE_MOVES[18]),
            },
        ],
    },
    DanceSequence {
        label: "Delights Small Stage Pole Routine",
        steps: &[
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0x64CBDF13,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "base_idle_00_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xC84A7E4C,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "base_to_p0_enter_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0x4BE2E26E,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p0_a_to_p1_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xC4BC5C26,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p1_b_to_p2_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xAC739CA0,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p2_a_to_p3_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xB6438106,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p3_b_to_p4_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0x80D9EE5C,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p4_a_to_p0_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xCC16797C,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p0_b_to_p1_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0x2E5916A1,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p1_a_to_p2_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0x397EDC56,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p2_b_to_p3_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0x6629287D,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p3_a_to_p4_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xC0A0FC18,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "p4_b_to_p0_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x883AD28C,
                clip_hash: 0xC603F997,
                dict_name: "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
                clip_name: "base_to_p0_exit_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
        ],
    },
    DanceSequence {
        label: "Delights Single Pole Dancer Flow",
        steps: &[
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x64CBDF13,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "base_idle_00_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xC84A7E4C,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "base_to_p0_enter_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x095F918D,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p0_a_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x4BE2E26E,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p0_a_to_p1_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x256B241D,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p1_b_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xC4BC5C26,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p1_b_to_p2_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x2C9247E5,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p2_a_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xAC739CA0,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p2_a_to_p3_b_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x00CD508B,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p3_b_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x8B56E9F3,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p3_b_flourish_0_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xB6438106,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "p3_b_to_p4_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0xA93FCFE7,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "loop_p4_a_ped_00",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[7]),
            },
            DanceStep {
                dict_hash: 0x99DD5953,
                clip_hash: 0x19FCF17E,
                dict_name: "scripted@non_interactive_events@club@delights@single_pole_dancer",
                clip_name: "base_to_p4_exit_a_ped_00",
                looping: false,
                hold_ms: 2400,
                pole_move: Some(POLE_MOVES[7]),
            },
        ],
    },
    DanceSequence {
        label: "JOH VIP Pole High-B Circuit",
        steps: &[
            // Endpoint-matched native high-state cycle from `club_joh_vip_pole_dancer.zas`:
            // every transition gap <= 0.0002 m, mover.z ~0.91, toe0 -0.86..-1.00 (uniform height).
            // 6 clips / 44.6 s.
            DanceStep {
                dict_hash: 0xF6D50359,
                clip_hash: 0xD4B8CF6B,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_b",
                clip_name: "high_b_pole_ccw_trans_pose_x_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xC0C1305C,
                clip_hash: 0x7045A3B6,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@pose_x",
                clip_name: "pose_x_pole_main_trans_high_b_pole_ccw_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xF6D50359,
                clip_hash: 0x55D0A47E,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_b",
                clip_name: "high_b_pole_ccw_trans_high_c_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0x090AA7C4,
                clip_hash: 0x2B4D861D,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c",
                clip_name: "high_c_pole_180_trans_high_b_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0xF6D50359,
                clip_hash: 0x8376BE77,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_b",
                clip_name: "high_b_pole_180_trans_high_c_pole_main_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
            DanceStep {
                dict_hash: 0x090AA7C4,
                clip_hash: 0x5A1750E5,
                dict_name: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c",
                clip_name: "high_c_pole_main_trans_high_b_pole_ccw_ped_00",
                looping: false,
                hold_ms: 4500,
                pole_move: Some(POLE_MOVES[8]),
            },
        ],
    },
    // Moved from the tail of the street/stage bank (`CLUB_DANCE_SEQUENCES`) into the pole bank
    // per user classification. All three steps share the pole-front twerk grip anchor
    // `POLE_MOVES[11]` (`ambient@scenarios@prop@stripperpole@front@...`).
    DanceSequence {
        label: "Stripper Pole Twerk Set",
        steps: &[
            DanceStep {
                dict_hash: 0x1AF750EA,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[11]),
            },
            DanceStep {
                dict_hash: 0x9E467F4B,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@prop@stripperpole@onback@dance@twerk@dancer@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 4200,
                pole_move: Some(POLE_MOVES[11]),
            },
            DanceStep {
                dict_hash: 0x2BAB5202,
                clip_hash: 0x44E21C90,
                dict_name: "ambient@scenarios@stand@dance@twerk@female_a@average@base",
                clip_name: "base",
                looping: true,
                hold_ms: 3800,
                pole_move: Some(POLE_MOVES[11]),
            },
        ],
    },
];

/// Number of *routines* in `DanceMode::Pole`'s rotation. The 18 native `POLE_MOVES` are
/// still the calibrated grip / clip-name pool, but they are now grouped into continuous
/// routines; `~INPUT_CONTEXT_Y~` cycles routines, and steps advance automatically.
fn pole_bank_len() -> usize {
    POLE_ROUTINES.len()
}

/// Total authored steps across all pole routines (retry budget for bad clips).
fn pole_routine_step_total() -> usize {
    POLE_ROUTINES.iter().map(|seq| seq.steps.len()).sum()
}

/// Calibrated grip / authored pole origin for the first step of a routine (used for the
/// standing anchor when a routine is entered or the pole dance is nudged).
fn pole_anchor_for_move(move_idx: usize) -> NativeDanceMove {
    POLE_ROUTINES
        .get(move_idx)
        .and_then(|seq| seq.steps.first())
        .and_then(|step| step.pole_move)
        .unwrap_or(POLE_MOVES[0])
}

/// Calibrated grip for the currently playing step of a routine.
fn pole_anchor_for_step(move_idx: usize, step_idx: usize) -> NativeDanceMove {
    POLE_ROUTINES
        .get(move_idx)
        .and_then(|seq| seq.steps.get(step_idx))
        .and_then(|step| step.pole_move)
        .unwrap_or_else(|| pole_anchor_for_move(move_idx))
}

fn pole_move_label(move_idx: usize) -> &'static str {
    POLE_ROUTINES.get(move_idx).map_or("?", |seq| seq.label)
}

pub(crate) fn capture_dance_candidates() -> impl Iterator<Item = crate::person_capture::AnimCandidate> {
    POLE_MOVES.iter().chain(TWERK_MOVES).map(|mv| crate::person_capture::AnimCandidate {
        dict: Some(mv.dict),
        // A captured clip whose exact name is still unknown gets a descriptive placeholder;
        // don't advertise it as a recovered name to the capture log.
        clip: if mv.clip_hash_override != 0 { None } else { Some(mv.clip) },
        dict_hash: mv.resolved_dict_hash(),
        clip_hash: mv.resolved_clip_hash(),
    }).chain(NINE1NINE_STAGE_MOVES.iter().map(|mv| crate::person_capture::AnimCandidate {
        dict: None,
        clip: None,
        dict_hash: mv.dict_hash,
        clip_hash: mv.clip_hash,
    })).chain(CLUB_DANCE_SEQUENCES.iter().flat_map(|seq| seq.steps).map(|step| crate::person_capture::AnimCandidate {
        dict: Some(step.dict_name),
        clip: Some(step.clip_name),
        dict_hash: step.dict_hash,
        clip_hash: step.clip_hash,
    })).chain(POLE_ROUTINES.iter().flat_map(|seq| seq.steps).map(|step| crate::person_capture::AnimCandidate {
        dict: Some(step.dict_name),
        clip: Some(step.clip_name),
        dict_hash: step.dict_hash,
        clip_hash: step.clip_hash,
    })).chain(DELIGHTS_DANCE_DICT_ANCHORS.iter().map(|dict| crate::person_capture::AnimCandidate {
        // `clip_hash = 0` marks a dictionary-only anchor: `capture_locked` skips it for the
        // ped's `IS_ENTITY_PLAYING_ANIM` query, while `findclip_candidates` still uses the
        // dict hash as a known-dance dictionary anchor.
        dict: Some(*dict),
        clip: None,
        dict_hash: joaat32(dict),
        clip_hash: 0,
    })).chain(EXPANDED_CLUB_DANCE_DICT_ANCHORS.iter().map(|dict| crate::person_capture::AnimCandidate {
        // Dictionary-only capture anchor for the decoded dance dictionary expansion.
        dict: Some(*dict),
        clip: None,
        dict_hash: joaat32(dict),
        clip_hash: 0,
    }))
}

/// Curated quiet Leonida pull-offs / beach lots / motels used as preferred secluded car-sex spots
/// when within `100m..650m` of pickup (and clear of dense/hostile NPC clusters); falls back to a
/// `WorldProbe`-validated, low-NPC-density off-axis quiet spot `~220m` away if outside range.
const SECLUDED_SPOTS: &[(&str, [f32; 3])] = &[
    ("Vice Beach Quiet Pull-Off", [1855.0, 1410.0, 3.2]),
    ("Ocean View Back Lot", [1760.0, 980.0, 3.5]),
    ("Key Lento Cove Pull-Off", [-2260.0, -5450.0, 4.2]),
    ("Keys Causeway Overlook", [-1940.0, -5210.0, 4.0]),
    ("Port Gellhorn Motel Back Lot", [-2815.0, 560.0, 4.0]),
    ("Port Gellhorn Dock Yard", [-3050.0, 420.0, 3.6]),
    ("Bayside Marina Lot", [420.0, 1180.0, 2.8]),
    ("South Beach Alley", [1620.0, 240.0, 3.4]),
    ("Starlet Motel Parking", [-5280.0, 3390.0, 65.0]),
    ("Ambrosia Industrial Lot", [-3140.0, -6480.0, 3.5]),
];

// ============================================================================
// State Machine Types
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct StripperPoleTarget {
    entity: usize,
    key64: u64,
    is_building: bool,
    /// True world OBB center of the metal pole cylinder (`raw_pos + right*mid.x + fwd*mid.y + up*mid.z`).
    world_pos: Vec3,
    /// Raw entity matrix pivot before local AABB midpoint transform (logged for diagnostics).
    raw_pos: Vec3,
    bb_min: Vec3,
    bb_max: Vec3,
    floor_z: f32,
    dist_2d: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum DanceMode {
    None,
    Pole {
        pole_pos: Vec3,
        floor_z: f32,
        stand_pos: Vec3,
        stand_yaw: f32,
        nudge_pos: Vec3,
        nudge_yaw: f32,
        exit_pos: Vec3,
        exit_yaw: f32,
        locked_ped: usize,
        started_ms: u64,
    },
    StreetTwerk,
    Nine1NineStage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoloOutfitStage {
    Clothed,
    TopOff,
    FullNude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SolicitPhase {
    Idle,
    /// Lucia is twerking outdoors; scanning nearby male traffic (or nearby parked car after 2s).
    Soliciting,
    /// Streaming & spawning a persistent `POPTYPE_MISSION` male companion client into a nearby car.
    SpawningClient,
    /// A real male client companion noticed her and is pulling over (with live companion map blip).
    ClientApproaching,
    /// Client stopped his car, steps out (`TASK_LEAVE_VEHICLE`), and walks over to Lucia face-to-face.
    ClientWalkingToPlayer,
    /// Client is standing right in front of Lucia (or beside his car) waiting to negotiate.
    ClientWaiting,
    /// VISE choice alert page is open for rate/service selection.
    Negotiating,
    /// Lucia cancelled an accepted deal; the client reacts before returning to his car.
    ClientReactingToCancel,
    /// The client took Lucia's cancellation badly and is attacking her.
    ClientAttacking,
    /// Deal accepted: client walks back into his driver seat; Lucia follows him & hops in passenger!
    FollowToCar,
    /// Both in car; client is driving to a secluded spot (or player took the wheel).
    DrivingToSpot,
    /// Arrived at secluded spot (or player hit "Park Here"); waiting for car to settle.
    Parking,
    /// Parked at the secluded spot! Player can start inside the car (Front Seat / Backseat / Truck Bed)
    /// OR walk out of the car so the client follows on foot (`CPedGroup`) for Car Hood/Trunk/Side, Wall,
    /// or open Public/Street scenes — all crediting the agreed payout on completion!
    AtSecludedSpot,
    /// VISF escort scene (car, hood, wall, or public) is actively running.
    InScene,
    /// Scene finished; cash credited, waiting for outfit restore before client drives off.
    PayoutAndDismiss,
}

#[derive(Clone, Copy, Debug)]
struct AnimRequest {
    dict_hash: u32,
    clip_hash: u32,
    label: &'static str,
    dict_name: &'static str,
    clip_name: &'static str,
    looping: bool,
    /// For a `DanceSequence` step: how long this clip plays before the routine advances
    /// (looping pose = authored hold; non-looping transition = safety cap). `0` = standalone move.
    hold_ms: u64,
    /// Pole routines only: calibrated grip / authored pole origin for this clip.
    pole_move: Option<NativeDanceMove>,
    requested_ms: u64,
    dispatched_ms: u64,
    dict_requested: bool,
    dict_loaded: bool,
    dispatched: bool,
    attempts_remaining: usize,
}

fn dance_move_count(dance_mode: DanceMode) -> usize {
    match dance_mode {
        DanceMode::Pole { .. } => pole_bank_len(),
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => {
            TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len() + CLUB_DANCE_SEQUENCES.len()
        }
        DanceMode::None => 0,
    }
}

fn dance_sequence_for_mode(
    dance_mode: DanceMode,
    move_idx: usize,
) -> Option<&'static DanceSequence> {
    let count = dance_move_count(dance_mode);
    if count == 0 {
        return None;
    }
    let idx = move_idx % count;
    match dance_mode {
        DanceMode::Pole { .. } => POLE_ROUTINES.get(idx),
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => {
            let standalone = TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len();
            if idx < standalone {
                return None;
            }
            CLUB_DANCE_SEQUENCES.get(idx - standalone)
        }
        DanceMode::None => None,
    }
}

/// Display name of the style / routine currently selected by `move_idx`. A grouped
/// `DanceSequence` wins over the standalone banks so the toast names the routine the player
/// just switched to, not the individual clip it happens to start on.
fn dance_move_label(dance_mode: DanceMode, move_idx: usize) -> &'static str {
    let count = dance_move_count(dance_mode);
    if count == 0 {
        return "?";
    }
    let idx = move_idx % count;
    if let Some(seq) = dance_sequence_for_mode(dance_mode, idx) {
        return seq.label;
    }
    match dance_mode {
        DanceMode::Pole { .. } => pole_move_label(idx),
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => TWERK_MOVES
            .get(idx)
            .map(|mv| mv.label)
            .or_else(|| {
                NINE1NINE_STAGE_MOVES
                    .get(idx.saturating_sub(TWERK_MOVES.len()))
                    .map(|mv| mv.label)
            })
            .unwrap_or("?"),
        DanceMode::None => "?",
    }
}

/// Show only the selected dance's name whenever the player switches styles with
/// `~INPUT_CONTEXT_Y~`. The opening toast keeps its full control hints / soliciting text;
/// this replacing toast deliberately carries no button hints so a switch is just a clean
/// name readout. It only fires on an actual switch, so routine-internal step advances
/// (which happen every few seconds) never spam the notification feed.
fn announce_dance_selection(dance_mode: DanceMode, move_idx: usize) {
    let count = dance_move_count(dance_mode);
    if count == 0 {
        return;
    }
    let idx = move_idx % count;
    let title = match dance_mode {
        DanceMode::Pole { .. } => "POLE ROUTINE",
        DanceMode::StreetTwerk => "DANCE STYLE",
        DanceMode::Nine1NineStage => "STAGE ROUTINE",
        DanceMode::None => return,
    };
    // `push_toast` translates title/body; translate the dynamic name first so the assembled
    // body is already localized instead of matching no key.
    let name = bbc_mods::i18n::translate_owned(dance_move_label(dance_mode, idx));
    let body = format!("{name}  ({}/{count})", idx + 1);
    undress::request_toast(title, &body, 3.0);
    tracing::info!(
        "intimacy[dance]: switched to '{}' ({}/{})",
        name,
        idx + 1,
        count
    );
}

/// Pre-stream dictionaries for the next few authored steps while the current clip plays.
/// `REQUEST_ANIM_DICT` is idempotent and the dance engine never calls `REMOVE_ANIM_DICT`, so
/// warming a dictionary once removes the 1-frame streaming gap at a routine step change and
/// any synchronous load hitch when switching anim families mid-routine.
fn prefetch_upcoming_dicts_locked(st: &mut EscortState, now_ms: u64) {
    if now_ms.saturating_sub(st.dict_prefetch_ms) < 200 {
        return;
    }
    let Some(seq) = dance_sequence_for_mode(st.dance_mode, st.move_idx) else {
        return;
    };
    if seq.steps.len() < 2 {
        return;
    }
    for offset in 1..=3 {
        let step = seq.steps[(st.seq_step + offset) % seq.steps.len()];
        if !unsafe { has_anim_dict_loaded_locked(step.dict_hash) }
            && unsafe { does_anim_dict_exist_locked(step.dict_hash) }
        {
            unsafe { request_anim_dict_locked(step.dict_hash) };
        }
    }
    st.dict_prefetch_ms = now_ms;
}

/// Advance a continuous routine to its next authored clip. Looping pose steps hold for
/// `hold_ms`; non-looping transition / flourish steps advance as soon as the native
/// `TASK_SCRIPTED_ANIMATION` finishes (with `hold_ms` as a safety cap).
fn advance_sequence_step(st: &mut EscortState, now_ms: u64, natural_finish: bool, hold_ms: u64) {
    let Some(seq) = dance_sequence_for_mode(st.dance_mode, st.move_idx) else {
        return;
    };
    if seq.steps.len() < 2 {
        return;
    }
    let next = (st.seq_step + 1) % seq.steps.len();
    let step = seq.steps[next];
    let label = seq.label;
    st.seq_step = next;
    if let Some(prev_anim) = st.active_anim.take() {
        st.pending_stop_anim = Some(prev_anim);
    }
    let mut req = dance_request_for_step(st.dance_mode, st.move_idx, next, now_ms, None);
    if let Some(r) = req.as_mut() {
        // A warmed dictionary (prefetched or shared with the previous step) is marked loaded
        // right away so `pump_tid0_locked` dispatches the new clip inside this very frame's
        // `tid == 0` barrier, instead of idling for one frame while streaming is re-checked.
        if unsafe { has_current_script_handler_locked() && has_anim_dict_loaded_locked(r.dict_hash) } {
            r.dict_requested = true;
            r.dict_loaded = true;
        }
    }
    st.anim_req = req;
    HAS_TID0_WORK.store(true, Ordering::Release);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[dance]: routine '{}' step {}/{} -> '{}' ({} hold={}ms{})",
        label,
        next + 1,
        seq.steps.len(),
        step.clip_name,
        if step.looping { "loop" } else { "transition" },
        hold_ms,
        if natural_finish { ", clip finished" } else { "" }
    );
}

/// Skip a clip that could not be streamed / dispatched. Inside a routine we try its next
/// authored step first (a routine with one bad clip must not lose the whole dance), and only
/// fall through to the next bank entry once the routine has been exhausted.
fn advance_after_bad_move(st: &mut EscortState, now_ms: u64, rem: usize) {
    if rem == 0 {
        tracing::warn!("intimacy[dance]: exhausted all clips in bank without a live match");
        st.anim_req = None;
        return;
    }
    let count = dance_move_count(st.dance_mode);
    if count == 0 {
        st.anim_req = None;
        return;
    }
    if let Some(seq) = dance_sequence_for_mode(st.dance_mode, st.move_idx) {
        let next = (st.seq_step + 1) % seq.steps.len().max(1);
        st.seq_step = next;
        if next == 0 {
            st.move_idx = (st.move_idx + 1) % count;
        }
        st.anim_req = dance_request_for_step(
            st.dance_mode,
            st.move_idx,
            st.seq_step,
            now_ms,
            Some(rem),
        );
    } else {
        st.move_idx = (st.move_idx + 1) % count;
        st.seq_step = 0;
        st.anim_req = dance_request_for_mode(st.dance_mode, st.move_idx, now_ms, Some(rem));
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn dance_request_for_mode(
    dance_mode: DanceMode,
    move_idx: usize,
    now_ms: u64,
    attempts_remaining: Option<usize>,
) -> Option<AnimRequest> {
    dance_request_for_step(dance_mode, move_idx, 0, now_ms, attempts_remaining)
}

fn dance_request_for_step(
    dance_mode: DanceMode,
    move_idx: usize,
    step_idx: usize,
    now_ms: u64,
    attempts_remaining: Option<usize>,
) -> Option<AnimRequest> {
    let move_count = dance_move_count(dance_mode);
    if move_count == 0 {
        return None;
    }
    let move_idx = move_idx % move_count;
    let attempts_remaining = attempts_remaining.unwrap_or_else(|| match dance_mode {
        DanceMode::Pole { .. } => pole_routine_step_total(),
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => move_count,
        DanceMode::None => 0,
    });

    // 1) A continuous club-dancer routine: pick the authored step at `step_idx`.
    if let Some(seq) = dance_sequence_for_mode(dance_mode, move_idx) {
        let step = seq.steps.get(step_idx % seq.steps.len().max(1))?;
        return Some(AnimRequest {
            dict_hash: step.dict_hash,
            clip_hash: step.clip_hash,
            label: seq.label,
            dict_name: step.dict_name,
            clip_name: step.clip_name,
            looping: step.looping,
            hold_ms: step.hold_ms,
            pole_move: step.pole_move.map(|mv| native_grip_for_clip(mv, step.clip_name)),
            requested_ms: now_ms,
            dispatched_ms: 0,
            dict_requested: false,
            dict_loaded: false,
            dispatched: false,
            attempts_remaining,
        });
    }

    // 2) Native named pole / twerk moves.
    let static_move = match dance_mode {
        DanceMode::Pole { .. } => POLE_MOVES.get(move_idx),
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage if move_idx < TWERK_MOVES.len() => {
            TWERK_MOVES.get(move_idx)
        }
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage | DanceMode::None => None,
    };
    if let Some(mv) = static_move {
        return Some(AnimRequest {
            dict_hash: mv.resolved_dict_hash(),
            clip_hash: mv.resolved_clip_hash(),
            label: mv.label,
            dict_name: mv.dict,
            clip_name: mv.clip,
            looping: mv.looping,
            hold_ms: 0,
            pole_move: if matches!(dance_mode, DanceMode::Pole { .. }) {
                Some(*mv)
            } else {
                None
            },
            requested_ms: now_ms,
            dispatched_ms: 0,
            dict_requested: false,
            dict_loaded: false,
            dispatched: false,
            attempts_remaining,
        });
    }

    // 3) The three NINE1NINE / Delights stage clips are hash-only `crClip` pairs.
    let (fixed_move, dict_name, clip_name) = match dance_mode {
        DanceMode::Pole { .. } | DanceMode::None => return None,
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => (
            NINE1NINE_STAGE_MOVES.get(move_idx.saturating_sub(TWERK_MOVES.len())),
            "NINE1NINE stage animation",
            "NINE1NINE stage clip",
        ),
    };
    let mv = fixed_move?;
    Some(AnimRequest {
        dict_hash: mv.dict_hash,
        clip_hash: mv.clip_hash,
        label: mv.label,
        dict_name,
        clip_name,
        looping: true,
        hold_ms: 0,
        pole_move: None,
        requested_ms: now_ms,
        dispatched_ms: 0,
        dict_requested: false,
        dict_loaded: false,
        dispatched: false,
        attempts_remaining,
    })
}

#[derive(Clone, Copy, Debug)]
struct PendingEscortCashVerify {
    before: LiveCashSnapshot,
    added_usd: u32,
    op_id: u32,
    verify_at_ms: u64,
}

#[derive(Clone, Copy, Debug)]
struct StreetClientBinding {
    player: usize,
    ped: usize,
    vehicle: usize,
}

struct EscortState {
    // Pole detection
    nearby_pole: Option<StripperPoleTarget>,
    snapped_stage_poles: Vec<(Vec3, f32, f32)>,
    last_pole_scan_ms: u64,
    last_logged_pole_sig: (usize, u64),

    // Active solo dance (pole or street twerk)
    dance_mode: DanceMode,
    move_idx: usize,
    /// Authored step index inside the active `CLUB_DANCE_SEQUENCES` routine (`0` for standalone moves).
    seq_step: usize,
    anim_req: Option<AnimRequest>,
    /// Throttle timestamp for pre-streaming the next routine steps' anim dictionaries.
    dict_prefetch_ms: u64,
    active_anim: Option<(u32, u32)>,
    pending_stop_anim: Option<(u32, u32)>,
    pending_pole_exit: Option<(Vec3, Vec3, f32)>,
    pending_pole_renudge_at_ms: u64,
    pole_ground_next_ms: u64,
    pole_ground_samples_left: u8,
    pole_cam_id: i32,
    pole_cam_rendering: bool,
    pole_cam_initialized: bool,
    pole_cam_yaw: f32,
    pole_cam_pitch: f32,
    pole_cam_dist: f32,
    pole_cam_fov: f32,
    pole_cam_smooth_focus: Vec3,
    pole_cam_smooth_dist: f32,
    pole_cam_ceiling_z: f32,
    pole_cam_wall_dist: f32,
    pole_cam_last_probe_ms: u64,
    pole_cam_delta_yaw: f32,
    pole_cam_delta_pitch: f32,
    pole_cam_delta_dist: f32,
    solo_outfit: SoloOutfitStage,
    pending_clear_player_tasks: bool,
    pending_clear_force_idle: bool,

    // Street solicitation & client car-sex loop
    solicit: SolicitPhase,
    client_ped: usize,
    client_veh: usize,
    street_client_binding: Option<StreetClientBinding>,
    client_configured: bool,
    client_exited_car_cmd_sent: bool,
    /// One-shot last-resort unstuck exit when repeated `TASK_LEAVE_VEHICLE` fail.
    client_force_exit_done: bool,
    taxi_ride_flags_applied: bool,
    driver_door_locked: bool,
    client_enter_task_active: bool,
    client_boarding_seat: Option<i32>,
    player_enter_task_active: bool,
    pending_clear_player_ride_flags: bool,
    pending_player_board_car: bool,
    client_entered_phase_ms: u64,
    client_on_foot_hold_until_ms: u64,
    last_client_diag_ms: u64,
    last_reentry_cancel_ms: u64,
    last_traffic_scan_ms: u64,
    last_scan_log_ms: u64,
    last_drive_cmd_ms: u64,
    preboard_hold_cmd_ms: u64,
    // Persistent companion client spawner (`bootycall.rs` `POPTYPE_MISSION` pipeline)
    spawn_roster_idx: usize,
    spawn_target_veh: usize,
    spawn_model_req: Option<Box<PinnedPedModelReq>>,
    spawn_look_checked: bool,
    spawn_look12: Option<[u8; 12]>,
    spawn_look_request_id: u64,
    spawn_look_wait_ms: u64,
    pending_release_model_req: bool,
    pullup_pos: Vec3,
    walk_target_pos: Vec3,
    walk_target_yaw: f32,
    secluded_spot: Vec3,
    secluded_spot_name: &'static str,
    agreed_rate_usd: u32,
    agreed_naked: bool,
    deal_cancelled: bool,
    cancel_attacks: bool,
    cancel_attack_started: bool,
    park_early_requested: bool,
    car_still_since_ms: u64,
    both_seated_since_ms: u64,
    player_out_of_car_since_ms: u64,
    last_car_pos: Vec3,
    last_car_check_ms: u64,
    spot_walked_out: bool,
    spot_primary_target: Option<FurnitureTarget>,
    spot_secondary_target: Option<FurnitureTarget>,
    last_spot_group_check_ms: u64,
    pending_launch_scene: Option<Option<FurnitureTarget>>,
    pending_payout_usd: u32,
    pending_cash_verify: Option<PendingEscortCashVerify>,
    pending_dismiss_client: Option<(usize, usize, u64, bool, u64)>,
    declined_vehs: Vec<(usize, u64)>,
    // Opt-in ambient NPC walk-ups (mirrors upstream VISF v0.1.29-wip).
    ambient: crate::ambient::Schedule,
    ambient_declined_peds: crate::flirt::CooldownList,
    pending_walk_up: Option<crate::ambient::Candidate>,
    walk_up_handle: Option<u32>,
    walk_up_launch_ready: bool,

    // Native HUD & blips
    blip_handle: i32,
    blip_wants_route: bool,
    desired_blip_pos: Option<(Vec3, &'static str, bool)>,
    last_blip_update_ms: u64,
    desired_objective: Option<String>,
    last_objective_sent: String,
    last_objective_ms: u64,

    // Desired labels for the shared Escort / Dance VISE prompts.
    prompt_primary: Option<&'static str>,
    prompt_secondary: Option<&'static str>,
    prompt_cancel: Option<&'static str>,
    prompts_dirty: bool,
    was_club_owned: bool,
}

impl EscortState {
    const fn new() -> Self {
        Self {
            nearby_pole: None,
            snapped_stage_poles: Vec::new(),
            last_pole_scan_ms: 0,
            last_logged_pole_sig: (0, 0),
            dance_mode: DanceMode::None,
            move_idx: 0,
            seq_step: 0,
            anim_req: None,
            dict_prefetch_ms: 0,
            active_anim: None,
            pending_stop_anim: None,
            pending_pole_exit: None,
            pending_pole_renudge_at_ms: 0,
            pole_ground_next_ms: 0,
            pole_ground_samples_left: 0,
            pole_cam_id: -1,
            pole_cam_rendering: false,
            pole_cam_initialized: false,
            pole_cam_yaw: 0.0,
            pole_cam_pitch: 0.08,
            pole_cam_dist: 1.80,
            pole_cam_fov: 45.0,
            pole_cam_smooth_focus: Vec3::ZERO,
            pole_cam_smooth_dist: 1.80,
            pole_cam_ceiling_z: 0.0,
            pole_cam_wall_dist: 1.80,
            pole_cam_last_probe_ms: 0,
            pole_cam_delta_yaw: 0.0,
            pole_cam_delta_pitch: 0.0,
            pole_cam_delta_dist: 0.0,
            solo_outfit: SoloOutfitStage::Clothed,
            pending_clear_player_tasks: false,
            pending_clear_force_idle: false,
            solicit: SolicitPhase::Idle,
            client_ped: 0,
            client_veh: 0,
            street_client_binding: None,
            client_configured: false,
            client_exited_car_cmd_sent: false,
            client_force_exit_done: false,
            taxi_ride_flags_applied: false,
            driver_door_locked: false,
            client_enter_task_active: false,
            client_boarding_seat: None,
            player_enter_task_active: false,
            pending_clear_player_ride_flags: false,
            pending_player_board_car: false,
            client_entered_phase_ms: 0,
            client_on_foot_hold_until_ms: 0,
            last_client_diag_ms: 0,
            last_reentry_cancel_ms: 0,
            last_traffic_scan_ms: 0,
            last_scan_log_ms: 0,
            last_drive_cmd_ms: 0,
            preboard_hold_cmd_ms: 0,
            spawn_roster_idx: 0,
            spawn_target_veh: 0,
            spawn_model_req: None,
            spawn_look_checked: false,
            spawn_look_request_id: 0,
            spawn_look12: None,
            spawn_look_wait_ms: 0,
            pending_release_model_req: false,
            pullup_pos: Vec3::ZERO,
            walk_target_pos: Vec3::ZERO,
            walk_target_yaw: 0.0,
            secluded_spot: Vec3::ZERO,
            secluded_spot_name: "",
            agreed_rate_usd: RATE_KEEP_OUTFIT_USD,
            agreed_naked: false,
            deal_cancelled: false,
            cancel_attacks: false,
            cancel_attack_started: false,
            park_early_requested: false,
            car_still_since_ms: 0,
            both_seated_since_ms: 0,
            player_out_of_car_since_ms: 0,
            last_car_pos: Vec3::ZERO,
            last_car_check_ms: 0,
            spot_walked_out: false,
            spot_primary_target: None,
            spot_secondary_target: None,
            last_spot_group_check_ms: 0,
            pending_launch_scene: None,
            pending_payout_usd: 0,
            pending_cash_verify: None,
            pending_dismiss_client: None,
            declined_vehs: Vec::new(),
            ambient: crate::ambient::Schedule::new(),
            ambient_declined_peds: crate::flirt::CooldownList::new(),
            pending_walk_up: None,
            walk_up_handle: None,
            walk_up_launch_ready: false,
            blip_handle: 0,
            blip_wants_route: false,
            desired_blip_pos: None,
            last_blip_update_ms: 0,
            desired_objective: None,
            last_objective_sent: String::new(),
            last_objective_ms: 0,
            prompt_primary: None,
            prompt_secondary: None,
            prompt_cancel: None,
            prompts_dirty: false,
            was_club_owned: false,
        }
    }
}

static STATE: Mutex<EscortState> = Mutex::new(EscortState::new());
static ENABLED: AtomicBool = AtomicBool::new(true);
static SOLICIT_ENABLED: AtomicBool = AtomicBool::new(true);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static HAS_TID0_WORK: AtomicBool = AtomicBool::new(false);
static DANCE_OR_SOLICIT_ACTIVE: AtomicBool = AtomicBool::new(false);
static NEAR_POLE_FAST: AtomicBool = AtomicBool::new(false);
static POLE_CAM_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Orbit deltas spooled by the frame thread. Kept separate from `STATE` so the script-thread
/// pump (which owns `STATE` for its whole tick) can never make `adjust_pole_cam_orbit`
/// lose a frame of right-stick / mouse input.
static POLE_CAM_ORBIT_INPUT: Mutex<(f32, f32, f32)> = Mutex::new((0.0, 0.0, 0.0));

/// Lock-free check for whether `escort` has queued main-thread (`tid == 0`) ped task/transform work.
pub fn has_tid0_work() -> bool {
    HAS_TID0_WORK.load(Ordering::Acquire)
}

/// Lock-free check for whether Lucia is actively dancing (pole/twerk) or running street solicitation.
pub fn is_active_dance_or_solicit_fast() -> bool {
    DANCE_OR_SOLICIT_ACTIVE.load(Ordering::Acquire)
}

/// Lock-free check for whether Lucia is standing near a real stripper pole.
pub fn is_near_pole_fast() -> bool {
    NEAR_POLE_FAST.load(Ordering::Acquire)
}

fn sync_active_atomic(st: &EscortState) {
    DANCE_OR_SOLICIT_ACTIVE.store(
        st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle,
        Ordering::Release,
    );
}

fn sync_tid0_work_atomic(st: &EscortState) {
    let has_t0 = st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
        || st.anim_req.is_some_and(|r| !r.dispatched && r.dict_loaded);
    HAS_TID0_WORK.store(has_t0, Ordering::Release);
}

/// Lock-free check for whether the native `camScriptDirector` third-person pole camera is active.
pub fn is_pole_cam_active() -> bool {
    POLE_CAM_ACTIVE.load(Ordering::Acquire)
}

/// Accumulates smooth orbit/zoom deltas (Controller Right Stick + LT/RT, Mouse X/Y + Wheel)
/// for the active native `camScriptDirector` third-person pole camera. The frame thread
/// spools into a tiny dedicated mutex instead of `STATE.try_lock()`: the script-thread pump
/// owns `STATE` for its entire tick, so `try_lock()` used to silently drop input frames.
pub fn adjust_pole_cam_orbit(dyaw: f32, dpitch: f32, ddist: f32) {
    if !POLE_CAM_ACTIVE.load(Ordering::Acquire) {
        return;
    }
    let mut spool = POLE_CAM_ORBIT_INPUT
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    accumulate_pole_cam_orbit(&mut spool, dyaw, dpitch, ddist);
}

fn accumulate_pole_cam_orbit(spool: &mut (f32, f32, f32), dyaw: f32, dpitch: f32, ddist: f32) {
    if dyaw.is_finite() {
        spool.0 += dyaw;
    }
    if dpitch.is_finite() {
        spool.1 += dpitch;
    }
    if ddist.is_finite() {
        spool.2 += ddist;
    }
}

/// Drains everything the frame thread spooled since the previous script-thread tick.
fn take_pole_cam_orbit_input() -> (f32, f32, f32) {
    let mut spool = POLE_CAM_ORBIT_INPUT
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let out = *spool;
    *spool = (0.0, 0.0, 0.0);
    out
}

/// Pure geometric solver for the native `camScriptDirector` third-person pole orbit camera.
/// Places the camera cleanly behind `focus` at `(yaw, pitch, safe_dist)` while clamping Z
/// strictly below `ceiling_z - 0.30m` and above `floor_z + 0.45m` so climbing high under a
/// low nightclub stage canopy smoothly tilts up without ever clipping or zooming in.
fn compute_pole_script_cam_pose(
    focus: Vec3,
    floor_z: f32,
    ceiling_z: f32,
    yaw: f32,
    pitch: f32,
    safe_dist: f32,
) -> Vec3 {
    let dist = safe_dist.clamp(1.15, 2.45);
    let min_z = floor_z + 0.45;
    let max_z = (ceiling_z - 0.30).max(floor_z + 1.15);
    let raw_z = focus.z + pitch.sin() * dist;
    let cam_z = raw_z.clamp(min_z, max_z);
    let dz = cam_z - focus.z;
    let horiz_dist = (dist * dist - dz * dz).max(1.05 * 1.05).sqrt().min(dist);
    Vec3::new(
        focus.x + yaw.sin() * horiz_dist,
        focus.y + yaw.cos() * horiz_dist,
        cam_z,
    )
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("switch off");
    }
}

pub fn solicit_enabled() -> bool {
    SOLICIT_ENABLED.load(Ordering::Relaxed)
}

pub fn set_solicit_enabled(on: bool) {
    SOLICIT_ENABLED.store(on, Ordering::Relaxed);
}

#[inline]
pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

// ============================================================================
// Pure Geometry & Selection Helpers (Unit-Tested)
// ============================================================================

#[inline]
fn is_catalog_stripper_pole(key64: u64) -> bool {
    key64 != 0 && STRIPPER_POLE_KEYS.contains(&key64)
}

/// Validates whether an indoor upright prop's local AABB matches a real floor-to-ceiling stripper pole.
#[inline]
fn is_geometric_indoor_pole(bb_min: Vec3, bb_max: Vec3, up_z: f32) -> bool {
    if up_z < 0.96 {
        return false;
    }
    let sx = bb_max.x - bb_min.x;
    let sy = bb_max.y - bb_min.y;
    let sz = bb_max.z - bb_min.z;
    if !(0.03..=0.55).contains(&sx) || !(0.03..=0.55).contains(&sy) {
        return false;
    }
    let aspect = sx / sy.max(0.001);
    if !(0.50..=2.00).contains(&aspect) {
        return false;
    }
    (2.00..=9.50).contains(&sz)
}

/// Returns the local-space center of the metal pole cylinder inside a pole archetype.
/// For composite apartment lounge props (`nm16_apt1b_lounge_pole_tidy` / `nm16_apt1b_lounge_pole`),
/// the `CBaseModelInfo` outer AABB (`5.83m x 4.34m`) includes the surrounding zebra rug & floor
/// clutter, so we use the exact metal pole sub-drawable cylinder center verified in `levels.rpf`
/// (`@0x19c0`/`@0x1b30`: `min=(0.060,0.177,-1.384) max=(0.173,0.290,1.397)` -> `(+0.1163,+0.2332,+0.0066)`).
#[inline]
fn pole_local_cylinder_center(key64: u64, bb_min: Vec3, bb_max: Vec3) -> Vec3 {
    if key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY {
        return Vec3::new(0.1163, 0.2332, 0.0066);
    }
    Vec3::new(
        0.5 * (bb_min.x + bb_max.x),
        0.5 * (bb_min.y + bb_max.y),
        0.5 * (bb_min.z + bb_max.z),
    )
}

/// Computes a vertical Z adjustment for a frozen pole-dance anchor so Lucia's lowest contact
/// bone (toes, feet, or floor-resting hand) sits flush on `floor_z` instead of floating above or
/// sinking into the stage deck. Leaves already-grounded poses (`|clearance| <= 0.035m`) and high
/// aerial climbs (`clearance > 0.65m`) untouched.
#[cfg(test)]
pub(crate) fn compute_pole_ground_z_adjustment(
    floor_z: f32,
    toe_min_z: Option<f32>,
    foot_min_z: Option<f32>,
    hand_min_z: Option<f32>,
) -> f32 {
    let mut sole_est = f32::MAX;
    if let Some(z) = toe_min_z {
        sole_est = sole_est.min(z - 0.035);
    }
    if let Some(z) = foot_min_z {
        sole_est = sole_est.min(z - 0.095);
    }
    if let Some(z) = hand_min_z {
        sole_est = sole_est.min(z - 0.045);
    }
    if !sole_est.is_finite() || sole_est > 1e8 {
        return 0.0;
    }
    let clearance = sole_est - floor_z;
    if clearance > 0.035 && clearance <= 0.65 {
        -clearance.clamp(0.0, 0.55)
    } else if clearance < -0.035 && clearance >= -0.45 {
        (-clearance).clamp(0.0, 0.35)
    } else {
        0.0
    }
}

/// Normalizes an angle in radians into `[-PI, PI]`.
#[inline]
fn normalize_yaw_rad(mut yaw: f32) -> f32 {
    while yaw > std::f32::consts::PI {
        yaw -= std::f32::consts::TAU;
    }
    while yaw < -std::f32::consts::PI {
        yaw += std::f32::consts::TAU;
    }
    yaw
}

/// Picks the closest yaw to `preferred_yaw` for which `is_open(yaw)` holds, sweeping symmetrically
/// in increasing angular steps so a player approaching from a stage lip or wall smoothly rotates
/// onto the nearest open solid stage deck facing the pole.
pub(crate) fn select_open_pole_yaw(
    preferred_yaw: f32,
    mut is_open: impl FnMut(f32) -> bool,
) -> f32 {
    const OFFSETS_DEG: &[f32] = &[
        0.0, 15.0, -15.0, 30.0, -30.0, 45.0, -45.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0, 150.0,
        -150.0, 180.0,
    ];
    for &deg in OFFSETS_DEG {
        let cand = normalize_yaw_rad(preferred_yaw + deg.to_radians());
        if is_open(cand) {
            return cand;
        }
    }
    normalize_yaw_rad(preferred_yaw)
}

/// Computes `(origin_pos, scene_yaw_rad, use_extract_initial_offset)` for native
/// `TASK_SCRIPTED_ANIMATION` pole dispatch:
/// - If `crClip::GetInitialTransform` reports a pole-local authored initial mover offset
///   (`0.02 < |xy| <= 0.85`, as in Rockstar's `joh@pole_dancer` / `club_joh_vip_pole_dancer` /
///   `delights@pole_dancer` clips), anchors the native scene origin directly on `pole_pos` (plus
///   any live user `nudge_pos`), rotates `scene_yaw_rad` so `clip_init.xy` lands directly on the
///   `WorldProbe`-verified open approach side `away = (+sin(eff_yaw), -cos(eff_yaw))` (preventing
///   clipping into the apartment coffee table / couch / stage edge!), and enables
///   `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`.
///   Clips authored relative to the deck (`m.z >= 0.45`) anchor at `floor_z`; clips authored
///   relative to standing ped center (`m.z < 0.45`) anchor at `floor_z + PED_STANDING_HALF_HEIGHT`.
/// - If `mv.scene_pole_local` is set (multi-pole vignette clips, including the Delights big-stage
///   anchor resolved per clip by `pole_grip_scene_local`), maps that authored pole centre
///   dead-center onto the world pole and rotates the scene so the ped stands on the open side.
/// - If the clip has zero horizontal mover (`|xy| <= 0.02`, e.g. `ambient@scenarios@prop@stripperpole`
///   base clips) OR a room-scale cutscene offset (`|xy| > 0.85`, where the authored scene origin is
///   away from the pole), anchors directly at `compute_pole_move_anchor` with `scene_yaw_rad = eff_yaw`
///   and `use_extract = false` so Lucia never teleports into a nearby wall or furniture.
/// `mv.origin_z_offset` is added to the scene origin on every path, so an authored inverted hang
/// can be lifted above the stage deck without touching the grounded clips of the same routine.

/// Derives a per-clip authored scene pole centre for multi-pole vignette anchors
/// (`scene_pole_from_clip_init`). `clip_init_mover` is the clip's own frame-0 origin `m`; the
/// table entry is the measured gripping-hand offset `g = hand_local - m`, so `P_local = m + g`
/// is exactly where the authored pole stands in that clip's scene space. Feeding `P_local` into
/// the verified `scene_pole_local` branch lands that hand dead-center on the world pole.
#[inline]
fn pole_grip_scene_local(
    mv: NativeDanceMove,
    clip_name: &str,
    clip_init_mover: Option<Vec3>,
) -> Option<[f32; 3]> {
    if !mv.scene_pole_from_clip_init {
        return None;
    }
    let m = clip_init_mover?;
    let grip = mv.clip_pole_grips.iter().find(|e| e.0 == clip_name)?;
    Some([m.x + grip.1, m.y + grip.2, m.z - PED_STANDING_HALF_HEIGHT])
}

fn compute_native_pole_origin(
    pole_pos: Vec3,
    floor_z: f32,
    eff_yaw: f32,
    nudge_pos: Vec3,
    clip_init_mover: Option<Vec3>,
    mv: NativeDanceMove,
) -> (Vec3, f32, bool) {
    if let Some(m) = clip_init_mover {
        if let Some([px, py, pz]) = mv.scene_pole_local {
            // Room-origin vignette clip whose pole base sits at `P_local = (px, py, pz)` in
            // authored scene space (e.g. Lucia's `ig1_stripper_pole_interaction` in `nm16_apt_1`).
            // Rotate the scene around the pole so `rel = clip_init - P_local` starts along the
            // `WorldProbe`-verified open approach ray `away`, then offset `origin_pos = pole_pos
            // - R(scene_yaw) * P_local` so the authored pole at `P_local` maps dead-center onto
            // `pole_pos` (at `floor_z`) with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`.
            let rel_x = m.x - px;
            let rel_y = m.y - py;
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let scene_yaw_rad = if rel_x.hypot(rel_y) > 0.02 {
                normalize_yaw_rad(desired_away_ang - rel_y.atan2(rel_x))
            } else {
                normalize_yaw_rad(eff_yaw)
            };
            let (sy, cy) = scene_yaw_rad.sin_cos();
            let rx = cy * px - sy * py;
            let ry = sy * px + cy * py;
            return (
                Vec3::new(
                    pole_pos.x - rx + nudge_pos.x,
                    pole_pos.y - ry + nudge_pos.y,
                    floor_z - pz + mv.origin_z_offset + nudge_pos.z,
                ),
                scene_yaw_rad,
                true,
            );
        }
        // `scene_pole_from_clip_init` anchors are resolved into `mv.scene_pole_local` by
        // `pole_grip_scene_local` at dispatch time. If the live clip has no table entry, the
        // room-scale mover (`|xy| > 0.85`) falls through to the calibrated grip anchor below.
        let xy = m.x.hypot(m.y);
        if xy > 0.02 && xy <= 0.85 {
            let origin_z = if m.z >= 0.45 {
                floor_z
            } else {
                floor_z + PED_STANDING_HALF_HEIGHT
            } + mv.origin_z_offset;
            // Desired open-space angle `away = (+sin(eff_yaw), -cos(eff_yaw))` has polar angle
            // `eff_yaw - FRAC_PI_2`; rotating `clip_init` by `scene_yaw_rad` lands it on `away`.
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let clip_ang = m.y.atan2(m.x);
            let scene_yaw_rad = normalize_yaw_rad(desired_away_ang - clip_ang);
            return (
                Vec3::new(
                    pole_pos.x + nudge_pos.x,
                    pole_pos.y + nudge_pos.y,
                    origin_z + nudge_pos.z,
                ),
                scene_yaw_rad,
                true,
            );
        }
    }
    let anchor = compute_pole_move_anchor(
        pole_pos,
        floor_z,
        eff_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset + mv.origin_z_offset,
    )
    .add(nudge_pos);
    (anchor, normalize_yaw_rad(eff_yaw), false)
}

/// Computes Lucia's world anchor position for a specific pole move with measured local hand-grip
/// offset `(grip_right, grip_fwd)` and frame-0 `base_z_offset`, placing her gripping hand(s)
/// dead-center on `pole_center` and her feet/floor-hand flush on `floor_z`.
#[inline]
fn compute_pole_move_anchor(
    pole_center: Vec3,
    floor_z: f32,
    yaw: f32,
    grip_right: f32,
    grip_fwd: f32,
    base_z_offset: f32,
) -> Vec3 {
    // Engine basis: fwd = (-sin(yaw), cos(yaw)), right = (cos(yaw), sin(yaw))
    let (sy, cy) = yaw.sin_cos();
    let fx = -sy;
    let fy = cy;
    let rx = cy;
    let ry = sy;
    Vec3::new(
        pole_center.x - rx * grip_right - fx * grip_fwd,
        pole_center.y - ry * grip_right - fy * grip_fwd,
        floor_z + PED_STANDING_HALF_HEIGHT + base_z_offset,
    )
}

/// Computes `(anchor_pos, stand_yaw, exit_pos, exit_yaw)` for a chosen `stand_yaw` facing the pole.
#[inline]
fn compute_pole_transforms_with_yaw(
    pole_center: Vec3,
    floor_z: f32,
    stand_yaw: f32,
    mv: NativeDanceMove,
    exit_standoff: f32,
) -> (Vec3, f32, Vec3, f32) {
    let (sy, cy) = stand_yaw.sin_cos();
    // `fwd = (-sy, cy)` points toward the pole; `away = (sy, -cy)` points away from the pole.
    let anchor = compute_pole_move_anchor(
        pole_center,
        floor_z,
        stand_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    );
    let exit_pos = Vec3::new(
        pole_center.x + sy * exit_standoff,
        pole_center.y - cy * exit_standoff,
        floor_z + PED_STANDING_HALF_HEIGHT,
    );
    (anchor, stand_yaw, exit_pos, stand_yaw)
}

/// Computes `(anchor_pos, stand_yaw, exit_pos, exit_yaw)` for pole dancing:
/// - `stand_yaw` faces toward the pole from Lucia's approach side so she dances on the open room side.
/// - `anchor_pos` applies the active move's measured `(grip_right, grip_fwd, base_z_offset)` so her
///   gripping hand(s) wrap dead-center around the real metal pole cylinder and her feet sit flush.
/// - `exit_pos` is a safe grounded dismount point `POLE_EXIT_STANDOFF_M` clear of the pole on her
///   approach side, used BEFORE re-enabling collision & unfreezing on Stop Dancing.
#[cfg(test)]
fn compute_pole_transforms(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(
        player_pos.x - pole_center.x,
        player_pos.y - pole_center.y,
        0.0,
    );
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    // Facing TOWARD pole (`-away`), matching engine `fwd = (-sin(yaw), cos(yaw))`.
    let to_pole = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_pole.x).atan2(to_pole.y);
    compute_pole_transforms_with_yaw(pole_center, floor_z, yaw, mv, POLE_EXIT_STANDOFF_M)
}

/// Selects the true flat floor Z around an apartment or non-stage pole from candidate downward
/// `WorldProbe` hits, rejecting elevated furniture surfaces (glass coffee table, couch cushions,
/// pole base flanges > `player_floor_z + 0.12m`) and drop-offs (< `player_floor_z - 0.22m`).
pub(crate) fn select_flat_pole_floor_z(player_floor_z: f32, candidate_hits: &[f32]) -> f32 {
    let mut min_valid = f32::INFINITY;
    let mut valid = [0.0f32; 8];
    let mut count = 0usize;
    for &z in candidate_hits {
        if z.is_finite() && z <= player_floor_z + 0.12 && z >= player_floor_z - 0.22 {
            if count < valid.len() {
                valid[count] = z;
                count += 1;
            }
            if z < min_valid {
                min_valid = z;
            }
        }
    }
    if count == 0 {
        return player_floor_z;
    }
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &valid[..count] {
        if (z - min_valid) <= 0.04 {
            sum += z;
            n += 1;
        }
    }
    (sum / (n.max(1) as f32)).clamp(player_floor_z - 0.15, player_floor_z + 0.12)
}

/// Checks via live `WorldProbe` whether standing at `yaw` facing `pole_center` keeps Lucia squarely
/// on solid same-level floor/stage deck (`|deck_z - floor_z| <= 0.14m`) with horizontal clearance
/// behind her at chest height (`+1.05m`) and optionally knee/coffee-table height (`+0.42m`).
fn is_pole_yaw_open_on_deck(
    pole_center: Vec3,
    floor_z: f32,
    yaw: f32,
    check_low_furniture: bool,
) -> bool {
    let (sy, cy) = yaw.sin_cos();
    let back_x = sy;
    let back_y = -cy;
    // 1) Solid same-level floor where Lucia stands (0.48m back from pole axis)
    let sx = pole_center.x + back_x * 0.48;
    let sy_p = pole_center.y + back_y * 0.48;
    let Some(hit) = probe_world_ray(
        Vec3::new(sx, sy_p, floor_z + 0.85),
        Vec3::new(sx, sy_p, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    ) else {
        return false;
    };
    if (hit.z - floor_z).abs() > 0.14 {
        return false;
    }
    // 2) Horizontal clearance behind Lucia at chest height (skip the pole's own 0.10m core)
    let clear_start = Vec3::new(
        pole_center.x + back_x * 0.12,
        pole_center.y + back_y * 0.12,
        floor_z + 1.05,
    );
    let clear_end = Vec3::new(
        pole_center.x + back_x * 0.65,
        pole_center.y + back_y * 0.65,
        floor_z + 1.05,
    );
    if probe_world_ray(clear_start, clear_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
        return false;
    }
    // 3) Low furniture clearance (coffee table / couch / ottoman at +0.42m above floor)
    if check_low_furniture {
        let low_start = Vec3::new(
            pole_center.x + back_x * 0.14,
            pole_center.y + back_y * 0.14,
            floor_z + 0.42,
        );
        let low_end = Vec3::new(
            pole_center.x + back_x * 0.68,
            pole_center.y + back_y * 0.68,
            floor_z + 0.42,
        );
        if probe_world_ray(low_start, low_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
            return false;
        }
    }
    true
}

/// Live `WorldProbe`-validated variant of `compute_pole_transforms`: keeps Lucia's natural approach
/// direction when open on the floor/stage deck, and smoothly rotates to the nearest open angle
/// (preferring full knee+chest clearance away from low furniture like the apartment coffee table)
/// if the approach direction would hang off a stage edge or clip a table/wall/railing.
fn compute_pole_transforms_live(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(
        player_pos.x - pole_center.x,
        player_pos.y - pole_center.y,
        0.0,
    );
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let preferred_yaw = away.x.atan2(-away.y); // same as (-(-away.x)).atan2(-away.y)
    let mut any_full_open = false;
    let stand_yaw_full = select_open_pole_yaw(preferred_yaw, |y| {
        let ok = is_pole_yaw_open_on_deck(pole_center, floor_z, y, true);
        if ok {
            any_full_open = true;
        }
        ok
    });
    let stand_yaw = if any_full_open {
        stand_yaw_full
    } else {
        select_open_pole_yaw(preferred_yaw, |y| {
            is_pole_yaw_open_on_deck(pole_center, floor_z, y, false)
        })
    };
    // Ensure exit point lands on solid stage deck too (pull in to 0.50m if 0.78m is past the lip).
    let (sy, cy) = stand_yaw.sin_cos();
    let ex_full_x = pole_center.x + sy * POLE_EXIT_STANDOFF_M;
    let ex_full_y = pole_center.y - cy * POLE_EXIT_STANDOFF_M;
    let full_exit_ok = probe_world_ray(
        Vec3::new(ex_full_x, ex_full_y, floor_z + 0.85),
        Vec3::new(ex_full_x, ex_full_y, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    )
    .is_some_and(|h| (h.z - floor_z).abs() <= 0.18);
    let exit_standoff = if full_exit_ok {
        POLE_EXIT_STANDOFF_M
    } else {
        0.50
    };
    compute_pole_transforms_with_yaw(pole_center, floor_z, stand_yaw, mv, exit_standoff)
}

/// Counts live ambient NPCs within `radius_m` of `pt` (excluding the local player) so secluded
/// car-sex destinations actively avoid crowded blocks and neighborhood gang clusters.
fn count_ambient_peds_near(pt: Vec3, radius_m: f32) -> usize {
    let skip = local_player_ped().unwrap_or(0);
    let mut count = 0usize;
    for_each_live_ped(skip, |ped, pos, _| {
        if !is_ped_dead_or_dying(ped) && pos.dist_2d(pt) <= radius_m {
            count += 1;
        }
    });
    count
}

/// Picks the best real secluded spot for the street client to drive to (100m..650m away from `origin`),
/// preferring low-NPC curated Leonida pull-offs / beach lots / motels, or scoring 8 `WorldProbe`-validated
/// off-axis dry-ground candidates `180m..270m` away by lowest live NPC density.
fn pick_secluded_spot(origin: Vec3, veh_fwd: Vec3) -> (&'static str, Vec3) {
    let mut best: Option<(&'static str, Vec3, f32)> = None;
    for &(name, raw) in SECLUDED_SPOTS {
        let pt = Vec3::new(raw[0], raw[1], raw[2]);
        let d = origin.dist_2d(pt);
        if !(100.0..=650.0).contains(&d) {
            continue;
        }
        let peds = count_ambient_peds_near(pt, 45.0);
        // Strongly prefer quiet spots with 0 nearby NPCs around ~240m away.
        let score = (d - 240.0).abs() + (peds as f32) * 140.0;
        if best.map_or(true, |b| score < b.2) {
            best = Some((name, pt, score));
        }
    }
    if let Some((name, pt, _)) = best {
        // Refine Z with WorldProbe if chunk is loaded nearby.
        let z = probe_world_ray(
            Vec3::new(pt.x, pt.y, pt.z + 25.0),
            Vec3::new(pt.x, pt.y, pt.z - 25.0),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .unwrap_or(pt.z);
        return (name, Vec3::new(pt.x, pt.y, z));
    }

    // Dynamic fallback: evaluate 8 candidate directions at 190m..270m on dry solid ground (`z > 1.2m`)
    // and pick the quietest spot (fewest live NPCs within 45m, avoiding gang/crowd clusters).
    let base_yaw = (-veh_fwd.x).atan2(veh_fwd.y);
    let mut best_dyn: Option<(Vec3, f32)> = None;
    for &(d_yaw, dist) in &[
        (0.40f32, 235.0f32),
        (-0.40, 235.0),
        (0.90, 215.0),
        (-0.90, 215.0),
        (1.45, 225.0),
        (-1.45, 225.0),
        (0.0, 260.0),
        (std::f32::consts::PI, 220.0),
    ] {
        let y = base_yaw + d_yaw;
        let cand_x = origin.x - y.sin() * dist;
        let cand_y = origin.y + y.cos() * dist;
        if let Some(hit) = probe_world_ray(
            Vec3::new(cand_x, cand_y, origin.z + 40.0),
            Vec3::new(cand_x, cand_y, origin.z - 25.0),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if hit.z > 1.2 && (hit.z - origin.z).abs() < 28.0 {
                let peds = count_ambient_peds_near(hit, 45.0);
                let score = (peds as f32) * 140.0 + (dist - 230.0).abs() + d_yaw.abs() * 15.0;
                if best_dyn.map_or(true, |b| score < b.1) {
                    best_dyn = Some((hit, score));
                }
            }
        }
    }
    if let Some((hit, _)) = best_dyn {
        return ("Quiet Side Street", hit);
    }
    // Last-resort valid coordinate ~210m ahead along road direction at current elevation.
    (
        "Quiet Spot",
        Vec3::new(
            origin.x - base_yaw.sin() * 210.0,
            origin.y + base_yaw.cos() * 210.0,
            origin.z,
        ),
    )
}

/// Probes the solid stage deck surface directly around `(cx, cy)` using 4 cardinal offsets at
/// `r = 0.35m` (avoiding the pole's own flange/cap while always hitting the raised stage deck
/// even if the player is standing on the lower club floor next to the stage).
fn probe_stage_deck_floor_z(cx: f32, cy: f32, ref_ped_z: f32) -> Option<f32> {
    let mut hits = [0.0f32; 4];
    let mut count = 0usize;
    let ray_top = ref_ped_z + 0.70;
    let ray_bot = ref_ped_z - 2.20;
    let max_valid_z = ref_ped_z + 0.55;
    for &(ox, oy) in &[(0.35f32, 0.0f32), (-0.35, 0.0), (0.0, 0.35), (0.0, -0.35)] {
        if let Some(h) = probe_world_ray(
            Vec3::new(cx + ox, cy + oy, ray_top),
            Vec3::new(cx + ox, cy + oy, ray_bot),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if h.z <= max_valid_z {
                hits[count] = h.z;
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    // Highest valid deck hits correspond to the raised stage deck (ignoring any single ray that
    // stepped off the stage lip onto the lower floor); average hits within 0.10m of the max.
    let max_z = hits[..count]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &hits[..count] {
        if (max_z - z) <= 0.10 {
            sum += z;
            n += 1;
        }
    }
    Some(sum / (n.max(1) as f32))
}

fn pole_probe_angle(origin: Vec3, seed: Option<Vec3>, index: usize) -> f32 {
    if let Some(seed) = seed {
        let dx = seed.x - origin.x;
        let dy = seed.y - origin.y;
        let distance = dx.hypot(dy);
        if distance < 0.001 {
            return index as f32 * (std::f32::consts::TAU / 36.0);
        }
        let lateral = (index as f32 - 23.0) * 0.02;
        (dy + dx * lateral / distance).atan2(dx - dy * lateral / distance)
    } else {
        index as f32 * (std::f32::consts::TAU / 36.0)
    }
}

/// Scans live physics geometry around `origin` at waist/chest/overhead heights to find the
/// exact physical center `(x, y)` and stage-deck `floor_z` of a thin vertical floor-to-ceiling
/// brass stripper pole baked into an interior stage mesh.
/// Returns `(pole_center, pole_floor_z, measured_radius, dist_from_origin)`.
fn probe_physical_stage_brass_pole(
    origin: Vec3,
    scan_floor_z: f32,
    seed: Option<Vec3>,
) -> Option<(Vec3, f32, f32, f32)> {
    const N_DIRS: usize = 36;
    const MAX_SCAN_M: f32 = 2.15;
    let z_low = scan_floor_z + 0.70;
    let z_mid = scan_floor_z + 1.30;
    let z_high = scan_floor_z + 1.85;

    let mut best: Option<(Vec3, f32, f32, f32)> = None;
    let directions = if seed.is_some() { 47 } else { N_DIRS };
    for i in 0..directions {
        let ang = pole_probe_angle(origin, seed, i);
        let dir_x = ang.cos();
        let dir_y = ang.sin();
        let perp_x = -dir_y;
        let perp_y = dir_x;

        let s_mid = Vec3::new(origin.x, origin.y, z_mid);
        let e_mid = Vec3::new(
            origin.x + dir_x * MAX_SCAN_M,
            origin.y + dir_y * MAX_SCAN_M,
            z_mid,
        );
        let Some(hit_mid) = probe_world_ray(s_mid, e_mid, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_mid = ((hit_mid.x - origin.x).powi(2) + (hit_mid.y - origin.y).powi(2)).sqrt();
        if !(0.12..=2.05).contains(&d_mid) {
            continue;
        }
        if best.is_some_and(|(_, _, _, bd)| d_mid >= bd + 0.08) {
            continue;
        }

        // 1) Vertical continuity check: a real floor-to-ceiling brass pole hits at the exact same
        // XY distance at waist (0.90m), chest (1.55m), and overhead (2.25m) heights.
        let s_lo = Vec3::new(origin.x, origin.y, z_low);
        let e_lo = Vec3::new(
            origin.x + dir_x * (d_mid + 0.25),
            origin.y + dir_y * (d_mid + 0.25),
            z_low,
        );
        let Some(hit_lo) = probe_world_ray(s_lo, e_lo, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_lo = ((hit_lo.x - origin.x).powi(2) + (hit_lo.y - origin.y).powi(2)).sqrt();
        if (d_lo - d_mid).abs() > 0.09 {
            continue;
        }

        let s_hi = Vec3::new(origin.x, origin.y, z_high);
        let e_hi = Vec3::new(
            origin.x + dir_x * (d_mid + 0.25),
            origin.y + dir_y * (d_mid + 0.25),
            z_high,
        );
        let Some(hit_hi) = probe_world_ray(s_hi, e_hi, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_hi = ((hit_hi.x - origin.x).powi(2) + (hit_hi.y - origin.y).powi(2)).sqrt();
        if (d_hi - d_mid).abs() > 0.09 {
            continue;
        }

        // 2) Thin-pole width check: parallel tangent rays offset ±0.11m perpendicular MUST pass
        // cleanly past the pole (eliminates walls, structural columns, railing posts, and backdrops).
        let mut blocked_side = false;
        for side in [-0.11f32, 0.11f32] {
            let sx = origin.x + perp_x * side;
            let sy = origin.y + perp_y * side;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(
                sx + dir_x * (d_mid + 0.16),
                sy + dir_y * (d_mid + 0.16),
                z_mid,
            );
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if sd <= d_mid + 0.12 {
                    blocked_side = true;
                    break;
                }
            }
        }
        if blocked_side {
            continue;
        }

        // 3) Sub-centimeter transverse silhouette scan across [-0.105, +0.105]m to pinpoint the
        // exact physical center & radius of the brass cylinder (rejects posts wider than 0.060m).
        let mut t_min = 0.0f32;
        let mut t_max = 0.0f32;
        let mut d_closest = d_mid;
        let mut hit_any = false;
        for step in -7i32..=7i32 {
            let t = (step as f32) * 0.015;
            let sx = origin.x + perp_x * t;
            let sy = origin.y + perp_y * t;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(
                sx + dir_x * (d_mid + 0.22),
                sy + dir_y * (d_mid + 0.22),
                z_mid,
            );
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if (sd - d_mid).abs() <= 0.10 {
                    if !hit_any {
                        t_min = t;
                        t_max = t;
                        hit_any = true;
                    } else {
                        t_min = t_min.min(t);
                        t_max = t_max.max(t);
                    }
                    d_closest = d_closest.min(sd);
                }
            }
        }
        if !hit_any {
            continue;
        }
        let raw_radius = 0.5 * (t_max - t_min);
        if raw_radius > 0.060 {
            continue;
        }
        let t_mid = 0.5 * (t_min + t_max);
        let radius = raw_radius.clamp(0.022, 0.055);
        let cx = origin.x + dir_x * (d_closest + radius) + perp_x * t_mid;
        let cy = origin.y + dir_y * (d_closest + radius) + perp_y * t_mid;
        let pole_floor_z = probe_stage_deck_floor_z(cx, cy, origin.z).unwrap_or(scan_floor_z);
        let center = Vec3::new(cx, cy, pole_floor_z + 1.40);
        let dist = origin.dist_2d(center);
        if dist <= POLE_PROMPT_MAX_DIST_M && best.is_none_or(|(_, _, _, bd)| dist < bd) {
            best = Some((center, pole_floor_z, radius, dist));
        }
    }
    best
}

/// Upserts a live-probed physical stage brass cylinder into `cache` (merging within `0.60m` 2D).
fn upsert_snapped_stage_pole(
    cache: &mut Vec<(Vec3, f32, f32)>,
    center: Vec3,
    floor_z: f32,
    radius: f32,
) {
    for entry in cache.iter_mut() {
        if entry.0.dist_2d(center) <= 0.60 {
            entry.0 = center;
            entry.1 = floor_z;
            entry.2 = radius;
            return;
        }
    }
    if cache.len() < 12 {
        cache.push((center, floor_z, radius));
    }
}

/// Scans `CObjectPool`, `CBuildingPool`, and live stage physics collision for a real stripper pole
/// within `POLE_PROMPT_MAX_DIST_M`.
fn scan_nearby_stripper_pole(
    player_pos: Vec3,
    snapped_cache: &mut Vec<(Vec3, f32, f32)>,
) -> Option<StripperPoleTarget> {
    let indoors = get_interior_at_coords(player_pos) != 0;
    let on_shift = crate::strip_club::is_on_shift();
    if !indoors || !on_shift {
        snapped_cache.clear();
    }
    let mut best: Option<StripperPoleTarget> = None;

    let mut check_entity = |ent: usize, ent_pos: Vec3, is_building: bool| {
        if !entity_is_visible(ent) {
            return;
        }
        let d2 = player_pos.dist_2d(ent_pos);
        if d2 > 3.2 || (ent_pos.z - player_pos.z).abs() > 2.6 {
            return;
        }
        let Some((key64, bb_min, bb_max)) = entity_model_key64_and_aabb(ent) else {
            return;
        };
        let Some((right, fwd, up, raw_pos)) = entity_basis_and_pos(ent) else {
            return;
        };
        let catalog_hit = is_catalog_stripper_pole(key64);
        let geo_hit = !catalog_hit && indoors && is_geometric_indoor_pole(bb_min, bb_max, up.z);
        if !catalog_hit && !geo_hit {
            return;
        }
        // Transform the actual metal pole cylinder center into world space (using the verified
        // sub-drawable pole center for composite lounge+pole models like `nm16_apt1b_lounge_pole_tidy`).
        let mid = pole_local_cylinder_center(key64, bb_min, bb_max);
        let pole_center = Vec3::new(
            raw_pos.x + right.x * mid.x + fwd.x * mid.y + up.x * mid.z,
            raw_pos.y + right.y * mid.x + fwd.y * mid.y + up.y * mid.z,
            raw_pos.z + right.z * mid.x + fwd.z * mid.y + up.z * mid.z,
        );
        // Determine the true floor Z under the pole:
        // - For apartment / non-stage poles (`nm16_apt1b_lounge_pole*` or `!on_shift`), probe 4
        //   cardinal points at `r = 0.42m` plus under the player and reject any elevated furniture
        //   hit (glass coffee table, couch cushions, pole flange > `player_floor_z + 0.12m`).
        // - For raised club stage poles (`on_shift`), use `probe_stage_deck_floor_z` so approaching
        //   from the lower club floor still locks onto the raised stage deck.
        let is_apt_pole = key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY;
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .filter(|&z| (z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() <= 0.35)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
        let floor_z = if is_apt_pole || !on_shift {
            let mut hits = [0.0f32; 5];
            let mut n = 0usize;
            for &(ox, oy) in &[(0.42f32, 0.0f32), (-0.42, 0.0), (0.0, 0.42), (0.0, -0.42)] {
                if let Some(h) = probe_world_ray(
                    Vec3::new(
                        pole_center.x + ox,
                        pole_center.y + oy,
                        player_floor_z + 0.50,
                    ),
                    Vec3::new(
                        pole_center.x + ox,
                        pole_center.y + oy,
                        player_floor_z - 1.20,
                    ),
                    WORLD_PROBE_FLAGS_MAP,
                ) {
                    hits[n] = h.z;
                    n += 1;
                }
            }
            hits[n] = player_floor_z;
            n += 1;
            select_flat_pole_floor_z(player_floor_z, &hits[..n])
        } else {
            probe_stage_deck_floor_z(pole_center.x, pole_center.y, player_pos.z)
                .unwrap_or(player_floor_z)
        };
        let center_z_min = raw_pos.z + bb_min.z;
        if geo_hit && (center_z_min - floor_z).abs() > 1.25 {
            return;
        }
        let dist_2d = player_pos.dist_2d(pole_center);
        if dist_2d > POLE_PROMPT_MAX_DIST_M {
            return;
        }
        if best.map_or(true, |b| {
            // Prefer exact catalog matches over geometric matches, then nearest distance.
            let b_cat = is_catalog_stripper_pole(b.key64);
            (catalog_hit && !b_cat) || (catalog_hit == b_cat && dist_2d < b.dist_2d)
        }) {
            best = Some(StripperPoleTarget {
                entity: ent,
                key64,
                is_building,
                world_pos: pole_center,
                raw_pos,
                bb_min,
                bb_max,
                floor_z,
                dist_2d,
            });
        }
    };

    for_each_live_object(|obj, pos| check_entity(obj, pos, false));
    for_each_live_building(|bldg, pos| check_entity(bldg, pos, true));

    // Priority 2 (Club stage poles baked into the stage mesh): probe live physics collision
    // directly for thin vertical floor-to-ceiling brass cylinders and snap/cache their exact
    // physical axis + stage-deck `floor_z` so they never flicker back to off-center dancer averages.
    if best.is_none() && indoors && on_shift {
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);

        if let Some((center, pole_floor_z, radius, _)) =
            probe_physical_stage_brass_pole(player_pos, player_floor_z, None)
        {
            upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
        }

        // Also refine any nearby captured stage dancer spot onto its exact physical brass cylinder
        // by probing from cardinal standoffs at stage-deck height if not yet cached.
        let captured = crate::strip_club::captured_stage_poles();
        for &seed in &captured {
            if player_pos.dist_2d(seed) > POLE_PROMPT_MAX_DIST_M + 0.65
                || (seed.z - player_pos.z).abs() > 1.5
            {
                continue;
            }
            if snapped_cache
                .iter()
                .any(|(c, _, _)| c.dist_2d(seed) <= 0.75)
            {
                continue;
            }
            let deck_z = probe_stage_deck_floor_z(seed.x, seed.y, seed.z)
                .unwrap_or(seed.z - PED_STANDING_HALF_HEIGHT);
            for &(ox, oy) in &[(0.85f32, 0.0f32), (-0.85, 0.0), (0.0, 0.85), (0.0, -0.85)] {
                let origin = Vec3::new(seed.x + ox, seed.y + oy, deck_z + PED_STANDING_HALF_HEIGHT);
                if let Some((center, pole_floor_z, radius, _)) =
                    probe_physical_stage_brass_pole(origin, deck_z, Some(seed))
                {
                    if center.dist_2d(seed) <= 0.90 {
                        upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
                        break;
                    }
                }
            }
        }

        // Pick the nearest snapped physical brass cylinder within interaction range.
        for &(center, pole_floor_z, radius) in snapped_cache.iter() {
            let d2 = player_pos.dist_2d(center);
            if d2 > POLE_PROMPT_MAX_DIST_M
                || (pole_floor_z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() > 1.25
            {
                continue;
            }
            if best.map_or(true, |b| d2 < b.dist_2d) {
                best = Some(StripperPoleTarget {
                    entity: 0,
                    key64: 0x57A6_E000_0000_0002,
                    is_building: true,
                    world_pos: center,
                    raw_pos: center,
                    bb_min: Vec3::new(-radius, -radius, -1.40),
                    bb_max: Vec3::new(radius, radius, 1.80),
                    floor_z: pole_floor_z,
                    dist_2d: d2,
                });
            }
        }

        // Priority 3: only if a club's stage pole genuinely has zero physics cylinder nearby,
        // use the captured live stage dancer spot snapped to stage-deck floor Z.
        if best.is_none() {
            for pole_pos in captured {
                let d2 = player_pos.dist_2d(pole_pos);
                if d2 > POLE_PROMPT_MAX_DIST_M || (pole_pos.z - player_pos.z).abs() > 1.4 {
                    continue;
                }
                let floor_z = probe_stage_deck_floor_z(pole_pos.x, pole_pos.y, pole_pos.z)
                    .unwrap_or(player_floor_z);
                if best.map_or(true, |b| d2 < b.dist_2d) {
                    best = Some(StripperPoleTarget {
                        entity: 0,
                        key64: 0x57A6_E000_0000_0001,
                        is_building: true,
                        world_pos: Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.40),
                        raw_pos: pole_pos,
                        bb_min: Vec3::new(-0.06, -0.06, 0.0),
                        bb_max: Vec3::new(0.06, 0.06, 3.20),
                        floor_z,
                        dist_2d: d2,
                    });
                }
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, Default)]
struct TrafficScanStats {
    total: u32,
    in_range: u32,
    size_ok: u32,
    seats_ok: u32,
    has_driver: u32,
    solo_front: u32,
    male_ok: u32,
    sample_reject: Option<(u32, u8, Option<u8>)>,
}

/// Scans live `CVehiclePool` for a passing or nearby civilian 2+ seat car driven by a live adult
/// male NPC with an empty front passenger seat, using the game's native `CSeatManager::GetPedInSeat`
/// (`seat = -1` driver, `seat = 0` front passenger).
fn scan_passing_male_client(
    player: usize,
    player_pos: Vec3,
    declined: &[(usize, u64)],
    now_ms: u64,
) -> (Option<(usize, usize, Vec3)>, TrafficScanStats) {
    let mut stats = TrafficScanStats::default();
    let mut best: Option<(usize, usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        stats.total += 1;
        if declined
            .iter()
            .any(|&(v, until)| v == veh && now_ms < until)
        {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(6.0..=45.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 7.5 {
            return;
        }
        stats.in_range += 1;
        let Some((_, _, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.85 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        // Civilian coupe/sedan/SUV/pickup (reject bikes, motorcycles, buses, semis).
        if !(1.35..=2.85).contains(&sx) || !(2.50..=6.60).contains(&sy) {
            return;
        }
        stats.size_ok += 1;
        if vehicle_num_seats(veh).unwrap_or(2) < 2 {
            return;
        }
        stats.seats_ok += 1;
        let (driver_opt, passenger_opt) = find_vehicle_front_occupants(veh);
        let Some(driver) = driver_opt else {
            return;
        };
        stats.has_driver += 1;
        if passenger_opt.is_some() {
            return;
        }
        stats.solo_front += 1;
        if driver == player
            || is_lucia_ped(driver)
            || !is_ped_live(driver)
            || is_ped_dead_or_dying(driver)
        {
            return;
        }
        if !is_ped_male_human(driver) {
            if stats.sample_reject.is_none() {
                stats.sample_reject = ped_gender_debug(driver);
            }
            return;
        }
        stats.male_ok += 1;
        // Prefer nearby vehicles around ~20m away so they pull over right in view.
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.3) {
            best = Some((driver, veh, vpos, score));
        }
    });
    (best.map(|(d, v, p, _)| (d, v, p)), stats)
}

/// Scans live `CVehiclePool` for an empty upright 2+ seat civilian car (`10m..48m` away) that we
/// can seat a persistent `POPTYPE_MISSION` male companion client into (using `bootycall.rs`'s
/// proven companion spawner + `PED::SET_PED_INTO_VEHICLE` `0x04C0_3010`) when no live solo male
/// driver is currently passing within 45m.
fn scan_nearby_parked_client_car(
    player_pos: Vec3,
    declined: &[(usize, u64)],
    now_ms: u64,
) -> Option<(usize, Vec3)> {
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        if declined
            .iter()
            .any(|&(v, until)| v == veh && now_ms < until)
        {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(10.0..=48.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 6.5 {
            return;
        }
        let Some((_, _, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.90 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        if !(1.45..=2.75).contains(&sx) || !(2.80..=6.20).contains(&sy) {
            return;
        }
        if vehicle_num_seats(veh).unwrap_or(2) < 2 {
            return;
        }
        let (driver_opt, passenger_opt) = find_vehicle_front_occupants(veh);
        if driver_opt.is_some() || passenger_opt.is_some() {
            return;
        }
        // Prefer a car around ~20m away so the companion pulls up right in view.
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.2) {
            best = Some((veh, vpos, score));
        }
    });
    best.map(|(v, p, _)| (v, p))
}

/// Computes a safe face-to-face standing point `1.85m` from `player_pos` toward `client_pos`
/// and the yaw facing squarely toward `player_pos`.
fn compute_client_walk_approach(player_pos: Vec3, client_pos: Vec3) -> (Vec3, f32) {
    let mut away = Vec3::new(
        client_pos.x - player_pos.x,
        client_pos.y - player_pos.y,
        0.0,
    );
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, 1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let raw = Vec3::new(
        player_pos.x + away.x * 1.85,
        player_pos.y + away.y * 1.85,
        player_pos.z,
    );
    let z = probe_world_ray(
        Vec3::new(raw.x, raw.y, raw.z + 2.5),
        Vec3::new(raw.x, raw.y, raw.z - 3.5),
        WORLD_PROBE_FLAGS_MAP,
    )
    .map(|h| h.z)
    .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
    let to_player = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_player.x).atan2(to_player.y);
    (Vec3::new(raw.x, raw.y, z), yaw)
}

fn client_ready_for_negotiation(player: usize, client: usize) -> bool {
    if player == 0 || client == 0 || !entity_is_visible(client) {
        return false;
    }
    let (Some(ppos), Some(cpos)) = (entity_world_pos(player), entity_world_pos(client)) else {
        return false;
    };
    if ppos.dist_2d(cpos) > 2.6 {
        return false;
    }
    let from = Vec3::new(ppos.x, ppos.y, ppos.z + 1.25);
    let to = Vec3::new(cpos.x, cpos.y, cpos.z + 1.25);
    probe_world_ray(from, to, WORLD_PROBE_FLAGS_MAP).is_none()
}

fn pump_client_follow_player(
    client: usize,
    player: usize,
    last_follow_ms: u64,
    now_ms: u64,
) -> Option<bool> {
    let target = entity_world_pos(player)?;
    let moving = is_ped_task_active(client, TASK_ID_CONTROL_MOVEMENT);
    if moving && now_ms.saturating_sub(last_follow_ms) < 2_000 {
        return Some(false);
    }
    Some(unsafe {
        task_follow_nav_mesh_to_coord_locked(
            client,
            target,
            1.55,
            -1,
            1.5,
            DEFAULT_NAVMESH_FINAL_HEADING,
        )
    })
}

/// Computes a safe curb pull-up point `~3.8m` from `player_pos` toward `car_pos`, ground-snapped.
fn compute_curb_pullup(player_pos: Vec3, car_pos: Vec3) -> Vec3 {
    let mut dir = Vec3::new(car_pos.x - player_pos.x, car_pos.y - player_pos.y, 0.0);
    let len = (dir.x * dir.x + dir.y * dir.y).sqrt().max(0.01);
    dir.x /= len;
    dir.y /= len;
    let raw = Vec3::new(
        player_pos.x + dir.x * 3.8,
        player_pos.y + dir.y * 3.8,
        player_pos.z,
    );
    let z = probe_world_ray(
        Vec3::new(raw.x, raw.y, raw.z + 3.0),
        Vec3::new(raw.x, raw.y, raw.z - 4.0),
        WORLD_PROBE_FLAGS_MAP,
    )
    .map(|h| h.z)
    .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
    Vec3::new(raw.x, raw.y, z)
}

fn queue_move_anim(st: &mut EscortState, now_ms: u64) {
    st.anim_req = dance_request_for_step(st.dance_mode, st.move_idx, st.seq_step, now_ms, None);
    if st.anim_req.is_none() {
        return;
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn set_desired_prompts(
    st: &mut EscortState,
    primary: Option<&'static str>,
    secondary: Option<&'static str>,
    cancel: Option<&'static str>,
) {
    if st.prompt_primary != primary
        || st.prompt_secondary != secondary
        || st.prompt_cancel != cancel
    {
        st.prompt_primary = primary;
        st.prompt_secondary = secondary;
        st.prompt_cancel = cancel;
        st.prompts_dirty = true;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn set_desired_objective(st: &mut EscortState, text: Option<&str>) {
    let text = text.map(bbc_mods::i18n::translate);
    match text {
        Some(t) => {
            if st.desired_objective.as_deref() != Some(t) {
                st.desired_objective = Some(t.to_owned());
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        None => {
            if st.desired_objective.is_some() || !st.last_objective_sent.is_empty() {
                st.desired_objective = None;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
    }
}

/// Probes overhead ceiling/canopy height and horizontal wall clearance behind `focus` along
/// `back_xy` for the Pole Third-Person Camera Guard, stepping cleanly past the active brass pole
/// and any neighboring club stage poles so thin poles never cause false camera zoom-in.
fn probe_pole_cam_clearance(
    pole_pos: Vec3,
    floor_z: f32,
    focus: Vec3,
    back_xy: Vec3,
    desired_dist: f32,
) -> (f32, f32) {
    // 1) Measure real overhead ceiling/canopy height using 4 points offset 0.85m around the pole
    // (avoiding the brass pole cylinder itself) plus a point 1.60m back along the camera line.
    let mut ceiling_z = floor_z + 4.80;
    let probe_pts = [
        (pole_pos.x + 0.85, pole_pos.y),
        (pole_pos.x - 0.85, pole_pos.y),
        (pole_pos.x, pole_pos.y + 0.85),
        (pole_pos.x, pole_pos.y - 0.85),
        (focus.x + back_xy.x * 1.60, focus.y + back_xy.y * 1.60),
    ];
    for (px, py) in probe_pts {
        if let Some(hit) = probe_world_ray(
            Vec3::new(px, py, floor_z + 1.15),
            Vec3::new(px, py, floor_z + 7.50),
            WORLD_PROBE_FLAGS_MAP_AND_PROPS,
        ) {
            if hit.z >= floor_z + 2.05 && hit.z < ceiling_z {
                ceiling_z = hit.z;
            }
        }
    }

    // 2) Measure real wall clearance along `back_xy`, starting 0.45m past `focus` and stepping
    // past any thin brass pole cylinder (active pole + neighboring Jack of Hearts stage poles).
    let stage_poles = crate::strip_club::captured_stage_poles();
    let probe_z = (focus.z + 0.25).clamp(floor_z + 0.65, (ceiling_z - 0.35).max(floor_z + 1.15));
    let mut t_start = 0.45f32;
    let max_t = desired_dist + 0.32;
    let mut wall_dist = desired_dist;
    for _ in 0..3 {
        if t_start >= max_t - 0.10 {
            break;
        }
        let s = Vec3::new(
            focus.x + back_xy.x * t_start,
            focus.y + back_xy.y * t_start,
            probe_z,
        );
        let e = Vec3::new(
            focus.x + back_xy.x * max_t,
            focus.y + back_xy.y * max_t,
            probe_z,
        );
        let Some(hit) = probe_world_ray(s, e, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            break;
        };
        let hit_t = ((hit.x - focus.x) * back_xy.x + (hit.y - focus.y) * back_xy.y).max(t_start);
        let is_brass_pole = hit.dist_2d(pole_pos) <= 0.26
            || stage_poles.iter().any(|sp| hit.dist_2d(*sp) <= 0.26)
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES
                .iter()
                .any(|sp| hit.dist_2d(*sp) <= 0.26);
        if is_brass_pole {
            t_start = hit_t + 0.28;
            continue;
        }
        let max_w = desired_dist.max(1.15);
        wall_dist = (hit_t - 0.28).clamp(1.15, max_w);
        break;
    }

    (ceiling_z, wall_dist)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DanceOutfitRecovery {
    None,
    Original,
    Shift,
}

fn dance_outfit_recovery(
    restore_outfit: bool,
    on_shift: bool,
    was_stripped: bool,
) -> DanceOutfitRecovery {
    if !was_stripped {
        DanceOutfitRecovery::None
    } else if restore_outfit {
        DanceOutfitRecovery::Original
    } else if on_shift {
        DanceOutfitRecovery::Shift
    } else {
        DanceOutfitRecovery::None
    }
}

fn stop_dance_inner(st: &mut EscortState, restore_outfit: bool) {
    POLE_CAM_ACTIVE.store(false, Ordering::Release);
    let prev_mode = st.dance_mode;
    if prev_mode != DanceMode::None {
        // A shift-swap dance just finished (stopped, aborted, or player entered a car): ask
        // strip_club to put the swapped-out colleague back on stage on the next script pump.
        crate::strip_club::notify_shift_swap_dance_ended();
        st.dance_mode = DanceMode::None;
        st.anim_req = None;
        st.seq_step = 0;
        st.pending_pole_renudge_at_ms = 0;
        st.pole_ground_next_ms = 0;
        st.pole_ground_samples_left = 0;
        st.pole_cam_last_probe_ms = 0;
        st.pole_cam_initialized = false;
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;
        if st.pole_cam_id >= 0 || st.pole_cam_rendering {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        if let Some(prev_anim) = st.active_anim.take() {
            st.pending_stop_anim = Some(prev_anim);
        }
        st.pending_clear_player_tasks = true;
        // Pole moves set `ANIM_FLAG_NOT_INTERRUPTABLE | ANIM_FLAG_OVERRIDE_PHYSICS` so they need
        // `CLEAR_PED_TASKS_IMMEDIATELY` at the safe `tid == 0` barrier; Street Twerk uses a normal
        // interruptable looping clip so `STOP_ANIM_TASK` + real `TASK::CLEAR_PED_TASKS` (`0x044F_74C0`)
        // blends back to idle cleanly without calling `aiTaskTree::DeleteTask`.
        st.pending_clear_force_idle = matches!(prev_mode, DanceMode::Pole { .. });
        if let DanceMode::Pole {
            pole_pos,
            exit_pos,
            exit_yaw,
            ..
        } = prev_mode
        {
            st.pending_pole_exit = Some((pole_pos, exit_pos, exit_yaw));
        }
        HAS_TID0_WORK.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
    sync_active_atomic(st);
    let on_shift = crate::strip_club::is_on_shift();
    let was_stripped = st.solo_outfit != SoloOutfitStage::Clothed;
    let recovery = dance_outfit_recovery(restore_outfit, on_shift, was_stripped);
    match recovery {
        DanceOutfitRecovery::None => {}
        DanceOutfitRecovery::Original => {
            undress::request_restore_all();
        }
        DanceOutfitRecovery::Shift => {
            if let Some(player) = local_player_ped() {
                crate::strip_club::reapply_shift_outfit(player);
            }
        }
    }
    if recovery != DanceOutfitRecovery::None {
        st.solo_outfit = SoloOutfitStage::Clothed;
        // The current local player may already be the other protagonist when a switch triggers
        // this abort, so release the SoloCycle by kind rather than by `local_player_ped()`.
        crate::outfit_scope::exit_all_of_kind(crate::outfit_scope::OutfitScopeKind::SoloCycle);
    }
}

fn cancel_reaction_attacks(now_ms: u64, client_handle: u32) -> bool {
    let mut x =
        now_ms ^ (client_handle as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 31;
    x & 1 == 0
}

fn client_is_pre_negotiation(phase: SolicitPhase) -> bool {
    matches!(
        phase,
        SolicitPhase::Soliciting
            | SolicitPhase::SpawningClient
            | SolicitPhase::ClientApproaching
            | SolicitPhase::ClientWalkingToPlayer
            | SolicitPhase::ClientWaiting
    )
}

fn bind_street_client(st: &mut EscortState, player: usize, ped: usize, vehicle: usize) {
    st.client_ped = ped;
    st.client_veh = vehicle;
    st.client_force_exit_done = false;
    st.street_client_binding = Some(StreetClientBinding {
        player,
        ped,
        vehicle,
    });
}

fn begin_cancelled_deal_inner(st: &mut EscortState, now_ms: u64) {
    st.deal_cancelled = true;
    st.cancel_attack_started = false;
    st.cancel_attacks = cancel_reaction_attacks(
        now_ms,
        entity_handle(st.client_ped).unwrap_or(st.client_ped as u32),
    );
    st.solicit = SolicitPhase::ClientReactingToCancel;
    st.client_entered_phase_ms = now_ms;
    st.last_drive_cmd_ms = 0;
    st.pending_player_board_car = false;
    let speech = if st.cancel_attacks {
        &[CTX_GENERIC_CURSE_HIGH, CTX_GENERIC_SHOCKED][..]
    } else {
        &[CTX_GENERIC_SHOCKED, CTX_GET_LOST][..]
    };
    crate::audio::request_ambient_speech(st.client_ped, speech);
    set_desired_objective(
        st,
        Some("You cancelled the deal. The ~COLOR_MISSION_SIDE~client~s~ is reacting."),
    );
    undress::request_toast(
        "DEAL CANCELLED",
        if st.cancel_attacks {
            "The client is losing his temper..."
        } else if st.walk_up_handle.is_some() {
            "The client is annoyed and is leaving."
        } else {
            "The client is annoyed and is heading back to his car."
        },
        if st.cancel_attacks { 3.0 } else { 3.5 },
    );
    tracing::info!(
        "intimacy[escort]: Lucia cancelled agreed deal with client={:#x}, attacks={}",
        st.client_ped,
        st.cancel_attacks
    );
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

/// Player ped that owned the `StreetEscort` scope at entry. Kept outside `STATE` so both the
/// enter path (before locking `STATE`) and the release path (while holding `STATE`) can pair
/// the exact same ped even if the local protagonist was switched mid-encounter.
static STREET_ESCORT_SCOPE_PLAYER: AtomicUsize = AtomicUsize::new(0);

fn enter_street_escort_scope(player: usize, c_ped: usize) {
    STREET_ESCORT_SCOPE_PLAYER.store(player, Ordering::Release);
    crate::outfit_scope::enter(player, crate::outfit_scope::OutfitScopeKind::StreetEscort);
    crate::outfit_scope::enter(c_ped, crate::outfit_scope::OutfitScopeKind::StreetEscort);
}

fn exit_street_escort_scope(c_ped: usize) {
    let recorded = STREET_ESCORT_SCOPE_PLAYER.swap(0, Ordering::AcqRel);
    if recorded != 0 {
        crate::outfit_scope::exit(recorded, crate::outfit_scope::OutfitScopeKind::StreetEscort);
    }
    if c_ped != 0 {
        crate::outfit_scope::exit(c_ped, crate::outfit_scope::OutfitScopeKind::StreetEscort);
    }
    if let Some(player) = local_player_ped() {
        if player != recorded {
            crate::outfit_scope::exit(player, crate::outfit_scope::OutfitScopeKind::StreetEscort);
        }
    }
}

fn release_client_inner(st: &mut EscortState, add_cooldown: bool, now_ms: u64) {
    let binding = st.street_client_binding.take();
    let ped = binding.map_or(st.client_ped, |client| client.ped);
    let veh = binding.map_or(st.client_veh, |client| client.vehicle);
    st.client_ped = 0;
    st.client_veh = 0;
    st.client_configured = false;
    st.client_exited_car_cmd_sent = false;
    if st.taxi_ride_flags_applied {
        st.pending_clear_player_ride_flags = true;
    }

    st.taxi_ride_flags_applied = false;
    st.driver_door_locked = false;
    st.client_enter_task_active = false;
    st.client_boarding_seat = None;
    st.player_enter_task_active = false;
    st.pending_player_board_car = false;
    st.client_on_foot_hold_until_ms = 0;
    st.last_client_diag_ms = 0;
    st.last_reentry_cancel_ms = 0;
    st.deal_cancelled = false;
    st.cancel_attacks = false;
    st.cancel_attack_started = false;
    st.park_early_requested = false;
    st.spot_walked_out = false;
    st.spot_primary_target = None;
    st.spot_secondary_target = None;
    st.last_spot_group_check_ms = 0;
    st.pending_launch_scene = None;
    st.pending_walk_up = None;
    st.walk_up_launch_ready = false;
    st.both_seated_since_ms = 0;
    st.player_out_of_car_since_ms = 0;
    st.preboard_hold_cmd_ms = 0;
    st.spawn_target_veh = 0;
    st.spawn_look_checked = false;
    st.spawn_look12 = None;
    st.spawn_look_request_id = 0;
    st.spawn_look_wait_ms = 0;
    if st.spawn_model_req.is_some() {
        st.pending_release_model_req = true;
    }
    st.desired_blip_pos = None;
    st.blip_wants_route = false;
    undress::clear_protected_escort_entities();
    if add_cooldown && veh != 0 {
        st.declined_vehs.retain(|&(_, until)| now_ms < until);
        st.declined_vehs.push((veh, now_ms.saturating_add(60_000)));
    }
    // Final exit point of the street client clothing flow: restore the entry baseline (if this
    // was the outermost active scope) and hand ownership back to Modmee.
    exit_street_escort_scope(ped);
    let walk_up = st.walk_up_handle.take();
    if let Some(handle) = walk_up {
        if st.solicit == SolicitPhase::Negotiating {
            crate::native_ui::cancel_offer_modal(true);
        }
        if add_cooldown {
            st.ambient_declined_peds
                .record_for(handle, now_ms, crate::ambient::AMBIENT_COOLDOWN_MS);
            st.ambient.defer(now_ms, 45_000);
        }
        // Walk-ups never touched a vehicle, group or mission task ownership.
        // Never dismiss or retask a recycled handle or a mission-owned pedestrian.
        tracing::info!(
            "intimacy/ambient: released walk-up handle={handle:#x} phase={:?}",
            st.solicit
        );
    } else if ped != 0 {
        let clear_combat = client_dismiss_needs_combat_cleanup(st.solicit);
        st.pending_dismiss_client = Some((ped, veh, now_ms, clear_combat, 0));
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn accepted_client_phase(walk_up: bool) -> SolicitPhase {
    if walk_up {
        SolicitPhase::AtSecludedSpot
    } else {
        SolicitPhase::FollowToCar
    }
}

fn walk_up_lost(st: &EscortState) -> bool {
    st.walk_up_handle.is_some_and(|handle| {
        !is_ped_live(st.client_ped)
            || entity_handle(st.client_ped) != Some(handle)
            || is_ped_dead_or_dying(st.client_ped)
    })
}

fn cancel_walk_up(st: &mut EscortState, now: u64) {
    release_client_inner(st, false, now);
    st.solicit = SolicitPhase::Idle;
    set_desired_objective(st, None);
    set_desired_prompts(st, None, None, None);
    sync_active_atomic(st);
}

/// Script-thread only: confirms the provisional `pending_walk_up` candidate generation/ownership
/// and drives the short walk/turn commands of an accepted walk-up.
unsafe fn validate_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::rva::ActiveProtagonist::Lucia;
    if let Some(handle) = st.walk_up_handle {
        // After handoff the scene owns its own cleanup and payout.
        if !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss) {
            if !enabled() || !unsafe { crate::ambient::eligible_locked(Lucia, st.client_ped, handle) }
            {
                cancel_walk_up(st, now);
            } else if st.pending_launch_scene.is_some() {
                st.walk_up_launch_ready = true;
            }
        }
        return;
    }

    let Some(candidate) = st.pending_walk_up.take() else {
        return;
    };
    if !enabled()
        || st.solicit != SolicitPhase::Idle
        || st.dance_mode != DanceMode::None
        || crate::native_ui::is_modal_open()
        || crate::is_scene_active()
        || crate::strip_club::owns_escort_prompts()
        || crate::flirt::is_in_progress()
    {
        return;
    }
    let ped = candidate.ped;
    if !unsafe { crate::ambient::eligible_locked(Lucia, ped, candidate.handle) } {
        st.ambient.skip(candidate.handle, now);
        tracing::info!(
            "intimacy/ambient: skipped ineligible walk-up handle={:#x}",
            candidate.handle
        );
        return;
    }
    st.ambient.started(now, Lucia);
    st.walk_up_handle = Some(candidate.handle);
    st.client_ped = ped;
    st.client_veh = 0;
    st.solicit = SolicitPhase::ClientWalkingToPlayer;
    st.client_entered_phase_ms = now;
    st.last_drive_cmd_ms = 0;
    undress::set_protected_escort_entities(ped, 0);
    st.desired_blip_pos = Some((candidate.pos, "Client", false));
    set_desired_objective(
        st,
        Some("A ~COLOR_MISSION_SIDE~man~s~ is walking over to make you an offer."),
    );
    undress::request_toast(
        "AMBIENT OFFER",
        "A guy noticed you and is walking over to talk.",
        3.5,
    );
    tracing::info!(
        "intimacy/ambient: started walk-up handle={:#x}",
        candidate.handle
    );
}

/// Walk-ups never enter the taxi configuration, vehicle, player-group or driver dismissal paths.
/// Only renew a short walk/turn while still eligible.
unsafe fn pump_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::ambient::COMMAND_MS;
    if !matches!(
        st.solicit,
        SolicitPhase::ClientWalkingToPlayer
            | SolicitPhase::ClientWaiting
            | SolicitPhase::Negotiating
            | SolicitPhase::AtSecludedSpot
    ) || (st.last_drive_cmd_ms != 0 && now.saturating_sub(st.last_drive_cmd_ms) < 1_200)
    {
        return;
    }
    let ped = st.client_ped;
    let Some(player) = local_player_ped() else {
        return cancel_walk_up(st, now);
    };
    let (Some(p), Some(c)) = (entity_world_pos(player), entity_world_pos(ped)) else {
        return cancel_walk_up(st, now);
    };
    let dist = p.dist_2d(c);
    st.last_drive_cmd_ms = now;
    if !dist.is_finite() || dist > 65.0 {
        return cancel_walk_up(st, now);
    }
    if matches!(st.solicit, SolicitPhase::ClientWaiting | SolicitPhase::Negotiating)
        || dist <= 3.5
    {
        if dist <= 5.0 {
            unsafe {
                let _ = task_turn_ped_to_face_entity_locked(ped, player, COMMAND_MS);
            }
        }
        return;
    }
    let Some((pos, yaw)) = crate::ambient::walk_target(p, c, crate::rva::probe_clear_floor) else {
        return cancel_walk_up(st, now);
    };
    if !unsafe { task_follow_nav_mesh_to_coord_locked(ped, pos, 1.25, COMMAND_MS, 1.5, yaw) } {
        cancel_walk_up(st, now);
    }
}

fn should_release_cancelled_client_back_in_car(
    deal_cancelled: bool,
    client_in_car: bool,
    elapsed_ms: u64,
) -> bool {
    deal_cancelled && client_in_car && elapsed_ms >= 1_000
}

fn should_end_cancelled_attack(
    client_live: bool,
    client_dead: bool,
    client_distance_m: Option<f32>,
    elapsed_ms: u64,
) -> bool {
    !client_live
        || client_dead
        || client_distance_m.is_some_and(|d| d > 65.0)
        || elapsed_ms >= 75_000
}

/// Returns `Some((pole_pos, floor_z, move_idx, outfit_stage))` while Lucia is actively dancing on a pole.
/// `outfit_stage`: `0` = Clothed/Shift, `1` = TopOff, `2` = FullNude.
pub fn is_pole_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if let DanceMode::Pole {
        pole_pos, floor_z, ..
    } = st.dance_mode
    {
        let stage = match st.solo_outfit {
            SoloOutfitStage::Clothed => 0,
            SoloOutfitStage::TopOff => 1,
            SoloOutfitStage::FullNude => 2,
        };
        Some((pole_pos, floor_z, st.move_idx, stage))
    } else {
        None
    }
}

/// Returns `Some((player_pos, floor_z, move_idx, outfit_stage))` while Lucia is actively doing a
/// floor/twerk dance (`DanceMode::StreetTwerk`), used for Private Apartment Twerk & Strip Shows
/// when no stripper pole is present (or when Lucia prefers twerking for a paying client).
pub fn is_floor_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if st.dance_mode != DanceMode::StreetTwerk {
        return None;
    }
    let player = local_player_ped()?;
    let ppos = entity_world_pos(player)?;
    let floor_z = ppos.z - PED_STANDING_HALF_HEIGHT;
    let stage = match st.solo_outfit {
        SoloOutfitStage::Clothed => 0,
        SoloOutfitStage::TopOff => 1,
        SoloOutfitStage::FullNude => 2,
    };
    Some((ppos, floor_z, st.move_idx, stage))
}

/// Starts a private floor/twerk & strip dance show for an active paying incall client (works in
/// any apartment or house, with or without a stripper pole, without triggering street solicitation).
pub fn request_start_client_floor_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_lucia_ped(player)
        || is_ped_dead_or_dying(player)
        || ped_current_vehicle(player).is_some()
        || !crate::bootycall::is_paying_client_active_fast()
    {
        return false;
    }
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    st.dance_mode = DanceMode::StreetTwerk;
    st.move_idx = 0;
    st.seq_step = 0;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "PRIVATE DANCE SHOW",
        "Dancing for your client! ~INPUT_CONTEXT_Y~ Next Dance, ~INPUT_CONTEXT_X~ Strip, ~INPUT_CONTEXT_B~ Finish & Collect Cash",
        4.0,
    );
    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying incall client");
    true
}

/// Live gamepad / positioning nudge for an active pole dance (`RB + Sticks / D-Pad` and `RB + L3`
/// reset). Applies world-space XY/Z offset and yaw rotation around the pole, preserving the offset
/// when cycling pole moves. Returns `true` if a pole dance was active and updated.
pub fn nudge_active_pole_dance(dxyz_world: Vec3, dyaw: f32, reset: bool) -> bool {
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    let move_idx = st.move_idx;
    let seq_step = st.seq_step;
    let DanceMode::Pole {
        pole_pos,
        floor_z,
        ref mut stand_pos,
        stand_yaw,
        ref mut nudge_pos,
        ref mut nudge_yaw,
        ..
    } = st.dance_mode
    else {
        return false;
    };
    if reset {
        *nudge_pos = Vec3::ZERO;
        *nudge_yaw = 0.0;
    } else {
        nudge_pos.x = (nudge_pos.x + dxyz_world.x).clamp(-1.5, 1.5);
        nudge_pos.y = (nudge_pos.y + dxyz_world.y).clamp(-1.5, 1.5);
        nudge_pos.z = (nudge_pos.z + dxyz_world.z).clamp(-0.85, 0.85);
        let ny = *nudge_yaw + dyaw;
        *nudge_yaw = ny.sin().atan2(ny.cos());
    }
    let ey = stand_yaw + *nudge_yaw;
    let eff_yaw = ey.sin().atan2(ey.cos());
    let mv = pole_anchor_for_step(move_idx, seq_step);
    *stand_pos = compute_pole_move_anchor(
        pole_pos,
        floor_z,
        eff_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    )
    .add(*nudge_pos);
    let now = crate::now_ms();
    st.pending_pole_renudge_at_ms = if reset { now } else { now.saturating_add(140) };
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    true
}

/// True when Lucia is currently standing within interaction range of a real stripper pole.
pub fn is_near_pole() -> bool {
    STATE.lock().is_ok_and(|st| st.nearby_pole.is_some())
}

/// True when `escort.rs` is actively running a pole dance, street twerk, or street client loop.
pub fn is_active_dance_or_solicit() -> bool {
    STATE
        .lock()
        .is_ok_and(|st| st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle)
}

/// Index of a labelled style inside the *non-pole* stage rotation
/// (`DanceMode::Nine1NineStage`), so a venue can open on its own authored style:
/// NINE1NINE -> 5/10 `Delights Private Dance`, Delights cage -> 10/10
/// `Delights Cage Dancers Set`. Covers the whole stage bank (twerk moves,
/// hash-only stage clips, and grouped club routines), never pole routines.
pub fn stage_dance_style_index(label: &str) -> Option<usize> {
    if let Some(i) = TWERK_MOVES.iter().position(|mv| mv.label == label) {
        return Some(i);
    }
    let standalone = TWERK_MOVES.len();
    if let Some(i) = NINE1NINE_STAGE_MOVES
        .iter()
        .position(|mv| mv.label == label)
    {
        return Some(standalone + i);
    }
    let sequence_base = standalone + NINE1NINE_STAGE_MOVES.len();
    CLUB_DANCE_SEQUENCES
        .iter()
        .position(|seq| seq.label == label)
        .map(|i| sequence_base + i)
}

/// Starts the non-pole stage-dance rotation after a fade-to-black teleport onto a club stage
/// (NINE1NINE platform or Delights cage stage). Pole routines are never used here.
pub fn request_start_club_stage_dance(
    player: usize,
    toast_title: &'static str,
    start_idx: usize,
) -> bool {
    if player == 0 || !crate::strip_club::is_on_shift() {
        return false;
    }
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }

    let count = dance_move_count(DanceMode::Nine1NineStage);
    st.dance_mode = DanceMode::Nine1NineStage;
    st.move_idx = start_idx % count;
    st.seq_step = 0;
    queue_move_anim(&mut st, crate::now_ms());
    set_desired_objective(&mut st, None);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    undress::request_toast(
        toast_title,
        "Dancing! ~INPUT_CONTEXT_Y~ Cycle 10 Styles, ~INPUT_CONTEXT_X~ Strip, ~INPUT_CONTEXT_B~ Stop",
        3.0,
    );
    tracing::info!(
        "intimacy[dance]: started '{}' stage dance with '{}' ({}/{}) for ped={player:#x}",
        toast_title,
        dance_move_label(st.dance_mode, st.move_idx),
        st.move_idx + 1,
        count
    );
    true
}

/// Immediately rescans the real stripper pole nearest `player_pos` and caches it as `nearby_pole`.
/// Used by a club shift-swap so Lucia can take over a colleague's pole on the same script-thread
/// pump without waiting for the 250 ms idle scan.
pub fn rescan_nearby_pole(player_pos: Vec3) -> bool {
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    st.nearby_pole = scan_nearby_stripper_pole(player_pos, &mut st.snapped_stage_poles);
    st.nearby_pole.is_some()
}

/// Starts dancing on the currently detected nearby stripper pole (called by `strip_club.rs` when
/// it owns the indoor club prompts and the player presses `[Y/E] Perform on Stage Pole`).
pub fn request_start_nearby_pole_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    let Some(pole) = st.nearby_pole else {
        return false;
    };
    let mv0 = POLE_MOVES[0];
    let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
        compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
    st.dance_mode = DanceMode::Pole {
        pole_pos: pole.world_pos,
        floor_z: pole.floor_z,
        stand_pos,
        stand_yaw,
        nudge_pos: Vec3::ZERO,
        nudge_yaw: 0.0,
        exit_pos,
        exit_yaw,
        locked_ped: player,
        started_ms: now,
    };
    st.move_idx = 0;
    st.seq_step = 0;
    st.pending_pole_exit = None;
    st.pending_pole_renudge_at_ms = 0;
    st.pending_clear_player_tasks = true;
    st.pending_clear_force_idle = false;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "STRIPPER POLE",
        "Dancing on the pole! ~INPUT_CONTEXT_Y~ Next Routine, ~INPUT_CONTEXT_X~ Strip, ~INPUT_CONTEXT_B~ Stop | RB+Sticks: Move",
        3.5,
    );
    tracing::info!(
        "intimacy[pole]: started native Pole Dance via club prompt ent={:#x} key={:#018x} pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} yaw={:.2}",
        pole.entity,
        pole.key64,
        pole.world_pos.x,
        pole.world_pos.y,
        pole.world_pos.z,
        pole.floor_z,
        stand_yaw
    );
    true
}

/// Cleanly stops an active pole dance without restoring street clothes (used when strip club shift aborts).
#[allow(dead_code)]
pub fn request_stop_pole_dance(restore_outfit: bool) {
    let Ok(mut st) = STATE.lock() else { return };
    if matches!(st.dance_mode, DanceMode::Pole { .. }) {
        stop_dance_inner(&mut st, restore_outfit);
    }
}

/// Aborts any active dance or street solicitation cleanly (e.g. switch toggled off or protagonist switched).
pub fn request_abort(reason: &str) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    st.pending_walk_up = None;
    let had_pole = st.nearby_pole.take().is_some();
    NEAR_POLE_FAST.store(false, Ordering::Release);
    let had_prompts =
        st.prompt_primary.is_some() || st.prompt_secondary.is_some() || st.prompt_cancel.is_some();
    if st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle {
        if st.solo_outfit != SoloOutfitStage::Clothed {
            stop_dance_inner(&mut st, true);
        }
        if had_pole || had_prompts {
            set_desired_prompts(&mut st, None, None, None);
            crate::prompt::reset_escort_latches();
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }
    tracing::info!("intimacy[escort]: aborting ({reason})");
    stop_dance_inner(&mut st, true);
    release_client_inner(&mut st, false, now);
    st.solicit = SolicitPhase::Idle;
    sync_active_atomic(&st);
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    crate::prompt::reset_escort_latches();
}

/// Called by `lib.rs::stop_scene` when a VISF scene ends. If we were running a Street Escort car sex
/// session, credits the agreed cash payout into Lucia's real Wallet and sends the client on his way!
pub fn on_scene_stopped(user_exit: bool) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    if st.solicit != SolicitPhase::InScene {
        return;
    }
    let elapsed_ms = now.saturating_sub(st.client_entered_phase_ms);
    if !user_exit && elapsed_ms < 1_500 {
        tracing::warn!(
            "intimacy[escort]: car sex scene aborted early after {elapsed_ms}ms (user_exit=false) -> releasing cleanly without payout"
        );
        release_client_inner(&mut st, false, now);
        st.solicit = SolicitPhase::Idle;
        set_desired_objective(&mut st, None);
        set_desired_prompts(&mut st, None, None, None);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
        return;
    }
    let rate = st.agreed_rate_usd;
    tracing::info!(
        "intimacy[escort]: car sex scene finished (user_exit={user_exit}, elapsed={elapsed_ms}ms) -> crediting +${rate} real Wallet cash"
    );
    st.pending_payout_usd = rate;
    st.solicit = SolicitPhase::PayoutAndDismiss;
    st.client_entered_phase_ms = now;
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

// ============================================================================
// Frame Tick (Runs from `lib.rs::tick_frame` — Input + State Machine)
// ============================================================================

/// Runs once per frame from `lib.rs::tick_frame`.
/// `twerk_aim_held`: `true` while the aim / target-lock control is held, showing the street-twerk prompt.
pub fn tick_frame(
    game_foreground: bool,
    game_paused: bool,
    scene_active: bool,
    twerk_aim_held: bool,
) {
    let now = crate::now_ms();

    if !ENABLED.load(Ordering::Relaxed) || scene_active {
        // Hide prompts while a VISF scene is playing or mod disabled.
        if let Ok(mut st) = STATE.lock() {
            st.pending_walk_up = None;
            if scene_active && st.walk_up_handle.is_some() && st.solicit != SolicitPhase::InScene {
                cancel_walk_up(&mut st, now);
            }
            if !ENABLED.load(Ordering::Relaxed)
                && (st.dance_mode != DanceMode::None
                    || st.solicit != SolicitPhase::Idle
                    || st.solo_outfit != SoloOutfitStage::Clothed)
            {
                stop_dance_inner(&mut st, true);
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    let Some(player) = local_player_ped() else {
        return;
    };
    if !is_lucia_ped(player) || is_ped_dead_or_dying(player) {
        request_abort("not playing as Lucia/female cast or ped dead");
        return;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return;
    };
    let in_veh = ped_current_vehicle(player);
    let indoors = get_interior_at_coords(ppos) != 0;
    let companion_active = crate::bootycall::active_companion_ped().is_some();
    let paying_client_active = companion_active && crate::bootycall::is_paying_client_active_fast();

    if let Ok(mut st) = STATE.lock()
        && st.walk_up_handle.is_some()
        && !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss)
        && (walk_up_lost(&st)
            || !crate::ambient::allowed()
            || in_veh.is_some()
            || companion_active
            || is_cellphone_active())
    {
        cancel_walk_up(&mut st, now);
    }

    // Handle native Street Escort negotiation modal result first (even while modal is closing).
    if let Some(choice) = crate::native_ui::take_street_escort_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.solicit == SolicitPhase::Negotiating {
                match choice {
                    KitchenChoice::Bikini | KitchenChoice::Nude => {
                        let naked = choice == KitchenChoice::Nude;
                        let rate = if naked {
                            RATE_NAKED_USD
                        } else {
                            RATE_KEEP_OUTFIT_USD
                        };
                        st.agreed_naked = naked;
                        st.agreed_rate_usd = rate;
                        st.deal_cancelled = false;
                        st.cancel_attacks = false;
                        st.cancel_attack_started = false;
                        // Stop twerking cleanly (keep outfit if they already stripped; restore on scene exit).
                        stop_dance_inner(&mut st, false);
                        st.solicit = accepted_client_phase(st.walk_up_handle.is_some());
                        st.client_entered_phase_ms = now;
                        st.last_drive_cmd_ms = 0;
                        st.client_enter_task_active = false;
                        st.client_boarding_seat = None;
                        st.player_enter_task_active = false;
                        st.both_seated_since_ms = 0;
                        st.player_out_of_car_since_ms = 0;
                        st.preboard_hold_cmd_ms = 0;
                        st.pending_player_board_car = false;
                        if st.solicit == SolicitPhase::FollowToCar {
                            set_desired_objective(
                                &mut st,
                                Some(
                                    "Follow the ~COLOR_MISSION_SIDE~client~s~ back to his car and press ~INPUT_CONTEXT_Y~ to get in.",
                                ),
                            );
                            undress::request_toast(
                                "STREET CLIENT",
                                &bbc_mods::i18n::translate(
                                    "Deal agreed (${rate}, {outfit}). Follow him back to his car!",
                                )
                                .replace("{rate}", &rate.to_string())
                                .replace(
                                    "{outfit}",
                                    bbc_mods::i18n::translate(if naked {
                                        "Naked"
                                    } else {
                                        "Keep Outfit"
                                    }),
                                ),
                                4.0,
                            );
                        } else {
                            st.spot_walked_out = true;
                            st.spot_primary_target = None;
                            st.spot_secondary_target = None;
                            st.last_spot_group_check_ms = 0;
                            st.client_exited_car_cmd_sent = false;
                            set_desired_objective(
                                &mut st,
                                Some(
                                    "Lead the ~COLOR_MISSION_SIDE~client~s~ to a wall, parked car, or quiet spot and press ~INPUT_CONTEXT_Y~.",
                                ),
                            );
                            undress::request_toast(
                                "STREET CLIENT",
                                &bbc_mods::i18n::translate(
                                    "Deal agreed (${rate}, {outfit}). He's following you - find a quiet spot!",
                                )
                                .replace("{rate}", &rate.to_string())
                                .replace(
                                    "{outfit}",
                                    bbc_mods::i18n::translate(if naked {
                                        "Naked"
                                    } else {
                                        "Keep Outfit"
                                    }),
                                ),
                                4.0,
                            );
                        }
                        tracing::info!(
                            "intimacy[escort]: deal accepted (rate=${rate}, naked={naked}, client={:#x}, veh={:#x}) -> {:?}",
                            st.client_ped,
                            st.client_veh,
                            st.solicit
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    KitchenChoice::Decline => {
                        tracing::info!("intimacy[escort]: player waved off client in modal");
                        release_client_inner(&mut st, true, now);
                        if st.dance_mode == DanceMode::StreetTwerk
                            && SOLICIT_ENABLED.load(Ordering::Relaxed)
                        {
                            st.solicit = SolicitPhase::Soliciting;
                            set_desired_objective(
                                &mut st,
                                Some(
                                    "Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~.",
                                ),
                            );
                        } else {
                            st.solicit = SolicitPhase::Idle;
                            set_desired_objective(&mut st, None);
                        }
                    }
                }
            }
        }
    }

    if !game_foreground || game_paused || crate::native_ui::is_modal_open() {
        crate::prompt::reset_escort_latches();
        return;
    }

    // Check if an escort scene launch was requested (car seat, truck bed, hood/trunk/side, wall, or public).
    let launch_req: Option<(usize, usize, bool, Option<FurnitureTarget>)> = {
        if let Ok(mut st) = STATE.lock() {
            if st.walk_up_handle.is_some() && st.pending_launch_scene.is_some() {
                if !st.walk_up_launch_ready || walk_up_lost(&st) || !crate::ambient::allowed() {
                    return;
                }
                st.walk_up_launch_ready = false;
                undress::register_ped_male_nude_profile(st.client_ped, MaleNudeProfile::tan_latino());
                undress::request_preload_male_files(st.client_ped);
            }
            st.pending_launch_scene
                .take()
                .map(|target| (st.client_ped, st.client_veh, st.agreed_naked, target))
        } else {
            None
        }
    };
    if let Some((c_ped, c_veh, naked, target)) = launch_req {
        // Entry point of the street client clothing flow: take ownership of both actors' outfits
        // before the scene strips anyone, so Modmee cannot rewrite them mid-encounter. Remember
        // the exact player ped so exit pairs with it even if the protagonist is switched later.
        if let Some(player) = local_player_ped() {
            enter_street_escort_scope(player, c_ped);
        } else {
            crate::outfit_scope::enter(c_ped, crate::outfit_scope::OutfitScopeKind::StreetEscort);
        }
        if crate::start_escort_scene(c_ped, c_veh, naked, target) {
            if let Ok(mut st) = STATE.lock() {
                st.solicit = SolicitPhase::InScene;
                st.client_entered_phase_ms = now;
                st.spot_primary_target = None;
                st.spot_secondary_target = None;
                set_desired_objective(&mut st, None);
                set_desired_prompts(&mut st, None, None, None);
                st.desired_blip_pos = None;
                st.blip_wants_route = false;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            return;
        } else {
            tracing::warn!(
                "intimacy[escort]: start_escort_scene failed -> staying at secluded spot"
            );
            // Roll back the scope ownership taken just before the failed launch.
            exit_street_escort_scope(c_ped);
        }
    }

    let club_owns_prompts = crate::strip_club::owns_escort_prompts();

    let Ok(mut st) = STATE.lock() else { return };
    if st
        .street_client_binding
        .is_some_and(|binding| binding.player != 0 && binding.player != player)
    {
        tracing::info!(
            "intimacy[escort]: player changed from bound street client session -> restoring client"
        );
        release_client_inner(&mut st, false, now);
        st.solicit = SolicitPhase::Idle;
        set_desired_objective(&mut st, None);
        return;
    }
    let followup_blocked = street_followup_blocked(&st, crate::followup_lock_blocked());

    // Poll shared VISE prompts only when `strip_club` does not own them this frame.
    let (p_primary, p_secondary, p_cancel) = if club_owns_prompts {
        (false, false, false)
    } else if followup_blocked {
        crate::prompt::reset_escort_latches();
        (false, false, false)
    } else {
        crate::prompt::poll_escort_triggered()
    };

    // 1) Scan nearby stripper pole every 250ms when on foot & idle (no active companion / solicitation ride)
    if in_veh.is_none()
        && st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && !companion_active
    {
        if now.saturating_sub(st.last_pole_scan_ms) >= 250 {
            st.last_pole_scan_ms = now;
            let pole = scan_nearby_stripper_pole(ppos, &mut st.snapped_stage_poles);
            if let Some(pt) = pole {
                let sig = (pt.entity, pt.key64);
                if st.last_logged_pole_sig != sig {
                    st.last_logged_pole_sig = sig;
                    tracing::info!(
                        "intimacy[pole]: detected pole candidate ent={:#x} key={:#018x} bldg={} center=({:.3},{:.3},{:.3}) raw=({:.3},{:.3},{:.3}) bb_min=({:.3},{:.3},{:.3}) bb_max=({:.3},{:.3},{:.3}) floor_z={:.3} dist={:.2}m",
                        pt.entity,
                        pt.key64,
                        pt.is_building,
                        pt.world_pos.x,
                        pt.world_pos.y,
                        pt.world_pos.z,
                        pt.raw_pos.x,
                        pt.raw_pos.y,
                        pt.raw_pos.z,
                        pt.bb_min.x,
                        pt.bb_min.y,
                        pt.bb_min.z,
                        pt.bb_max.x,
                        pt.bb_max.y,
                        pt.bb_max.z,
                        pt.floor_z,
                        pt.dist_2d
                    );
                }
            }
            st.nearby_pole = pole;
        }
    } else if st.dance_mode != DanceMode::None
        || in_veh.is_some()
        || (companion_active && !paying_client_active)
    {
        st.nearby_pole = None;
    }
    NEAR_POLE_FAST.store(st.nearby_pole.is_some(), Ordering::Release);

    // 2) Start Street Twerk (`RMB + F` on KB or `LT + Y` on Controller)
    let mut just_started_twerk = false;
    if p_primary
        && in_veh.is_none()
        && !companion_active
        && st.nearby_pole.is_none()
        && can_start_street_twerk(&st, indoors)
        && !club_owns_prompts
        && crate::prompt::street_twerk_entry_accepted()
    {
        st.dance_mode = DanceMode::StreetTwerk;
        just_started_twerk = true;
        st.move_idx = 0;
        st.seq_step = 0;
        queue_move_anim(&mut st, now);
        if SOLICIT_ENABLED.load(Ordering::Relaxed) {
            st.solicit = SolicitPhase::Soliciting;
            st.client_entered_phase_ms = now;
            st.last_traffic_scan_ms = 0;
            set_desired_objective(
                &mut st,
                Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
            );
            undress::request_toast(
                "STREET SOLICITING",
                "Twerking on the street! Wait for a guy to pull up.",
                3.5,
            );
        } else {
            undress::request_toast("TWERK", "Twerking! ~INPUT_CONTEXT_Y~ Next Style, ~INPUT_CONTEXT_B~ Stop", 3.0);
        }
        tracing::info!(
            "intimacy[dance]: started Street Twerk (indoors={indoors}, solicit={:?})",
            st.solicit
        );
    } else if p_cancel
        && in_veh.is_none()
        && !companion_active
        && st.nearby_pole.is_none()
        && matches!(st.dance_mode, DanceMode::Pole { .. })
    {
        let was_soliciting = st.solicit == SolicitPhase::Soliciting;
        stop_dance_inner(&mut st, !crate::strip_club::is_on_shift());
        if was_soliciting {
            st.solicit = SolicitPhase::Idle;
            set_desired_objective(&mut st, None);
        }
        tracing::info!("intimacy[dance]: stopped dancing via toggle");
    }

    if st.dance_mode == DanceMode::None
        && can_start_street_twerk(&st, indoors)
        && in_veh.is_none()
        && twerk_aim_held
        && p_cancel
    {
        cycle_solo_outfit(&mut st, player);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }

    // Opt-in ambient street walk-ups: provisional candidate only; no actor protection,
    // prompts or tasks until `validate_walk_up_locked` confirms generation and ownership.
    if st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && in_veh.is_none()
        && !companion_active
        && !club_owns_prompts
        && !p_primary
        && !p_secondary
        && !p_cancel
        && !crate::strip_club::is_on_shift()
        && !crate::flirt::is_in_progress()
        && crate::ambient::enabled()
        && !is_cellphone_active()
        && game_foreground
    {
        let EscortState {
            ambient,
            ambient_declined_peds,
            ..
        } = &mut *st;
        if let Some(candidate) = ambient.poll(
            now,
            crate::rva::ActiveProtagonist::Lucia,
            player,
            ppos,
            ambient_declined_peds,
        ) {
            st.pending_walk_up = Some(candidate);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    // 3) Handle the pole entry action on the slot selected by the VISE prompt arbitration.
    let mut just_started_pole = false;
    if pole_entry_pressed(p_primary, p_secondary, paying_client_active)
        && st.dance_mode == DanceMode::None
    {
        tracing::info!(
            "intimacy[pole-diag]: visible VISE pole prompt pressed nearby_pole={} in_vehicle={} solicit={:?} club_owns_prompts={} companion_active={} paying_client_active={}",
            st.nearby_pole.is_some(),
            in_veh.is_some(),
            st.solicit,
            club_owns_prompts,
            companion_active,
            paying_client_active,
        );
    }
    if st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && in_veh.is_none()
        && (!companion_active || paying_client_active)
    {
        if let Some(pole) = st.nearby_pole {
            if pole_entry_pressed(p_primary, p_secondary, paying_client_active) {
                let mv0 = POLE_MOVES[0];
                let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
                    compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
                st.dance_mode = DanceMode::Pole {
                    pole_pos: pole.world_pos,
                    floor_z: pole.floor_z,
                    stand_pos,
                    stand_yaw,
                    nudge_pos: Vec3::ZERO,
                    nudge_yaw: 0.0,
                    exit_pos,
                    exit_yaw,
                    locked_ped: player,
                    started_ms: now,
                };
                st.move_idx = 0;
                st.seq_step = 0;
                st.pending_pole_exit = None;
                st.pending_pole_renudge_at_ms = 0;
                st.pending_clear_player_tasks = true;
                st.pending_clear_force_idle = false;
                queue_move_anim(&mut st, now);
                tracing::info!(
                    "intimacy[pole-diag]: X/G pole start accepted pole_ent={:#x} key={:#018x}",
                    pole.entity,
                    pole.key64,
                );
                just_started_pole = true;
                undress::request_toast(
                    "STRIPPER POLE",
                    "Dancing on the pole! ~INPUT_CONTEXT_Y~ Next Routine, ~INPUT_CONTEXT_X~ Strip, ~INPUT_CONTEXT_B~ Stop | RB+Sticks: Move",
                    3.5,
                );
                tracing::info!(
                    "intimacy[pole]: started native Pole Dance at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                    pole.world_pos.x,
                    pole.world_pos.y,
                    pole.world_pos.z,
                    pole.floor_z,
                    exit_pos.x,
                    exit_pos.y,
                    exit_pos.z,
                    stand_yaw
                );
            }
        }
    }

    // 4) Handle In-Dance Controls (Cycle Move / Strip Outfit / Stop)
    if st.dance_mode != DanceMode::None && !just_started_pole && !just_started_twerk {
        // Ensure script-thread native pole camera keeps ticking every frame while on a pole.
        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }

        // One-shot read-only bone alignment telemetry ~360ms after a pole move starts (once the
        // 0.28s blend-in completes). We deliberately do NOT lower `stand_pos.z` in a loop here:
        // `TASK_SCRIPTED_ANIMATION` + native Foot-IK already ground flat-stage clips cleanly onto
        // `floor_z`, whereas repeatedly pushing `ent.z` down fights Foot-IK and sinks the ped into
        // the stage floor.
        if st.pole_ground_samples_left > 0
            && st.pole_ground_next_ms != 0
            && now >= st.pole_ground_next_ms
        {
            st.pole_ground_samples_left = 0;
            st.pole_ground_next_ms = 0;
            if let DanceMode::Pole {
                pole_pos, floor_z, ..
            } = st.dance_mode
            {
                let ent_d = ppos.sub(pole_pos);
                let pelv =
                    entity_bone_world_pos(player, joaat32("SKEL_Pelvis")).map(|v| v.sub(pole_pos));
                let lhand_w = entity_bone_world_pos(player, joaat32("SKEL_L_Hand"));
                let rhand_w = entity_bone_world_pos(player, joaat32("SKEL_R_Hand"));
                let ltoe_w = entity_bone_world_pos(player, joaat32("SKEL_L_Toe0"));
                let rtoe_w = entity_bone_world_pos(player, joaat32("SKEL_R_Toe0"));
                let lfoot_w = entity_bone_world_pos(player, joaat32("SKEL_L_Foot"));
                let rfoot_w = entity_bone_world_pos(player, joaat32("SKEL_R_Foot"));
                let toe_min_z = match (ltoe_w, rtoe_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let foot_min_z = match (lfoot_w, rfoot_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let lhand = lhand_w.map(|v| v.sub(pole_pos));
                let rhand = rhand_w.map(|v| v.sub(pole_pos));
                let mv_label = pole_move_label(st.move_idx);
                tracing::info!(
                    "intimacy[pole-align]: move='{}' ent_d=({:.3},{:.3},z={:.3} above_floor={:.3}) pelvis_d={:?} lhand_d={:?} rhand_d={:?} toe_above={:?} foot_above={:?}",
                    mv_label,
                    ent_d.x,
                    ent_d.y,
                    ent_d.z,
                    ppos.z - floor_z,
                    pelv.map(|v| (v.x, v.y, v.z)),
                    lhand.map(|v| (v.x, v.y, v.z)),
                    rhand.map(|v| (v.x, v.y, v.z)),
                    toe_min_z.map(|z| z - floor_z),
                    foot_min_z.map(|z| z - floor_z),
                );
            }
        }

        // Stop automatically if player got into a car.
        if in_veh.is_some() {
            stop_dance_inner(&mut st, false);
        } else {
            let near_waiting_client = st.solicit == SolicitPhase::ClientWaiting
                && st.client_ped != 0
                && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 4.8);

            if !near_waiting_client {
                if p_primary {
                    let bank_len = match st.dance_mode {
                        DanceMode::Pole { .. } => pole_bank_len(),
                        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => {
                            dance_move_count(st.dance_mode)
                        }
                        DanceMode::None => 1,
                    };
                    if let Some(prev_anim) = st.active_anim.take() {
                        st.pending_stop_anim = Some(prev_anim);
                    }
                    let next_idx = (st.move_idx + 1) % bank_len.max(1);
                    st.move_idx = next_idx;
                    st.seq_step = 0;
                    if let DanceMode::Pole {
                        pole_pos,
                        floor_z,
                        ref mut stand_pos,
                        stand_yaw,
                        nudge_pos,
                        nudge_yaw,
                        ..
                    } = st.dance_mode
                    {
                        let mv = pole_anchor_for_move(next_idx);
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        *stand_pos = compute_pole_move_anchor(
                            pole_pos,
                            floor_z,
                            eff_yaw,
                            mv.grip_right,
                            mv.grip_fwd,
                            mv.base_z_offset,
                        )
                        .add(nudge_pos);
                    }
                    st.pending_pole_renudge_at_ms = 0;
                    st.pole_ground_next_ms = 0;
                    st.pole_ground_samples_left = 0;
                    queue_move_anim(&mut st, now);
                    announce_dance_selection(st.dance_mode, next_idx);
                } else if p_secondary {
                    cycle_solo_outfit(&mut st, player);
                } else if p_cancel {
                    let had_unconfirmed_client = client_is_pre_negotiation(st.solicit)
                        && (st.client_ped != 0
                            || st.client_veh != 0
                            || st.spawn_target_veh != 0);
                    let was_nine1nine_stage = st.dance_mode == DanceMode::Nine1NineStage;
                    let restore_outfit = (had_unconfirmed_client
                        || st.solicit == SolicitPhase::Soliciting
                        || st.solicit == SolicitPhase::Idle)
                        && !crate::strip_club::is_on_shift();
                    stop_dance_inner(&mut st, restore_outfit);
                    if had_unconfirmed_client {
                        release_client_inner(&mut st, true, now);
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                        undress::request_toast(
                            "STREET CLIENT",
                            "Dance stopped. The client is returning to his car.",
                            3.0,
                        );
                        tracing::info!(
                            "intimacy[dance]: stopped before negotiation -> restoring client to original vehicle"
                        );
                    } else if st.solicit == SolicitPhase::Soliciting {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                    if was_nine1nine_stage {
                        crate::strip_club::request_leave_nine1nine_stage();
                    }
                    tracing::info!("intimacy[dance]: stopped dancing via [B] prompt");
                }
            }
        }
    }

    // 5) Street Solicitation & Client Lifecycle State Machine
    match st.solicit {
        SolicitPhase::Idle => {}
        SolicitPhase::Soliciting => {
            if st.dance_mode != DanceMode::StreetTwerk {
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if st.pending_dismiss_client.is_some() {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            } else if now.saturating_sub(st.last_traffic_scan_ms) >= 600 {
                st.last_traffic_scan_ms = now;
                let (found, stats) = scan_passing_male_client(player, ppos, &st.declined_vehs, now);
                if let Some((driver, veh, vpos)) = found {
                    let pullup = compute_curb_pullup(ppos, vpos);
                    bind_street_client(&mut st, player, driver, veh);
                    st.client_configured = false;
                    st.client_exited_car_cmd_sent = false;
                    st.pending_player_board_car = false;
                    st.client_on_foot_hold_until_ms = 0;
                    st.last_client_diag_ms = 0;
                    st.pullup_pos = pullup;
                    st.solicit = SolicitPhase::ClientApproaching;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    st.car_still_since_ms = 0;
                    undress::set_protected_escort_entities(driver, veh);
                    // Register default male nude profile & preload genitals so car sex has full anatomy!
                    undress::register_ped_male_nude_profile(driver, MaleNudeProfile::tan_latino());
                    undress::request_preload_male_files(driver);
                    st.desired_blip_pos = Some((vpos, "Client", false));
                    set_desired_objective(
                        &mut st,
                        Some(
                            "A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over.",
                        ),
                    );
                    undress::request_toast(
                        "CLIENT APPROACHING",
                        "A guy spotted you and is pulling over!",
                        3.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: locked onto male client ped={driver:#x} veh={veh:#x} dist={:.1}m pullup=({:.1},{:.1},{:.1}) [scan: total={} range={} size={} seats={} drv={} solo={} male={}]",
                        ppos.dist_2d(vpos),
                        pullup.x,
                        pullup.y,
                        pullup.z,
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo_front,
                        stats.male_ok,
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if now.saturating_sub(st.client_entered_phase_ms) >= 2_000 {
                    // No live solo male driver passing within 45m -> spawn a real persistent
                    // `POPTYPE_MISSION` male companion client into a nearby empty civilian car
                    // (exact `bootycall.rs` companion pipeline + `PED::SET_PED_INTO_VEHICLE`).
                    if let Some((veh, vpos)) =
                        scan_nearby_parked_client_car(ppos, &st.declined_vehs, now)
                    {
                        st.spawn_target_veh = veh;
                        st.spawn_look_checked = false;
                        st.spawn_look12 = None;
                        st.spawn_look_request_id = 0;
                        st.spawn_look_wait_ms = 0;
                        if st.spawn_model_req.is_none() {
                            st.spawn_model_req = Some(PinnedPedModelReq::new_boxed());
                        }
                        st.pending_release_model_req = false;
                        st.solicit = SolicitPhase::SpawningClient;
                        st.client_entered_phase_ms = now;
                        st.pullup_pos = compute_curb_pullup(ppos, vpos);
                        let arch =
                            STREET_CLIENT_ROSTER[st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
                        tracing::info!(
                            "intimacy[escort]: no live male driver within 45m -> spawning persistent companion '{}' into nearby car veh={veh:#x} dist={:.1}m",
                            arch.name,
                            ppos.dist_2d(vpos)
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                        st.last_scan_log_ms = now;
                        tracing::info!(
                            "intimacy[escort]: soliciting scan (no nearby male driver or empty car within 48m) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo_front={} male_ok={} sample_reject={:?}",
                            stats.total,
                            stats.in_range,
                            stats.size_ok,
                            stats.seats_ok,
                            stats.has_driver,
                            stats.solo_front,
                            stats.male_ok,
                            stats.sample_reject,
                        );
                    }
                } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                    st.last_scan_log_ms = now;
                    tracing::info!(
                        "intimacy[escort]: soliciting scan (no match yet) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo_front={} male_ok={} sample_reject={:?}",
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo_front,
                        stats.male_ok,
                        stats.sample_reject,
                    );
                }
            }
        }
        SolicitPhase::SpawningClient => {
            if st.dance_mode != DanceMode::StreetTwerk {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if st.spawn_target_veh == 0
                || !is_vehicle_live(st.spawn_target_veh)
                || now.saturating_sub(st.client_entered_phase_ms) >= 12_000
            {
                tracing::warn!(
                    "intimacy[escort]: SpawningClient target lost/timed out -> resuming Soliciting"
                );
                st.spawn_target_veh = 0;
                if st.spawn_model_req.is_some() {
                    st.pending_release_model_req = true;
                }
                st.solicit = SolicitPhase::Soliciting;
                st.client_entered_phase_ms = now;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            } else {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::ClientApproaching => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
            {
                tracing::info!("intimacy[escort]: approaching client lost -> resuming scan");
                release_client_inner(&mut st, false, now);
                st.solicit = if st.dance_mode == DanceMode::StreetTwerk {
                    SolicitPhase::Soliciting
                } else {
                    SolicitPhase::Idle
                };
                if st.solicit == SolicitPhase::Idle {
                    set_desired_objective(&mut st, None);
                } else {
                    set_desired_objective(
                        &mut st,
                        Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                    );
                }
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d2 = ppos.dist_2d(vpos);
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((vpos, "Client", false));

                // Track car speed so if he is already parked/stopped near Lucia, he steps right out!
                if now.saturating_sub(st.last_car_check_ms) >= 300 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 1.2 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }
                let already_stopped_nearby = client_approaching_pulled_over(
                    d2,
                    elapsed,
                    st.car_still_since_ms,
                    now,
                );
                let client_on_foot = ped_current_vehicle(st.client_ped).is_none();
                let exited_early = client_on_foot
                    && elapsed >= 2_500
                    && (d2 <= 15.0
                        || (st.car_still_since_ms != 0
                            && now.saturating_sub(st.car_still_since_ms) >= 700));
                if client_on_foot && d2 > 18.0 && !exited_early {
                    tracing::info!(
                        "intimacy[escort]: client left moving vehicle too far from Lucia ({d2:.1}m) -> restoring original car"
                    );
                    release_client_inner(&mut st, true, now);
                    st.solicit = if st.dance_mode == DanceMode::StreetTwerk {
                        SolicitPhase::Soliciting
                    } else {
                        SolicitPhase::Idle
                    };
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    return;
                }

                if already_stopped_nearby || exited_early {
                    let cpos = entity_world_pos(st.client_ped).unwrap_or(vpos);
                    let (wpos, wyaw) = compute_client_walk_approach(ppos, cpos);
                    st.walk_target_pos = wpos;
                    st.walk_target_yaw = wyaw;
                    st.solicit = SolicitPhase::ClientWalkingToPlayer;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    st.car_still_since_ms = 0;
                    set_desired_objective(
                        &mut st,
                        Some(
                            "A ~COLOR_MISSION_SIDE~client~s~ pulled over and is walking over to you.",
                        ),
                    );
                    undress::request_toast(
                        "CLIENT PULLED OVER",
                        "A guy stopped his car and is walking over to talk to you!",
                        4.0,
                    );
                    tracing::info!(
                        "intimacy[escort]: client pulled over at dist={d2:.1}m (stopped={already_stopped_nearby}, exited={exited_early}) -> ClientWalkingToPlayer"
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if elapsed >= 24_000 || d2 > 115.0 {
                    tracing::warn!(
                        "intimacy[escort]: approaching client timed out/left at dist={d2:.1}m elapsed={elapsed}ms still_since={} on_foot={} -> releasing",
                        st.car_still_since_ms,
                        ped_current_vehicle(st.client_ped).is_none()
                    );
                    release_client_inner(&mut st, true, now);
                    st.solicit = if st.dance_mode == DanceMode::StreetTwerk {
                        SolicitPhase::Soliciting
                    } else {
                        SolicitPhase::Idle
                    };
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                } else if now.saturating_sub(st.last_drive_cmd_ms) >= 3_500 {
                    st.pullup_pos = compute_curb_pullup(ppos, vpos);
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWalkingToPlayer => {
            if st.walk_up_handle.is_some() {
                if let Some(cpos) = entity_world_pos(st.client_ped) {
                    let d_ped = ppos.dist_2d(cpos);
                    let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                    st.desired_blip_pos = Some((cpos, "Client", false));
                    if d_ped <= 3.5 && client_ready_for_negotiation(player, st.client_ped) {
                        st.solicit = SolicitPhase::ClientWaiting;
                        st.client_entered_phase_ms = now;
                        st.client_on_foot_hold_until_ms =
                            now.saturating_add(CLIENT_NEGOTIATION_HOLD_MS);
                        st.last_drive_cmd_ms = 0;
                        set_desired_objective(
                            &mut st,
                            Some("Talk to the ~COLOR_MISSION_SIDE~client~s~ to negotiate."),
                        );
                        undress::request_toast(
                            "CLIENT READY",
                            "Press ~INPUT_CONTEXT_Y~ to negotiate, or ~INPUT_CONTEXT_X~ to wave him off.",
                            4.0,
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    } else if elapsed >= 45_000 || d_ped > 65.0 {
                        cancel_walk_up(&mut st, now);
                    } else {
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                } else {
                    cancel_walk_up(&mut st, now);
                }
            } else if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
            {
                tracing::info!(
                    "intimacy[escort]: walking client lost -> resuming scan if still twerking"
                );
                release_client_inner(&mut st, false, now);
                if st.dance_mode == DanceMode::StreetTwerk {
                    st.solicit = SolicitPhase::Soliciting;
                    st.client_entered_phase_ms = now;
                    set_desired_objective(
                        &mut st,
                        Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                    );
                } else {
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                }
            } else if let (Some(cpos), Some(vpos)) = (
                entity_world_pos(st.client_ped),
                entity_world_pos(st.client_veh),
            ) {
                let d_ped = ppos.dist_2d(cpos);
                let d_veh = ppos.dist_2d(vpos);
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((cpos, "Client", false));

                // Track car deceleration so TASK_LEAVE_VEHICLE fires cleanly once stopped.
                if ped_current_vehicle(st.client_ped) == Some(st.client_veh) {
                    if now.saturating_sub(st.last_car_check_ms) >= 250 {
                        let dt =
                            (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                        let speed = vpos.dist(st.last_car_pos) / dt;
                        st.last_car_pos = vpos;
                        st.last_car_check_ms = now;
                        if speed <= 1.5 {
                            if st.car_still_since_ms == 0 {
                                st.car_still_since_ms = now;
                            }
                        } else {
                            st.car_still_since_ms = 0;
                        }
                    }
                } else {
                    st.walk_target_pos = ppos;
                    st.walk_target_yaw = DEFAULT_NAVMESH_FINAL_HEADING;
                }

                let arrived_on_foot = ped_current_vehicle(st.client_ped).is_none()
                    && d_ped <= 2.6
                    && client_ready_for_negotiation(player, st.client_ped);
                if arrived_on_foot {
                    st.solicit = SolicitPhase::ClientWaiting;
                    st.client_entered_phase_ms = now;
                    st.client_on_foot_hold_until_ms =
                        now.saturating_add(CLIENT_NEGOTIATION_HOLD_MS);
                    st.last_drive_cmd_ms = 0;
                    set_desired_objective(
                        &mut st,
                        Some("Talk to the ~COLOR_MISSION_SIDE~client~s~ to negotiate."),
                    );
                    undress::request_toast(
                        "CLIENT READY",
                        "Press ~INPUT_CONTEXT_Y~ to negotiate, or ~INPUT_CONTEXT_X~ to wave him off.",
                        4.0,
                    );
                    tracing::info!(
                        "intimacy[escort]: client reached Lucia (d_ped={d_ped:.1}m, d_veh={d_veh:.1}m, on_foot={}) -> ClientWaiting",
                        ped_current_vehicle(st.client_ped).is_none()
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if elapsed >= 32_000 || (d_ped > 85.0 && d_veh > 85.0) {
                    tracing::info!(
                        "intimacy[escort]: walking client timed out (d_ped={d_ped:.1}m, d_veh={d_veh:.1}m) -> releasing"
                    );
                    release_client_inner(&mut st, true, now);
                    st.solicit = if st.dance_mode == DanceMode::StreetTwerk {
                        SolicitPhase::Soliciting
                    } else {
                        SolicitPhase::Idle
                    };
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWaiting => {
            let veh_lost = st.client_veh != 0 && !is_vehicle_live(st.client_veh);
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || veh_lost
            {
                if st.walk_up_handle.is_some() {
                    cancel_walk_up(&mut st, now);
                } else {
                    release_client_inner(&mut st, false, now);
                }
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let d_ped = ppos.dist_2d(cpos);
                let d_near = d_ped;
                let ready = client_ready_for_negotiation(player, st.client_ped);
                st.desired_blip_pos = Some((cpos, "Client", false));
                if now.saturating_sub(st.client_entered_phase_ms) >= 300_000 {
                    tracing::info!(
                        "intimacy[escort]: waiting client timed out after 5 minutes (dist={d_near:.1}m)"
                    );
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if ready && p_primary {
                    st.solicit = SolicitPhase::Negotiating;
                    st.client_entered_phase_ms = now;
                    crate::native_ui::open_street_escort_modal(
                        RATE_KEEP_OUTFIT_USD,
                        RATE_NAKED_USD,
                        st.client_veh == 0,
                    );
                } else if ready && p_secondary {
                    tracing::info!("intimacy[escort]: player waved off waiting client");
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk
                        && SOLICIT_ENABLED.load(Ordering::Relaxed)
                    {
                        st.solicit = SolicitPhase::Soliciting;
                        set_desired_objective(
                            &mut st,
                            Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                        );
                    } else {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                }
            }
        }
        SolicitPhase::Negotiating => {
            if now.saturating_sub(st.client_entered_phase_ms) >= 60_000 {
                st.solicit = SolicitPhase::ClientWaiting;
                st.client_entered_phase_ms = now;
            }
        }
        SolicitPhase::ClientReactingToCancel => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if now.saturating_sub(st.client_entered_phase_ms) >= 2_500 {
                st.solicit = if st.cancel_attacks {
                    SolicitPhase::ClientAttacking
                } else {
                    SolicitPhase::FollowToCar
                };
                st.client_entered_phase_ms = now;
                st.last_drive_cmd_ms = 0;
                if st.cancel_attacks {
                    set_desired_objective(
                        &mut st,
                        Some("The ~COLOR_MISSION_SIDE~client~s~ took your cancellation badly!"),
                    );
                    undress::request_toast(
                        "CLIENT ATTACKING",
                        "The client lost his temper. Get ready to defend yourself!",
                        4.0,
                    );
                } else {
                    set_desired_objective(
                        &mut st,
                        Some("The deal is cancelled. Let the ~COLOR_MISSION_SIDE~client~s~ leave."),
                    );
                }
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::ClientAttacking => {
            let client_live = is_ped_live(st.client_ped);
            let client_dead = is_ped_dead_or_dying(st.client_ped);
            let client_distance_m = entity_world_pos(st.client_ped)
                .zip(entity_world_pos(player))
                .map(|(cp, pp)| cp.dist_2d(pp));
            if should_end_cancelled_attack(
                client_live,
                client_dead,
                client_distance_m,
                now.saturating_sub(st.client_entered_phase_ms),
            ) {
                tracing::info!("intimacy[escort]: cancelled-deal attack ended");
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::FollowToCar => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
            {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let (Some(cpos), Some(vpos)) = (
                entity_world_pos(st.client_ped),
                entity_world_pos(st.client_veh),
            ) {
                let client_in_car = ped_current_vehicle(st.client_ped) == Some(st.client_veh);
                let player_in_car = in_veh == Some(st.client_veh);
                let blip_pt = if client_in_car { vpos } else { cpos };
                st.desired_blip_pos = Some((blip_pt, "Client", false));

                if should_release_cancelled_client_back_in_car(
                    st.deal_cancelled,
                    client_in_car,
                    now.saturating_sub(st.client_entered_phase_ms),
                ) {
                    tracing::info!(
                        "intimacy[escort]: cancelled-deal client returned to car -> dismissing"
                    );
                    release_client_inner(&mut st, true, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                    return;
                }

                // Native primary prompt `[Y / E] Get In Passenger Seat`. With the game's Taxi/RydeMe
                // flags (`veh lock flag 44` + `SET_VEHICLE_EXCLUSIVE_DRIVER` + driver door locked once
                // seated + player config flag `539`), `[Y / E]` boards the front passenger seat via
                // real `TASK_ENTER_VEHICLE` (`0x0580_3700`, `seat = 0`, `flags = 0x41`) with zero carjacking.
                if !st.deal_cancelled && !player_in_car && ppos.dist_2d(vpos) <= 5.5 && p_primary {
                    st.pending_player_board_car = true;
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if !player_in_car && p_secondary {
                    begin_cancelled_deal_inner(&mut st, now);
                    return;
                }

                let (driver_opt, pass_opt) = find_vehicle_front_occupants(st.client_veh);
                let player_entering = st.player_enter_task_active;
                let client_entering = st.client_enter_task_active;
                let both_fully_seated = both_ride_participants_seated(
                    player_in_car,
                    client_in_car,
                    player_entering,
                    client_entering,
                    driver_opt,
                    player,
                    st.client_ped,
                );

                if !st.deal_cancelled {
                    if player_in_car && driver_opt == Some(player) && !client_in_car {
                        set_desired_objective(
                            &mut st,
                            Some("Wait for the ~COLOR_MISSION_SIDE~client~s~ to get in before driving."),
                        );
                    } else {
                        set_desired_objective(
                            &mut st,
                            Some("Follow the ~COLOR_MISSION_SIDE~client~s~ back to his car and press ~INPUT_CONTEXT_Y~ to get in."),
                        );
                    }
                }

                // Wait 1.0s after BOTH enter animations finish (`tid 0x30` cleared, doors closed)
                // so the car never accelerates out from under Lucia mid-boarding.
                if both_fully_seated {
                    if st.both_seated_since_ms == 0 {
                        st.both_seated_since_ms = now;
                    }
                } else {
                    st.both_seated_since_ms = 0;
                }

                if st.both_seated_since_ms != 0
                    && now.saturating_sub(st.both_seated_since_ms) >= 1_000
                {
                    let (_, fwd, _, vpos_now) = entity_basis_and_pos(st.client_veh).unwrap_or((
                        Vec3::ZERO,
                        Vec3::new(0.0, 1.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        vpos,
                    ));
                    let (spot_name, spot) = pick_secluded_spot(vpos_now, fwd);
                    st.secluded_spot = spot;
                    st.secluded_spot_name = spot_name;
                    st.solicit = SolicitPhase::DrivingToSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.car_still_since_ms = 0;
                    st.player_out_of_car_since_ms = 0;
                    st.last_car_pos = vpos_now;
                    st.last_car_check_ms = now;
                    st.desired_blip_pos = Some((spot, spot_name, true));
                    if driver_opt == Some(player) {
                        set_desired_objective(
                            &mut st,
                            Some("Drive to a ~COLOR_MISSION_SIDE~secluded spot~s~ and park."),
                        );
                    } else {
                        set_desired_objective(
                            &mut st,
                            Some("Ride with the ~COLOR_MISSION_SIDE~client~s~ to a secluded spot."),
                        );
                    }
                    tracing::info!(
                        "intimacy[escort]: both fully seated in veh={:#x} (drv={driver_opt:#x?} pass={pass_opt:#x?} p_ent={player_entering} c_ent={client_entering}) -> DrivingToSpot '{}' ({:.1},{:.1},{:.1}) dist={:.0}m",
                        st.client_veh,
                        spot_name,
                        spot.x,
                        spot.y,
                        spot.z,
                        vpos_now.dist_2d(spot)
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if now.saturating_sub(st.client_entered_phase_ms) >= 180_000
                    || (ppos.dist_2d(vpos) > 110.0 && ppos.dist_2d(cpos) > 110.0)
                {
                    tracing::info!("intimacy[escort]: FollowToCar timed out -> releasing client");
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::DrivingToSpot => {
            let lost_entity = !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh);
            if in_veh != Some(st.client_veh) {
                if st.player_out_of_car_since_ms == 0 {
                    st.player_out_of_car_since_ms = now;
                }
            } else {
                st.player_out_of_car_since_ms = 0;
            }
            let exited_sustained = st.player_out_of_car_since_ms != 0
                && now.saturating_sub(st.player_out_of_car_since_ms) >= 600;
            if lost_entity || exited_sustained {
                let (d_opt, p_opt) = if is_vehicle_live(st.client_veh) {
                    find_vehicle_front_occupants(st.client_veh)
                } else {
                    (None, None)
                };
                tracing::info!(
                    "intimacy[escort]: exited client vehicle during ride -> cancelling job (lost={lost_entity} in_veh={in_veh:#x?} drv={d_opt:#x?} pass={p_opt:#x?} c_in_veh={:#x?})",
                    ped_current_vehicle(st.client_ped)
                );
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d_spot = vpos.dist_2d(st.secluded_spot);
                let (driver_opt, _) = find_vehicle_front_occupants(st.client_veh);
                let player_driving = driver_opt == Some(player);

                // Track vehicle speed for player-driven parking OR stall detection.
                if now.saturating_sub(st.last_car_check_ms) >= 250 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 0.45 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }

                if p_secondary {
                    st.park_early_requested = true;
                }

                let arrived_at_spot = d_spot <= 20.0;
                let player_parked = player_driving
                    && st.car_still_since_ms != 0
                    && now.saturating_sub(st.car_still_since_ms) >= 1_200
                    && now.saturating_sub(st.client_entered_phase_ms) >= 4_000;
                let ride_timeout = now.saturating_sub(st.client_entered_phase_ms) >= 90_000;

                if arrived_at_spot || st.park_early_requested || player_parked || ride_timeout {
                    st.solicit = SolicitPhase::Parking;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.car_still_since_ms = 0;
                    set_desired_objective(&mut st, Some("Parking for your session..."));
                    tracing::info!(
                        "intimacy[escort]: transitioning to Parking (arrived={arrived_at_spot}, early={}, player_parked={player_parked}, d={d_spot:.1}m)",
                        st.park_early_requested
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if !player_driving
                    && !is_ped_task_active(st.client_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    && now.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                {
                    // Only re-issue Taxi drive task if `tid 0xCD` actually dropped (never clobber active driving!).
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::Parking => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
                || in_veh != Some(st.client_veh)
            {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                if now.saturating_sub(st.last_car_check_ms) >= 200 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 0.45 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }
                let settled =
                    st.car_still_since_ms != 0 && now.saturating_sub(st.car_still_since_ms) >= 600;
                let force_settle = now.saturating_sub(st.client_entered_phase_ms) >= 5_000;
                if settled || force_settle {
                    st.solicit = SolicitPhase::AtSecludedSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.spot_walked_out = false;
                    st.last_spot_group_check_ms = 0;
                    st.taxi_ride_flags_applied = false;
                    st.pending_clear_player_ride_flags = true;
                    st.desired_blip_pos = None;
                    st.blip_wants_route = false;
                    if let Some(cpos) = entity_world_pos(st.client_ped) {
                        if let Some((front, sec)) = furniture::solve_parked_car_targets_now(
                            st.client_veh,
                            player,
                            st.client_ped,
                            ppos,
                            cpos,
                        ) {
                            st.spot_primary_target = Some(front);
                            st.spot_secondary_target = sec;
                        }
                    }
                    set_desired_objective(
                        &mut st,
                        Some(
                            "Start inside the car, or step out and lead the ~COLOR_MISSION_SIDE~client~s~ to a spot (hood, wall, or street).",
                        ),
                    );
                    undress::request_toast(
                        "SECLUDED SPOT",
                        "Start in the car, or step out so he follows you to the hood, a wall, or the street!",
                        4.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: car parked cleanly (settled={settled}, force={force_settle}) -> AtSecludedSpot (secondary={:?})",
                        st.spot_secondary_target.map(|t| t.kind),
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::AtSecludedSpot => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let d_client = ppos.dist_2d(cpos);
                let client_veh_now = ped_current_vehicle(st.client_ped);

                if d_client > 65.0 {
                    tracing::info!(
                        "intimacy[escort]: Lucia walked >65m away at secluded spot -> releasing client"
                    );
                    release_client_inner(&mut st, true, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if in_veh == Some(st.client_veh) && is_vehicle_live(st.client_veh) {
                    // Inside the parked car: if Lucia stepped back in, wait until client is also inside
                    // before showing/launching inside-car scenes.
                    st.spot_walked_out = false;
                    st.desired_blip_pos = None;
                    if client_veh_now == Some(st.client_veh) {
                        if now.saturating_sub(st.last_car_check_ms) >= 400
                            || st.spot_primary_target.is_none()
                        {
                            st.last_car_check_ms = now;
                            if let Some((front, sec)) = furniture::solve_parked_car_targets_now(
                                st.client_veh,
                                player,
                                st.client_ped,
                                ppos,
                                cpos,
                            ) {
                                st.spot_primary_target = Some(front);
                                st.spot_secondary_target = sec;
                            }
                        }
                        if p_secondary {
                            if let Some(front) = st.spot_primary_target {
                                st.pending_launch_scene = Some(Some(front));
                            }
                        } else if p_cancel {
                            if let Some(sec) = st.spot_secondary_target {
                                st.pending_launch_scene = Some(Some(sec));
                            }
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                } else if in_veh.is_none() {
                    // Lucia walked out of the car -> client exits and follows her via native CPedGroup!
                    if !st.spot_walked_out {
                        st.spot_walked_out = true;
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                        st.client_exited_car_cmd_sent = false;
                        st.last_spot_group_check_ms = 0;
                        set_desired_objective(
                            &mut st,
                            Some(
                                "Lead the ~COLOR_MISSION_SIDE~client~s~ to the car hood, a wall, or any street spot and press ~INPUT_CONTEXT_Y~.",
                            ),
                        );
                        tracing::info!(
                            "intimacy[escort]: Lucia stepped out at secluded spot -> client exiting & following on foot"
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    // Keep client blip visible while walking around on foot so she never loses him.
                    st.desired_blip_pos = Some((cpos, "Client", false));

                    // Once client is on foot, scan real VISF context targets (Car Hood/Trunk/Truck Bed/Side, Wall, or indoor furniture).
                    if client_veh_now.is_none() {
                        let in_interior = get_interior_at_coords(ppos) != 0;
                        let ctx = furniture::scan_context_targets(
                            player,
                            st.client_ped,
                            ppos,
                            entity_yaw(player),
                            cpos,
                            in_interior,
                            None,
                            None,
                            now,
                        );
                        st.spot_primary_target = ctx.map(|(p, _)| p);
                        st.spot_secondary_target = ctx.and_then(|(_, s)| s);

                        if p_primary && d_client <= 6.5 {
                            // Launch matched Hood/Trunk/TruckBed/Side/Wall/Furniture target, or open public street scene (`None`).
                            st.walk_up_launch_ready = false;
                            st.pending_launch_scene = Some(st.spot_primary_target);
                        } else if p_cancel {
                            begin_cancelled_deal_inner(&mut st, now);
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                }
            }
        }
        SolicitPhase::InScene => {}
        SolicitPhase::PayoutAndDismiss => {
            // Wait ~1.8s after scene exit for outfit restoration to settle, then send client on his way.
            if st.pending_payout_usd == 0 && now.saturating_sub(st.client_entered_phase_ms) >= 1_800
            {
                release_client_inner(&mut st, true, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
        }
    }

    // 6) Compute desired labels for the shared Escort / Dance VISE prompts.
    // Only write prompt slots when `strip_club` is NOT currently owning them for indoor club actions.
    if !club_owns_prompts {
        let handed_back = st.was_club_owned;
        st.was_club_owned = false;
        let (want_p, want_s, want_c) = compute_desired_prompts(
            &st,
            ppos,
            in_veh,
            companion_active,
            paying_client_active,
            twerk_aim_held,
            crate::followup_lock_blocked(),
            indoors,
        );
        set_desired_prompts(&mut st, want_p, want_s, want_c);
        if handed_back {
            st.prompts_dirty = true;
        }
    } else {
        st.was_club_owned = true;
        // Clear cached labels so returning from club prompts always re-syncs cleanly.
        st.prompt_primary = None;
        st.prompt_secondary = None;
        st.prompt_cancel = None;
        st.prompts_dirty = false;
    }

    // Keep script & tid0 pumps alive whenever objective/blip/anim/client work is active.
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    if st.anim_req.is_some_and(|r| !r.dispatched && !r.dict_loaded)
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.pending_clear_player_ride_flags
        || st.pending_release_model_req
        || st.prompts_dirty
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
    {
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn can_start_street_twerk(st: &EscortState, indoors: bool) -> bool {
    !indoors && st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle
}

fn cycle_solo_outfit(st: &mut EscortState, player: usize) {
    if undress::outfit_transition_busy(player) {
        tracing::info!(
            "intimacy[outfit]: ignored transition request while clothing request is pending ped={player:#x}"
        );
        return;
    }
    let previous = st.solo_outfit;
    st.solo_outfit = match st.solo_outfit {
        SoloOutfitStage::Clothed => SoloOutfitStage::TopOff,
        SoloOutfitStage::TopOff => SoloOutfitStage::FullNude,
        SoloOutfitStage::FullNude => SoloOutfitStage::Clothed,
    };
    // First strip is the entry point of the three-state cycle: capture the current Modmee outfit
    // before any REQ_ADD happens; intermediate TopOff <-> FullNude switches keep that baseline.
    if previous == SoloOutfitStage::Clothed && st.solo_outfit != SoloOutfitStage::Clothed {
        crate::outfit_scope::enter(player, crate::outfit_scope::OutfitScopeKind::SoloCycle);
    }
    match st.solo_outfit {
        SoloOutfitStage::Clothed => {
            undress::clear_strip_target(player);
            if crate::strip_club::is_on_shift() {
                crate::strip_club::reapply_shift_outfit(player);
                undress::request_toast("OUTFIT", "Stage outfit restored", 2.0);
            } else {
                undress::request_restore_all();
                undress::request_toast("OUTFIT", "Outfit restored", 2.0);
            }
            crate::outfit_scope::exit(player, crate::outfit_scope::OutfitScopeKind::SoloCycle);
        }
        SoloOutfitStage::TopOff => {
            undress::request_strip(player, StripLevel::Top, true);
            undress::request_toast("OUTFIT", "Top removed", 2.0);
        }
        SoloOutfitStage::FullNude => {
            undress::request_strip(player, StripLevel::Full, true);
            undress::request_toast("OUTFIT", "Full nude", 2.0);
        }
    }
    tracing::info!(
        "intimacy[outfit]: solo cycle ped={player:#x} {:?} -> {:?}",
        previous,
        st.solo_outfit
    );
}

fn solo_outfit_action_label(stage: SoloOutfitStage) -> &'static str {
    match stage {
        SoloOutfitStage::Clothed => "Strip Top",
        SoloOutfitStage::TopOff => "Strip Naked",
        SoloOutfitStage::FullNude => "Put Outfit Back On",
    }
}

fn street_followup_blocked(st: &EscortState, lock_blocked: bool) -> bool {
    lock_blocked
        && st.dance_mode == DanceMode::None
        && st.solicit != SolicitPhase::Idle
}

fn pole_entry_pressed(primary: bool, secondary: bool, paying_client_active: bool) -> bool {
    if paying_client_active {
        primary
    } else {
        secondary
    }
}

fn compute_desired_prompts(
    st: &EscortState,
    ppos: Vec3,
    in_veh: Option<usize>,
    companion_active: bool,
    paying_client_active: bool,
    twerk_aim_held: bool,
    lock_blocked: bool,
    indoors: bool,
) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
    if street_followup_blocked(st, lock_blocked) {
        return (None, None, None);
    }
    if companion_active {
        if !paying_client_active {
            return (None, None, None);
        }
        return match st.dance_mode {
            DanceMode::Pole { .. } => (
                Some("Next Pole Move"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Stop Dancing"),
            ),
            DanceMode::StreetTwerk => (
                Some("Next Dance Style"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Finish Show"),
            ),
            DanceMode::None if in_veh.is_none() && st.nearby_pole.is_some() => {
                (Some("Dance on Pole for Client"), None, None)
            }
            _ => (None, None, None),
        };
    }
    match st.solicit {
        SolicitPhase::ClientWaiting => {
            let near_client = st.client_ped != 0
            && local_player_ped().is_some_and(|player| {
                client_ready_for_negotiation(player, st.client_ped)
            });
            if in_veh.is_none() && near_client {
                return (Some("Negotiate with Client"), Some("Wave Client Off"), None);
            }
        }
        SolicitPhase::FollowToCar => {
            let return_for_cancel = st.deal_cancelled;
            if in_veh.is_none()
                && st.client_veh != 0
                && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 5.5)
            {
                return (
                    (!return_for_cancel).then_some("Get In Passenger Seat"),
                    Some("Cancel Deal"),
                    None,
                );
            }
            if in_veh.is_none() && !return_for_cancel {
                return (None, Some("Cancel Deal"), None);
            }
            if in_veh.is_none() && return_for_cancel {
                return (None, None, None);
            }
            return (None, None, None);
        }
        SolicitPhase::DrivingToSpot => {
            if in_veh == Some(st.client_veh) && !st.park_early_requested {
                return (None, Some("Tell Client to Park Here"), None);
            }
            return (None, None, None);
        }
        SolicitPhase::AtSecludedSpot => {
            if in_veh == Some(st.client_veh)
                && st.client_ped != 0
                && ped_current_vehicle(st.client_ped) == Some(st.client_veh)
            {
                // Inside parked car: keep `[Y / F]` completely free so Lucia can step out normally!
                let sec_label = match st.spot_secondary_target.map(|t| t.kind) {
                    Some(FurnitureKind::TruckBed) => Some("Truck Bed with Client"),
                    Some(FurnitureKind::CarRear) => Some("Backseat with Client"),
                    _ => None,
                };
                return (None, Some("Front Seat with Client"), sec_label);
            }
            if in_veh.is_none()
                && st.client_ped != 0
                && ped_current_vehicle(st.client_ped).is_none()
                && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 6.5)
            {
                let prim_label = match st.spot_primary_target.map(|t| t.kind) {
                    Some(FurnitureKind::CarHood) => "Use Car Hood with Client",
                    Some(FurnitureKind::CarTrunk) => "Use Car Trunk with Client",
                    Some(FurnitureKind::TruckBed) => "Use Truck Bed with Client",
                    Some(FurnitureKind::CarSide) => "Use Car Side with Client",
                    Some(FurnitureKind::Wall) => "Use Wall with Client",
                    Some(FurnitureKind::Bed) => "Use Bed with Client",
                    Some(FurnitureKind::Couch) => "Use Couch with Client",
                    Some(FurnitureKind::Chair) => "Use Chair with Client",
                    Some(FurnitureKind::Table) => "Use Table with Client",
                    Some(FurnitureKind::Counter) => "Use Counter with Client",
                    _ => "Start with Client",
                };
                return (Some(prim_label), None, Some("Cancel & Send Client Away"));
            }
            return (None, None, None);
        }
        SolicitPhase::Negotiating
        | SolicitPhase::ClientReactingToCancel
        | SolicitPhase::ClientAttacking
        | SolicitPhase::Parking
        | SolicitPhase::InScene
        | SolicitPhase::PayoutAndDismiss => {
            return (None, None, None);
        }
        SolicitPhase::Idle
        | SolicitPhase::Soliciting
        | SolicitPhase::SpawningClient
        | SolicitPhase::ClientApproaching
        | SolicitPhase::ClientWalkingToPlayer => {}
    }

    match st.dance_mode {
        DanceMode::Pole { .. } => (
            Some("Next Pole Move"),
            Some(solo_outfit_action_label(st.solo_outfit)),
            Some("Stop Dancing"),
        ),
        DanceMode::StreetTwerk | DanceMode::Nine1NineStage => (
            Some("Next Twerk Style"),
            Some(solo_outfit_action_label(st.solo_outfit)),
            Some("Stop Twerking"),
        ),
        DanceMode::None => {
            if in_veh.is_none() && st.nearby_pole.is_some() {
                (None, Some("Dance on Pole"), None)
            } else if in_veh.is_none() && twerk_aim_held && !indoors {
                (
                    Some("Start Street Twerk"),
                    None,
                    Some(solo_outfit_action_label(st.solo_outfit)),
                )
            } else {
                (None, None, None)
            }
        }
    }
}

// ============================================================================
// Script-Thread Pump (Runs Inside `undress::pump_under_natives_lock` Under `RVA_NATIVES_LOCK`)
// ============================================================================

/// Executes all the Xbox title script-thread operations (anim dict streaming, `TASK_SCRIPTED_ANIMATION`,
/// `TASK_VEHICLE_*`, `CInventory::AddItemAutoResolve`, `CBlipManager`, `uiObjectivesDataProvider`,
/// and `CUiPrompt` updates). Caller MUST hold `RVA_NATIVES_LOCK`.
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let (orbit_dyaw, orbit_dpitch, orbit_ddist) = take_pole_cam_orbit_input();
    let Ok(mut st) = STATE.lock() else {
        return;
    };

    unsafe { validate_walk_up_locked(&mut st, now_ms) };

    // 1) Sync native `CUiPrompt` slots [6..9] (only if `strip_club` does not currently own them)
    if st.prompts_dirty && !crate::strip_club::owns_escort_prompts() {
        if crate::prompt::set_escort_prompts(
            st.prompt_primary,
            st.prompt_secondary,
            st.prompt_cancel,
        ) {
            st.prompts_dirty = false;
        } else {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    // 2) Sync native bottom-center mission objective bar (`uiObjectivesDataProvider`)
    match st.desired_objective.as_deref() {
        Some(text) => {
            let changed = text != st.last_objective_sent;
            let refresh = now_ms.saturating_sub(st.last_objective_ms) >= 45_000;
            if changed || refresh {
                if set_native_objective_text(text, 90_000) {
                    st.last_objective_sent = text.to_owned();
                    st.last_objective_ms = now_ms;
                }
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

    // 3) Sync native companion map blip & GPS route (100% identical to live-verified `bootycall.rs`!)
    match st.desired_blip_pos {
        Some((pos, label, want_route)) => {
            if st.blip_handle == 0 {
                let sprite = joaat32("blip_ambient_partner");
                let id = unsafe {
                    create_native_blip_at_coords_locked(pos, BLIP_STYLE_OBJECTIVE, sprite, label)
                };
                if id != 0 {
                    st.blip_handle = id;
                    st.last_blip_update_ms = now_ms;
                    if want_route {
                        unsafe {
                            add_native_blip_modifier_locked(id, BLIP_MODIFIER_GPS_WAYPOINT);
                            set_native_gps_blip_locked(id);
                            set_native_blip_route_locked(id);
                        }
                        st.blip_wants_route = true;
                    }
                    tracing::info!(
                        "intimacy[escort]: created native companion blip_id={id} label='{label}' route={want_route} pos=({:.1},{:.1},{:.1})",
                        pos.x,
                        pos.y,
                        pos.z
                    );
                }
            } else if now_ms.saturating_sub(st.last_blip_update_ms) >= 250 {
                st.last_blip_update_ms = now_ms;
                unsafe { set_native_blip_coords_locked(st.blip_handle, pos) };
                if want_route && !st.blip_wants_route {
                    unsafe {
                        add_native_blip_modifier_locked(st.blip_handle, BLIP_MODIFIER_GPS_WAYPOINT);
                        set_native_gps_blip_locked(st.blip_handle);
                        set_native_blip_route_locked(st.blip_handle);
                    }
                    st.blip_wants_route = true;
                }
            }
        }
        None => {
            if st.blip_handle != 0 {
                let id = st.blip_handle;
                st.blip_handle = 0;
                st.blip_wants_route = false;
                unsafe {
                    clear_native_blip_route_locked();
                    set_native_gps_blip_locked(0);
                    remove_native_blip_locked(id);
                }
            }
        }
    }

    // 3b) Release any retired model streaming request cleanly on script thread
    if st.pending_release_model_req {
        st.pending_release_model_req = false;
        if let Some(ref mut req) = st.spawn_model_req {
            unsafe { req.release_locked() };
        }
        st.spawn_model_req = None;
    }

    // 3c) Persistent `POPTYPE_MISSION` companion client spawner (`bootycall.rs` pipeline + `SET_PED_INTO_VEHICLE`)
    if st.solicit == SolicitPhase::SpawningClient && st.spawn_target_veh != 0 {
        let target_veh = st.spawn_target_veh;
        if !is_vehicle_live(target_veh) {
            st.spawn_target_veh = 0;
            st.solicit = SolicitPhase::Soliciting;
            st.client_entered_phase_ms = now_ms;
            st.client_on_foot_hold_until_ms = 0;
        } else {
            let arch = STREET_CLIENT_ROSTER[st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
            let model_idx_opt = st
                .spawn_model_req
                .as_mut()
                .and_then(|req| unsafe { req.poll_ready_locked(arch.model_key) });
            if let Some(model_idx) = model_idx_opt {
                let mut look_ready = false;
                if !st.spawn_look_checked {
                    st.spawn_look_checked = true;
                    let look = find_model_look_by_outfit(model_idx, arch.outfit_id)
                        .or_else(|| default_model_look(model_idx, 0));
                    st.spawn_look12 = look;
                    if let Some(l) = look {
                        if has_look_loaded(model_idx, &l) {
                            look_ready = true;
                        } else {
                            // Actively stream the exact look on the frame-boundary hook. A
                            // residency-only check never loads it, so `CreatePedDirect` fell back
                            // to an unloaded stock look (`mode=0x06`) and spawned an invisible ped.
                            st.spawn_look_request_id =
                                undress::request_load_look(model_idx, l);
                            st.spawn_look_wait_ms = 0;
                        }
                    } else {
                        look_ready = true;
                    }
                } else if let Some(l) = st.spawn_look12 {
                    if st.spawn_look_wait_ms == 0 {
                        if let Some((resolved, loaded_now)) =
                            undress::take_preloaded_look(st.spawn_look_request_id)
                        {
                            st.spawn_look12 = Some(resolved);
                            if loaded_now {
                                look_ready = true;
                            } else {
                                st.spawn_look_wait_ms = now_ms.max(1);
                            }
                        }
                    } else if has_look_loaded(model_idx, &l) {
                        look_ready = true;
                    } else if now_ms.saturating_sub(st.spawn_look_wait_ms) >= 4_000 {
                        tracing::warn!(
                            "intimacy[escort]: exact look {:#010x} remained unloaded for 4s on model_idx={model_idx}; using native stock look",
                            u32::from_le_bytes([l[0], l[1], l[2], l[3]])
                        );
                        st.spawn_look12 = None;
                        look_ready = true;
                    }
                } else {
                    look_ready = true;
                }

                if look_ready {
                    if let Some(vpos) = entity_world_pos(target_veh) {
                        let vyaw = entity_yaw(target_veh);
                        let spawn_pt = Vec3::new(vpos.x, vpos.y, vpos.z + 0.5);
                        if let Some(ped) = unsafe {
                            spawn_world_ped_stock_locked(model_idx, spawn_pt, vyaw, st.spawn_look12)
                        } {
                            let unlocked = unsafe { unlock_vehicle_doors_locked(target_veh) };
                            let mut seated =
                                unsafe { set_ped_into_vehicle_locked(ped, target_veh, -1) };
                            if !seated {
                                seated = ped_current_vehicle(ped) == Some(target_veh)
                                    || unsafe {
                                        task_enter_vehicle_locked(
                                            ped,
                                            target_veh,
                                            8_000,
                                            -1,
                                            1.0,
                                            0x1000,
                                        )
                                    };
                            }
                            if !seated {
                                // A ped left standing outside the car can never drive to the
                                // curb or be recognized as the client -> decline this car.
                                unsafe { queue_destroy_entity_locked(ped) };
                                st.declined_vehs
                                    .push((target_veh, now_ms.saturating_add(12_000)));
                                st.spawn_target_veh = 0;
                                st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                                st.solicit = SolicitPhase::Soliciting;
                                st.client_entered_phase_ms = now_ms;
                                tracing::warn!(
                                    "intimacy[escort]: spawned companion '{}' could not enter veh={target_veh:#x} -> declining car and rescanning",
                                    arch.name
                                );
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                                return;
                            }
                            let (rb, ra, blk) =
                                unsafe { configure_escort_client_ped_locked(ped, true) };
                            unsafe {
                                // Clear any stale module-15 hide bit left on a recycled CPed slot
                                // (e.g. a previously stashed club dancer) so the client renders.
                                set_ped_visible_locked(ped, true);
                                let _ = set_ped_config_flag_locked(ped, 180, false);
                            }
                            undress::set_protected_escort_entities(ped, target_veh);
                            undress::register_ped_male_nude_profile(ped, arch.nude_profile);
                            undress::request_preload_male_files(ped);

                            let ppos = local_player_ped()
                                .and_then(entity_world_pos)
                                .unwrap_or(vpos);
                            bind_street_client(
                                &mut st,
                                local_player_ped().unwrap_or(0),
                                ped,
                                target_veh,
                            );
                            st.client_configured = true;
                            st.client_exited_car_cmd_sent = false;
                            st.pending_player_board_car = false;
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.pullup_pos = compute_curb_pullup(ppos, vpos);
                            st.solicit = SolicitPhase::ClientApproaching;
                            st.client_entered_phase_ms = now_ms;
                            st.last_client_diag_ms = 0;
                            st.last_drive_cmd_ms = 0;
                            st.last_car_pos = vpos;
                            st.last_car_check_ms = now_ms;
                            st.car_still_since_ms = 0;
                            st.desired_blip_pos = Some((vpos, "Client", false));
                            set_desired_objective(
                                &mut st,
                                Some(
                                    "A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over.",
                                ),
                            );
                            undress::request_toast(
                                "CLIENT APPROACHING",
                                &bbc_mods::i18n::translate_owned(&format!(
                                    "{} spotted you and is pulling up!",
                                    arch.name
                                )),
                                3.5,
                            );
                            tracing::info!(
                                "intimacy[escort]: spawned persistent companion '{}' ped={ped:#x} into veh={target_veh:#x} dist={:.1}m unlocked={unlocked} seated={seated} rel={rb:#x}->{ra:#x} blk={blk}",
                                arch.name,
                                ppos.dist_2d(vpos)
                            );
                        } else {
                            tracing::warn!(
                                "intimacy[escort]: spawn_world_ped_stock_locked failed for '{}' (model_idx={model_idx}) -> resuming Soliciting",
                                arch.name
                            );
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.solicit = SolicitPhase::Soliciting;
                            st.client_entered_phase_ms = now_ms;
                        }
                    }
                }
            }
        }
    }

    // 4) Player `aiTaskTree` / transform operations (`STOP_ANIM_TASK`, `CLEAR_PED_TASKS`,
    //    `CLEAR_PED_TASKS_IMMEDIATELY`, `TASK_SCRIPTED_ANIMATION`, pole dismount `SET_ENTITY_COORDS`)
    //    are executed exclusively at the main-thread `scrThread::UpdateAll` (`tid == 0`) barrier in
    //    `pump_tid0_locked` where zero parallel ped-task worker threads are running and `STATE` is
    //    never held across engine calls. Arm `HAS_TID0_WORK` here if any are pending.
    if st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
    {
        HAS_TID0_WORK.store(true, Ordering::Release);
    }

    // 4b) Debounced live nudge re-anchor for native pole dancing (`RB + Sticks` / `RB + L3`).
    if st.pending_pole_renudge_at_ms != 0 && now_ms >= st.pending_pole_renudge_at_ms {
        st.pending_pole_renudge_at_ms = 0;
        if matches!(st.dance_mode, DanceMode::Pole { .. })
            && !st.anim_req.is_some_and(|r| !r.dispatched)
        {
            queue_move_anim(&mut st, now_ms);
        }
    }

    // 4c) Native `camScriptDirector` Third-Person Pole Orbit Camera (`DEFAULT_SCRIPTED_CAMERA`).
    // Runs natively on the script thread so `camFollowPedCamera` + `camCollision` never slam into
    // low nightclub stage canopies or brass poles AND never trigger near-camera ped alpha fade/flashing.
    let want_pole_cam = if let DanceMode::Pole {
        pole_pos, floor_z, ..
    } = st.dance_mode
    {
        if is_first_person_view_active() {
            None
        } else {
            local_player_ped()
                .filter(|&p| ped_current_vehicle(p).is_none())
                .map(|player| (player, pole_pos, floor_z))
        }
    } else {
        None
    };
    if let Some((player, pole_pos, floor_z)) = want_pole_cam {
        let ppos = entity_world_pos(player).unwrap_or(pole_pos);
        let body = entity_bone_world_pos(player, joaat32("SKEL_Spine2"))
            .or_else(|| entity_bone_world_pos(player, joaat32("SKEL_Pelvis")))
            .unwrap_or(Vec3::new(ppos.x, ppos.y, floor_z + 1.0));
        let target_focus = Vec3::new(
            pole_pos.x + (body.x - pole_pos.x) * 0.40,
            pole_pos.y + (body.y - pole_pos.y) * 0.40,
            body.z.clamp(floor_z + 0.50, floor_z + 2.35),
        );
        let is_club = crate::strip_club::is_on_shift()
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES
                .iter()
                .any(|sp| pole_pos.dist_2d(*sp) < 25.0);
        if !st.pole_cam_initialized {
            let default_dist = if is_club { 1.80 } else { 1.65 };
            let mut init_yaw = 0.0f32;
            let mut init_pitch = 0.08f32;
            let mut init_dist = default_dist;
            let mut init_fov = 45.0f32;
            if let Some((gpos, gfwd, gfov)) = gameplay_cam_frame() {
                let dx = gpos.x - target_focus.x;
                let dy = gpos.y - target_focus.y;
                let dz = gpos.z - target_focus.z;
                let hdist = dx.hypot(dy);
                if hdist > 0.25 && hdist < 10.0 {
                    init_yaw = dx.atan2(dy);
                    init_pitch = (dz / hdist.max(0.25)).atan().clamp(-0.35, 0.55);
                    init_dist = gpos.dist(target_focus).clamp(1.55, 1.95);
                } else if gfwd.x.hypot(gfwd.y) > 0.05 {
                    init_yaw = (-gfwd.x).atan2(-gfwd.y);
                }
                if gfov.is_finite() && gfov >= 35.0 && gfov <= 65.0 {
                    init_fov = gfov.clamp(44.0, 48.0);
                }
            }
            st.pole_cam_yaw = init_yaw;
            st.pole_cam_pitch = init_pitch;
            st.pole_cam_dist = init_dist;
            st.pole_cam_fov = init_fov;
            st.pole_cam_smooth_focus = target_focus;
            st.pole_cam_smooth_dist = init_dist;
            st.pole_cam_wall_dist = init_dist;
            st.pole_cam_ceiling_z = floor_z + 4.80;
            st.pole_cam_last_probe_ms = 0;
            st.pole_cam_delta_yaw = 0.0;
            st.pole_cam_delta_pitch = 0.0;
            st.pole_cam_delta_dist = 0.0;
            st.pole_cam_initialized = true;
        }

        // Feed the frame-thread orbit spool into this tick's camera pose. Done here (after
        // the one-shot init block) so no input frame is lost to `STATE` lock contention.
        st.pole_cam_delta_yaw += orbit_dyaw;
        st.pole_cam_delta_pitch += orbit_dpitch;
        st.pole_cam_delta_dist += orbit_ddist;
        st.pole_cam_yaw += st.pole_cam_delta_yaw;
        st.pole_cam_pitch = (st.pole_cam_pitch + st.pole_cam_delta_pitch).clamp(-0.42, 0.68);
        st.pole_cam_dist = (st.pole_cam_dist + st.pole_cam_delta_dist).clamp(1.20, 2.35);
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;

        // Smoothly track Lucia's spine/torso focus as she climbs up and slides down the pole.
        if st.pole_cam_smooth_focus.dist(target_focus) > 3.5 {
            st.pole_cam_smooth_focus = target_focus;
        } else {
            let f = st.pole_cam_smooth_focus;
            st.pole_cam_smooth_focus = Vec3::new(
                f.x + (target_focus.x - f.x) * 0.22,
                f.y + (target_focus.y - f.y) * 0.22,
                f.z + (target_focus.z - f.z) * 0.16,
            );
        }

        if st.pole_cam_last_probe_ms == 0 || now_ms.saturating_sub(st.pole_cam_last_probe_ms) >= 100
        {
            st.pole_cam_last_probe_ms = now_ms;
            let back_xy = Vec3::new(st.pole_cam_yaw.sin(), st.pole_cam_yaw.cos(), 0.0);
            let (ceil_z, wall_d) = probe_pole_cam_clearance(
                pole_pos,
                floor_z,
                st.pole_cam_smooth_focus,
                back_xy,
                st.pole_cam_dist,
            );
            st.pole_cam_ceiling_z = ceil_z;
            st.pole_cam_wall_dist = wall_d;
        }
        let target_dist = st
            .pole_cam_wall_dist
            .min(st.pole_cam_dist)
            .clamp(1.15, 2.35);
        st.pole_cam_smooth_dist += (target_dist - st.pole_cam_smooth_dist) * 0.18;

        let cam_pos = compute_pole_script_cam_pose(
            st.pole_cam_smooth_focus,
            floor_z,
            st.pole_cam_ceiling_z,
            st.pole_cam_yaw,
            st.pole_cam_pitch,
            st.pole_cam_smooth_dist,
        );

        let mut newly_created = false;
        if st.pole_cam_id < 0 || !unsafe { script_cam_exists_locked(st.pole_cam_id) } {
            let id = unsafe { script_cam_create_locked() };
            if id >= 0 {
                st.pole_cam_id = id;
                newly_created = true;
            }
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_configure_locked(
                    st.pole_cam_id,
                    cam_pos,
                    st.pole_cam_smooth_focus,
                    st.pole_cam_fov,
                    0.08,
                );
            }
            if !st.pole_cam_rendering || newly_created {
                unsafe {
                    script_cam_set_active_locked(st.pole_cam_id, true);
                    script_cam_render_locked(true, true, 250);
                }
                st.pole_cam_rendering = true;
                POLE_CAM_ACTIVE.store(true, Ordering::Release);
                tracing::info!(
                    "intimacy[pole-cam]: activated native DEFAULT_SCRIPTED_CAMERA id={} dist={:.2}m fov={:.1} ceil_z={:.2} club={}",
                    st.pole_cam_id,
                    st.pole_cam_smooth_dist,
                    st.pole_cam_fov,
                    st.pole_cam_ceiling_z,
                    is_club
                );
            }
        }
    } else if st.pole_cam_id >= 0 || st.pole_cam_rendering {
        POLE_CAM_ACTIVE.store(false, Ordering::Release);
        if st.pole_cam_rendering {
            unsafe { script_cam_render_locked(false, true, 250) };
            st.pole_cam_rendering = false;
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_set_active_locked(st.pole_cam_id, false);
                script_cam_destroy_locked(st.pole_cam_id);
            }
            tracing::info!(
                "intimacy[pole-cam]: released native DEFAULT_SCRIPTED_CAMERA id={}",
                st.pole_cam_id
            );
            st.pole_cam_id = -1;
        }
        st.pole_cam_initialized = false;
    }

    // 5) Stream native anim dicts under live `scriptHandler` (`TLS + 0x1478 != 0`).
    //    Once loaded (`req.dict_loaded = true`), `pump_tid0_locked` dispatches
    //    `TASK_SCRIPTED_ANIMATION` safely at the `scrThread::UpdateAll` (`tid == 0`) barrier.
    if let Some(mut req) = st.anim_req {
        // Pre-stream the next few authored clips while the current clip plays. Dictionaries are
        // never removed by the dance engine, so warming them once removes both the 1-frame
        // streaming gap at step boundaries and synchronous load hitches on family switches.
        if req.dispatched && unsafe { has_current_script_handler_locked() } {
            prefetch_upcoming_dicts_locked(&mut st, now_ms);
        }
        if !req.dispatched && !req.dict_loaded {
            let mut advance_to_next = false;
            if unsafe { has_current_script_handler_locked() } {
                if !req.dict_requested {
                    if !unsafe { does_anim_dict_exist_locked(req.dict_hash) } {
                        tracing::warn!(
                            "intimacy[dance]: anim dict '{}' ({:#010x}) not found in fwAnimManager — skipping to next move",
                            req.dict_name,
                            req.dict_hash
                        );
                        advance_to_next = true;
                    } else {
                        unsafe { request_anim_dict_locked(req.dict_hash) };
                        req.dict_requested = true;
                        req.requested_ms = now_ms;
                    }
                } else if unsafe { has_anim_dict_loaded_locked(req.dict_hash) } {
                    let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                    if clip_ptr == 0 {
                        tracing::warn!(
                            "intimacy[dance]: clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                            req.clip_name,
                            req.clip_hash,
                            req.dict_name
                        );
                        advance_to_next = true;
                    } else {
                        req.dict_loaded = true;
                        HAS_TID0_WORK.store(true, Ordering::Release);
                    }
                } else if now_ms.saturating_sub(req.requested_ms) >= 2_500 {
                    tracing::warn!(
                        "intimacy[dance]: timed out streaming dict '{}' — skipping to next move",
                        req.dict_name
                    );
                    advance_to_next = true;
                }
            }
            if advance_to_next {
                advance_after_bad_move(&mut st, now_ms, req.attempts_remaining.saturating_sub(1));
            } else {
                st.anim_req = Some(req);
            }
        } else if req.dispatched && now_ms.saturating_sub(req.dispatched_ms) >= 500 {
            let elapsed = now_ms.saturating_sub(req.dispatched_ms);
            if let Some(seq) = dance_sequence_for_mode(st.dance_mode, st.move_idx) {
                if let Some(step) = seq.steps.get(st.seq_step % seq.steps.len().max(1)) {
                    let task_finished = !step.looping && local_player_ped().is_some_and(|player| {
                        !unsafe { is_script_task_active_locked(player, TASK_ID_SCRIPTED_ANIM) }
                    });
                    // Authored `_trans_` clips can be 10..30s long: `hold_ms` is only a loop-step
                    // duration, never a cut-off for a native transition. Most routines use 2..6s
                    // holds, while Big Stage steps carry their full authored 6.57..26.33s duration.
                    // Advance transitions when their scripted task finishes (60s safety cap),
                    // otherwise looping steps advance on `hold_ms`.
                    let limit_ms = if step.looping { req.hold_ms } else { 60_000 };
                    if elapsed >= limit_ms || task_finished {
                        advance_sequence_step(&mut st, now_ms, task_finished, limit_ms);
                    }
                }
            } else if !req.looping && matches!(st.dance_mode, DanceMode::Pole { .. }) {
                if let Some(player) = local_player_ped() {
                    if !unsafe { is_script_task_active_locked(player, TASK_ID_SCRIPTED_ANIM) } {
                        let next_idx = (st.move_idx + 1) % pole_bank_len();
                        tracing::info!(
                            "intimacy[pole]: non-looping move '{}' finished -> auto-advancing to '{}'",
                            req.label,
                            pole_move_label(next_idx)
                        );
                        st.move_idx = next_idx;
                        queue_move_anim(&mut st, now_ms);
                    }
                }
            }
        }
    }

    // 7) Real Persisted Cash Payout (`CInventory::AddItemAutoResolve` + deferred native HUD refresh!)
    if st.pending_payout_usd > 0 {
        let amt = st.pending_payout_usd;
        st.pending_payout_usd = 0;
        let res = unsafe { add_player_cash_locked(amt) };
        play_text_alert_sound();
        if let Some(r) = res {
            st.pending_cash_verify = Some(PendingEscortCashVerify {
                before: r.before,
                added_usd: amt,
                op_id: r.op_id,
                verify_at_ms: now_ms.saturating_add(450),
            });
            let display_bal = if r.before.is_sp_inv {
                r.after_immediate.sp_96f2.max(r.before.sp_96f2 + amt as i64)
            } else {
                r.after_immediate.total.max(r.before.total + amt as i64)
            };
            undress::request_toast(
                "ESCORT PAYOUT",
                &bbc_mods::i18n::translate("Client paid you +${amount} (Cash: ${balance})")
                    .replace("{amount}", &amt.to_string())
                    .replace("{balance}", &display_bal.to_string()),
                4.5,
            );
        } else {
            tracing::warn!("intimacy[escort]: add_player_cash_locked(+${amt}) returned None");
        }
    }

    // 7a) Deferred post-commit cash verification & native HUD cash refresh (~450ms after async
    //     `CInventory::AddItemAutoResolve`, matching `bootycall.rs` so the top-right cash counter
    //     updates once the transaction commits and logs the verified delta).
    if let Some(pv) = st.pending_cash_verify {
        if now_ms >= pv.verify_at_ms {
            st.pending_cash_verify = None;
            if local_player_ped().is_some_and(is_ped_live) {
                unsafe { refresh_native_hud_cash_locked() };
                if let Some(after) = unsafe { snapshot_player_cash_locked() } {
                    let d_wallet = after.sp_96f2 - pv.before.sp_96f2;
                    let d_total = after.total - pv.before.total;
                    tracing::info!(
                        "intimacy[cash]: verified escort payout (+${}, op_id=0x{:08X}): Wallet {} -> {} (delta={:+}), total {} -> {} (delta={:+}) is_sp={}",
                        pv.added_usd,
                        pv.op_id,
                        pv.before.sp_96f2,
                        after.sp_96f2,
                        d_wallet,
                        pv.before.total,
                        after.total,
                        d_total,
                        after.is_sp_inv,
                    );
                }
            }
        }
    }

    // 7b) Clear Taxi/RydeMe player passenger-ride config flags on release/abort so Lucia's normal
    //     vehicle entry/stealing behavior is 100% restored after the escort ride ends.
    if st.pending_clear_player_ride_flags {
        st.pending_clear_player_ride_flags = false;
        if let Some(player) = local_player_ped() {
            unsafe {
                let _ = set_ped_config_flag_locked(player, 539, false);
                let _ = set_ped_passenger_opt_locked(player, 3, false, 1);
            }
        }
    }

    // 8) Dismiss released client cleanly (restore vehicle locks/exclusive-driver, then cruise away)
    if let Some((ped, veh, queued_ms, mut clear_combat, mut last_enter_cmd_ms)) =
        st.pending_dismiss_client
    {
        let mut complete = !is_ped_live(ped) || is_ped_dead_or_dying(ped);
        if veh != 0 && is_vehicle_live(veh) {
            unsafe {
                let _ = set_vehicle_lock_flag_locked(veh, 44, false);
                let _ = set_vehicle_exclusive_driver_locked(veh, None, 0);
                let _ = set_vehicle_individual_door_lock_locked(veh, 0, 1);
                let _ = set_vehicle_individual_door_lock_locked(veh, 1, 1);
            }
        }
        if !complete {
            unsafe {
                let _ = remove_ped_from_group_locked(ped);
                let _ = set_ped_config_flag_locked(ped, 180, false);
            }
            if clear_combat {
                unsafe {
                    let _ = clear_ped_tasks_primary_locked(ped, true, true, true, true);
                }
                clear_combat = false;
                tracing::info!(
                    "intimacy[escort]: cancelled attack task before dismissing client ped={ped:#x}"
                );
            }
            if veh != 0 && is_vehicle_live(veh) {
                let (driver, _) = find_vehicle_front_occupants(veh);
                if ped_current_vehicle(ped) == Some(veh) {
                    if driver == Some(ped) {
                        unsafe {
                            let _ = clear_ped_tasks_real_locked(ped);
                            task_vehicle_drive_wander_locked(ped, veh, 15.0, DRIVING_MODE_TAXI);
                        }
                    } else {
                        let ok = unsafe { task_leave_vehicle_locked(ped, veh, 0) };
                        tracing::info!(
                            "intimacy[escort]: dismissed passenger leaving vehicle ped={ped:#x} veh={veh:#x} exit_requested={ok}"
                        );
                    }
                    complete = true;
                } else if driver.is_some_and(|occupant| occupant != ped) {
                    let ok = unsafe {
                        task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0)
                    };
                    tracing::info!(
                        "intimacy[escort]: dismissed client without reclaiming occupied driver seat ped={ped:#x} veh={veh:#x} wander_requested={ok}"
                    );
                    complete = true;
                } else {
                    let entering = matches!(
                        unsafe { get_script_task_status_locked(ped, TASK_ID_ENTER_VEHICLE) },
                        0 | 1
                    );
                    let d_to_vehicle = entity_world_pos(ped)
                        .zip(entity_world_pos(veh))
                        .map(|(p, v)| p.dist_2d(v));
                    if !entering && let Some(distance) = d_to_vehicle {
                        if distance > 4.5
                            && (last_enter_cmd_ms == 0
                                || now_ms.saturating_sub(last_enter_cmd_ms) >= 1_500)
                        {
                            last_enter_cmd_ms = now_ms;
                            let vehicle_pos = entity_world_pos(veh).unwrap();
                            let client_pos = entity_world_pos(ped).unwrap();
                            let delta = client_pos.sub(vehicle_pos);
                            let len = delta.x.hypot(delta.y);
                            let target = if len > 0.1 {
                                vehicle_pos.add(Vec3::new(
                                    delta.x * (2.4 / len),
                                    delta.y * (2.4 / len),
                                    0.0,
                                ))
                            } else {
                                vehicle_pos
                            };
                            let ok = unsafe {
                                task_follow_nav_mesh_to_coord_locked(
                                    ped,
                                    target,
                                    0.8,
                                    -1,
                                    1.0,
                                    entity_yaw(veh),
                                )
                            };
                            tracing::info!(
                                "intimacy[escort]: dismissed client walking to original vehicle ped={ped:#x} veh={veh:#x} distance={distance:.1}m ok={ok}"
                            );
                        } else if distance <= 4.5
                            && (last_enter_cmd_ms == 0
                                || now_ms.saturating_sub(last_enter_cmd_ms) >= 5_000)
                        {
                            last_enter_cmd_ms = now_ms;
                            let ok = unsafe {
                                let _ = clear_ped_tasks_primary_locked(ped, true, true, true, true);
                                let _ = set_ped_blocking_non_temp_events_locked(ped, true);
                                task_enter_vehicle_locked(ped, veh, 20_000, -1, 1.0, 0x1000)
                            };
                            tracing::info!(
                                "intimacy[escort]: dismissed client entering original vehicle ped={ped:#x} veh={veh:#x} distance={distance:.1}m ok={ok}"
                            );
                        }
                    }
                    if now_ms.saturating_sub(queued_ms) >= 20_000 {
                        unsafe {
                            task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                        }
                        complete = true;
                        tracing::warn!(
                            "intimacy[escort]: dismissed client did not re-enter vehicle within 20s; restored ambient wander ped={ped:#x}"
                        );
                    }
                }
            } else {
                unsafe {
                    task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                }
                complete = true;
            }
        }
        if complete && is_ped_live(ped) {
            if !unsafe { set_ped_blocking_non_temp_events_locked(ped, false) } {
                tracing::warn!("intimacy[escort]: could not restore ambient events for dismissed client ped={ped:#x}");
            }
        }
        st.pending_dismiss_client = if complete {
            None
        } else {
            Some((ped, veh, queued_ms, clear_combat, last_enter_cmd_ms))
        };
    }

    // 9) Active Street Client AI Commands (`ClientApproaching`, `ClientWaiting`, `FollowToCar`, `DrivingToSpot`, `Parking`)
    let c_ped = st.client_ped;
    let c_veh = st.client_veh;
    if st.walk_up_handle.is_some() {
        unsafe { pump_walk_up_locked(&mut st, now_ms) };
    } else if c_ped != 0 && c_veh != 0 && is_ped_live(c_ped) && is_vehicle_live(c_veh) {
        if now_ms.saturating_sub(st.last_client_diag_ms) >= 1_000 {
            st.last_client_diag_ms = now_ms;
            let current_veh = ped_current_vehicle(c_ped);
            let enter_status =
                unsafe { get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE) };
            let leave_status =
                unsafe { get_script_task_status_locked(c_ped, TASK_ID_LEAVE_VEHICLE) };
            let native_enter = is_ped_task_active_in_primary_tree(c_ped, TASK_TYPE_ENTER_VEHICLE);
            let move_active = is_ped_task_active(c_ped, TASK_ID_CONTROL_MOVEMENT);
            let cdist = entity_world_pos(c_ped).and_then(|cp| {
                local_player_ped()
                    .and_then(entity_world_pos)
                    .map(|pp| pp.dist_2d(cp))
            });
            let vdist = entity_world_pos(c_veh).and_then(|vp| {
                local_player_ped()
                    .and_then(entity_world_pos)
                    .map(|pp| pp.dist_2d(vp))
            });
            tracing::info!(
                "intimacy[escort-diag]: phase={:?} ped={c_ped:#x} veh={c_veh:#x} client_visible={} current_veh={current_veh:?} client_dist={cdist:?}m veh_dist={vdist:?}m enter_task={enter_status} native_enter={native_enter} leave_task={leave_status} move_active={move_active} phase_elapsed={}ms hold_until={} last_cmd={}ms",
                st.solicit,
                entity_is_visible(c_ped),
                now_ms.saturating_sub(st.client_entered_phase_ms),
                st.client_on_foot_hold_until_ms,
                st.last_drive_cmd_ms,
            );
        }
        if !st.client_configured {
            st.client_configured = true;
            let (rb, ra, blk) = unsafe {
                let _ = unlock_vehicle_doors_locked(c_veh);
                let rel = configure_escort_client_ped_locked(c_ped, true);
                // Keep Taxi driver config flag 180 = false while approaching/exiting/re-entering
                // (`d2601e252151e04b` `0x3d42a8`). Do NOT set lock flag 44 until the client is back
                // inside the driver seat so `CanPedEnterVehicle` never blocks him.
                let _ = set_ped_config_flag_locked(c_ped, 180, false);
                let _ = clear_ped_tasks_real_locked(c_ped);
                rel
            };
            tracing::info!(
                "intimacy[escort]: configured client ped={c_ped:#x} with Taxi neutral rel=0x{rb:08x}->0x{ra:08x} block_events={blk}"
            );
        }
        let client_vehicle = ped_current_vehicle(c_ped);
        // Once the client has stepped out in ClientWalkingToPlayer, the game's taxi script keeps
        // re-attaching a native TASK_ENTER_VEHICLE to him; without suppression here he oscillates
        // between Lucia and the car and finally boards on his own before the deal closes.
        let must_stay_on_foot = client_on_foot_guard_active(
            st.solicit,
            client_vehicle == Some(c_veh),
            now_ms,
            st.client_on_foot_hold_until_ms,
        );
        if must_stay_on_foot {
            let entering_vehicle = matches!(
                unsafe { get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE) },
                0 | 1
            );
            let native_entering =
                is_ped_task_active_in_primary_tree(c_ped, TASK_TYPE_ENTER_VEHICLE);
            let leaving_vehicle = matches!(
                unsafe { get_script_task_status_locked(c_ped, TASK_ID_LEAVE_VEHICLE) },
                0 | 1
            );
            if client_entry_needs_abort(
                must_stay_on_foot,
                client_vehicle == Some(c_veh),
                entering_vehicle,
                native_entering,
            ) {
                if st.last_reentry_cancel_ms == 0
                    || now_ms.saturating_sub(st.last_reentry_cancel_ms) >= 180
                {
                    st.last_reentry_cancel_ms = now_ms;
                    let (blocked, cleared, hard_cleared) = unsafe {
                        (
                            set_ped_blocking_non_temp_events_locked(c_ped, true),
                            clear_ped_tasks_primary_locked(c_ped, true, true, true, true),
                            clear_ped_tasks_real_locked(c_ped),
                        )
                    };
                    // Reassert the on-foot interaction task immediately; otherwise the game's
                    // script re-attaches TASK_ENTER_VEHICLE on the very next tick and pulls the
                    // client several metres toward the car between two abort ticks.
                    if matches!(
                        st.solicit,
                        SolicitPhase::ClientWaiting | SolicitPhase::Negotiating
                    ) && let Some(player) = local_player_ped()
                    {
                        unsafe {
                            let _ = task_turn_ped_to_face_entity_locked(c_ped, player, 300_000);
                        }
                    }
                    tracing::info!(
                        "intimacy[escort]: aborting unwanted vehicle entry ped={c_ped:#x} script={entering_vehicle} native={native_entering} blocked={blocked} clear_requested={cleared} hard_cleared={hard_cleared}"
                    );
                }
            } else if client_vehicle == Some(c_veh)
                && !leaving_vehicle
                && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 900
            {
                let flags = if now_ms.saturating_sub(st.client_entered_phase_ms) >= 2_800 {
                    CLIENT_LEAVE_VEHICLE_WARP_FLAG
                } else {
                    0
                };
                st.last_drive_cmd_ms = now_ms;
                st.client_exited_car_cmd_sent = true;
                let ok = unsafe {
                    let _ = unlock_vehicle_doors_locked(c_veh);
                    let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                    let _ = set_vehicle_exclusive_driver_locked(c_veh, None, 0);
                    let _ = set_ped_blocking_non_temp_events_locked(c_ped, true);
                    let _ = clear_ped_tasks_primary_locked(c_ped, true, true, true, true);
                    task_leave_vehicle_locked(c_ped, c_veh, flags)
                };
                tracing::info!(
                    "intimacy[escort]: enforcing on-foot negotiation phase ped={c_ped:#x} veh={c_veh:#x} flags={flags:#x} hold_until={} exit_ok={ok}",
                    st.client_on_foot_hold_until_ms,
                );
            }
        }
        match st.solicit {
            SolicitPhase::ClientApproaching => {
                let driving =
                    unsafe { is_script_task_active_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD) };
                if st.last_drive_cmd_ms == 0
                    || (!driving && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500)
                {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.pullup_pos,
                            11.0,
                            DRIVING_MODE_TAXI,
                            0,
                            12.0,
                            3.5,
                        )
                    };
                    let st_after = unsafe {
                        get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    };
                    tracing::info!(
                        "intimacy[escort]: Taxi TASK_VEHICLE_DRIVE_TO_COORD pullup client={c_ped:#x} veh={c_veh:#x} dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={st_after}",
                        st.pullup_pos.x,
                        st.pullup_pos.y,
                        st.pullup_pos.z
                    );
                }
            }
            SolicitPhase::ClientWalkingToPlayer => {
                if ped_current_vehicle(c_ped) == Some(c_veh) {
                    let leaving_vehicle = matches!(
                        unsafe { get_script_task_status_locked(c_ped, TASK_ID_LEAVE_VEHICLE) },
                        0 | 1
                    );
                    // First bring the car to a smooth stop; then task client out via TASK_LEAVE_VEHICLE.
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                    } else {
                        let car_slow = st.car_still_since_ms != 0
                            && now_ms.saturating_sub(st.car_still_since_ms) >= 350;
                        let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                        let ready_to_exit = car_slow || elapsed >= 1_200;
                        let since_last_cmd = now_ms.saturating_sub(st.last_drive_cmd_ms);
                        if ready_to_exit
                            && client_leave_should_retry(
                                elapsed,
                                since_last_cmd,
                                st.client_exited_car_cmd_sent,
                                leaving_vehicle,
                            )
                        {
                            let flags = client_leave_warp_flag(elapsed);
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe {
                                let _ = unlock_vehicle_doors_locked(c_veh);
                                let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                                let _ = set_vehicle_exclusive_driver_locked(c_veh, None, 0);
                                if flags != 0 {
                                    let _ = clear_ped_tasks_real_locked(c_ped);
                                } else {
                                    let _ =
                                        clear_ped_tasks_primary_locked(c_ped, true, true, true, true);
                                }
                                task_leave_vehicle_locked(c_ped, c_veh, flags)
                            };
                            tracing::info!(
                                "intimacy[escort]: TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} flags={flags:#x} elapsed={elapsed}ms leave_task={leaving_vehicle} ok={ok}"
                            );
                        }
                        // Last-resort unstuck: a ped whose leave task is wedged (locked door,
                        // moving car, blocked navmesh) must not stall the encounter.
                        if elapsed >= 8_000
                            && !st.client_force_exit_done
                            && ped_current_vehicle(c_ped) == Some(c_veh)
                        {
                            st.client_force_exit_done = true;
                            if let Some((_, right, _, vpos)) = entity_basis_and_pos(c_veh) {
                                let exit_pos = Vec3::new(
                                    vpos.x - right.x * 1.6,
                                    vpos.y - right.y * 1.6,
                                    vpos.z + PED_STANDING_HALF_HEIGHT,
                                );
                                unsafe {
                                    let _ = clear_ped_tasks_real_locked(c_ped);
                                    let _ = unlock_vehicle_doors_locked(c_veh);
                                    set_entity_coords_locked(c_ped, exit_pos, entity_yaw(c_veh));
                                }
                                st.last_drive_cmd_ms = 0;
                                tracing::warn!(
                                    "intimacy[escort]: forced stuck client out of vehicle ped={c_ped:#x} veh={c_veh:#x} elapsed={elapsed}ms -> ({:.1},{:.1},{:.1})",
                                    exit_pos.x,
                                    exit_pos.y,
                                    exit_pos.z
                                );
                            }
                        }
                    }
                } else {
                    if let Some(player) = local_player_ped() {
                        if let Some(issued) = pump_client_follow_player(
                            c_ped,
                            player,
                            st.last_drive_cmd_ms,
                            now_ms,
                        ) {
                            if issued {
                                st.last_drive_cmd_ms = now_ms;
                            }
                        }
                    }
                }
            }
            SolicitPhase::ClientWaiting
            | SolicitPhase::Negotiating
            | SolicitPhase::ClientReactingToCancel => {
                if ped_current_vehicle(c_ped) == Some(c_veh) {
                    if st.solicit == SolicitPhase::ClientReactingToCancel
                        && (st.last_drive_cmd_ms == 0
                            || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_800)
                    {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            let _ = unlock_vehicle_doors_locked(c_veh);
                            let _ = clear_ped_tasks_primary_locked(c_ped, true, true, true, true);
                            task_leave_vehicle_locked(c_ped, c_veh, 0)
                        };
                        tracing::info!(
                            "intimacy[escort]: retrying client exit during cancellation reaction ped={c_ped:#x} veh={c_veh:#x} ok={ok}"
                        );
                    }
                } else if let Some(player) = local_player_ped() {
                    let follow_player = st.solicit == SolicitPhase::ClientWaiting
                        && entity_world_pos(c_ped)
                            .zip(entity_world_pos(player))
                            .is_some_and(|(cp, pp)| cp.dist_2d(pp) > 2.8);
                    if follow_player {
                        if let Some(issued) = pump_client_follow_player(
                            c_ped,
                            player,
                            st.last_drive_cmd_ms,
                            now_ms,
                        ) {
                            if issued {
                                st.last_drive_cmd_ms = now_ms;
                            }
                        }
                    } else {
                        // Keep the client standing right in front of Lucia facing her via verified
                        // `TASK_TURN_PED_TO_FACE_ENTITY` (`0x044E_C280`, `tid = 0x05`) so the game's
                        // idle ambient AI never wanders him away while negotiating!
                        let facing = unsafe {
                            is_script_task_active_locked(c_ped, TASK_ID_TURN_TO_FACE_ENTITY)
                        };
                        if st.last_drive_cmd_ms == 0
                            || (!facing
                                && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 1_500)
                        {
                            let first_cmd = st.last_drive_cmd_ms == 0;
                            st.last_drive_cmd_ms = now_ms;
                            if first_cmd {
                                unsafe {
                                    let _ = clear_ped_tasks_primary_locked(
                                        c_ped, true, true, true, true,
                                    );
                                }
                            }
                            let ok = unsafe {
                                task_turn_ped_to_face_entity_locked(c_ped, player, 300_000)
                            };
                            if first_cmd {
                                tracing::info!(
                                    "intimacy[escort]: client standing & facing Lucia ped={c_ped:#x} ok={ok}"
                                );
                            }
                        }
                    }
                }
            }
            SolicitPhase::ClientAttacking => {
                if !st.cancel_attack_started {
                    st.cancel_attack_started = true;
                    st.last_drive_cmd_ms = now_ms;
                    if let Some(player) = local_player_ped() {
                        unsafe {
                            let _ = set_ped_blocking_non_temp_events_locked(c_ped, false);
                            clear_ped_tasks_real_locked(c_ped);
                            let ok = task_combat_ped_locked(c_ped, player, 0, 0, 60_000);
                            tracing::info!(
                                "intimacy[escort]: client attacks Lucia after cancelled deal (ped={c_ped:#x}, ok={ok})"
                            );
                        }
                    }
                }
            }
            SolicitPhase::FollowToCar => {
                // Poll real the Xbox title `GET_SCRIPT_TASK_STATUS(..., 0x30)` (`0x044F_5070`) for both peds.
                let mut client_enter_st =
                    unsafe { get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE) };
                let mut native_entering =
                    is_ped_task_active_in_primary_tree(c_ped, TASK_TYPE_ENTER_VEHICLE);
                // The taxi script's native TASK_ENTER_VEHICLE can survive the negotiation hold and
                // immediately drag the client back into his car the moment we stop aborting it.
                // Only our own `client boarding` command is allowed to put him in the vehicle.
                if native_entry_premature_in_follow_to_car(
                    ped_current_vehicle(c_ped) == Some(c_veh),
                    native_entering,
                    st.client_boarding_seat.is_some(),
                ) && (st.last_reentry_cancel_ms == 0
                    || now_ms.saturating_sub(st.last_reentry_cancel_ms) >= 180)
                {
                    st.last_reentry_cancel_ms = now_ms;
                    unsafe {
                        let _ = set_ped_blocking_non_temp_events_locked(c_ped, true);
                        let _ = clear_ped_tasks_primary_locked(c_ped, true, true, true, true);
                        let _ = clear_ped_tasks_real_locked(c_ped);
                    }
                    client_enter_st =
                        unsafe { get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE) };
                    native_entering =
                        is_ped_task_active_in_primary_tree(c_ped, TASK_TYPE_ENTER_VEHICLE);
                    tracing::info!(
                        "intimacy[escort]: aborting premature native vehicle entry in FollowToCar ped={c_ped:#x} status_0x30={client_enter_st} native={native_entering}"
                    );
                }
                let client_entering = matches!(client_enter_st, 0 | 1) || native_entering;
                st.client_enter_task_active = client_entering;

                let player_opt = local_player_ped();
                let player_enter_st = player_opt
                    .map(|p| unsafe { get_script_task_status_locked(p, TASK_ID_ENTER_VEHICLE) })
                    .unwrap_or(7);
                let player_entering = matches!(player_enter_st, 0 | 1)
                    || player_opt.is_some_and(|p| {
                        is_ped_task_active_in_primary_tree(p, TASK_TYPE_ENTER_VEHICLE)
                    });
                st.player_enter_task_active = player_entering;

                let (driver, passenger) = find_vehicle_front_occupants(c_veh);
                let player_driving = player_opt.is_some_and(|player| driver == Some(player));
                if player_driving && (st.driver_door_locked || st.taxi_ride_flags_applied) {
                    st.driver_door_locked = false;
                    st.taxi_ride_flags_applied = false;
                    let (lock, exclusive, client_flag, player_flag, passenger_opt) = unsafe {
                        (
                            set_vehicle_lock_flag_locked(c_veh, 44, false),
                            set_vehicle_exclusive_driver_locked(c_veh, None, 0),
                            set_ped_config_flag_locked(c_ped, 180, false),
                            player_opt.is_some_and(|player| set_ped_config_flag_locked(player, 539, false)),
                            player_opt.is_some_and(|player| set_ped_passenger_opt_locked(player, 3, false, 1)),
                        )
                    };
                    if !(lock && exclusive && client_flag && player_flag && passenger_opt) {
                        tracing::warn!(
                            "intimacy[escort]: failed to clear taxi flags after Lucia took driver seat lock={lock} exclusive={exclusive} client_flag={client_flag} player_flag={player_flag} passenger_opt={passenger_opt}"
                        );
                    }
                }

                // Give a natural 1.8s beat after the deal closes, then first walk at a relaxed pace
                // to a point outside the vehicle. TASK_ENTER_VEHICLE is intentionally delayed until
                // that walk is nearly finished, otherwise the engine rushes the client to the door.
                let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                if ped_current_vehicle(c_ped) != Some(c_veh) {
                    if client_driver_entry_conflicts(
                        client_entering,
                        st.client_boarding_seat,
                        player_entering,
                        player_driving,
                    ) {
                        let ok = unsafe {
                            clear_ped_tasks_primary_locked(c_ped, true, true, true, true)
                        };
                        if ok {
                            st.client_boarding_seat = None;
                            st.last_drive_cmd_ms = 0;
                        }
                        if ok {
                            tracing::info!(
                                "intimacy[escort]: aborting client driver-seat entry while Lucia boards or drives"
                            );
                        } else {
                            tracing::warn!(
                                "intimacy[escort]: could not abort client driver-seat entry while Lucia boards or drives"
                            );
                        }
                    } else if elapsed < 1_800 {
                        if let Some(player) = player_opt {
                            let facing = unsafe {
                                is_script_task_active_locked(c_ped, TASK_ID_TURN_TO_FACE_ENTITY)
                            };
                            if !facing {
                                unsafe {
                                    let _ =
                                        task_turn_ped_to_face_entity_locked(c_ped, player, 3_000);
                                }
                            }
                        }
                    } else if !client_entering {
                        let seat = client_boarding_seat(driver, passenger, player_opt, player_entering)
                            .filter(|&seat| !st.deal_cancelled || seat == -1);
                        let client_pos = entity_world_pos(c_ped);
                        let vehicle_pos = entity_world_pos(c_veh);
                        let d_to_veh = client_pos
                            .zip(vehicle_pos)
                            .map(|(cp, vp)| cp.dist_2d(vp))
                            .unwrap_or(-1.0);
                        let walk_ready = d_to_veh >= 0.0 && d_to_veh <= 4.5;
                        if !walk_ready
                            && (st.last_drive_cmd_ms == 0
                                || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500)
                        {
                            if let (Some(cp), Some(vp)) = (client_pos, vehicle_pos) {
                                let away = cp.sub(vp);
                                let away_len = away.x.hypot(away.y);
                                let target = if away_len > 0.1 {
                                    vp.add(Vec3::new(
                                        away.x * (2.6 / away_len),
                                        away.y * (2.6 / away_len),
                                        0.0,
                                    ))
                                } else {
                                    vp
                                };
                                st.last_drive_cmd_ms = now_ms;
                                let ok = unsafe {
                                    task_follow_nav_mesh_to_coord_locked(
                                        c_ped,
                                        target,
                                        0.55,
                                        -1,
                                        1.0,
                                        entity_yaw(c_veh),
                                    )
                                };
                                tracing::info!(
                                    "intimacy[escort]: client walking slowly to vehicle approach ped={c_ped:#x} d_veh={d_to_veh:.1}m target=({:.1},{:.1},{:.1}) ok={ok}",
                                    target.x,
                                    target.y,
                                    target.z
                                );
                            }
                        } else if walk_ready
                            && let Some(seat) = seat
                            && (st.last_drive_cmd_ms == 0
                                || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_000)
                        {
                            st.last_drive_cmd_ms = now_ms;
                            let warp = elapsed >= 28_000 && seat == -1 && d_to_veh <= 2.8;
                            let ok = if warp {
                                unsafe { set_ped_into_vehicle_locked(c_ped, c_veh, seat) }
                            } else {
                                unsafe {
                                    let _ = unlock_vehicle_doors_locked(c_veh);
                                    task_enter_vehicle_locked(c_ped, c_veh, 20_000, seat, 1.0, 0x1000)
                                }
                            };
                            if ok && !warp {
                                st.client_boarding_seat = Some(seat);
                            }
                            let st_after = unsafe {
                                get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE)
                            };
                            st.client_enter_task_active = matches!(st_after, 0 | 1);
                            let d_to_veh = entity_world_pos(c_ped)
                                .zip(entity_world_pos(c_veh))
                                .map(|(cp, vp)| cp.dist_2d(vp))
                                .unwrap_or(-1.0);
                            let lock_st = vehicle_door_lock_state(c_veh).unwrap_or(99);
                            tracing::info!(
                                "intimacy[escort]: client boarding ped={c_ped:#x} veh={c_veh:#x} seat={seat} warp={warp} d_veh={d_to_veh:.1}m lock={lock_st} ok={ok} status_0x30={client_enter_st}->{st_after}"
                            );
                        }
                    }
                } else if !client_entering && driver == Some(c_ped) {
                    // Client is seated in the driver seat -> NOW apply the game's Taxi/RydeMe
                    // passenger-boarding protection (`d2601e252151e04b` `0x4462c5..0x4463cf`,
                    // `0x3d4dff`, `0x3d4eb7`): keep ALL doors `CARLOCK_UNLOCKED (1)` (never set
                    // `door 0 = 2` so `classic-mode` never converts it to `door_lock = 7` stealable
                    // car-theft witness state!), set lock flag `44` + exclusive driver + driver flag
                    // `180 = true` + player flag `539 = true` + passenger opt `(3, true, 1)`, and
                    // park to hold the brakes patiently until Lucia climbs in.
                    let vpos_now = entity_world_pos(c_veh);
                    let drive_active = unsafe {
                        matches!(
                            get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD),
                            0 | 1
                        )
                    } || is_ped_task_active(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD);
                    let mut speed_mps = 0.0;
                    if st.last_car_check_ms == 0 {
                        if let Some(vp) = vpos_now {
                            st.last_car_pos = vp;
                            st.last_car_check_ms = now_ms;
                        }
                    } else if now_ms.saturating_sub(st.last_car_check_ms) >= 200 {
                        let dt =
                            (now_ms.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                        speed_mps = vpos_now
                            .map(|vp| vp.dist(st.last_car_pos) / dt)
                            .unwrap_or(0.0);
                        st.last_car_pos = vpos_now.unwrap_or(Vec3::ZERO);
                        st.last_car_check_ms = now_ms;
                    }
                    let hold_needed = client_preboard_hold_needed(
                        st.solicit,
                        true,
                        player_opt.and_then(ped_current_vehicle) == Some(c_veh),
                        driver,
                        c_ped,
                        drive_active,
                        speed_mps,
                    );
                    if !st.driver_door_locked {
                        st.driver_door_locked = true;
                        st.taxi_ride_flags_applied = true;
                        unsafe {
                            let _ = set_vehicle_lock_flag_locked(c_veh, 44, true);
                            let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 0, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 1, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 2, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 3, 1);
                            let _ = set_ped_config_flag_locked(c_ped, 180, true);
                            if let Some(player) = player_opt {
                                let _ = set_ped_config_flag_locked(player, 539, true);
                                let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                            }
                        }
                        if let Some(vpos) = vpos_now {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                        tracing::info!(
                            "intimacy[escort]: client seated & waiting patiently (Taxi lock flag 44 + exclusive driver, all doors unlocked, parked)"
                        );
                    }
                    // The native Taxi script keeps re-attaching `TASK_VEHICLE_DRIVE_TO_COORD`
                    // (or rolling the car) even after our one-shot park. Until Lucia is actually
                    // inside this vehicle, continuously abort that drive task and re-park.
                    let hold_throttle_ms = if drive_active { 180 } else { 250 };
                    if hold_needed
                        && (st.preboard_hold_cmd_ms == 0
                            || now_ms.saturating_sub(st.preboard_hold_cmd_ms) >= hold_throttle_ms)
                    {
                        st.preboard_hold_cmd_ms = now_ms;
                        unsafe {
                            let _ = unlock_vehicle_doors_locked(c_veh);
                            let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                            let _ = clear_ped_tasks_real_locked(c_ped);
                        }
                        if let Some(vpos) = vpos_now {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                        tracing::info!(
                            "intimacy[escort]: holding client car parked until Lucia boards ped={c_ped:#x} veh={c_veh:#x} drive_active={drive_active} speed={speed_mps:.2}m/s"
                        );
                    }
                }

                // If Lucia pressed `[Y / E] Get In Passenger Seat`, board front passenger seat (`seat = 0`)
                // via the game's real `TASK_ENTER_VEHICLE` (`0x0580_3700`, `tid = 0x30`, `flags = 0x41`).
                if st.pending_player_board_car {
                    st.pending_player_board_car = false;
                    if let Some(player) = player_opt {
                        if ped_current_vehicle(player) != Some(c_veh) && !player_entering {
                            if !st.taxi_ride_flags_applied {
                                st.taxi_ride_flags_applied = true;
                                unsafe {
                                    let _ = set_ped_config_flag_locked(player, 539, true);
                                    let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                                    let _ =
                                        set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                                }
                            }
                            let ok = unsafe {
                                task_enter_vehicle_locked(player, c_veh, 20_000, 0, 1.0, 0x41)
                            };
                            let st_after = unsafe {
                                get_script_task_status_locked(player, TASK_ID_ENTER_VEHICLE)
                            };
                            st.player_enter_task_active = matches!(st_after, 0 | 1);
                            tracing::info!(
                                "intimacy[escort]: Lucia boarding front passenger seat veh={c_veh:#x} ok={ok} status_0x30={player_enter_st}->{st_after}"
                            );
                        }
                    }
                }
            }
            SolicitPhase::DrivingToSpot => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                let drive_st =
                    unsafe { get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD) };
                let drive_active = matches!(drive_st, 0 | 1);
                if driver_opt == Some(c_ped)
                    && (st.last_drive_cmd_ms == 0
                        || (!drive_active && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500))
                {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.secluded_spot,
                            16.0,
                            DRIVING_MODE_TAXI,
                            0,
                            20.0,
                            6.0,
                        )
                    };
                    let st_after = unsafe {
                        get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    };
                    tracing::info!(
                        "intimacy[escort]: DrivingToSpot Taxi TASK_VEHICLE_DRIVE_TO_COORD dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={drive_st}->{st_after}",
                        st.secluded_spot.x,
                        st.secluded_spot.y,
                        st.secluded_spot.z
                    );
                }
            }
            SolicitPhase::Parking => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                if driver_opt == Some(c_ped) && st.last_drive_cmd_ms == 0 {
                    st.last_drive_cmd_ms = now_ms;
                    if let Some(vpos) = entity_world_pos(c_veh) {
                        let vyaw = entity_yaw(c_veh);
                        unsafe {
                            task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 75.0, true);
                        }
                    }
                }
            }
            SolicitPhase::AtSecludedSpot => {
                let player_opt = local_player_ped();
                let player_in_veh = player_opt.and_then(ped_current_vehicle);
                let client_in_veh = ped_current_vehicle(c_ped);

                // Unlock Taxi lock flag 44 / exclusive-driver once arrived so Lucia & client can step out freely.
                if st.driver_door_locked {
                    st.driver_door_locked = false;
                    unsafe {
                        let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                        let _ = set_vehicle_exclusive_driver_locked(c_veh, None, 0);
                        let _ = set_ped_config_flag_locked(c_ped, 180, false);
                    }
                }

                if st.spot_walked_out && player_in_veh.is_none() {
                    if client_in_veh == Some(c_veh) {
                        if !st.client_exited_car_cmd_sent
                            || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                        {
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe {
                                let _ = clear_ped_tasks_real_locked(c_ped);
                                task_leave_vehicle_locked(c_ped, c_veh, 0)
                            };
                            tracing::info!(
                                "intimacy[escort]: AtSecludedSpot TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} ok={ok}"
                            );
                        }
                    } else if let Some(player) = player_opt {
                        // Client is on foot -> join Lucia's native `CPedGroup` so he follows her naturally
                        // to the car hood, trunk, truck bed, alley wall, or anywhere on the street!
                        if st.last_spot_group_check_ms == 0
                            || now_ms.saturating_sub(st.last_spot_group_check_ms) >= 1_500
                        {
                            st.last_spot_group_check_ms = now_ms;
                            let in_grp = unsafe {
                                if let Some(grp) =
                                    crate::bootycall::resolve_player_group_locked(player).0
                                {
                                    if is_ped_in_group_of_locked(c_ped, &grp, false) {
                                        true
                                    } else {
                                        let _ = set_group_separation_range_locked(&grp, 40.0);
                                        let _ = set_group_formation_locked(&grp, 0);
                                        let _ = set_ped_as_group_member_locked(c_ped, &grp);
                                        let _ =
                                            set_ped_never_leaves_group_locked(c_ped, &grp, true);
                                        tracing::info!(
                                            "intimacy[escort]: AtSecludedSpot joined client={c_ped:#x} to Lucia CPedGroup (following on foot)"
                                        );
                                        true
                                    }
                                } else {
                                    false
                                }
                            };
                            if !in_grp {
                                if let (Some(ppos), Some(cpos)) =
                                    (entity_world_pos(player), entity_world_pos(c_ped))
                                {
                                    if ppos.dist_2d(cpos) > 3.5 {
                                        let to_p = ppos.sub(cpos);
                                        let yaw = (-to_p.x).atan2(to_p.y);
                                        unsafe {
                                            let _ = task_follow_nav_mesh_to_coord_locked(
                                                c_ped, ppos, 1.25, 15_000, 1.8, yaw,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else if player_in_veh == Some(c_veh) && client_in_veh == Some(c_veh) {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Clear HAS_SCRIPT_WORK only when completely idle and all pump_under_natives_lock queues drained.
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    let still_busy = st.prompts_dirty
        || st.pending_pole_renudge_at_ms != 0
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.anim_req.is_some_and(|r| {
            (!r.dispatched && !r.dict_loaded)
                || (r.dispatched && !r.looping && matches!(st.dance_mode, DanceMode::Pole { .. }))
        })
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
        || (st.desired_objective.is_none() && !st.last_objective_sent.is_empty())
        || (st.desired_blip_pos.is_none() && st.blip_handle != 0);
    HAS_SCRIPT_WORK.store(still_busy, Ordering::Release);
}

/// Safe main-thread (`scrThread::UpdateAll`, `tid == 0`, zero parallel ped-task workers running)
/// executor for all player `aiTaskTree` and entity-transform natives (`STOP_ANIM_TASK`,
/// `TASK::CLEAR_PED_TASKS`, `TASK::CLEAR_PED_TASKS_IMMEDIATELY`, `TASK_SCRIPTED_ANIMATION`, and
/// pole dismount `SET_ENTITY_COORDS`).
///
/// Extracts pending commands under `STATE`, immediately releases `STATE`, invokes the game natives
/// while holding `RVA_NATIVES_LOCK` (with zero mutexes held across engine calls), and briefly
/// re-acquires `STATE` only to commit the result.
pub unsafe fn pump_tid0_locked(now_ms: u64) {
    let (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job) = {
        let Ok(mut st) = STATE.lock() else {
            return;
        };
        let stop_anim = st.pending_stop_anim.take();
        let clear_tasks = st.pending_clear_player_tasks;
        st.pending_clear_player_tasks = false;
        let force_idle = st.pending_clear_force_idle;
        st.pending_clear_force_idle = false;
        let pole_exit = st.pending_pole_exit.take();
        let dispatch_job = st
            .anim_req
            .filter(|r| !r.dispatched && r.dict_loaded)
            .map(|r| (r, st.dance_mode, st.move_idx));
        (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job)
    };

    // 1) Stop previous scripted anim cleanly at `tid == 0`.
    if let Some((dict_hash, clip_hash)) = stop_anim {
        if let Some(player) = local_player_ped() {
            let ok = unsafe { stop_anim_task_locked(player, dict_hash, clip_hash, -4.0) };
            tracing::info!(
                "intimacy[dance]: tid0 STOP_ANIM_TASK(0x044E_C5A0) dict={dict_hash:#010x} clip={clip_hash:#010x} ok={ok}"
            );
        }
    }

    // 2) Flush player tasks cleanly at `tid == 0` (zero parallel ped-task worker race!).
    if clear_tasks {
        if let Some(player) = local_player_ped() {
            let ok_clr = unsafe { clear_ped_tasks_primary_locked(player, true, true, true, true) };
            let ok_imm = if force_idle {
                unsafe { clear_ped_tasks_immediately_real_locked(player, true) }
            } else {
                false
            };
            tracing::info!(
                "intimacy[dance]: tid0 CLEAR_PED_TASKS(0x044F_74C0)={ok_clr} CLEAR_PED_TASKS_IMMEDIATELY(0x01C9_7670,force_idle={force_idle})={ok_imm} ped={player:#x}"
            );
        }
    }

    // 3) Pole dismount step-off teleport safely at `tid == 0`.
    if let Some((pole_pos, exit_pos, exit_yaw)) = pole_exit {
        if let Some(player) = local_player_ped() {
            if let Some(cur_pos) = entity_world_pos(player) {
                let d_pole = cur_pos.dist_2d(pole_pos);
                if d_pole < 0.50 {
                    unsafe { set_entity_coords_locked(player, exit_pos, exit_yaw) };
                    tracing::info!(
                        "intimacy[pole]: tid0 dismount step-off (d_pole={d_pole:.3}m < 0.50m) -> exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                        exit_pos.x,
                        exit_pos.y,
                        exit_pos.z,
                        exit_yaw
                    );
                } else {
                    tracing::info!(
                        "intimacy[pole]: tid0 clean dismount in-place (d_pole={d_pole:.3}m >= 0.50m)"
                    );
                }
            }
        }
    }

    // 4) Dispatch streamed dance clip via `TASK_SCRIPTED_ANIMATION` safely at `tid == 0`.
    let mut dispatch_outcome: Option<(u32, u32, bool, bool)> = None; // (dict, clip, ok, clip_missing)
    if let Some((req, dance_mode, move_idx)) = dispatch_job {
        if dance_mode != DanceMode::None {
            if let Some(player) = local_player_ped() {
                let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                if clip_ptr == 0 {
                    tracing::warn!(
                        "intimacy[dance]: tid0 clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                        req.clip_name,
                        req.clip_hash,
                        req.dict_name
                    );
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, false, true));
                } else {
                    let ok = if let DanceMode::Pole {
                        pole_pos,
                        floor_z,
                        stand_yaw,
                        nudge_pos,
                        nudge_yaw,
                        ..
                    } = dance_mode
                    {
                        let mut mv = req
                            .pole_move
                            .unwrap_or_else(|| pole_anchor_for_move(move_idx));
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        let clip_init_mover = unsafe { clip_initial_mover_pos_locked(clip_ptr) };
                        if let Some(p_local) =
                            pole_grip_scene_local(mv, req.clip_name, clip_init_mover)
                        {
                            mv.scene_pole_local = Some(p_local);
                        }
                        let (origin_pos, scene_yaw, use_extract) = compute_native_pole_origin(
                            pole_pos,
                            floor_z,
                            eff_yaw,
                            nudge_pos,
                            clip_init_mover,
                            mv,
                        );
                        let flags1 = ANIM_FLAG_OVERRIDE_PHYSICS
                            | ANIM_FLAG_USE_KINEMATIC_PHYSICS
                            | ANIM_FLAG_NOT_INTERRUPTABLE
                            | if req.looping { ANIM_FLAG_LOOPING } else { 0 }
                            | if use_extract {
                                ANIM_FLAG_EXTRACT_INITIAL_OFFSET
                            } else {
                                0
                            };
                        let ok = unsafe {
                            task_scripted_anim_at_origin_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.30,
                                0.35,
                                origin_pos,
                                scene_yaw,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[pole]: native dispatch '{}' ({} / {}) loop={} extract={} flags1={:#x} clip_init={:?} origin=({:.3},{:.3},{:.3}) eff_yaw={:.1}deg scene_yaw={:.1}deg anchor='{}' authored_pole={} scene_pole={:?} z_off={:.2}",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping,
                                use_extract,
                                flags1,
                                clip_init_mover.map(|v| (v.x, v.y, v.z)),
                                origin_pos.x,
                                origin_pos.y,
                                origin_pos.z,
                                eff_yaw.to_degrees(),
                                scene_yaw.to_degrees(),
                                mv.label,
                                mv.scene_pole_from_clip_init,
                                mv.scene_pole_local.map(|p| (p[0], p[1], p[2])),
                                mv.origin_z_offset
                            );
                        }
                        ok
                    } else {
                        let flags1 = if req.looping { ANIM_FLAG_LOOPING } else { 0 };
                        let ok = unsafe {
                            task_scripted_anim_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.28,
                                0.35,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[dance]: playing native in-game clip '{}' ({} / {}) loop={}",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping
                            );
                        }
                        ok
                    };
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, ok, false));
                }
            }
        }
    }

    // 5) Commit dispatch result & recompute `HAS_TID0_WORK` under a brief lock.
    if let Ok(mut st) = STATE.lock() {
        if let Some((dict_hash, clip_hash, ok, clip_missing)) = dispatch_outcome {
            if let Some(mut req) = st.anim_req {
                if !req.dispatched && req.dict_hash == dict_hash && req.clip_hash == clip_hash {
                    if ok && st.dance_mode != DanceMode::None {
                        req.dispatched = true;
                        req.dispatched_ms = now_ms;
                        st.anim_req = Some(req);
                        st.active_anim = Some((dict_hash, clip_hash));
                        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
                            st.pole_ground_next_ms = now_ms.saturating_add(360);
                            st.pole_ground_samples_left = 1;
                            if !req.looping {
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            }
                        }
                    } else if clip_missing && st.dance_mode != DanceMode::None {
                        advance_after_bad_move(
                            &mut st,
                            now_ms,
                            req.attempts_remaining.saturating_sub(1),
                        );
                    }
                }
            }
        }
        sync_tid0_work_atomic(&st);
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopping_stripped_pole_dance_restores_the_expected_outfit() {
        assert_eq!(
            dance_outfit_recovery(false, false, true),
            DanceOutfitRecovery::None
        );
        assert_eq!(
            dance_outfit_recovery(false, true, true),
            DanceOutfitRecovery::Shift
        );
        assert_eq!(
            dance_outfit_recovery(true, true, true),
            DanceOutfitRecovery::Original
        );
        assert_eq!(
            dance_outfit_recovery(false, true, false),
            DanceOutfitRecovery::None
        );
    }

    #[test]
    fn parked_client_car_within_spawn_radius_reaches_exit_phase() {
        // A companion spawned into an empty parked car 40m away whose drive-to-curb task
        // never moves the car must still be allowed to step out.
        assert!(client_approaching_pulled_over(40.0, 3_000, 2_000, 3_500));
        assert!(!client_approaching_pulled_over(40.0, 1_000, 0, 1_000));
        assert!(!client_approaching_pulled_over(52.0, 10_000, 9_000, 10_000));
        assert!(client_approaching_pulled_over(30.0, 4_000, 0, 4_000));
    }

    #[test]
    fn stuck_leave_vehicle_task_never_blocks_retries() {
        // First command sent, leave task fresh -> honor it briefly.
        assert!(!client_leave_should_retry(1_200, 400, true, true));
        // Same task stuck past the grace window -> retry with warp flag.
        assert!(client_leave_should_retry(3_500, 2_600, true, true));
        assert_eq!(client_leave_warp_flag(2_999), 0);
        assert_eq!(client_leave_warp_flag(3_000), CLIENT_LEAVE_VEHICLE_WARP_FLAG);
        assert!(client_leave_should_retry(0, 0, false, false));
    }

    #[test]
    fn street_dance_stop_toast_is_localized() {
        // Shown when Lucia stops twerking via [B] while a client is still walking over.
        const STOP_TOAST: &str = "Dance stopped. The client is returning to his car.";
        assert_eq!(
            bbc_mods::i18n::translate_for("zh-CN", STOP_TOAST),
            "舞蹈已停止，顾客正返回他的车。"
        );
        assert_ne!(
            bbc_mods::i18n::translate_for("zh-CN", "STREET CLIENT"),
            "STREET CLIENT"
        );
    }

    #[test]
    fn bundled_dance_moves_have_chinese_labels() {
        // Two `POLE_MOVES` are internal scene-origin calibration anchors, never surfaced as a
        // selectable dance, so they need no localized display label.
        let display_pole_moves = POLE_MOVES.iter().filter(|dance| {
            dance.label != "Delights Big Stage Pole Anchor"
                && dance.label != "Pole Pose A (High, Raised)"
        });
        for label in display_pole_moves
            .map(|dance| dance.label)
            .chain(TWERK_MOVES.iter().map(|dance| dance.label))
            .chain(NINE1NINE_STAGE_MOVES.iter().map(|dance| dance.label))
            .chain(CLUB_DANCE_SEQUENCES.iter().map(|seq| seq.label))
            .chain(POLE_ROUTINES.iter().map(|seq| seq.label))
        {
            assert_ne!(bbc_mods::i18n::translate_for("zh-CN", label), label);
        }
    }

    #[test]
    fn cage_stage_opens_on_the_cage_dancers_stage_routine() {
        let idx = stage_dance_style_index("Delights Cage Dancers Set")
            .expect("the cage dancers set must be in the stage bank");
        assert_eq!(
            dance_move_label(DanceMode::Nine1NineStage, idx),
            "Delights Cage Dancers Set"
        );
        assert_eq!(
            dance_sequence_for_mode(DanceMode::Nine1NineStage, idx)
                .expect("cage set is a continuous routine")
                .label,
            "Delights Cage Dancers Set"
        );
        assert!(idx < dance_move_count(DanceMode::Nine1NineStage));
        // No pole routine may be reachable as a stage-dance style.
        assert!(stage_dance_style_index("JOH Pole Pose Flow").is_none());
        assert!(stage_dance_style_index("Delights Big Stage Pole Routine").is_none());
    }

    #[test]
    fn nine1nine_stage_opens_on_the_fifth_style() {
        let idx = stage_dance_style_index("Delights Private Dance")
            .expect("the 5th stage style must be reachable by label");
        assert_eq!(idx, 4);
        assert_eq!(
            dance_move_label(DanceMode::Nine1NineStage, idx),
            "Delights Private Dance"
        );
        let total = dance_move_count(DanceMode::Nine1NineStage);
        assert_eq!(total, 13);
        // Cycling from the opening style advances to 6/13, not back to 1/13.
        assert_eq!(
            dance_move_label(DanceMode::Nine1NineStage, (idx + 1) % total),
            "Dancers Solicit Patron 1"
        );
        // The street-twerk bank is shared and must stay untouched.
        assert_eq!(dance_move_label(DanceMode::StreetTwerk, 0), "Standing Twerk");
    }

    #[test]
    fn switching_a_dance_announces_a_localized_name() {
        let pole = DanceMode::Pole {
            pole_pos: Vec3::ZERO,
            floor_z: 0.0,
            stand_pos: Vec3::ZERO,
            stand_yaw: 0.0,
            nudge_pos: Vec3::ZERO,
            nudge_yaw: 0.0,
            exit_pos: Vec3::ZERO,
            exit_yaw: 0.0,
            locked_ped: 0,
            started_ms: 0,
        };
        let standalone = TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len();
        assert_eq!(dance_move_label(DanceMode::StreetTwerk, 0), TWERK_MOVES[0].label);
        assert_eq!(
            dance_move_label(DanceMode::StreetTwerk, TWERK_MOVES.len()),
            NINE1NINE_STAGE_MOVES[0].label
        );
        assert_eq!(
            dance_move_label(DanceMode::StreetTwerk, standalone),
            CLUB_DANCE_SEQUENCES[0].label
        );
        assert_eq!(dance_move_label(pole, 0), POLE_ROUTINES[0].label);
        for mode in [DanceMode::StreetTwerk, DanceMode::Nine1NineStage, pole] {
            let count = dance_move_count(mode);
            assert!(count > 0);
            for idx in 0..count {
                let label = dance_move_label(mode, idx);
                assert_ne!(label, "?", "mode {mode:?} idx {idx}");
                assert_ne!(bbc_mods::i18n::translate_for("zh-CN", label), label);
            }
        }
        for key in ["POLE ROUTINE", "DANCE STYLE", "STAGE ROUTINE"] {
            assert_ne!(
                bbc_mods::i18n::translate_for("zh-CN", key),
                key,
                "missing translation: {key}"
            );
        }
    }

    #[test]
    fn street_and_stage_dance_banks_share_all_styles() {
        let expected_count =
            TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len() + CLUB_DANCE_SEQUENCES.len();
        assert_eq!(dance_move_count(DanceMode::StreetTwerk), expected_count);
        assert_eq!(dance_move_count(DanceMode::Nine1NineStage), expected_count);
        for mode in [DanceMode::StreetTwerk, DanceMode::Nine1NineStage] {
            assert!(
                dance_request_for_mode(mode, 0, 0, None)
                    .is_some_and(|request| request.label == TWERK_MOVES[0].label)
            );
            for idx in 0..NINE1NINE_STAGE_MOVES.len() {
                let request = dance_request_for_mode(mode, TWERK_MOVES.len() + idx, 0, None);
                assert_eq!(
                    request.map(|request| request.label),
                    Some(NINE1NINE_STAGE_MOVES[idx].label)
                );
            }
            for idx in 0..CLUB_DANCE_SEQUENCES.len() {
                let request = dance_request_for_mode(
                    mode,
                    TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len() + idx,
                    0,
                    None,
                );
                assert_eq!(
                    request.map(|request| request.label),
                    Some(CLUB_DANCE_SEQUENCES[idx].label)
                );
            }
            assert!(
                dance_request_for_mode(mode, expected_count, 0, None)
                    .is_some_and(|request| request.label == TWERK_MOVES[0].label)
            );
        }
    }

    #[test]
    fn captured_dances_are_native_pole_moves() {
        let pole = DanceMode::Pole {
            pole_pos: Vec3::ZERO,
            floor_z: 0.0,
            stand_pos: Vec3::ZERO,
            stand_yaw: 0.0,
            nudge_pos: Vec3::ZERO,
            nudge_yaw: 0.0,
            exit_pos: Vec3::ZERO,
            exit_yaw: 0.0,
            locked_ped: 0,
            started_ms: 0,
        };
        // (label, dict_hash, clip_hash) of the five captured Jack of Hearts pose clips.
        const CAPTURED: &[(&str, u32, u32)] = &[
            ("Captured Pole Dance 1", 0x3DD6_1ED6, 0x7926_28C4),
            ("Captured Pole Dance 2", 0x3DD6_1ED6, 0xD045_DEC3),
            ("Jack of Hearts Stripper Dance 1", 0x66B9_5C0B, 0x41C3_B50A),
            ("Jack of Hearts Stripper Dance 2", 0x66B9_5C0B, 0x8818_88B0),
            ("Jack of Hearts Stripper Dance 3", 0x66B9_5C0B, 0x53E5_C9FA),
        ];
        const NATIVE_POLE_COUNT: usize = 13;
        // Two trailing `NativeDanceMove`s are scene-origin calibration anchors (big-stage pole
        // alignment + raised `a_high` hang); they are never dispatched as standalone dances.
        const CALIBRATION_ANCHORS: usize = 2;
        assert_eq!(
            POLE_MOVES.len(),
            NATIVE_POLE_COUNT + CAPTURED.len() + CALIBRATION_ANCHORS
        );
        assert_eq!(pole_bank_len(), POLE_ROUTINES.len());
        assert_eq!(dance_move_count(pole), pole_bank_len());
        for (i, &(label, dict_hash, clip_hash)) in CAPTURED.iter().enumerate() {
            let mv = POLE_MOVES[NATIVE_POLE_COUNT + i];
            assert_eq!(mv.label, label);
            assert_eq!(mv.resolved_dict_hash(), dict_hash);
            assert_eq!(joaat32(mv.dict), dict_hash);
            assert_eq!(mv.resolved_clip_hash(), clip_hash);
            assert!(mv.looping);
            assert!(mv.scene_pole_local.is_none());
            // RPF frame-0 gripping-hand XY: `d_low_*` uses the `low_d` left-hand grip,
            // `e/f_low_*` uses `e_low_base_ped_00`'s two-handed grip.
            let (expected_right, expected_fwd) = if i < 2 {
                (-0.105, 0.427)
            } else {
                (-0.003, 0.184)
            };
            assert!((mv.grip_right - expected_right).abs() < 1e-4);
            assert!((mv.grip_fwd - expected_fwd).abs() < 1e-4);
            let (ri, si) = POLE_ROUTINES
                .iter()
                .enumerate()
                .flat_map(|(ri, seq)| seq.steps.iter().enumerate().map(move |(si, s)| (ri, si, s)))
                .find(|(_, _, step)| step.dict_hash == dict_hash && step.clip_hash == clip_hash)
                .map(|(ri, si, _)| (ri, si))
                .unwrap_or_else(|| panic!("captured pole move {label} missing from the routines"));
            let req = dance_request_for_step(pole, ri, si, 0, None)
                .expect("captured pole move must be reachable as a routine step");
            assert_eq!(req.dict_hash, dict_hash);
            assert_eq!(req.clip_hash, clip_hash);
            assert_eq!(req.label, POLE_ROUTINES[ri].label);
            assert_eq!(req.dict_name, mv.dict);
            assert_eq!(req.clip_name, mv.clip);
            assert_eq!(req.pole_move.map(|m| m.label), Some(mv.label));
            assert!(req.looping);
        }
        // All five recovered clip names really hash to the observed clip hashes.
        assert_eq!(joaat32("d_low_idle_o1_ped_00"), 0x7926_28C4);
        assert_eq!(joaat32("d_low_base_ped_00"), 0xD045_DEC3);
        assert_eq!(joaat32("e_low_idle_02_ped_00"), 0x41C3_B50A);
        assert_eq!(joaat32("e_low_base_ped_00"), 0x8818_88B0);
        assert_eq!(joaat32("f_low_idle_02_ped_00"), 0x53E5_C9FA);
        assert_eq!(
            dance_request_for_mode(pole, pole_bank_len(), 0, None)
                .map(|req| req.label),
            Some(POLE_ROUTINES[0].label)
        );
        assert_eq!(pole_move_label(0), POLE_ROUTINES[0].label);
        assert_eq!(
            pole_anchor_for_move(0).label,
            POLE_ROUTINES[0].steps[0].pole_move.unwrap().label
        );
        assert_eq!(
            pole_anchor_for_step(0, 1).label,
            POLE_ROUTINES[0].steps[1].pole_move.unwrap().label
        );
        // The street/stage bank is 4 twerk + 3 stage + 3 continuous club-dancer routines.
        assert_eq!(NINE1NINE_STAGE_MOVES.len(), 3);
        assert_eq!(
            dance_move_count(DanceMode::StreetTwerk),
            TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len() + CLUB_DANCE_SEQUENCES.len()
        );
        // All five captured pairs remain dictionary anchors for tiered capture candidates, and
        // clips whose name is still unresolved are not advertised as recovered names.
        let candidates: Vec<_> = capture_dance_candidates().collect();
        for &(label, dict_hash, clip_hash) in CAPTURED {
            let candidate = candidates
                .iter()
                .find(|candidate| candidate.dict_hash == dict_hash && candidate.clip_hash == clip_hash)
                .unwrap_or_else(|| panic!("missing capture candidate for {label}"));
            assert!(candidate.dict.is_some_and(|d| !d.is_empty()));
            let mv = POLE_MOVES.iter().find(|mv| mv.label == label).unwrap();
            assert_eq!(candidate.clip.is_some(), mv.clip_hash_override == 0);
        }
    }

    #[test]
    fn cancelled_deal_hides_follow_and_cancel_prompts() {
        let mut state = EscortState::new();
        state.solicit = SolicitPhase::FollowToCar;
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, false, false, false),
            (None, Some("Cancel Deal"), None)
        );

        state.deal_cancelled = true;
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, false, false, false),
            (None, None, None)
        );
    }

    #[test]
    fn pole_entry_uses_the_prompt_slot_that_visibly_owns_the_action() {
        assert!(pole_entry_pressed(false, true, false));
        assert!(!pole_entry_pressed(true, false, false));
        assert!(pole_entry_pressed(true, false, true));
        assert!(!pole_entry_pressed(false, true, true));

        let mut state = EscortState::new();
        state.nearby_pole = Some(StripperPoleTarget {
            entity: 1,
            key64: 2,
            is_building: false,
            world_pos: Vec3::ZERO,
            raw_pos: Vec3::ZERO,
            bb_min: Vec3::ZERO,
            bb_max: Vec3::ZERO,
            floor_z: 0.0,
            dist_2d: 1.0,
        });
        assert_eq!(
            compute_desired_prompts(
                &state,
                Vec3::ZERO,
                None,
                false,
                false,
                false,
                false,
                true
            ),
            (None, Some("Dance on Pole"), None)
        );
        assert_eq!(
            compute_desired_prompts(
                &state,
                Vec3::ZERO,
                None,
                true,
                true,
                false,
                false,
                true
            ),
            (Some("Dance on Pole for Client"), None, None)
        );
    }

    #[test]
    fn street_followups_yield_to_target_lock_without_disabling_start() {
        let mut state = EscortState::new();
        assert!(can_start_street_twerk(&state, false));
        assert!(!can_start_street_twerk(&state, true));
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, true, true, false),
            (Some("Start Street Twerk"), None, Some("Strip Top"))
        );
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, true, true, true),
            (None, None, None)
        );

        state.dance_mode = DanceMode::StreetTwerk;
        assert!(!can_start_street_twerk(&state, false));
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, true, true, false),
            (
                Some("Next Twerk Style"),
                Some("Strip Top"),
                Some("Stop Twerking")
            )
        );
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, false, false, false).0,
            Some("Next Twerk Style")
        );

        state.dance_mode = DanceMode::None;
        state.solicit = SolicitPhase::FollowToCar;
        assert!(!can_start_street_twerk(&state, false));
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, true, true, false),
            (None, None, None)
        );
        assert_eq!(
            compute_desired_prompts(&state, Vec3::ZERO, None, false, false, false, false, false),
            (None, Some("Cancel Deal"), None)
        );
    }

    #[test]
    fn street_twerk_undress_prompt_tracks_all_three_states() {
        let mut state = EscortState::new();
        for (stage, label) in [
            (SoloOutfitStage::Clothed, "Strip Top"),
            (SoloOutfitStage::TopOff, "Strip Naked"),
            (SoloOutfitStage::FullNude, "Put Outfit Back On"),
        ] {
            state.solo_outfit = stage;
            assert_eq!(
                compute_desired_prompts(&state, Vec3::ZERO, None, false, false, true, false, false),
                (Some("Start Street Twerk"), None, Some(label),)
            );
        }
    }

    #[test]
    fn cancelled_client_release_waits_only_for_vehicle_occupancy() {
        assert!(!should_release_cancelled_client_back_in_car(
            true, false, 5_000
        ));
        assert!(!should_release_cancelled_client_back_in_car(
            true, true, 999
        ));
        assert!(should_release_cancelled_client_back_in_car(
            true, true, 1_000
        ));
        assert!(!should_release_cancelled_client_back_in_car(
            false, true, 5_000
        ));
    }

    #[test]
    fn cancelled_attack_ends_on_death_without_waiting_for_distance() {
        assert!(should_end_cancelled_attack(true, true, Some(1.0), 0));
        assert!(should_end_cancelled_attack(false, false, None, 0));
        assert!(!should_end_cancelled_attack(
            true,
            false,
            Some(12.0),
            30_000
        ));
        assert!(should_end_cancelled_attack(true, false, Some(12.0), 75_000));
    }

    #[test]
    fn attacking_client_dismissal_cancels_combat_task() {
        assert!(client_dismiss_needs_combat_cleanup(
            SolicitPhase::ClientAttacking
        ));
        assert!(!client_dismiss_needs_combat_cleanup(
            SolicitPhase::FollowToCar
        ));
        assert!(!client_dismiss_needs_combat_cleanup(SolicitPhase::Idle));
    }

    #[test]
    fn client_stays_out_of_car_through_five_minute_negotiation_window() {
        let deadline = 10_000 + CLIENT_NEGOTIATION_HOLD_MS;
        assert!(!client_must_stay_on_foot(
            SolicitPhase::ClientWalkingToPlayer,
            0,
            0
        ));
        assert!(client_must_stay_on_foot(
            SolicitPhase::ClientWaiting,
            deadline - 1,
            deadline
        ));
        assert!(client_must_stay_on_foot(
            SolicitPhase::Negotiating,
            deadline - 1,
            deadline
        ));
        assert!(client_must_stay_on_foot(
            SolicitPhase::ClientWaiting,
            deadline,
            deadline
        ));
        assert!(!client_must_stay_on_foot(
            SolicitPhase::FollowToCar,
            deadline - 1,
            deadline
        ));
    }

    #[test]
    fn unwanted_native_entry_is_aborted_only_during_on_foot_phases() {
        assert!(client_entry_needs_abort(true, false, false, true));
        assert!(client_entry_needs_abort(true, false, true, false));
        assert!(!client_entry_needs_abort(true, false, false, false));
        assert!(!client_entry_needs_abort(false, false, false, true));
        assert!(!client_entry_needs_abort(true, true, false, true));
    }

    #[test]
    fn on_foot_guard_starts_as_soon_as_client_steps_out() {
        assert!(client_on_foot_guard_active(
            SolicitPhase::ClientWalkingToPlayer,
            false,
            1_000,
            0
        ));
        assert!(!client_on_foot_guard_active(
            SolicitPhase::ClientWalkingToPlayer,
            true,
            1_000,
            0
        ));
        assert!(!client_on_foot_guard_active(
            SolicitPhase::ClientApproaching,
            true,
            1_000,
            0
        ));
        assert!(client_on_foot_guard_active(
            SolicitPhase::ClientWaiting,
            false,
            1_000,
            0
        ));
        assert!(!client_on_foot_guard_active(
            SolicitPhase::FollowToCar,
            false,
            1_000,
            0
        ));
    }

    #[test]
    fn follow_to_car_rejects_native_reentry_before_our_boarding_command() {
        assert!(native_entry_premature_in_follow_to_car(
            false, true, false
        ));
        assert!(!native_entry_premature_in_follow_to_car(
            false, true, true
        ));
        assert!(!native_entry_premature_in_follow_to_car(
            false, false, false
        ));
        assert!(!native_entry_premature_in_follow_to_car(
            true, true, false
        ));
    }

    #[test]
    fn client_uses_free_seat_without_displacing_lucia_or_another_passenger() {
        let player = Some(10);
        assert_eq!(client_boarding_seat(None, None, player, false), Some(-1));
        assert_eq!(client_boarding_seat(Some(10), None, player, false), Some(0));
        assert_eq!(client_boarding_seat(Some(10), Some(20), player, false), None);
        assert_eq!(client_boarding_seat(Some(30), None, player, false), None);
        assert_eq!(client_boarding_seat(None, None, player, true), None);
        assert_eq!(client_boarding_seat(None, None, None, false), None);
        assert!(client_driver_entry_conflicts(true, Some(-1), true, false));
        assert!(client_driver_entry_conflicts(true, Some(-1), false, true));
        assert!(!client_driver_entry_conflicts(true, Some(0), false, true));
        assert!(!client_driver_entry_conflicts(false, Some(-1), false, true));
    }

    #[test]
    fn ride_starts_only_after_both_participants_finish_boarding() {
        assert!(!both_ride_participants_seated(true, false, false, false, Some(10), 10, 20));
        assert!(!both_ride_participants_seated(true, true, false, true, Some(10), 10, 20));
        assert!(!both_ride_participants_seated(true, true, true, false, Some(20), 10, 20));
        assert!(!both_ride_participants_seated(true, true, false, false, Some(30), 10, 20));
        assert!(both_ride_participants_seated(true, true, false, false, Some(10), 10, 20));
        assert!(both_ride_participants_seated(true, true, false, false, Some(20), 10, 20));
    }

    #[test]
    fn client_car_holds_park_until_lucia_is_inside() {
        let client = 0x20;
        // Native drive task re-attached while Lucia is still outside -> must hold the brakes.
        assert!(client_preboard_hold_needed(
            SolicitPhase::FollowToCar,
            true,
            false,
            Some(client),
            client,
            true,
            0.0
        ));
        // Car is already rolling toward the curb before Lucia boards -> must stop it.
        assert!(client_preboard_hold_needed(
            SolicitPhase::FollowToCar,
            true,
            false,
            Some(client),
            client,
            false,
            1.2
        ));
        // Lucia finally inside -> release the hold and allow DrivingToSpot.
        assert!(!client_preboard_hold_needed(
            SolicitPhase::FollowToCar,
            true,
            true,
            Some(client),
            client,
            false,
            0.0
        ));
        // Other phases / non-client driver never trigger the pre-boarding hold.
        assert!(!client_preboard_hold_needed(
            SolicitPhase::DrivingToSpot,
            true,
            false,
            Some(client),
            client,
            true,
            1.2
        ));
        assert!(!client_preboard_hold_needed(
            SolicitPhase::FollowToCar,
            false,
            false,
            Some(client),
            client,
            true,
            1.2
        ));
        assert!(!client_preboard_hold_needed(
            SolicitPhase::FollowToCar,
            true,
            false,
            Some(0x10),
            client,
            true,
            1.2
        ));
    }

    #[test]
    fn only_unconfirmed_clients_are_restored_when_dance_stops() {
        for phase in [
            SolicitPhase::Soliciting,
            SolicitPhase::SpawningClient,
            SolicitPhase::ClientApproaching,
            SolicitPhase::ClientWalkingToPlayer,
            SolicitPhase::ClientWaiting,
        ] {
            assert!(client_is_pre_negotiation(phase), "{phase:?}");
        }
        assert!(!client_is_pre_negotiation(SolicitPhase::Negotiating));
        assert!(!client_is_pre_negotiation(SolicitPhase::FollowToCar));
        assert!(!client_is_pre_negotiation(
            SolicitPhase::ClientReactingToCancel
        ));
    }

    #[test]
    fn cancelled_deal_randomly_selects_both_reactions() {
        let mut attacks = 0;
        let mut leaves = 0;
        for i in 0..64 {
            if cancel_reaction_attacks(12_345 + i * 997, 0xA500 + i as u32) {
                attacks += 1;
            } else {
                leaves += 1;
            }
        }
        assert!(attacks > 0);
        assert!(leaves > 0);
    }

    #[test]
    fn catalog_matches_50pct_save_apartment_stripper_pole() {
        assert!(is_catalog_stripper_pole(0x3224_D252_8650_0794));
        assert!(!is_catalog_stripper_pole(0));
        assert!(!is_catalog_stripper_pole(0x1234_5678_9ABC_DEF0));
    }

    #[test]
    fn geometric_indoor_pole_accepts_brass_poles_and_rejects_furniture() {
        // Real floor-to-ceiling dance pole: 0.14m x 0.14m x 3.1m upright
        assert!(is_geometric_indoor_pole(
            Vec3::new(-0.07, -0.07, 0.0),
            Vec3::new(0.07, 0.07, 3.10),
            1.0
        ));
        // Rejects couch (wide), lamp (too short), tilted prop
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-1.1, -0.4, 0.0),
            Vec3::new(1.1, 0.4, 0.9),
            1.0
        ));
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-0.10, -0.10, 0.0),
            Vec3::new(0.10, 0.10, 1.40),
            1.0
        ));
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-0.07, -0.07, 0.0),
            Vec3::new(0.07, 0.07, 3.10),
            0.80
        ));
    }

    #[test]
    fn pole_stand_transform_anchors_grips_on_pole_axis_and_exits_safely() {
        let pole = Vec3::new(10.0, 20.0, 5.0);
        let player = Vec3::new(10.0, 18.5, 5.965); // Approaching from south (-Y)
        let mv = POLE_MOVES[0]; // Pole Pose B (High): grip_right=0.0, grip_fwd=+0.36
        let (anchor, yaw, exit_pos, exit_yaw) = compute_pole_transforms(pole, 5.0, player, mv);
        // Facing north (+Y) => yaw == 0.0, fwd == (0, +1), right == (+1, 0)
        assert!(yaw.abs() < 1e-4);
        assert!(exit_yaw.abs() < 1e-4);
        // Lucia stands back by grip_fwd so her gripping hands land dead-center on pole (10, 20)
        // and starts grounded at `floor_z + PED_STANDING_HALF_HEIGHT + mv.base_z_offset`.
        assert!((anchor.x - (10.0 - mv.grip_right)).abs() < 1e-4);
        assert!((anchor.y - (20.0 - mv.grip_fwd)).abs() < 1e-4);
        assert!((anchor.z - (5.0 + PED_STANDING_HALF_HEIGHT + mv.base_z_offset)).abs() < 1e-4);
        // Verify arbitrary approach directions (all quadrants) still land gripping hand on pole axis
        for deg in [0.0f32, 37.0, 90.0, 145.0, 180.0, -125.0, -63.0] {
            let rad = deg.to_radians();
            let approach = Vec3::new(pole.x + rad.cos() * 1.4, pole.y + rad.sin() * 1.4, 5.965);
            for &m in POLE_MOVES {
                let (anc, y, _, _) = compute_pole_transforms(pole, 5.0, approach, m);
                let (sy, cy) = y.sin_cos();
                let grip_x = anc.x + cy * m.grip_right - sy * m.grip_fwd;
                let grip_y = anc.y + sy * m.grip_right + cy * m.grip_fwd;
                assert!((grip_x - pole.x).abs() < 1e-4, "move={} deg={deg}", m.label);
                assert!((grip_y - pole.y).abs() < 1e-4, "move={} deg={deg}", m.label);
            }
        }
        // Safe grounded exit clear of pole on south approach side
        assert!((exit_pos.x - 10.0).abs() < 1e-4);
        assert!((exit_pos.y - (20.0 - POLE_EXIT_STANDOFF_M)).abs() < 1e-4);
        assert!((exit_pos.z - (5.0 + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);
        // Composite apartment lounge pole uses exact levels.rpf cylinder center, not rug AABB
        let apt_mid = pole_local_cylinder_center(
            APT_LOUNGE_POLE_TIDY_KEY,
            Vec3::new(-3.0, -1.96, -1.44),
            Vec3::new(2.83, 2.38, 1.43),
        );
        assert!((apt_mid.x - 0.1163).abs() < 1e-4);
        assert!((apt_mid.y - 0.2332).abs() < 1e-4);
    }

    #[test]
    fn dance_banks_have_unique_valid_native_clip_names() {
        assert_eq!(POLE_MOVES.len(), 20); // 18 dispatchable native moves + 2 scene-origin calibration anchors
        assert!(TWERK_MOVES.len() >= 4);
        let lucia_practice = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .expect("Lucia's native apartment pole practice clip must be present");
        assert_eq!(lucia_practice.resolved_dict_hash(), 0x3059_5318);
        assert_eq!(joaat32(lucia_practice.clip), 0x9411_FEF2);
        // Recovered captured clip names live in the native pole bank with their real hashes.
        let joh_pose_e = POLE_MOVES
            .iter()
            .find(|m| m.clip == "e_low_base_ped_00")
            .expect("recovered Jack of Hearts pose clip name must be present");
        assert_eq!(joh_pose_e.resolved_clip_hash(), 0x8818_88B0);
        // Every captured pole clip now has a recovered real name; no hash-only placeholders left.
        assert!(POLE_MOVES.iter().all(|mv| mv.clip_hash_override == 0));
        assert_eq!(joaat32("d_low_idle_o1_ped_00"), 0x7926_28C4);
        assert_eq!(joaat32("e_low_idle_02_ped_00"), 0x41C3_B50A);
        assert_eq!(joaat32("f_low_idle_02_ped_00"), 0x53E5_C9FA);
        for (i, mv) in POLE_MOVES.iter().enumerate() {
            if !mv.looping {
                let next = POLE_MOVES[(i + 1) % POLE_MOVES.len()];
                assert!(
                    next.looping,
                    "non-looping pole spin '{}' must auto-advance into a looping pose",
                    mv.label
                );
            }
        }
        for mv in POLE_MOVES.iter().chain(TWERK_MOVES.iter()) {
            assert!(!mv.dict.is_empty() && !mv.clip.is_empty());
            assert_ne!(mv.resolved_dict_hash(), 0);
            assert_ne!(mv.resolved_clip_hash(), 0);
            assert!(!mv.dict.contains("vip_pole_dancer@pose_x"));
            assert!(!mv.dict.contains("delights@single_pole_dancer"));
            // Named clips must hash to themselves; captured clips with an override keep the
            // observed hash until their exact `crClip` name is recovered.
            if mv.clip_hash_override == 0 {
                assert_eq!(joaat32(mv.clip), mv.resolved_clip_hash());
            }
            assert_eq!(
                mv.base_z_offset, 0.0,
                "move={} must anchor at standing height",
                mv.label
            );
        }
    }

    #[test]
    fn native_pole_origin_uses_extract_offset_when_clip_has_mover_and_falls_back_cleanly() {
        let pole = Vec3::new(-684.627, 1218.644, 4.487);
        let floor_z = 3.087;
        let nudge = Vec3::new(0.05, -0.02, 0.01);
        let mv = POLE_MOVES[0]; // Pose B (High)

        // Deck-origin authored clip (`m.z >= 0.45`, e.g. Pose B High): anchors at `floor_z` with
        // extract=true, and rotates `scene_yaw` so `clip_init.xy` lands directly on the open `away` ray!
        let m_pose_b = Vec3::new(0.1585, 0.3726, 0.8829);
        for deg in [-135.0f32, -45.0, 0.0, 60.0, 123.6, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) =
                compute_native_pole_origin(pole, floor_z, eff_yaw, nudge, Some(m_pose_b), mv);
            assert!(extract);
            assert!((orig.x - (pole.x + nudge.x)).abs() < 1e-4);
            assert!((orig.y - (pole.y + nudge.y)).abs() < 1e-4);
            assert!((orig.z - (floor_z + nudge.z)).abs() < 1e-4);
            let (s, c) = scene_yaw.sin_cos();
            let rx = c * m_pose_b.x - s * m_pose_b.y;
            let ry = s * m_pose_b.x + c * m_pose_b.y;
            let rlen = m_pose_b.x.hypot(m_pose_b.y);
            let (sy, cy) = eff_yaw.sin_cos();
            // Expected open-space `away = (+sin(eff_yaw), -cos(eff_yaw)) * rlen`
            assert!(
                (rx - sy * rlen).abs() < 1e-3,
                "deg={deg} rx={rx} exp={}",
                sy * rlen
            );
            assert!(
                (ry - (-cy * rlen)).abs() < 1e-3,
                "deg={deg} ry={ry} exp={}",
                -cy * rlen
            );
        }

        // Standing-origin authored clip (`|xy| > 0.02`, `m.z ~ 0.0`): anchors at `floor_z + 0.965` with extract=true
        let (orig_stand, _, extract_stand) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(0.0, -0.36, 0.0)),
            mv,
        );
        assert!(extract_stand);
        assert!((orig_stand.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        // Floor-lying clip (`m.z = -0.50 < 0.45`): stays relative to standing height so it never sinks below floor
        let (orig_low, _, extract_low) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(0.0, -0.25, -0.50)),
            mv,
        );
        assert!(extract_low);
        assert!((orig_low.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        // Scenario base clip with zero horizontal mover `(0, 0, 1.0)` (verified on
        // `ambient@scenarios@prop@stripperpole` base clips): falls back to calibrated grip anchor
        // with extract=false so hands still land on the pole axis.
        let (orig_zero, yaw_zero, extract_zero) = compute_native_pole_origin(
            pole,
            floor_z,
            0.75,
            Vec3::ZERO,
            Some(Vec3::new(0.0, 0.0, 1.0)),
            mv,
        );
        assert!(!extract_zero);
        assert!((yaw_zero - 0.75).abs() < 1e-4);
        let expected_anchor =
            compute_pole_move_anchor(pole, floor_z, 0.75, mv.grip_right, mv.grip_fwd, 0.0);
        assert!((orig_zero.x - expected_anchor.x).abs() < 1e-4);
        assert!((orig_zero.y - expected_anchor.y).abs() < 1e-4);

        // Room-scale story cutscene mover WITHOUT `scene_pole_local` (`|xy| > 0.85`):
        // safely falls back to pole anchor instead of teleporting Lucia into an apartment wall!
        let (_, _, extract_far) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(2.1, -1.9, 0.90)),
            mv,
        );
        assert!(!extract_far);

        // Room-origin vignette WITH verified `scene_pole_local` (`Lucia Pole Practice`,
        // `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`): maps `P_local` dead-center
        // onto ANY target pole (apartment OR Jack of Hearts stage) with `extract=true`, and places
        // Lucia's frame-0 position cleanly on the open `away` ray at exact standing height!
        let lucia_mv = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .unwrap();
        assert_eq!(
            lucia_mv.dict,
            "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction"
        );
        assert_eq!(joaat32(lucia_mv.dict), 0x3059_5318);
        let p_local = lucia_mv.scene_pole_local.unwrap();
        let m_lucia = Vec3::new(-1.6188282, 2.215932, -0.8087859);
        let rel_len = (m_lucia.x - p_local[0]).hypot(m_lucia.y - p_local[1]);
        for deg in [-135.0f32, -50.18, 0.0, 45.0, 132.9, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) =
                compute_native_pole_origin(pole, floor_z, eff_yaw, nudge, Some(m_lucia), *lucia_mv);
            assert!(extract);
            let (s, c) = scene_yaw.sin_cos();
            // 1) Authored pole `P_local` maps dead-center onto `pole + nudge` (at `floor_z + nudge.z`)!
            let mapped_pole_x = orig.x + c * p_local[0] - s * p_local[1];
            let mapped_pole_y = orig.y + s * p_local[0] + c * p_local[1];
            let mapped_pole_z = orig.z + p_local[2];
            assert!((mapped_pole_x - (pole.x + nudge.x)).abs() < 1e-3);
            assert!((mapped_pole_y - (pole.y + nudge.y)).abs() < 1e-3);
            assert!((mapped_pole_z - (floor_z + nudge.z)).abs() < 1e-3);
            // 2) Frame-0 Lucia lands along `away = (+sin(eff_yaw), -cos(eff_yaw)) * rel_len`!
            let w0_x = orig.x + c * m_lucia.x - s * m_lucia.y;
            let w0_y = orig.y + s * m_lucia.x + c * m_lucia.y;
            let w0_z = orig.z + m_lucia.z;
            let (sy, cy) = eff_yaw.sin_cos();
            assert!(((w0_x - (pole.x + nudge.x)) - sy * rel_len).abs() < 1e-3);
            assert!(((w0_y - (pole.y + nudge.y)) - (-cy * rel_len)).abs() < 1e-3);
            assert!((w0_z - (floor_z + nudge.z + 0.9442)).abs() < 0.01);
        }
    }

    #[test]
    fn pole_origin_calibrations_align_big_stage_pole_and_lift_high_hang() {
        let pole = Vec3::new(-469.003, 1240.586, 7.096);
        let floor_z = 7.096;
        let nudge = Vec3::ZERO;
        let big = POLE_MOVES[18];
        let raised = POLE_MOVES[19];
        assert!(big.scene_pole_from_clip_init);
        assert_eq!(big.clip_pole_grips.len(), 6);
        assert!((raised.origin_z_offset - 1.30).abs() < 1e-4);
        assert_eq!(big.origin_z_offset, 0.0);

        // Every big-stage step resolves its own authored pole centre from the live clip mover.
        // The old "clip_init IS the pole" mapping put the ped ON the pole axis and left the
        // gripping hand orbiting it by 0.32..0.47m (live `rhand_d` telemetry, two sessions).
        let big_routine = POLE_ROUTINES
            .iter()
            .find(|s| s.label == "Delights Big Stage Pole Routine")
            .unwrap();
        assert_eq!(big_routine.steps.len(), 6);
        assert!(big_routine.steps.iter().all(|s| s.pole_move == Some(big)));
        assert!(big_routine.steps.iter().all(|s| big
            .clip_pole_grips
            .iter()
            .any(|(c, _, _)| *c == s.clip_name)));
        assert!(pole_grip_scene_local(big, "unknown_clip", Some(Vec3::ZERO)).is_none());
        assert!(pole_grip_scene_local(POLE_MOVES[5], "polea_flourish_1_ped_00", Some(Vec3::ZERO)).is_none());

        let m_big = Vec3::new(-2.3419213, 1.8183811, 1.0256);
        let g = big.clip_pole_grips[0];
        let p_local = pole_grip_scene_local(big, "polea_flourish_1_ped_00", Some(m_big)).unwrap();
        assert!((p_local[0] - (m_big.x + g.1)).abs() < 1e-4);
        assert!((p_local[1] - (m_big.y + g.2)).abs() < 1e-4);
        let mut mv = big;
        mv.scene_pole_local = Some(p_local);
        for deg in [-90.0f32, -3.4, 0.0, 47.0, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) =
                compute_native_pole_origin(pole, floor_z, eff_yaw, nudge, Some(m_big), mv);
            assert!(extract);
            let (s, c) = scene_yaw.sin_cos();
            // Authored pole centre `P_local = m + grip_local` maps dead-center onto the world pole,
            // i.e. the gripping hand itself lands on the cylinder axis.
            assert!((orig.x + c * p_local[0] - s * p_local[1] - pole.x).abs() < 1e-3);
            assert!((orig.y + s * p_local[0] + c * p_local[1] - pole.y).abs() < 1e-3);
            // The ped stands beside the pole at exactly one arm's length on the open side.
            let ent_x = orig.x + c * m_big.x - s * m_big.y;
            let ent_y = orig.y + s * m_big.x + c * m_big.y;
            assert!(((ent_x - pole.x).hypot(ent_y - pole.y) - g.1.hypot(g.2)).abs() < 1e-3);
            // Frame-0 ped stays at exact standing height above the deck (no vertical drift).
            assert!((orig.z + m_big.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-3);
        }

        // `a_high_base_ped_00` is a deck-origin clip whose inverted hang needs a raised scene
        // origin; its grounded `a_low_base_ped_00` sibling keeps the original origin.
        let m_high = Vec3::new(-0.14866927, 0.10215929, 0.8829121);
        let (orig_high, _, extract_high) =
            compute_native_pole_origin(pole, floor_z, 0.0, nudge, Some(m_high), raised);
        assert!(extract_high);
        assert!((orig_high.z - (floor_z + raised.origin_z_offset)).abs() < 1e-4);
        let (orig_low, _, _) =
            compute_native_pole_origin(pole, floor_z, 0.0, nudge, Some(m_high), POLE_MOVES[5]);
        assert!((orig_low.z - floor_z).abs() < 1e-4);
        assert!((orig_high.z - orig_low.z - 1.30).abs() < 1e-4);

        // The elevated inverted hang is isolated in its own routine so the grounded pose flow
        // never crosses a 1.30 m height cliff inside a single routine.
        let hang = POLE_ROUTINES
            .iter()
            .find(|s| s.label == "JOH A-High Inverted Hang")
            .unwrap();
        assert_eq!(hang.steps[0].clip_name, "a_high_base_ped_00");
        assert_eq!(hang.steps[0].pole_move, Some(raised));
        let flow = &POLE_ROUTINES[0];
        assert_eq!(flow.steps[0].clip_name, "a_low_base_ped_00");
        assert_eq!(flow.steps[0].pole_move, Some(POLE_MOVES[5]));
    }

    #[test]
    fn pole_ground_z_adjustment_snaps_floating_or_sunken_feet_without_breaking_floor_or_aerial_poses()
 {
        let floor_z = 2.86;
        // Standing flush on floor (toes ~0.04m above floor) -> no adjustment
        assert_eq!(
            compute_pole_ground_z_adjustment(
                floor_z,
                Some(floor_z + 0.04),
                Some(floor_z + 0.11),
                Some(floor_z + 1.20)
            ),
            0.0
        );
        // Floating 18cm above floor -> nudges down by -0.18m
        let dz_float = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z + 0.215),
            Some(floor_z + 0.285),
            Some(floor_z + 1.35),
        );
        assert!((dz_float - (-0.18)).abs() < 1e-3, "dz_float={dz_float}");
        // Sunken 10cm below floor -> lifts up by +0.10m
        let dz_sunk = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z - 0.065),
            Some(floor_z + 0.01),
            Some(floor_z + 1.00),
        );
        assert!((dz_sunk - 0.10).abs() < 1e-3, "dz_sunk={dz_sunk}");
        // Elevated crouched/flourish clip (e.g. Delights Pole Flourish: toe +0.40m, foot +0.50m)
        // is smoothly brought down flush onto floor_z instead of floating in mid-air.
        let dz_delights = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z + 0.40),
            Some(floor_z + 0.50),
            Some(floor_z + 0.62),
        );
        assert!(
            (dz_delights - (-0.365)).abs() < 1e-3,
            "dz_delights={dz_delights}"
        );
        // Floor-hand pose (Pose A High: left hand resting at +0.05m above floor) -> no adjustment
        assert_eq!(
            compute_pole_ground_z_adjustment(
                floor_z,
                Some(floor_z + 0.30),
                Some(floor_z + 0.35),
                Some(floor_z + 0.05)
            ),
            0.0
        );
        // High aerial climb (>0.65m above floor) -> untouched
        assert_eq!(
            compute_pole_ground_z_adjustment(
                floor_z,
                Some(floor_z + 0.85),
                Some(floor_z + 0.92),
                Some(floor_z + 1.70)
            ),
            0.0
        );
    }

    #[test]
    fn open_pole_yaw_preserves_open_approach_and_rotates_away_from_blocked_stage_edge() {
        // Open preferred angle is preserved verbatim
        let kept = select_open_pole_yaw(0.5, |_| true);
        assert!((kept - 0.5).abs() < 1e-4);
        // Blocked front-edge cone (-25..+25 deg around 0.0) rotates cleanly to nearest open angle (+30 deg)
        let rotated = select_open_pole_yaw(0.0, |y| y.abs() > 25.0f32.to_radians());
        assert!(
            (rotated - 30.0f32.to_radians()).abs() < 1e-3,
            "rotated={rotated}"
        );
    }

    #[test]
    fn snapped_stage_pole_cache_merges_same_cylinder_and_keeps_distinct_poles() {
        let mut cache = Vec::new();
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.57, 1218.83, 4.26), 2.86, 0.025);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.58, 1218.84, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 1);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-681.57, 1217.62, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn seeded_pole_probe_covers_observed_off_center_cylinder() {
        let seed = Vec3::new(-684.627, 1218.644, 4.052);
        let origin = Vec3::new(seed.x + 0.85, seed.y, seed.z);
        let pole = Vec3::new(-684.575, 1218.835, 4.259);
        let dx = pole.x - origin.x;
        let dy = pole.y - origin.y;
        let closest = |count, seed| {
            (0..count)
                .map(|i| {
                    let a = pole_probe_angle(origin, seed, i);
                    (dx * a.sin() - dy * a.cos()).abs()
                })
                .fold(f32::INFINITY, f32::min)
        };
        assert!(closest(36, None) > 0.022);
        assert!(closest(47, Some(seed)) < 0.022);
    }

    #[test]
    fn flat_pole_floor_z_rejects_coffee_table_and_couch_hits() {
        // Apartment floor at 3.20m; glass coffee table top at +0.45m (3.65m), couch cushion at +0.48m
        let player_floor_z = 3.20;
        let z = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.68, 3.21, 3.19]);
        assert!(
            (z - 3.20).abs() < 1e-4,
            "must reject coffee table/couch and average true floor hits, got {z}"
        );

        // Even if ALL surrounding probes hit elevated furniture around the pole, fall back cleanly
        // to `player_floor_z` instead of floating Lucia 45cm in the air!
        let z_all_high = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.70, 3.55]);
        assert!(
            (z_all_high - player_floor_z).abs() < 1e-4,
            "all-high fallback got {z_all_high}"
        );

        // Drop-off/basement ray (< player_floor_z - 0.22m) is also rejected
        let z_drop = select_flat_pole_floor_z(player_floor_z, &[1.10, 3.205, 3.65]);
        assert!(
            (z_drop - 3.205).abs() < 1e-4,
            "drop-off hit should be rejected, got {z_drop}"
        );

        // Verify calibrated native grip on Pose C (Low)
        let pose_c = POLE_MOVES
            .iter()
            .find(|m| m.clip == "c_low_base_ped_00")
            .unwrap();
        assert!((pose_c.grip_right - 0.21).abs() < 1e-4);
        assert!((pose_c.grip_fwd - (-0.10)).abs() < 1e-4);
    }

    #[test]
    fn pole_cam_orbit_spool_accumulates_every_frame_and_rejects_non_finite() {
        let mut spool = (0.0f32, 0.0f32, 0.0f32);
        accumulate_pole_cam_orbit(&mut spool, 0.10, -0.05, 0.02);
        accumulate_pole_cam_orbit(&mut spool, f32::NAN, 0.03, f32::INFINITY);
        assert!((spool.0 - 0.10).abs() < 1e-6);
        assert!((spool.1 - (-0.02)).abs() < 1e-6);
        assert!((spool.2 - 0.02).abs() < 1e-6);
    }

    #[test]
    fn pole_script_cam_pose_frames_high_climb_below_canopy_at_natural_distance() {
        let floor_z = 2.86;
        let ceiling_z = 5.30; // Low Jack of Hearts overhead canopy
        let focus = Vec3::new(-684.57, 1218.84, floor_z + 1.85); // Climbed high up pole (4.71m)
        let dist = 1.80;
        let pos = compute_pole_script_cam_pose(focus, floor_z, ceiling_z, 0.5, 0.45, dist);
        assert!(
            pos.z <= ceiling_z - 0.299,
            "cam_z={} exceeded ceiling!",
            pos.z
        );
        assert!(pos.z >= floor_z + 0.45);
        assert!(
            (pos.dist(focus) - dist).abs() < 0.05,
            "dist={}",
            pos.dist(focus)
        );
        // Natural indoor framing stays within 1.15m..2.45m even if extreme dist is passed
        let far = compute_pole_script_cam_pose(focus, floor_z, floor_z + 4.80, 0.0, 0.05, 5.0);
        assert!(far.dist(focus) <= 2.46);
    }

    #[test]
    fn delights_dance_dicts_extend_capture_anchors() {
        let candidates: Vec<_> = capture_dance_candidates().collect();
        let mut anchored = 0;
        for dict in DELIGHTS_DANCE_DICT_ANCHORS {
            let hash = joaat32(dict);
            let entry = candidates
                .iter()
                .find(|candidate| candidate.dict_hash == hash && candidate.clip_hash == 0)
                .unwrap_or_else(|| panic!("missing Delights capture anchor for {dict}"));
            // Dictionary-only anchors must never be sent to IS_ENTITY_PLAYING_ANIM.
            assert_eq!(entry.clip_hash, 0);
            assert_eq!(entry.dict, Some(*dict));
            assert_eq!(entry.clip, None);
            anchored += 1;
        }
        assert_eq!(anchored, 3);
        // The renamed private-dance move still keeps its (now correctly labelled) dict anchor.
        assert!(NINE1NINE_STAGE_MOVES
            .iter()
            .any(|mv| mv.label == "Delights Private Dance" && mv.dict_hash == 0xCDF5_8064));
        assert_eq!(
            joaat32("scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance"),
            0xCDF5_8064
        );
        // Decoded `vicerpf` name table resolves the previously unknown 0x953C_842F dict.
        assert_eq!(
            joaat32("scripted@non_interactive_events@club@dancers_solicit_patron"),
            0x953C_842F
        );
        assert_eq!(
            NINE1NINE_STAGE_MOVES
                .iter()
                .filter(|mv| mv.dict_hash == 0x953C_842F)
                .map(|mv| mv.label)
                .collect::<Vec<_>>(),
            vec!["Dancers Solicit Patron 1", "Dancers Solicit Patron 2"]
        );
    }

    #[test]
    fn expanded_dance_dict_anchors_are_dictionary_only_and_unique() {
        let candidates: Vec<_> = capture_dance_candidates().collect();
        let mut seen = std::collections::HashSet::new();
        for dict in EXPANDED_CLUB_DANCE_DICT_ANCHORS {
            let hash = joaat32(dict);
            assert!(seen.insert(hash), "duplicate expanded anchor: {dict}");
            let entry = candidates
                .iter()
                .find(|c| c.dict_hash == hash && c.clip_hash == 0)
                .unwrap_or_else(|| panic!("missing expanded capture anchor for {dict}"));
            assert_eq!(entry.dict, Some(*dict));
            assert_eq!(entry.clip, None);
        }
        assert_eq!(EXPANDED_CLUB_DANCE_DICT_ANCHORS.len(), 255);
    }

    #[test]
    fn club_dance_routines_use_verified_name_table_hashes() {
        let mut steps = 0usize;
        let mut transitions = 0usize;
        for seq in CLUB_DANCE_SEQUENCES {
            assert!(seq.steps.len() >= 3, "routine '{}' is too short", seq.label);
            assert_ne!(bbc_mods::i18n::translate_for("zh-CN", seq.label), seq.label);
            for step in seq.steps {
                assert_eq!(joaat32(step.dict_name), step.dict_hash, "dict in '{}'", seq.label);
                assert_eq!(joaat32(step.clip_name), step.clip_hash, "clip in '{}'", seq.label);
                assert!(!step.dict_name.is_empty() && !step.clip_name.is_empty());
                assert!(step.hold_ms >= 2_000 && step.hold_ms <= 6_000);
                steps += 1;
                if !step.looping {
                    transitions += 1;
                    assert!(
                        step.clip_name.contains("_to_")
                            || step.clip_name.contains("_trans_")
                            || step.clip_name.contains("flourish")
                            || step.clip_name.contains("react")
                    );
                }
            }
        }
        assert_eq!(CLUB_DANCE_SEQUENCES.len(), 6);
        assert_eq!(steps, 26);
        assert_eq!(transitions, 2);
    }

    #[test]
    fn club_dance_routines_play_their_authored_steps() {
        let seq_idx = TWERK_MOVES.len() + NINE1NINE_STAGE_MOVES.len();
        for mode in [DanceMode::StreetTwerk, DanceMode::Nine1NineStage] {
            let seq = &CLUB_DANCE_SEQUENCES[2]; // Delights cage-dancers routine
            for (i, step) in seq.steps.iter().enumerate() {
                let req = dance_request_for_step(mode, seq_idx + 2, i, 1_000, None).unwrap();
                assert_eq!(req.label, seq.label);
                assert_eq!(req.dict_hash, step.dict_hash);
                assert_eq!(req.clip_hash, step.clip_hash);
                assert_eq!(req.looping, step.looping);
                assert_eq!(req.hold_ms, step.hold_ms);
            }
            // Step indices wrap within the routine, never leak into the next bank entry.
            let wrapped = dance_request_for_step(mode, seq_idx + 2, seq.steps.len(), 1_000, None)
                .unwrap();
            assert_eq!(wrapped.clip_hash, seq.steps[0].clip_hash);
            assert!(dance_sequence_for_mode(mode, seq_idx - 1).is_none());
            assert!(dance_sequence_for_mode(mode, seq_idx + CLUB_DANCE_SEQUENCES.len()).is_none());
        }
        let pole = DanceMode::Pole {
            pole_pos: Vec3::ZERO, floor_z: 0.0, stand_pos: Vec3::ZERO, stand_yaw: 0.0,
            nudge_pos: Vec3::ZERO, nudge_yaw: 0.0, exit_pos: Vec3::ZERO, exit_yaw: 0.0,
            locked_ped: 0, started_ms: 0,
        };
        assert_eq!(dance_sequence_for_mode(pole, 0).map(|s| s.label), Some(POLE_ROUTINES[0].label));
        // Bank indices wrap, so one past the last routine returns to the first one.
        assert_eq!(
            dance_sequence_for_mode(pole, POLE_ROUTINES.len()).map(|s| s.label),
            Some(POLE_ROUTINES[0].label)
        );
    }


    #[test]
    fn pole_routines_use_verified_name_table_hashes_and_grips() {
        let mut steps = 0usize;
        let mut transitions = 0usize;
        let mut covered = std::collections::BTreeSet::new();
        for seq in POLE_ROUTINES {
            assert!(!seq.steps.is_empty());
            assert_ne!(bbc_mods::i18n::translate_for("zh-CN", seq.label), seq.label);
            for step in seq.steps {
                assert_eq!(joaat32(step.dict_name), step.dict_hash, "dict in '{}'", seq.label);
                assert_eq!(joaat32(step.clip_name), step.clip_hash, "clip in '{}'", seq.label);
                // Big Stage flourishes / pole-to-pole transitions run their full authored
                // 6.57..26.33s duration; other routines keep short loop-step holds.
                let max_hold = if seq.label == "Delights Big Stage Pole Routine" {
                    30_000
                } else {
                    6_000
                };
                assert!(step.hold_ms >= 2_000 && step.hold_ms <= max_hold);
                let mv = step
                    .pole_move
                    .expect("every pole-routine step needs a calibrated grip");
                if let Some(i) = POLE_MOVES.iter().position(|m| m.label == mv.label) {
                    covered.insert(i);
                }
                steps += 1;
                if !step.looping {
                    transitions += 1;
                }
            }
        }
        assert_eq!(POLE_ROUTINES.len(), 16);
        assert_eq!(steps, 96);
        assert_eq!(transitions, 45);
        assert_eq!(pole_routine_step_total(), 96);
    }

    #[test]
    fn big_stage_hold_ms_match_authored_clip_durations() {
        // RSC8 `clip_obj(+0x78)` playback durations of `delights@big_stage.zcd`
        // (30 fps, 264 clips / 71 .anim groups verified by exact binding).
        let expected = [26333, 6567, 15733, 15133, 12933, 18133];
        let seq = POLE_ROUTINES
            .iter()
            .find(|s| s.label == "Delights Big Stage Pole Routine")
            .expect("Big Stage routine");
        assert_eq!(seq.steps.len(), expected.len());
        for (step, ms) in seq.steps.iter().zip(expected) {
            assert_eq!(step.hold_ms, ms, "clip '{}'", step.clip_name);
        }
    }

    #[test]
    fn pole_routines_dispatch_their_authored_steps() {
        let pole = DanceMode::Pole {
            pole_pos: Vec3::ZERO, floor_z: 0.0, stand_pos: Vec3::ZERO, stand_yaw: 0.0,
            nudge_pos: Vec3::ZERO, nudge_yaw: 0.0, exit_pos: Vec3::ZERO, exit_yaw: 0.0,
            locked_ped: 0, started_ms: 0,
        };
        assert_eq!(dance_move_count(pole), POLE_ROUTINES.len());
        for (ri, seq) in POLE_ROUTINES.iter().enumerate() {
            for (si, step) in seq.steps.iter().enumerate() {
                let req = dance_request_for_step(pole, ri, si, 1_000, None).unwrap();
                assert_eq!(req.label, seq.label);
                assert_eq!(req.dict_hash, step.dict_hash);
                assert_eq!(req.clip_hash, step.clip_hash);
                assert_eq!(req.looping, step.looping);
                assert_eq!(req.hold_ms, step.hold_ms);
                assert_eq!(
                    req.pole_move,
                    step.pole_move.map(|mv| native_grip_for_clip(mv, step.clip_name))
                );
                assert_eq!(pole_anchor_for_step(ri, si).label, step.pole_move.unwrap().label);
            }
            let wrapped = dance_request_for_step(pole, ri, seq.steps.len(), 1_000, None).unwrap();
            assert_eq!(wrapped.clip_hash, seq.steps[0].clip_hash);
        }
    }

    #[test]
    fn walk_up_release_clears_handoff_without_queuing_driver_cleanup() {
        for phase in [
            SolicitPhase::ClientWalkingToPlayer,
            SolicitPhase::ClientWaiting,
            SolicitPhase::AtSecludedSpot,
            SolicitPhase::InScene,
            SolicitPhase::PayoutAndDismiss,
        ] {
            for declined in [true, false] {
                let mut st = EscortState::new();
                st.solicit = phase;
                st.client_ped = 123;
                st.walk_up_handle = Some(42);
                st.walk_up_launch_ready = true;
                st.pending_launch_scene = Some(None);
                release_client_inner(&mut st, declined, 1000);
                assert_eq!(st.client_ped, 0);
                assert_eq!(st.walk_up_handle, None);
                assert!(st.pending_dismiss_client.is_none());
                assert!(!st.walk_up_launch_ready && st.pending_launch_scene.is_none());
                assert_eq!(
                    st.ambient_declined_peds
                        .is_cooled_down(42, 1001),
                    declined
                );
            }
        }
        let mut driver = EscortState::new();
        driver.client_ped = 123;
        driver.client_veh = 456;
        release_client_inner(&mut driver, true, 1000);
        assert_eq!(driver.pending_dismiss_client.map(|(p, v, ..)| (p, v)), Some((123, 456)));
    }

    #[test]
    fn ambient_deals_skip_the_car_and_driver_deals_keep_it() {
        assert_eq!(accepted_client_phase(true), SolicitPhase::AtSecludedSpot);
        assert_eq!(accepted_client_phase(false), SolicitPhase::FollowToCar);
    }

}

// -------------------------------------------------------------------------------------
// `upstream/main` (VISF v0.1.27..v0.1.30) version of this module, retained verbatim
// while rebasing the VISE port. The VISE implementation above replaces the standalone
// hook/state architecture, so this reference copy is compiled out.
// -------------------------------------------------------------------------------------
#[cfg(any())]
mod upstream_visf_escort {
//! Female-Side VISF Stripper Pole Dancing, Street Twerking & Street Escort Solicitation Loop.
//!
//! Works for **Lucia** (`LUCIA_MODEL_KEY`) and all Character-Swapped playable female cast members
//! (**Mandy**, **Vicki**, etc. — detected natively on Lucia's ped via `undress::detect_swapped_female_profile`).
//!
//! ## Features
//! 1. **Apartment & Club Stripper Pole Dancing (100% Real native in-game Clips):**
//!    - Detects the real stripper pole in the 50% save apartment (`nm16_apt1b_lounge_pole_tidy`,
//!      `key64 = 0x3224_D252_8650_0794` inside `nm16_apt_1_gfa_bespoke`) plus real strip-club stage
//!      poles via `CObjectPool` / `CBuildingPool` + `WorldProbe` floor snap.
//!    - Shows native bottom-right `CUiPrompt` `[Y / E] Dance on Pole` and streams/plays the game's real
//!      `joh@pole_dancer`, `delights@single_pole_dancer`, `delights@pole_dancer@counterclockwise`, and
//!      `ambient@scenarios@prop@stripperpole` animations via `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`).
//!    - In-dance native `CUiPrompt` controls: `[Y/E] Next Pole Move`, `[X/G] Strip / Restore Outfit`,
//!      `[B] Stop Dancing` (KB+M & Controller).
//! 2. **Twerk Anywhere (On Foot):**
//!    - Toggle anytime on foot as Lucia/Mandy/Vicki via **`T`** (KB) or **`LB + D-Pad Down`** (Controller).
//!    - Streams/plays the game's real `scripted@non_interactive_events@ped_twerk@showoff_twerk` (standing &
//!      hands-on-ground twerk loops) and `ambient@scenarios@stand@dance@twerk@female_a/b` clips.
//! 3. **Street Solicitation -> Client Pulls Up -> Drives & Parks -> VISF Car Sex -> Real Cash Payout:**
//!    - Twerking outdoors near a road enters native mission state (`uiObjectivesDataProvider` bottom-center
//!      objective bar + `CBlipManager` blip + `MAP::SET_BLIP_ROUTE` GPS).
//!    - Attracts a real passing male NPC driver (`CVehiclePool` + `CSeatManager::GetPedInSeat` + `is_ped_male_human` + empty passenger seat),
//!      tasks him to pull up (`TASK_VEHICLE_DRIVE_TO_COORD_LONGRANGE` `0x044D_A330` + `TASK_VEHICLE_PARK` `0x044D_8670`).
//!    - Native `CUiPrompt` `[Y/E] Negotiate with Client` opens the VISE choice alert page
//!      choice dialog (`$200` Keep Outfit / `$350` Naked / Wave Off).
//!    - Lucia boards the front passenger seat (`TASK_ENTER_VEHICLE` seat `0`), client drives to a quiet
//!      secluded spot & parks (or pulls over early anytime via `[X/G] Tell Client to Park Here`, or Lucia
//!      can take the wheel herself), VISF launches its native `car_front` / `car_rear` car sex scene with
//!      skin-tone-matched male genitals + VI CBBE + breast/butt jiggle, and on exit credits real persisted
//!      Green Wallet cash (`CInventory::AddItemAutoResolve` `0x02EC_47E0` + `HUD_REFRESH_ALL_CASH`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::furniture::{self, FurnitureTarget};
use crate::furniture_catalog::FurnitureKind;
use crate::math::{Vec3, joaat32};
use crate::native_ui::KitchenChoice;
use crate::pack::StripLevel;
use crate::rva::{
    ANIM_FLAG_EXTRACT_INITIAL_OFFSET, ANIM_FLAG_LOOPING, ANIM_FLAG_NOT_INTERRUPTABLE,
    ANIM_FLAG_OVERRIDE_PHYSICS, ANIM_FLAG_USE_KINEMATIC_PHYSICS, DEFAULT_NAVMESH_FINAL_HEADING,
    DRIVING_MODE_TAXI, LiveCashSnapshot, PinnedPedModelReq, TASK_ID_CONTROL_MOVEMENT,
    TASK_ID_ENTER_VEHICLE, TASK_ID_SCRIPTED_ANIM, TASK_ID_TURN_TO_FACE_ENTITY,
    TASK_ID_VEHICLE_DRIVE_TO_COORD, WORLD_PROBE_FLAGS_MAP, WORLD_PROBE_FLAGS_MAP_AND_PROPS,
    add_native_blip_modifier_locked, add_player_cash_locked, clear_native_blip_route_locked,
    clear_native_objective_text, clear_ped_tasks_immediately_real_locked,
    clear_ped_tasks_primary_locked, clear_ped_tasks_real_locked, clip_initial_mover_pos_locked,
    configure_escort_client_ped_locked,
    create_native_blip_at_coords_locked, default_model_look, does_anim_dict_exist_locked,
    entity_basis_and_pos, entity_bone_world_pos, entity_handle, entity_is_visible, entity_model_key64_and_aabb,
    entity_world_pos, entity_yaw, find_model_look_by_outfit, find_vehicle_front_occupants,
    for_each_live_building, for_each_live_object, for_each_live_ped, for_each_live_vehicle,
    gameplay_cam_frame, get_anim_clip_locked, get_interior_at_coords,
    get_script_task_status_locked, has_anim_dict_loaded_locked, has_current_script_handler_locked,
    has_look_loaded, is_cellphone_active, is_first_person_view_active, is_lucia_ped,
    is_ped_dead_or_dying, is_ped_in_group_of_locked, is_ped_live, is_ped_male_human, is_ped_task_active,
    is_script_task_active_locked, is_vehicle_live, local_player_ped, ped_current_vehicle,
    ped_gender_debug, play_text_alert_sound, probe_world_ray, queue_destroy_entity_locked,
    refresh_native_hud_cash_locked, remove_native_blip_locked, remove_ped_from_group_locked,
    request_anim_dict_locked,
    script_cam_configure_locked, script_cam_create_locked, script_cam_destroy_locked,
    script_cam_exists_locked, script_cam_render_locked, script_cam_set_active_locked,
    set_entity_coords_locked,
    set_group_formation_locked, set_group_separation_range_locked, set_native_blip_coords_locked,
    set_native_blip_route_locked, set_native_gps_blip_locked, set_native_objective_text,
    set_ped_as_group_member_locked, set_ped_config_flag_locked, set_ped_into_vehicle_locked,
    set_ped_never_leaves_group_locked, set_ped_passenger_opt_locked,
    set_vehicle_exclusive_driver_locked, set_vehicle_individual_door_lock_locked,
    set_vehicle_lock_flag_locked, snapshot_player_cash_locked, spawn_world_ped_stock_locked,
    stop_anim_task_locked, task_enter_vehicle_locked, task_follow_nav_mesh_to_coord_locked,
    task_leave_vehicle_locked, task_scripted_anim_at_origin_locked, task_scripted_anim_locked,
    task_turn_ped_to_face_entity_locked, task_vehicle_drive_to_coord_taxi_locked,
    task_vehicle_drive_wander_locked, task_vehicle_park_locked, task_wander_standard_locked,
    unlock_vehicle_doors_locked, vehicle_door_lock_state, vehicle_num_seats,
};
use crate::undress::{self, MaleNudeProfile};

// ============================================================================
// Constants & Verified Native Catalogs
// ============================================================================

const RATE_KEEP_OUTFIT_USD: u32 = 200;
const RATE_NAKED_USD: u32 = 350;

/// Verified native in-game companion blip style, sprite & GPS modifier hashes
/// (identical to `bootycall.rs` & `mod-burglary/src/burglary.rs`, live-verified on radar + map).
const BLIP_STYLE_OBJECTIVE: u32 = 0x1857_A152;
const BLIP_MODIFIER_GPS_WAYPOINT: u32 = 0x17A6_64B2;

/// Verified adult male street client archetypes (reused from live-verified `pester.rs` male cast,
/// spawned via `bootycall.rs`'s `POPTYPE_MISSION` pipeline so clients never despawn mid-encounter).
#[derive(Clone, Copy)]
struct StreetClientArchetype {
    name: &'static str,
    model_key: u64,
    outfit_id: u32,
    nude_profile: MaleNudeProfile,
}

const STREET_CLIENT_ROSTER: &[StreetClientArchetype] = &[
    StreetClientArchetype {
        name: "Mateo",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: 0x78E3_6BA3,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Devon",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x1F9D_7095,
        nude_profile: MaleNudeProfile::deep_brown(),
    },
    StreetClientArchetype {
        name: "Luke",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: 0xF5A1_57D8,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Rafa",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0xA2A7_F6AC,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Nico",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: 0xA3C1_5B42,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Tariq",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x7C45_A9E8,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
];

/// Ped world Z offset above physical floor (`SKEL_L_Toe0 ~ -0.966 m`).
const PED_STANDING_HALF_HEIGHT: f32 = 0.965;
/// Distance from the true pole cylinder axis where Lucia anchors while dancing (`0.0m`:
/// Native pole clips orbit around the local `(0, 0)` pole axis; collision is disabled + root
/// frozen at `tid == 0` so Havok cannot push her off the solid `CBuilding` pole).
const POLE_EXIT_STANDOFF_M: f32 = 0.72;
/// Maximum distance from a stripper pole to show `[Y / E] Dance on Pole`.
const POLE_PROMPT_MAX_DIST_M: f32 = 1.95;

/// Verified 64-bit `mm3_64` archetype keys for the composite apartment lounge+pole props (`levels.rpf`).
const APT_LOUNGE_POLE_TIDY_KEY: u64 = 0x3224_D252_8650_0794;
const APT_LOUNGE_POLE_KEY: u64 = 0x3A92_0115_7BB4_83B5;

/// Verified 64-bit `mm3_64` archetype keys for real the Xbox title stripper poles (`levels.rpf`).
const STRIPPER_POLE_KEYS: &[u64] = &[
    0x3224_D252_8650_0794, // nm16_apt1b_lounge_pole_tidy (50% save Crosstown Story Apartment!)
    0x3A92_0115_7BB4_83B5, // nm16_apt1b_lounge_pole
    0xCCDB_E5B7_CA57_D115, // prop_am_stripper_pole_01a
    0x643F_6283_3B9F_C25D, // prop_am_strip_pole_01a
    0xDADD_9F56_1770_556B, // prop_strip_pole_01
];

/// Verified native in-game animation move definition (`dict_name` + `clip_name` from `anim.rpf` / `story000.rpf`).
#[derive(Clone, Copy)]
struct NativeDanceMove {
    label: &'static str,
    dict: &'static str,
    /// Optional pre-resolved 32-bit `fwAnimManager` dictionary hash (`0` = compute `joaat32(dict)`).
    dict_hash_override: u32,
    clip: &'static str,
    looping: bool,
    /// Optional pole cylinder base `(x, y, floor_z)` in this clip's authored scene space when the
    /// scene origin is offset from the pole (e.g. `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`
    /// in Crosstown Story Apartment `nm16_apt_1_gfa_bespoke`, where `S_world = (-468.140, 1237.740, 8.850)`
    /// at `0°` yaw and the pole base sits at `(-469.003, 1240.586, 7.097)` -> `(-0.863, +2.846, -1.753)`).
    /// When `Some([px, py, pz])`, `compute_native_pole_origin` places `origin_pos = pole_pos - R(scene_yaw) * P_local`
    /// with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` so the authored pole maps dead-center onto any pole in the world.
    scene_pole_local: Option<[f32; 3]>,
    /// Measured local `(right, fwd)` coordinates in Lucia's frame where this clip's gripping
    /// hand(s) hold the virtual pole; used only when a clip lacks a pole-local authored mover.
    grip_right: f32,
    grip_fwd: f32,
    /// Measured vertical Z offset applied on top of `floor_z + PED_STANDING_HALF_HEIGHT` on frame 0
    /// so each clip lands flush on the stage deck without mid-air spawning.
    base_z_offset: f32,
}

impl NativeDanceMove {
    #[inline]
    fn resolved_dict_hash(self) -> u32 {
        if self.dict_hash_override != 0 {
            self.dict_hash_override
        } else {
            joaat32(self.dict)
        }
    }
}

/// Real native stripper pole dance, Lucia's own apartment pole practice, and Jack of Hearts VIP
/// spinning moves verified in `anim.rpf` & `story000.rpf`. Dispatched natively via
/// `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`) with world scene origin (`initial_pos` +
/// `initial_rot` in degrees) + kinematic physics + `AF_EXTRACT_INITIAL_OFFSET`.
/// Non-looping spin clips automatically advance to the next looping pose on completion.
const POLE_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Pole Pose B (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "b_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.36,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Lucia Pole Practice",
        dict: "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction",
        dict_hash_override: 0,
        clip: "pole_dance_practice_lucia",
        looping: true,
        // Verified to 1mm in `story000.rpf sub=371 #24` (`0x3059_5318`) + `nm16_apt_1_gfa_bespoke`:
        // scene origin `S = (-468.140, 1237.740, 8.850)` @ 0deg; pole base `(-469.003, 1240.586, 7.097)`.
        scene_pole_local: Some([-0.863, 2.846, -1.753]),
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose B (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "b_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.01,
        grip_fwd: 0.33,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CCW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_b",
        dict_hash_override: 0,
        clip: "low_b_pole_main_trans_low_d_pole_ccw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose A (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "a_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.05,
        grip_fwd: -0.06,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin 180 (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_180_long_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Delights Pole Spin",
        dict: "scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise",
        dict_hash_override: 0,
        clip: "cc_idle_00_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.09,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (High)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c",
        dict_hash_override: 0,
        clip: "high_c_pole_main_trans_high_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose C (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
        dict_hash_override: 0,
        clip: "c_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.10,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low D)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d",
        dict_hash_override: 0,
        clip: "low_d_pole_main_trans_low_a_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Twerk (Front)",
        dict: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.38,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose A (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "a_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.07,
        base_z_offset: 0.0,
    },
];

/// Real native street / free-roam standing & floor twerk moves verified in `anim.rpf`.
const TWERK_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Standing Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip: "1f_standing_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Hands-on-Ground Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip: "1f_hands_on_ground_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Street Twerk (Style A)",
        dict: "ambient@scenarios@stand@dance@twerk@female_a@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Street Twerk (Style B)",
        dict: "ambient@scenarios@stand@dance@twerk@female_b@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
];

/// Curated quiet Leonida pull-offs / beach lots / motels used as preferred secluded car-sex spots
/// when within `100m..650m` of pickup (and clear of dense/hostile NPC clusters); falls back to a
/// `WorldProbe`-validated, low-NPC-density off-axis quiet spot `~220m` away if outside range.
const SECLUDED_SPOTS: &[(&str, [f32; 3])] = &[
    ("Vice Beach Quiet Pull-Off", [1855.0, 1410.0, 3.2]),
    ("Ocean View Back Lot", [1760.0, 980.0, 3.5]),
    ("Key Lento Cove Pull-Off", [-2260.0, -5450.0, 4.2]),
    ("Keys Causeway Overlook", [-1940.0, -5210.0, 4.0]),
    ("Port Gellhorn Motel Back Lot", [-2815.0, 560.0, 4.0]),
    ("Port Gellhorn Dock Yard", [-3050.0, 420.0, 3.6]),
    ("Bayside Marina Lot", [420.0, 1180.0, 2.8]),
    ("South Beach Alley", [1620.0, 240.0, 3.4]),
    ("Starlet Motel Parking", [-5280.0, 3390.0, 65.0]),
    ("Ambrosia Industrial Lot", [-3140.0, -6480.0, 3.5]),
];

// ============================================================================
// State Machine Types
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct StripperPoleTarget {
    entity: usize,
    key64: u64,
    is_building: bool,
    /// True world OBB center of the metal pole cylinder (`raw_pos + right*mid.x + fwd*mid.y + up*mid.z`).
    world_pos: Vec3,
    /// Raw entity matrix pivot before local AABB midpoint transform (logged for diagnostics).
    raw_pos: Vec3,
    bb_min: Vec3,
    bb_max: Vec3,
    floor_z: f32,
    dist_2d: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum DanceMode {
    None,
    Pole {
        pole_pos: Vec3,
        floor_z: f32,
        stand_pos: Vec3,
        stand_yaw: f32,
        nudge_pos: Vec3,
        nudge_yaw: f32,
        exit_pos: Vec3,
        exit_yaw: f32,
        locked_ped: usize,
        started_ms: u64,
    },
    StreetTwerk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoloOutfitStage {
    Clothed,
    TopOff,
    FullNude,
}

struct TwerkNotice {
    min_delay_ms: u64,
    chance_pct: u32,
    parked_delay_ms: u64,
}

impl SoloOutfitStage {
    fn twerk_notice(self) -> TwerkNotice {
        match self {
            Self::Clothed => TwerkNotice { min_delay_ms: 6_500, chance_pct: 12, parked_delay_ms: 18_000 },
            Self::TopOff => TwerkNotice { min_delay_ms: 4_000, chance_pct: 28, parked_delay_ms: 12_000 },
            Self::FullNude => TwerkNotice { min_delay_ms: 2_000, chance_pct: 45, parked_delay_ms: 8_000 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrafficScan {
    PassingOnly,
    PassingThenParked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SolicitPhase {
    Idle,
    /// Lucia is twerking outdoors and waiting for a driver to notice her.
    Soliciting,
    /// Streaming & spawning a persistent `POPTYPE_MISSION` male companion client into a nearby car.
    SpawningClient,
    /// A real male client companion noticed her and is pulling over (with live companion map blip).
    ClientApproaching,
    /// A pedestrian or a driver who has pulled over is approaching Lucia.
    ClientWalkingToPlayer,
    /// Client is standing right in front of Lucia (or beside his car) waiting to negotiate.
    ClientWaiting,
    /// VISE choice alert page is open for rate/service selection.
    Negotiating,
    /// Deal accepted: client walks back into his driver seat; Lucia follows him & hops in passenger!
    FollowToCar,
    /// Both in car; client is driving to a secluded spot (or player took the wheel).
    DrivingToSpot,
    /// Arrived at secluded spot (or player hit "Park Here"); waiting for car to settle.
    Parking,
    /// Parked at the secluded spot! Player can start inside the car (Front Seat / Backseat / Truck Bed)
    /// OR walk out of the car so the client follows on foot (`CPedGroup`) for Car Hood/Trunk/Side, Wall,
    /// or open Public/Street scenes — all crediting the agreed payout on completion!
    AtSecludedSpot,
    /// VISF escort scene (car, hood, wall, or public) is actively running.
    InScene,
    /// Scene finished; cash credited, waiting for outfit restore before client drives off.
    PayoutAndDismiss,
}

#[derive(Clone, Copy, Debug)]
struct AnimRequest {
    dict_hash: u32,
    clip_hash: u32,
    label: &'static str,
    dict_name: &'static str,
    clip_name: &'static str,
    looping: bool,
    requested_ms: u64,
    dispatched_ms: u64,
    dict_requested: bool,
    dict_loaded: bool,
    dispatched: bool,
    attempts_remaining: usize,
}

#[derive(Clone, Copy, Debug)]
struct PendingEscortCashVerify {
    before: LiveCashSnapshot,
    added_usd: u32,
    op_id: u32,
    verify_at_ms: u64,
}

struct EscortState {
    // Pole detection
    nearby_pole: Option<StripperPoleTarget>,
    snapped_stage_poles: Vec<(Vec3, f32, f32)>,
    last_pole_scan_ms: u64,
    last_logged_pole_sig: (usize, u64),

    // Active solo dance (pole or street twerk)
    dance_mode: DanceMode,
    move_idx: usize,
    anim_req: Option<AnimRequest>,
    active_anim: Option<(u32, u32)>,
    pending_stop_anim: Option<(u32, u32)>,
    pending_pole_exit: Option<(Vec3, Vec3, f32)>,
    pending_pole_renudge_at_ms: u64,
    pole_ground_next_ms: u64,
    pole_ground_samples_left: u8,
    pole_cam_id: i32,
    pole_cam_rendering: bool,
    pole_cam_initialized: bool,
    pole_cam_yaw: f32,
    pole_cam_pitch: f32,
    pole_cam_dist: f32,
    pole_cam_fov: f32,
    pole_cam_smooth_focus: Vec3,
    pole_cam_smooth_dist: f32,
    pole_cam_ceiling_z: f32,
    pole_cam_wall_dist: f32,
    pole_cam_last_probe_ms: u64,
    pole_cam_delta_yaw: f32,
    pole_cam_delta_pitch: f32,
    pole_cam_delta_dist: f32,
    solo_outfit: SoloOutfitStage,
    pending_clear_player_tasks: bool,
    pending_clear_force_idle: bool,

    // Street solicitation & client car-sex loop
    solicit: SolicitPhase,
    client_ped: usize,
    client_veh: usize,
    client_configured: bool,
    client_exited_car_cmd_sent: bool,
    taxi_ride_flags_applied: bool,
    driver_door_locked: bool,
    client_enter_task_active: bool,
    player_enter_task_active: bool,
    pending_clear_player_ride_flags: bool,
    pending_player_board_car: bool,
    client_entered_phase_ms: u64,
    last_traffic_scan_ms: u64,
    notice_roll_counter: u64,
    last_scan_log_ms: u64,
    last_drive_cmd_ms: u64,
    preboard_hold_cmd_ms: u64,
    // Persistent companion client spawner (`bootycall.rs` `POPTYPE_MISSION` pipeline)
    spawn_roster_idx: usize,
    spawn_target_veh: usize,
    spawn_model_req: Option<Box<PinnedPedModelReq>>,
    spawn_look_checked: bool,
    spawn_look12: Option<[u8; 12]>,
    spawn_look_wait_ms: u64,
    pending_release_model_req: bool,
    pullup_pos: Vec3,
    walk_target_pos: Vec3,
    walk_target_yaw: f32,
    secluded_spot: Vec3,
    secluded_spot_name: &'static str,
    agreed_rate_usd: u32,
    agreed_naked: bool,
    park_early_requested: bool,
    car_still_since_ms: u64,
    both_seated_since_ms: u64,
    player_out_of_car_since_ms: u64,
    last_car_pos: Vec3,
    last_car_check_ms: u64,
    spot_walked_out: bool,
    spot_primary_target: Option<FurnitureTarget>,
    spot_secondary_target: Option<FurnitureTarget>,
    last_spot_group_check_ms: u64,
    pending_launch_scene: Option<Option<FurnitureTarget>>,
    pending_payout_usd: u32,
    pending_cash_verify: Option<PendingEscortCashVerify>,
    pending_dismiss_client: Option<(usize, usize)>,
    declined_vehs: Vec<(usize, u64)>,
    ambient: crate::ambient::Schedule,
    ambient_declined_peds: crate::flirt::CooldownList,
    pending_walk_up: Option<crate::ambient::Candidate>,
    walk_up_handle: Option<u32>,
    walk_up_launch_ready: bool,

    // Native HUD & blips
    blip_handle: i32,
    blip_wants_route: bool,
    desired_blip_pos: Option<(Vec3, &'static str, bool)>,
    last_blip_update_ms: u64,
    desired_objective: Option<String>,
    last_objective_sent: String,
    last_objective_ms: u64,

    // Desired native CUiPrompt labels (`slot[6..9]`)
    prompt_primary: Option<&'static str>,
    prompt_secondary: Option<&'static str>,
    prompt_cancel: Option<&'static str>,
    prompts_dirty: bool,
    was_club_owned: bool,
}

impl EscortState {
    fn start_soliciting(&mut self, now: u64) {
        self.solicit = SolicitPhase::Soliciting;
        self.client_entered_phase_ms = now;
        self.last_traffic_scan_ms = now;
    }

    fn traffic_scan(&mut self, now: u64, roll: impl FnOnce(u64) -> u32) -> Option<TrafficScan> {
        if now.saturating_sub(self.last_traffic_scan_ms) < 600 {
            return None;
        }
        self.last_traffic_scan_ms = now;
        let elapsed = now.saturating_sub(self.client_entered_phase_ms);
        let notice = self.solo_outfit.twerk_notice();
        if elapsed < notice.min_delay_ms {
            return None;
        }
        self.notice_roll_counter = self.notice_roll_counter.wrapping_add(1);
        if roll(self.notice_roll_counter) >= notice.chance_pct {
            return None;
        }
        Some(if elapsed >= notice.parked_delay_ms {
            TrafficScan::PassingThenParked
        } else {
            TrafficScan::PassingOnly
        })
    }

    const fn new() -> Self {
        Self {
            nearby_pole: None,
            snapped_stage_poles: Vec::new(),
            last_pole_scan_ms: 0,
            last_logged_pole_sig: (0, 0),
            dance_mode: DanceMode::None,
            move_idx: 0,
            anim_req: None,
            active_anim: None,
            pending_stop_anim: None,
            pending_pole_exit: None,
            pending_pole_renudge_at_ms: 0,
            pole_ground_next_ms: 0,
            pole_ground_samples_left: 0,
            pole_cam_id: -1,
            pole_cam_rendering: false,
            pole_cam_initialized: false,
            pole_cam_yaw: 0.0,
            pole_cam_pitch: 0.08,
            pole_cam_dist: 1.80,
            pole_cam_fov: 45.0,
            pole_cam_smooth_focus: Vec3::ZERO,
            pole_cam_smooth_dist: 1.80,
            pole_cam_ceiling_z: 0.0,
            pole_cam_wall_dist: 1.80,
            pole_cam_last_probe_ms: 0,
            pole_cam_delta_yaw: 0.0,
            pole_cam_delta_pitch: 0.0,
            pole_cam_delta_dist: 0.0,
            solo_outfit: SoloOutfitStage::Clothed,
            pending_clear_player_tasks: false,
            pending_clear_force_idle: false,
            solicit: SolicitPhase::Idle,
            client_ped: 0,
            client_veh: 0,
            client_configured: false,
            client_exited_car_cmd_sent: false,
            taxi_ride_flags_applied: false,
            driver_door_locked: false,
            client_enter_task_active: false,
            player_enter_task_active: false,
            pending_clear_player_ride_flags: false,
            pending_player_board_car: false,
            client_entered_phase_ms: 0,
            last_traffic_scan_ms: 0,
            notice_roll_counter: 0,
            last_scan_log_ms: 0,
            last_drive_cmd_ms: 0,
            preboard_hold_cmd_ms: 0,
            spawn_roster_idx: 0,
            spawn_target_veh: 0,
            spawn_model_req: None,
            spawn_look_checked: false,
            spawn_look12: None,
            spawn_look_wait_ms: 0,
            pending_release_model_req: false,
            pullup_pos: Vec3::ZERO,
            walk_target_pos: Vec3::ZERO,
            walk_target_yaw: 0.0,
            secluded_spot: Vec3::ZERO,
            secluded_spot_name: "",
            agreed_rate_usd: RATE_KEEP_OUTFIT_USD,
            agreed_naked: false,
            park_early_requested: false,
            car_still_since_ms: 0,
            both_seated_since_ms: 0,
            player_out_of_car_since_ms: 0,
            last_car_pos: Vec3::ZERO,
            last_car_check_ms: 0,
            spot_walked_out: false,
            spot_primary_target: None,
            spot_secondary_target: None,
            last_spot_group_check_ms: 0,
            pending_launch_scene: None,
            pending_payout_usd: 0,
            pending_cash_verify: None,
            pending_dismiss_client: None,
            declined_vehs: Vec::new(),
            ambient: crate::ambient::Schedule::new(),
            ambient_declined_peds: crate::flirt::CooldownList::new(),
            pending_walk_up: None,
            walk_up_handle: None,
            walk_up_launch_ready: false,
            blip_handle: 0,
            blip_wants_route: false,
            desired_blip_pos: None,
            last_blip_update_ms: 0,
            desired_objective: None,
            last_objective_sent: String::new(),
            last_objective_ms: 0,
            prompt_primary: None,
            prompt_secondary: None,
            prompt_cancel: None,
            prompts_dirty: false,
            was_club_owned: false,
        }
    }
}

static STATE: Mutex<EscortState> = Mutex::new(EscortState::new());
static ENABLED: AtomicBool = AtomicBool::new(true);
static SOLICIT_ENABLED: AtomicBool = AtomicBool::new(true);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static HAS_TID0_WORK: AtomicBool = AtomicBool::new(false);
static DANCE_OR_SOLICIT_ACTIVE: AtomicBool = AtomicBool::new(false);
static NEAR_POLE_FAST: AtomicBool = AtomicBool::new(false);
static POLE_CAM_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Lock-free check for whether `escort` has queued main-thread (`tid == 0`) ped task/transform work.
pub fn has_tid0_work() -> bool {
    HAS_TID0_WORK.load(Ordering::Acquire)
}

/// Lock-free check for whether Lucia is actively dancing (pole/twerk) or running street solicitation.
pub fn is_active_dance_or_solicit_fast() -> bool {
    DANCE_OR_SOLICIT_ACTIVE.load(Ordering::Acquire)
}

/// Lock-free check for whether Lucia is standing near a real stripper pole.
pub fn is_near_pole_fast() -> bool {
    NEAR_POLE_FAST.load(Ordering::Acquire)
}

fn sync_active_atomic(st: &EscortState) {
    DANCE_OR_SOLICIT_ACTIVE.store(
        st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle,
        Ordering::Release,
    );
}

fn sync_tid0_work_atomic(st: &EscortState) {
    let has_t0 = st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
        || st.anim_req.is_some_and(|r| !r.dispatched && r.dict_loaded);
    HAS_TID0_WORK.store(has_t0, Ordering::Release);
}

/// Lock-free check for whether the native `camScriptDirector` third-person pole camera is active.
pub fn is_pole_cam_active() -> bool {
    POLE_CAM_ACTIVE.load(Ordering::Acquire)
}

/// Accumulates smooth orbit/zoom deltas (Controller Right Stick + LT/RT, Mouse X/Y + Wheel)
/// for the active native `camScriptDirector` third-person pole camera.
pub fn adjust_pole_cam_orbit(dyaw: f32, dpitch: f32, ddist: f32) {
    if !POLE_CAM_ACTIVE.load(Ordering::Acquire) {
        return;
    }
    if let Ok(mut st) = STATE.try_lock() {
        if dyaw.is_finite() {
            st.pole_cam_delta_yaw += dyaw;
        }
        if dpitch.is_finite() {
            st.pole_cam_delta_pitch += dpitch;
        }
        if ddist.is_finite() {
            st.pole_cam_delta_dist += ddist;
        }
    }
}

/// Pure geometric solver for the native `camScriptDirector` third-person pole orbit camera.
/// Places the camera cleanly behind `focus` at `(yaw, pitch, safe_dist)` while clamping Z
/// strictly below `ceiling_z - 0.30m` and above `floor_z + 0.45m` so climbing high under a
/// low nightclub stage canopy smoothly tilts up without ever clipping or zooming in.
fn compute_pole_script_cam_pose(
    focus: Vec3,
    floor_z: f32,
    ceiling_z: f32,
    yaw: f32,
    pitch: f32,
    safe_dist: f32,
) -> Vec3 {
    let dist = safe_dist.clamp(1.15, 2.45);
    let min_z = floor_z + 0.45;
    let max_z = (ceiling_z - 0.30).max(floor_z + 1.15);
    let raw_z = focus.z + pitch.sin() * dist;
    let cam_z = raw_z.clamp(min_z, max_z);
    let dz = cam_z - focus.z;
    let horiz_dist = (dist * dist - dz * dz)
        .max(1.05 * 1.05)
        .sqrt()
        .min(dist);
    Vec3::new(
        focus.x + yaw.sin() * horiz_dist,
        focus.y + yaw.cos() * horiz_dist,
        cam_z,
    )
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("switch off");
    }
}

pub fn solicit_enabled() -> bool {
    SOLICIT_ENABLED.load(Ordering::Relaxed)
}

pub fn set_solicit_enabled(on: bool) {
    SOLICIT_ENABLED.store(on, Ordering::Relaxed);
}

#[inline]
pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

// ============================================================================
// Pure Geometry & Selection Helpers (Unit-Tested)
// ============================================================================

#[inline]
fn is_catalog_stripper_pole(key64: u64) -> bool {
    key64 != 0 && STRIPPER_POLE_KEYS.contains(&key64)
}

/// Validates whether an indoor upright prop's local AABB matches a real floor-to-ceiling stripper pole.
#[inline]
fn is_geometric_indoor_pole(bb_min: Vec3, bb_max: Vec3, up_z: f32) -> bool {
    if up_z < 0.96 {
        return false;
    }
    let sx = bb_max.x - bb_min.x;
    let sy = bb_max.y - bb_min.y;
    let sz = bb_max.z - bb_min.z;
    if !(0.03..=0.55).contains(&sx) || !(0.03..=0.55).contains(&sy) {
        return false;
    }
    let aspect = sx / sy.max(0.001);
    if !(0.50..=2.00).contains(&aspect) {
        return false;
    }
    (2.00..=9.50).contains(&sz)
}

/// Returns the local-space center of the metal pole cylinder inside a pole archetype.
/// For composite apartment lounge props (`nm16_apt1b_lounge_pole_tidy` / `nm16_apt1b_lounge_pole`),
/// the `CBaseModelInfo` outer AABB (`5.83m x 4.34m`) includes the surrounding zebra rug & floor
/// clutter, so we use the exact metal pole sub-drawable cylinder center verified in `levels.rpf`
/// (`@0x19c0`/`@0x1b30`: `min=(0.060,0.177,-1.384) max=(0.173,0.290,1.397)` -> `(+0.1163,+0.2332,+0.0066)`).
#[inline]
fn pole_local_cylinder_center(key64: u64, bb_min: Vec3, bb_max: Vec3) -> Vec3 {
    if key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY {
        return Vec3::new(0.1163, 0.2332, 0.0066);
    }
    Vec3::new(
        0.5 * (bb_min.x + bb_max.x),
        0.5 * (bb_min.y + bb_max.y),
        0.5 * (bb_min.z + bb_max.z),
    )
}

/// Computes a vertical Z adjustment for a frozen pole-dance anchor so Lucia's lowest contact
/// bone (toes, feet, or floor-resting hand) sits flush on `floor_z` instead of floating above or
/// sinking into the stage deck. Leaves already-grounded poses (`|clearance| <= 0.035m`) and high
/// aerial climbs (`clearance > 0.65m`) untouched.
#[cfg(test)]
pub(crate) fn compute_pole_ground_z_adjustment(
    floor_z: f32,
    toe_min_z: Option<f32>,
    foot_min_z: Option<f32>,
    hand_min_z: Option<f32>,
) -> f32 {
    let mut sole_est = f32::MAX;
    if let Some(z) = toe_min_z {
        sole_est = sole_est.min(z - 0.035);
    }
    if let Some(z) = foot_min_z {
        sole_est = sole_est.min(z - 0.095);
    }
    if let Some(z) = hand_min_z {
        sole_est = sole_est.min(z - 0.045);
    }
    if !sole_est.is_finite() || sole_est > 1e8 {
        return 0.0;
    }
    let clearance = sole_est - floor_z;
    if clearance > 0.035 && clearance <= 0.65 {
        -clearance.clamp(0.0, 0.55)
    } else if clearance < -0.035 && clearance >= -0.45 {
        (-clearance).clamp(0.0, 0.35)
    } else {
        0.0
    }
}

/// Normalizes an angle in radians into `[-PI, PI]`.
#[inline]
fn normalize_yaw_rad(mut yaw: f32) -> f32 {
    while yaw > std::f32::consts::PI {
        yaw -= std::f32::consts::TAU;
    }
    while yaw < -std::f32::consts::PI {
        yaw += std::f32::consts::TAU;
    }
    yaw
}

/// Picks the closest yaw to `preferred_yaw` for which `is_open(yaw)` holds, sweeping symmetrically
/// in increasing angular steps so a player approaching from a stage lip or wall smoothly rotates
/// onto the nearest open solid stage deck facing the pole.
pub(crate) fn select_open_pole_yaw(preferred_yaw: f32, mut is_open: impl FnMut(f32) -> bool) -> f32 {
    const OFFSETS_DEG: &[f32] = &[
        0.0, 15.0, -15.0, 30.0, -30.0, 45.0, -45.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0,
        150.0, -150.0, 180.0,
    ];
    for &deg in OFFSETS_DEG {
        let cand = normalize_yaw_rad(preferred_yaw + deg.to_radians());
        if is_open(cand) {
            return cand;
        }
    }
    normalize_yaw_rad(preferred_yaw)
}

/// Computes `(origin_pos, scene_yaw_rad, use_extract_initial_offset)` for native
/// `TASK_SCRIPTED_ANIMATION` pole dispatch:
/// - If `crClip::GetInitialTransform` reports a pole-local authored initial mover offset
///   (`0.02 < |xy| <= 0.85`, as in Rockstar's `joh@pole_dancer` / `club_joh_vip_pole_dancer` /
///   `delights@pole_dancer` clips), anchors the native scene origin directly on `pole_pos` (plus
///   any live user `nudge_pos`), rotates `scene_yaw_rad` so `clip_init.xy` lands directly on the
///   `WorldProbe`-verified open approach side `away = (+sin(eff_yaw), -cos(eff_yaw))` (preventing
///   clipping into the apartment coffee table / couch / stage edge!), and enables
///   `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`.
///   Clips authored relative to the deck (`m.z >= 0.45`) anchor at `floor_z`; clips authored
///   relative to standing ped center (`m.z < 0.45`) anchor at `floor_z + PED_STANDING_HALF_HEIGHT`.
/// - If the clip has zero horizontal mover (`|xy| <= 0.02`, e.g. `ambient@scenarios@prop@stripperpole`
///   base clips) OR a room-scale cutscene offset (`|xy| > 0.85`, where the authored scene origin is
///   away from the pole), anchors directly at `compute_pole_move_anchor` with `scene_yaw_rad = eff_yaw`
///   and `use_extract = false` so Lucia never teleports into a nearby wall or furniture.
fn compute_native_pole_origin(
    pole_pos: Vec3,
    floor_z: f32,
    eff_yaw: f32,
    nudge_pos: Vec3,
    clip_init_mover: Option<Vec3>,
    mv: NativeDanceMove,
) -> (Vec3, f32, bool) {
    if let Some(m) = clip_init_mover {
        if let Some([px, py, pz]) = mv.scene_pole_local {
            // Room-origin vignette clip whose pole base sits at `P_local = (px, py, pz)` in
            // authored scene space (e.g. Lucia's `ig1_stripper_pole_interaction` in `nm16_apt_1`).
            // Rotate the scene around the pole so `rel = clip_init - P_local` starts along the
            // `WorldProbe`-verified open approach ray `away`, then offset `origin_pos = pole_pos
            // - R(scene_yaw) * P_local` so the authored pole at `P_local` maps dead-center onto
            // `pole_pos` (at `floor_z`) with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`.
            let rel_x = m.x - px;
            let rel_y = m.y - py;
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let scene_yaw_rad = if rel_x.hypot(rel_y) > 0.02 {
                normalize_yaw_rad(desired_away_ang - rel_y.atan2(rel_x))
            } else {
                normalize_yaw_rad(eff_yaw)
            };
            let (sy, cy) = scene_yaw_rad.sin_cos();
            let rx = cy * px - sy * py;
            let ry = sy * px + cy * py;
            return (
                Vec3::new(
                    pole_pos.x - rx + nudge_pos.x,
                    pole_pos.y - ry + nudge_pos.y,
                    floor_z - pz + nudge_pos.z,
                ),
                scene_yaw_rad,
                true,
            );
        }
        let xy = m.x.hypot(m.y);
        if xy > 0.02 && xy <= 0.85 {
            let origin_z = if m.z >= 0.45 {
                floor_z
            } else {
                floor_z + PED_STANDING_HALF_HEIGHT
            };
            // Desired open-space angle `away = (+sin(eff_yaw), -cos(eff_yaw))` has polar angle
            // `eff_yaw - FRAC_PI_2`; rotating `clip_init` by `scene_yaw_rad` lands it on `away`.
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let clip_ang = m.y.atan2(m.x);
            let scene_yaw_rad = normalize_yaw_rad(desired_away_ang - clip_ang);
            return (
                Vec3::new(
                    pole_pos.x + nudge_pos.x,
                    pole_pos.y + nudge_pos.y,
                    origin_z + nudge_pos.z,
                ),
                scene_yaw_rad,
                true,
            );
        }
    }
    let anchor = compute_pole_move_anchor(
        pole_pos,
        floor_z,
        eff_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    )
    .add(nudge_pos);
    (anchor, normalize_yaw_rad(eff_yaw), false)
}

/// Computes Lucia's world anchor position for a specific pole move with measured local hand-grip
/// offset `(grip_right, grip_fwd)` and frame-0 `base_z_offset`, placing her gripping hand(s)
/// dead-center on `pole_center` and her feet/floor-hand flush on `floor_z`.
#[inline]
fn compute_pole_move_anchor(
    pole_center: Vec3,
    floor_z: f32,
    yaw: f32,
    grip_right: f32,
    grip_fwd: f32,
    base_z_offset: f32,
) -> Vec3 {
    // Engine basis: fwd = (-sin(yaw), cos(yaw)), right = (cos(yaw), sin(yaw))
    let (sy, cy) = yaw.sin_cos();
    let fx = -sy;
    let fy = cy;
    let rx = cy;
    let ry = sy;
    Vec3::new(
        pole_center.x - rx * grip_right - fx * grip_fwd,
        pole_center.y - ry * grip_right - fy * grip_fwd,
        floor_z + PED_STANDING_HALF_HEIGHT + base_z_offset,
    )
}

/// Computes `(anchor_pos, stand_yaw, exit_pos, exit_yaw)` for a chosen `stand_yaw` facing the pole.
#[inline]
fn compute_pole_transforms_with_yaw(
    pole_center: Vec3,
    floor_z: f32,
    stand_yaw: f32,
    mv: NativeDanceMove,
    exit_standoff: f32,
) -> (Vec3, f32, Vec3, f32) {
    let (sy, cy) = stand_yaw.sin_cos();
    // `fwd = (-sy, cy)` points toward the pole; `away = (sy, -cy)` points away from the pole.
    let anchor = compute_pole_move_anchor(
        pole_center,
        floor_z,
        stand_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    );
    let exit_pos = Vec3::new(
        pole_center.x + sy * exit_standoff,
        pole_center.y - cy * exit_standoff,
        floor_z + PED_STANDING_HALF_HEIGHT,
    );
    (anchor, stand_yaw, exit_pos, stand_yaw)
}

/// Computes `(anchor_pos, stand_yaw, exit_pos, exit_yaw)` for pole dancing:
/// - `stand_yaw` faces toward the pole from Lucia's approach side so she dances on the open room side.
/// - `anchor_pos` applies the active move's measured `(grip_right, grip_fwd, base_z_offset)` so her
///   gripping hand(s) wrap dead-center around the real metal pole cylinder and her feet sit flush.
/// - `exit_pos` is a safe grounded dismount point `POLE_EXIT_STANDOFF_M` clear of the pole on her
///   approach side, used BEFORE re-enabling collision & unfreezing on Stop Dancing.
#[cfg(test)]
fn compute_pole_transforms(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(player_pos.x - pole_center.x, player_pos.y - pole_center.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    // Facing TOWARD pole (`-away`), matching engine `fwd = (-sin(yaw), cos(yaw))`.
    let to_pole = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_pole.x).atan2(to_pole.y);
    compute_pole_transforms_with_yaw(pole_center, floor_z, yaw, mv, POLE_EXIT_STANDOFF_M)
}

/// Selects the true flat floor Z around an apartment or non-stage pole from candidate downward
/// `WorldProbe` hits, rejecting elevated furniture surfaces (glass coffee table, couch cushions,
/// pole base flanges > `player_floor_z + 0.12m`) and drop-offs (< `player_floor_z - 0.22m`).
pub(crate) fn select_flat_pole_floor_z(player_floor_z: f32, candidate_hits: &[f32]) -> f32 {
    let mut min_valid = f32::INFINITY;
    let mut valid = [0.0f32; 8];
    let mut count = 0usize;
    for &z in candidate_hits {
        if z.is_finite() && z <= player_floor_z + 0.12 && z >= player_floor_z - 0.22 {
            if count < valid.len() {
                valid[count] = z;
                count += 1;
            }
            if z < min_valid {
                min_valid = z;
            }
        }
    }
    if count == 0 {
        return player_floor_z;
    }
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &valid[..count] {
        if (z - min_valid) <= 0.04 {
            sum += z;
            n += 1;
        }
    }
    (sum / (n.max(1) as f32)).clamp(player_floor_z - 0.15, player_floor_z + 0.12)
}

/// Checks via live `WorldProbe` whether standing at `yaw` facing `pole_center` keeps Lucia squarely
/// on solid same-level floor/stage deck (`|deck_z - floor_z| <= 0.14m`) with horizontal clearance
/// behind her at chest height (`+1.05m`) and optionally knee/coffee-table height (`+0.42m`).
fn is_pole_yaw_open_on_deck(pole_center: Vec3, floor_z: f32, yaw: f32, check_low_furniture: bool) -> bool {
    let (sy, cy) = yaw.sin_cos();
    let back_x = sy;
    let back_y = -cy;
    // 1) Solid same-level floor where Lucia stands (0.48m back from pole axis)
    let sx = pole_center.x + back_x * 0.48;
    let sy_p = pole_center.y + back_y * 0.48;
    let Some(hit) = probe_world_ray(
        Vec3::new(sx, sy_p, floor_z + 0.85),
        Vec3::new(sx, sy_p, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    ) else {
        return false;
    };
    if (hit.z - floor_z).abs() > 0.14 {
        return false;
    }
    // 2) Horizontal clearance behind Lucia at chest height (skip the pole's own 0.10m core)
    let clear_start = Vec3::new(pole_center.x + back_x * 0.12, pole_center.y + back_y * 0.12, floor_z + 1.05);
    let clear_end = Vec3::new(pole_center.x + back_x * 0.65, pole_center.y + back_y * 0.65, floor_z + 1.05);
    if probe_world_ray(clear_start, clear_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
        return false;
    }
    // 3) Low furniture clearance (coffee table / couch / ottoman at +0.42m above floor)
    if check_low_furniture {
        let low_start = Vec3::new(pole_center.x + back_x * 0.14, pole_center.y + back_y * 0.14, floor_z + 0.42);
        let low_end = Vec3::new(pole_center.x + back_x * 0.68, pole_center.y + back_y * 0.68, floor_z + 0.42);
        if probe_world_ray(low_start, low_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
            return false;
        }
    }
    true
}

/// Live `WorldProbe`-validated variant of `compute_pole_transforms`: keeps Lucia's natural approach
/// direction when open on the floor/stage deck, and smoothly rotates to the nearest open angle
/// (preferring full knee+chest clearance away from low furniture like the apartment coffee table)
/// if the approach direction would hang off a stage edge or clip a table/wall/railing.
fn compute_pole_transforms_live(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(player_pos.x - pole_center.x, player_pos.y - pole_center.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let preferred_yaw = away.x.atan2(-away.y); // same as (-(-away.x)).atan2(-away.y)
    let mut any_full_open = false;
    let stand_yaw_full = select_open_pole_yaw(preferred_yaw, |y| {
        let ok = is_pole_yaw_open_on_deck(pole_center, floor_z, y, true);
        if ok {
            any_full_open = true;
        }
        ok
    });
    let stand_yaw = if any_full_open {
        stand_yaw_full
    } else {
        select_open_pole_yaw(preferred_yaw, |y| {
            is_pole_yaw_open_on_deck(pole_center, floor_z, y, false)
        })
    };
    // Ensure exit point lands on solid stage deck too (pull in to 0.50m if 0.78m is past the lip).
    let (sy, cy) = stand_yaw.sin_cos();
    let ex_full_x = pole_center.x + sy * POLE_EXIT_STANDOFF_M;
    let ex_full_y = pole_center.y - cy * POLE_EXIT_STANDOFF_M;
    let full_exit_ok = probe_world_ray(
        Vec3::new(ex_full_x, ex_full_y, floor_z + 0.85),
        Vec3::new(ex_full_x, ex_full_y, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    )
    .is_some_and(|h| (h.z - floor_z).abs() <= 0.18);
    let exit_standoff = if full_exit_ok { POLE_EXIT_STANDOFF_M } else { 0.50 };
    compute_pole_transforms_with_yaw(pole_center, floor_z, stand_yaw, mv, exit_standoff)
}

/// Counts live ambient NPCs within `radius_m` of `pt` (excluding the local player) so secluded
/// car-sex destinations actively avoid crowded blocks and neighborhood gang clusters.
fn count_ambient_peds_near(pt: Vec3, radius_m: f32) -> usize {
    let skip = local_player_ped().unwrap_or(0);
    let mut count = 0usize;
    for_each_live_ped(skip, |ped, pos, _| {
        if !is_ped_dead_or_dying(ped) && pos.dist_2d(pt) <= radius_m {
            count += 1;
        }
    });
    count
}

/// Picks the best real secluded spot for the street client to drive to (100m..650m away from `origin`),
/// preferring low-NPC curated Leonida pull-offs / beach lots / motels, or scoring 8 `WorldProbe`-validated
/// off-axis dry-ground candidates `180m..270m` away by lowest live NPC density.
fn pick_secluded_spot(origin: Vec3, veh_fwd: Vec3) -> (&'static str, Vec3) {
    let mut best: Option<(&'static str, Vec3, f32)> = None;
    for &(name, raw) in SECLUDED_SPOTS {
        let pt = Vec3::new(raw[0], raw[1], raw[2]);
        let d = origin.dist_2d(pt);
        if !(100.0..=650.0).contains(&d) {
            continue;
        }
        let peds = count_ambient_peds_near(pt, 45.0);
        // Strongly prefer quiet spots with 0 nearby NPCs around ~240m away.
        let score = (d - 240.0).abs() + (peds as f32) * 140.0;
        if best.map_or(true, |b| score < b.2) {
            best = Some((name, pt, score));
        }
    }
    if let Some((name, pt, _)) = best {
        // Refine Z with WorldProbe if chunk is loaded nearby.
        let z = probe_world_ray(
            Vec3::new(pt.x, pt.y, pt.z + 25.0),
            Vec3::new(pt.x, pt.y, pt.z - 25.0),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .unwrap_or(pt.z);
        return (name, Vec3::new(pt.x, pt.y, z));
    }

    // Dynamic fallback: evaluate 8 candidate directions at 190m..270m on dry solid ground (`z > 1.2m`)
    // and pick the quietest spot (fewest live NPCs within 45m, avoiding gang/crowd clusters).
    let base_yaw = (-veh_fwd.x).atan2(veh_fwd.y);
    let mut best_dyn: Option<(Vec3, f32)> = None;
    for &(d_yaw, dist) in &[
        (0.40f32, 235.0f32),
        (-0.40, 235.0),
        (0.90, 215.0),
        (-0.90, 215.0),
        (1.45, 225.0),
        (-1.45, 225.0),
        (0.0, 260.0),
        (std::f32::consts::PI, 220.0),
    ] {
        let y = base_yaw + d_yaw;
        let cand_x = origin.x - y.sin() * dist;
        let cand_y = origin.y + y.cos() * dist;
        if let Some(hit) = probe_world_ray(
            Vec3::new(cand_x, cand_y, origin.z + 40.0),
            Vec3::new(cand_x, cand_y, origin.z - 25.0),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if hit.z > 1.2 && (hit.z - origin.z).abs() < 28.0 {
                let peds = count_ambient_peds_near(hit, 45.0);
                let score = (peds as f32) * 140.0 + (dist - 230.0).abs() + d_yaw.abs() * 15.0;
                if best_dyn.map_or(true, |b| score < b.1) {
                    best_dyn = Some((hit, score));
                }
            }
        }
    }
    if let Some((hit, _)) = best_dyn {
        return ("Quiet Side Street", hit);
    }
    // Last-resort valid coordinate ~210m ahead along road direction at current elevation.
    (
        "Quiet Spot",
        Vec3::new(
            origin.x - base_yaw.sin() * 210.0,
            origin.y + base_yaw.cos() * 210.0,
            origin.z,
        ),
    )
}

/// Probes the solid stage deck surface directly around `(cx, cy)` using 4 cardinal offsets at
/// `r = 0.35m` (avoiding the pole's own flange/cap while always hitting the raised stage deck
/// even if the player is standing on the lower club floor next to the stage).
fn probe_stage_deck_floor_z(cx: f32, cy: f32, ref_ped_z: f32) -> Option<f32> {
    let mut hits = [0.0f32; 4];
    let mut count = 0usize;
    let ray_top = ref_ped_z + 0.70;
    let ray_bot = ref_ped_z - 2.20;
    let max_valid_z = ref_ped_z + 0.55;
    for &(ox, oy) in &[(0.35f32, 0.0f32), (-0.35, 0.0), (0.0, 0.35), (0.0, -0.35)] {
        if let Some(h) = probe_world_ray(
            Vec3::new(cx + ox, cy + oy, ray_top),
            Vec3::new(cx + ox, cy + oy, ray_bot),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if h.z <= max_valid_z {
                hits[count] = h.z;
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    // Highest valid deck hits correspond to the raised stage deck (ignoring any single ray that
    // stepped off the stage lip onto the lower floor); average hits within 0.10m of the max.
    let max_z = hits[..count].iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &hits[..count] {
        if (max_z - z) <= 0.10 {
            sum += z;
            n += 1;
        }
    }
    Some(sum / (n.max(1) as f32))
}

/// Scans live physics geometry around `origin` at waist/chest/overhead heights to find the
/// exact physical center `(x, y)` and stage-deck `floor_z` of a thin vertical floor-to-ceiling
/// brass stripper pole baked into an interior stage mesh.
/// Returns `(pole_center, pole_floor_z, measured_radius, dist_from_origin)`.
fn probe_physical_stage_brass_pole(origin: Vec3, scan_floor_z: f32) -> Option<(Vec3, f32, f32, f32)> {
    const N_DIRS: usize = 36;
    const MAX_SCAN_M: f32 = 2.15;
    let z_low = scan_floor_z + 0.70;
    let z_mid = scan_floor_z + 1.30;
    let z_high = scan_floor_z + 1.85;

    let mut best: Option<(Vec3, f32, f32, f32)> = None;
    for i in 0..N_DIRS {
        let ang = (i as f32) * (std::f32::consts::TAU / N_DIRS as f32);
        let dir_x = ang.cos();
        let dir_y = ang.sin();
        let perp_x = -dir_y;
        let perp_y = dir_x;

        let s_mid = Vec3::new(origin.x, origin.y, z_mid);
        let e_mid = Vec3::new(origin.x + dir_x * MAX_SCAN_M, origin.y + dir_y * MAX_SCAN_M, z_mid);
        let Some(hit_mid) = probe_world_ray(s_mid, e_mid, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_mid = ((hit_mid.x - origin.x).powi(2) + (hit_mid.y - origin.y).powi(2)).sqrt();
        if !(0.12..=2.05).contains(&d_mid) {
            continue;
        }
        if best.is_some_and(|(_, _, _, bd)| d_mid >= bd + 0.08) {
            continue;
        }

        // 1) Vertical continuity check: a real floor-to-ceiling brass pole hits at the exact same
        // XY distance at waist (0.90m), chest (1.55m), and overhead (2.25m) heights.
        let s_lo = Vec3::new(origin.x, origin.y, z_low);
        let e_lo = Vec3::new(origin.x + dir_x * (d_mid + 0.25), origin.y + dir_y * (d_mid + 0.25), z_low);
        let Some(hit_lo) = probe_world_ray(s_lo, e_lo, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_lo = ((hit_lo.x - origin.x).powi(2) + (hit_lo.y - origin.y).powi(2)).sqrt();
        if (d_lo - d_mid).abs() > 0.09 {
            continue;
        }

        let s_hi = Vec3::new(origin.x, origin.y, z_high);
        let e_hi = Vec3::new(origin.x + dir_x * (d_mid + 0.25), origin.y + dir_y * (d_mid + 0.25), z_high);
        let Some(hit_hi) = probe_world_ray(s_hi, e_hi, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_hi = ((hit_hi.x - origin.x).powi(2) + (hit_hi.y - origin.y).powi(2)).sqrt();
        if (d_hi - d_mid).abs() > 0.09 {
            continue;
        }

        // 2) Thin-pole width check: parallel tangent rays offset ±0.11m perpendicular MUST pass
        // cleanly past the pole (eliminates walls, structural columns, railing posts, and backdrops).
        let mut blocked_side = false;
        for side in [-0.11f32, 0.11f32] {
            let sx = origin.x + perp_x * side;
            let sy = origin.y + perp_y * side;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(sx + dir_x * (d_mid + 0.16), sy + dir_y * (d_mid + 0.16), z_mid);
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if sd <= d_mid + 0.12 {
                    blocked_side = true;
                    break;
                }
            }
        }
        if blocked_side {
            continue;
        }

        // 3) Sub-centimeter transverse silhouette scan across [-0.105, +0.105]m to pinpoint the
        // exact physical center & radius of the brass cylinder (rejects posts wider than 0.060m).
        let mut t_min = 0.0f32;
        let mut t_max = 0.0f32;
        let mut d_closest = d_mid;
        let mut hit_any = false;
        for step in -7i32..=7i32 {
            let t = (step as f32) * 0.015;
            let sx = origin.x + perp_x * t;
            let sy = origin.y + perp_y * t;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(sx + dir_x * (d_mid + 0.22), sy + dir_y * (d_mid + 0.22), z_mid);
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if (sd - d_mid).abs() <= 0.10 {
                    if !hit_any {
                        t_min = t;
                        t_max = t;
                        hit_any = true;
                    } else {
                        t_min = t_min.min(t);
                        t_max = t_max.max(t);
                    }
                    d_closest = d_closest.min(sd);
                }
            }
        }
        if !hit_any {
            continue;
        }
        let raw_radius = 0.5 * (t_max - t_min);
        if raw_radius > 0.060 {
            continue;
        }
        let t_mid = 0.5 * (t_min + t_max);
        let radius = raw_radius.clamp(0.022, 0.055);
        let cx = origin.x + dir_x * (d_closest + radius) + perp_x * t_mid;
        let cy = origin.y + dir_y * (d_closest + radius) + perp_y * t_mid;
        let pole_floor_z = probe_stage_deck_floor_z(cx, cy, origin.z).unwrap_or(scan_floor_z);
        let center = Vec3::new(cx, cy, pole_floor_z + 1.40);
        let dist = origin.dist_2d(center);
        if dist <= POLE_PROMPT_MAX_DIST_M && best.is_none_or(|(_, _, _, bd)| dist < bd) {
            best = Some((center, pole_floor_z, radius, dist));
        }
    }
    best
}

/// Upserts a live-probed physical stage brass cylinder into `cache` (merging within `0.60m` 2D).
fn upsert_snapped_stage_pole(cache: &mut Vec<(Vec3, f32, f32)>, center: Vec3, floor_z: f32, radius: f32) {
    for entry in cache.iter_mut() {
        if entry.0.dist_2d(center) <= 0.60 {
            entry.0 = center;
            entry.1 = floor_z;
            entry.2 = radius;
            return;
        }
    }
    if cache.len() < 12 {
        cache.push((center, floor_z, radius));
    }
}

/// Scans `CObjectPool`, `CBuildingPool`, and live stage physics collision for a real stripper pole
/// within `POLE_PROMPT_MAX_DIST_M`.
fn scan_nearby_stripper_pole(
    player_pos: Vec3,
    snapped_cache: &mut Vec<(Vec3, f32, f32)>,
) -> Option<StripperPoleTarget> {
    let indoors = get_interior_at_coords(player_pos) != 0;
    let on_shift = crate::strip_club::is_on_shift();
    if !indoors || !on_shift {
        snapped_cache.clear();
    }
    let mut best: Option<StripperPoleTarget> = None;

    let mut check_entity = |ent: usize, ent_pos: Vec3, is_building: bool| {
        if !entity_is_visible(ent) {
            return;
        }
        let d2 = player_pos.dist_2d(ent_pos);
        if d2 > 3.2 || (ent_pos.z - player_pos.z).abs() > 2.6 {
            return;
        }
        let Some((key64, bb_min, bb_max)) = entity_model_key64_and_aabb(ent) else {
            return;
        };
        let Some((right, fwd, up, raw_pos)) = entity_basis_and_pos(ent) else {
            return;
        };
        let catalog_hit = is_catalog_stripper_pole(key64);
        let geo_hit = !catalog_hit && indoors && is_geometric_indoor_pole(bb_min, bb_max, up.z);
        if !catalog_hit && !geo_hit {
            return;
        }
        // Transform the actual metal pole cylinder center into world space (using the verified
        // sub-drawable pole center for composite lounge+pole models like `nm16_apt1b_lounge_pole_tidy`).
        let mid = pole_local_cylinder_center(key64, bb_min, bb_max);
        let pole_center = Vec3::new(
            raw_pos.x + right.x * mid.x + fwd.x * mid.y + up.x * mid.z,
            raw_pos.y + right.y * mid.x + fwd.y * mid.y + up.y * mid.z,
            raw_pos.z + right.z * mid.x + fwd.z * mid.y + up.z * mid.z,
        );
        // Determine the true floor Z under the pole:
        // - For apartment / non-stage poles (`nm16_apt1b_lounge_pole*` or `!on_shift`), probe 4
        //   cardinal points at `r = 0.42m` plus under the player and reject any elevated furniture
        //   hit (glass coffee table, couch cushions, pole flange > `player_floor_z + 0.12m`).
        // - For raised club stage poles (`on_shift`), use `probe_stage_deck_floor_z` so approaching
        //   from the lower club floor still locks onto the raised stage deck.
        let is_apt_pole = key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY;
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .filter(|&z| (z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() <= 0.35)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
        let floor_z = if is_apt_pole || !on_shift {
            let mut hits = [0.0f32; 5];
            let mut n = 0usize;
            for &(ox, oy) in &[
                (0.42f32, 0.0f32),
                (-0.42, 0.0),
                (0.0, 0.42),
                (0.0, -0.42),
            ] {
                if let Some(h) = probe_world_ray(
                    Vec3::new(pole_center.x + ox, pole_center.y + oy, player_floor_z + 0.50),
                    Vec3::new(pole_center.x + ox, pole_center.y + oy, player_floor_z - 1.20),
                    WORLD_PROBE_FLAGS_MAP,
                ) {
                    hits[n] = h.z;
                    n += 1;
                }
            }
            hits[n] = player_floor_z;
            n += 1;
            select_flat_pole_floor_z(player_floor_z, &hits[..n])
        } else {
            probe_stage_deck_floor_z(pole_center.x, pole_center.y, player_pos.z)
                .unwrap_or(player_floor_z)
        };
        let center_z_min = raw_pos.z + bb_min.z;
        if geo_hit && (center_z_min - floor_z).abs() > 1.25 {
            return;
        }
        let dist_2d = player_pos.dist_2d(pole_center);
        if dist_2d > POLE_PROMPT_MAX_DIST_M {
            return;
        }
        if best.map_or(true, |b| {
            // Prefer exact catalog matches over geometric matches, then nearest distance.
            let b_cat = is_catalog_stripper_pole(b.key64);
            (catalog_hit && !b_cat) || (catalog_hit == b_cat && dist_2d < b.dist_2d)
        }) {
            best = Some(StripperPoleTarget {
                entity: ent,
                key64,
                is_building,
                world_pos: pole_center,
                raw_pos,
                bb_min,
                bb_max,
                floor_z,
                dist_2d,
            });
        }
    };

    for_each_live_object(|obj, pos| check_entity(obj, pos, false));
    for_each_live_building(|bldg, pos| check_entity(bldg, pos, true));

    // Priority 2 (Club stage poles baked into the stage mesh): probe live physics collision
    // directly for thin vertical floor-to-ceiling brass cylinders and snap/cache their exact
    // physical axis + stage-deck `floor_z` so they never flicker back to off-center dancer averages.
    if best.is_none() && indoors && on_shift {
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);

        if let Some((center, pole_floor_z, radius, _)) =
            probe_physical_stage_brass_pole(player_pos, player_floor_z)
        {
            upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
        }

        // Also refine any nearby captured stage dancer spot onto its exact physical brass cylinder
        // by probing from cardinal standoffs at stage-deck height if not yet cached.
        let captured = crate::strip_club::captured_stage_poles();
        for &seed in &captured {
            if player_pos.dist_2d(seed) > POLE_PROMPT_MAX_DIST_M + 0.65
                || (seed.z - player_pos.z).abs() > 1.5
            {
                continue;
            }
            if snapped_cache.iter().any(|(c, _, _)| c.dist_2d(seed) <= 0.75) {
                continue;
            }
            let deck_z = probe_stage_deck_floor_z(seed.x, seed.y, seed.z)
                .unwrap_or(seed.z - PED_STANDING_HALF_HEIGHT);
            for &(ox, oy) in &[(0.85f32, 0.0f32), (-0.85, 0.0), (0.0, 0.85), (0.0, -0.85)] {
                let origin = Vec3::new(seed.x + ox, seed.y + oy, deck_z + PED_STANDING_HALF_HEIGHT);
                if let Some((center, pole_floor_z, radius, _)) =
                    probe_physical_stage_brass_pole(origin, deck_z)
                {
                    if center.dist_2d(seed) <= 0.90 {
                        upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
                        break;
                    }
                }
            }
        }

        // Pick the nearest snapped physical brass cylinder within interaction range.
        for &(center, pole_floor_z, radius) in snapped_cache.iter() {
            let d2 = player_pos.dist_2d(center);
            if d2 > POLE_PROMPT_MAX_DIST_M
                || (pole_floor_z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() > 1.25
            {
                continue;
            }
            if best.map_or(true, |b| d2 < b.dist_2d) {
                best = Some(StripperPoleTarget {
                    entity: 0,
                    key64: 0x57A6_E000_0000_0002,
                    is_building: true,
                    world_pos: center,
                    raw_pos: center,
                    bb_min: Vec3::new(-radius, -radius, -1.40),
                    bb_max: Vec3::new(radius, radius, 1.80),
                    floor_z: pole_floor_z,
                    dist_2d: d2,
                });
            }
        }

        // Priority 3: only if a club's stage pole genuinely has zero physics cylinder nearby,
        // use the captured live stage dancer spot snapped to stage-deck floor Z.
        if best.is_none() {
            for pole_pos in captured {
                let d2 = player_pos.dist_2d(pole_pos);
                if d2 > POLE_PROMPT_MAX_DIST_M || (pole_pos.z - player_pos.z).abs() > 1.4 {
                    continue;
                }
                let floor_z = probe_stage_deck_floor_z(pole_pos.x, pole_pos.y, pole_pos.z)
                    .unwrap_or(player_floor_z);
                if best.map_or(true, |b| d2 < b.dist_2d) {
                    best = Some(StripperPoleTarget {
                        entity: 0,
                        key64: 0x57A6_E000_0000_0001,
                        is_building: true,
                        world_pos: Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.40),
                        raw_pos: pole_pos,
                        bb_min: Vec3::new(-0.06, -0.06, 0.0),
                        bb_max: Vec3::new(0.06, 0.06, 3.20),
                        floor_z,
                        dist_2d: d2,
                    });
                }
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, Default)]
struct TrafficScanStats {
    total: u32,
    in_range: u32,
    size_ok: u32,
    seats_ok: u32,
    has_driver: u32,
    solo_front: u32,
    male_ok: u32,
    sample_reject: Option<(u32, u8, Option<u8>)>,
}

/// Scans live `CVehiclePool` for a passing or nearby civilian 2+ seat car driven by a live adult
/// male NPC with an empty front passenger seat, using the game's native `CSeatManager::GetPedInSeat`
/// (`seat = -1` driver, `seat = 0` front passenger).
fn scan_passing_male_client(
    player: usize,
    player_pos: Vec3,
    declined: &[(usize, u64)],
    now_ms: u64,
) -> (Option<(usize, usize, Vec3)>, TrafficScanStats) {
    let mut stats = TrafficScanStats::default();
    let mut best: Option<(usize, usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        stats.total += 1;
        if declined.iter().any(|&(v, until)| v == veh && now_ms < until) {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(6.0..=45.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 7.5 {
            return;
        }
        stats.in_range += 1;
        let Some((_, _, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.85 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        // Civilian coupe/sedan/SUV/pickup (reject bikes, motorcycles, buses, semis).
        if !(1.35..=2.85).contains(&sx) || !(2.50..=6.60).contains(&sy) {
            return;
        }
        stats.size_ok += 1;
        if vehicle_num_seats(veh).unwrap_or(2) < 2 {
            return;
        }
        stats.seats_ok += 1;
        let (driver_opt, passenger_opt) = find_vehicle_front_occupants(veh);
        let Some(driver) = driver_opt else {
            return;
        };
        stats.has_driver += 1;
        if passenger_opt.is_some() {
            return;
        }
        stats.solo_front += 1;
        if driver == player
            || is_lucia_ped(driver)
            || !is_ped_live(driver)
            || is_ped_dead_or_dying(driver)
        {
            return;
        }
        if !is_ped_male_human(driver) {
            if stats.sample_reject.is_none() {
                stats.sample_reject = ped_gender_debug(driver);
            }
            return;
        }
        stats.male_ok += 1;
        // Prefer nearby vehicles around ~20m away so they pull over right in view.
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.3) {
            best = Some((driver, veh, vpos, score));
        }
    });
    (best.map(|(d, v, p, _)| (d, v, p)), stats)
}

/// Scans live `CVehiclePool` for an empty upright 2+ seat civilian car (`10m..48m` away) that we
/// can seat a persistent `POPTYPE_MISSION` male companion client into (using `bootycall.rs`'s
/// proven companion spawner + `PED::SET_PED_INTO_VEHICLE` `0x04C0_3010`) when no live solo male
/// driver is currently passing within 45m.
fn scan_nearby_parked_client_car(
    player_pos: Vec3,
    declined: &[(usize, u64)],
    now_ms: u64,
) -> Option<(usize, Vec3)> {
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        if declined.iter().any(|&(v, until)| v == veh && now_ms < until) {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(10.0..=48.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 6.5 {
            return;
        }
        let Some((_, _, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.90 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        if !(1.45..=2.75).contains(&sx) || !(2.80..=6.20).contains(&sy) {
            return;
        }
        if vehicle_num_seats(veh).unwrap_or(2) < 2 {
            return;
        }
        let (driver_opt, passenger_opt) = find_vehicle_front_occupants(veh);
        if driver_opt.is_some() || passenger_opt.is_some() {
            return;
        }
        // Prefer a car around ~20m away so the companion pulls up right in view.
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.2) {
            best = Some((veh, vpos, score));
        }
    });
    best.map(|(v, p, _)| (v, p))
}

fn accepted_client_phase(walk_up: bool) -> SolicitPhase {
    if walk_up { SolicitPhase::AtSecludedSpot } else { SolicitPhase::FollowToCar }
}

fn walk_up_lost(st: &EscortState) -> bool {
    st.walk_up_handle.is_some_and(|handle| {
        !is_ped_live(st.client_ped)
            || entity_handle(st.client_ped) != Some(handle)
            || is_ped_dead_or_dying(st.client_ped)
    })
}

fn cancel_walk_up(st: &mut EscortState, now: u64) {
    release_client_inner(st, false, now);
    st.solicit = SolicitPhase::Idle;
    set_desired_objective(st, None);
    set_desired_prompts(st, None, None, None);
    sync_active_atomic(st);
}

unsafe fn validate_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::rva::ActiveProtagonist::Lucia;
    if let Some(handle) = st.walk_up_handle {
        // After handoff the scene owns its own cleanup and payout.
        if !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss) {
            if !enabled() || !unsafe { crate::ambient::eligible_locked(Lucia, st.client_ped, handle) } {
                cancel_walk_up(st, now);
            } else if st.pending_launch_scene.is_some() {
                st.walk_up_launch_ready = true;
            }
        }
        return;
    }

    let Some(candidate) = st.pending_walk_up.take() else { return };
    if !enabled() || st.solicit != SolicitPhase::Idle || st.dance_mode != DanceMode::None
        || crate::native_ui::is_modal_open() || crate::is_scene_active()
        || crate::strip_club::owns_escort_prompts() || crate::flirt::is_in_progress()
    {
        return;
    }
    let ped = candidate.ped;
    if !unsafe { crate::ambient::eligible_locked(Lucia, ped, candidate.handle) } {
        st.ambient.skip(candidate.handle, now);
        tracing::info!("intimacy/ambient: skipped ineligible walk-up handle={:#x}", candidate.handle);
        return;
    }
    st.ambient.started(now, Lucia);
    st.walk_up_handle = Some(candidate.handle);
    st.client_ped = ped;
    st.client_veh = 0;
    st.solicit = SolicitPhase::ClientWalkingToPlayer;
    st.client_entered_phase_ms = now;
    st.last_drive_cmd_ms = 0;
    undress::set_protected_escort_entities(ped, 0);
    st.desired_blip_pos = Some((candidate.pos, "Client", false));
    set_desired_objective(st, Some("A ~COLOR_MISSION_SIDE~man~s~ is walking over to make you an offer."));
    undress::request_toast("AMBIENT OFFER", "A guy noticed you and is walking over to talk.", 3.5);
    tracing::info!("intimacy/ambient: started walk-up handle={:#x}", candidate.handle);
}

// Walk-ups never enter the taxi configuration, vehicle, player-group or
// driver dismissal paths. Only renew a short walk/turn while still eligible.
unsafe fn pump_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::ambient::COMMAND_MS;
    if !matches!(st.solicit, SolicitPhase::ClientWalkingToPlayer | SolicitPhase::ClientWaiting
        | SolicitPhase::Negotiating | SolicitPhase::AtSecludedSpot)
        || (st.last_drive_cmd_ms != 0 && now.saturating_sub(st.last_drive_cmd_ms) < 1_200)
    {
        return;
    }
    let ped = st.client_ped;
    let Some(player) = local_player_ped() else { return cancel_walk_up(st, now) };
    let (Some(p), Some(c)) = (entity_world_pos(player), entity_world_pos(ped))
        else { return cancel_walk_up(st, now) };
    let dist = p.dist_2d(c);
    st.last_drive_cmd_ms = now;
    if !dist.is_finite() || dist > 65.0 {
        return cancel_walk_up(st, now);
    }
    if matches!(st.solicit, SolicitPhase::ClientWaiting | SolicitPhase::Negotiating) || dist <= 3.5 {
        if dist <= 5.0 {
            unsafe { let _ = task_turn_ped_to_face_entity_locked(ped, player, COMMAND_MS); }
        }
        return;
    }
    let Some((pos, yaw)) = crate::ambient::walk_target(p, c, crate::rva::probe_clear_floor)
        else { return cancel_walk_up(st, now) };
    if !unsafe { task_follow_nav_mesh_to_coord_locked(ped, pos, 1.25, COMMAND_MS, 1.5, yaw) } {
        cancel_walk_up(st, now);
    }
}

/// Computes a safe face-to-face standing point `1.85m` from `player_pos` toward `client_pos`
/// and the yaw facing squarely toward `player_pos`.
fn compute_client_walk_approach(player_pos: Vec3, client_pos: Vec3) -> (Vec3, f32) {
    let mut away = Vec3::new(client_pos.x - player_pos.x, client_pos.y - player_pos.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, 1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let raw = Vec3::new(player_pos.x + away.x * 1.85, player_pos.y + away.y * 1.85, player_pos.z);
    let z = probe_world_ray(
        Vec3::new(raw.x, raw.y, raw.z + 2.5),
        Vec3::new(raw.x, raw.y, raw.z - 3.5),
        WORLD_PROBE_FLAGS_MAP,
    )
    .map(|h| h.z)
    .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
    let to_player = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_player.x).atan2(to_player.y);
    (Vec3::new(raw.x, raw.y, z), yaw)
}

/// Computes a safe curb pull-up point `~3.8m` from `player_pos` toward `car_pos`, ground-snapped.
fn compute_curb_pullup(player_pos: Vec3, car_pos: Vec3) -> Vec3 {
    let mut dir = Vec3::new(car_pos.x - player_pos.x, car_pos.y - player_pos.y, 0.0);
    let len = (dir.x * dir.x + dir.y * dir.y).sqrt().max(0.01);
    dir.x /= len;
    dir.y /= len;
    let raw = Vec3::new(player_pos.x + dir.x * 3.8, player_pos.y + dir.y * 3.8, player_pos.z);
    let z = probe_world_ray(
        Vec3::new(raw.x, raw.y, raw.z + 3.0),
        Vec3::new(raw.x, raw.y, raw.z - 4.0),
        WORLD_PROBE_FLAGS_MAP,
    )
    .map(|h| h.z)
    .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
    Vec3::new(raw.x, raw.y, z)
}

fn queue_move_anim(st: &mut EscortState, now_ms: u64) {
    let bank = match st.dance_mode {
        DanceMode::Pole { .. } => POLE_MOVES,
        DanceMode::StreetTwerk => TWERK_MOVES,
        DanceMode::None => return,
    };
    if bank.is_empty() {
        return;
    }
    let idx = st.move_idx % bank.len();
    let mv = bank[idx];
    st.anim_req = Some(AnimRequest {
        dict_hash: mv.resolved_dict_hash(),
        clip_hash: joaat32(mv.clip),
        label: mv.label,
        dict_name: mv.dict,
        clip_name: mv.clip,
        looping: mv.looping,
        requested_ms: now_ms,
        dispatched_ms: 0,
        dict_requested: false,
        dict_loaded: false,
        dispatched: false,
        attempts_remaining: bank.len(),
    });
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn set_desired_prompts(
    st: &mut EscortState,
    primary: Option<&'static str>,
    secondary: Option<&'static str>,
    cancel: Option<&'static str>,
) {
    if st.prompt_primary != primary || st.prompt_secondary != secondary || st.prompt_cancel != cancel {
        st.prompt_primary = primary;
        st.prompt_secondary = secondary;
        st.prompt_cancel = cancel;
        st.prompts_dirty = true;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn set_desired_objective(st: &mut EscortState, text: Option<&str>) {
    match text {
        Some(t) => {
            if st.desired_objective.as_deref() != Some(t) {
                st.desired_objective = Some(t.to_owned());
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        None => {
            if st.desired_objective.is_some() || !st.last_objective_sent.is_empty() {
                st.desired_objective = None;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
    }
}

/// Probes overhead ceiling/canopy height and horizontal wall clearance behind `focus` along
/// `back_xy` for the Pole Third-Person Camera Guard, stepping cleanly past the active brass pole
/// and any neighboring club stage poles so thin poles never cause false camera zoom-in.
fn probe_pole_cam_clearance(
    pole_pos: Vec3,
    floor_z: f32,
    focus: Vec3,
    back_xy: Vec3,
    desired_dist: f32,
) -> (f32, f32) {
    // 1) Measure real overhead ceiling/canopy height using 4 points offset 0.85m around the pole
    // (avoiding the brass pole cylinder itself) plus a point 1.60m back along the camera line.
    let mut ceiling_z = floor_z + 4.80;
    let probe_pts = [
        (pole_pos.x + 0.85, pole_pos.y),
        (pole_pos.x - 0.85, pole_pos.y),
        (pole_pos.x, pole_pos.y + 0.85),
        (pole_pos.x, pole_pos.y - 0.85),
        (focus.x + back_xy.x * 1.60, focus.y + back_xy.y * 1.60),
    ];
    for (px, py) in probe_pts {
        if let Some(hit) = probe_world_ray(
            Vec3::new(px, py, floor_z + 1.15),
            Vec3::new(px, py, floor_z + 7.50),
            WORLD_PROBE_FLAGS_MAP_AND_PROPS,
        ) {
            if hit.z >= floor_z + 2.05 && hit.z < ceiling_z {
                ceiling_z = hit.z;
            }
        }
    }

    // 2) Measure real wall clearance along `back_xy`, starting 0.45m past `focus` and stepping
    // past any thin brass pole cylinder (active pole + neighboring Jack of Hearts stage poles).
    let stage_poles = crate::strip_club::captured_stage_poles();
    let probe_z = (focus.z + 0.25).clamp(floor_z + 0.65, (ceiling_z - 0.35).max(floor_z + 1.15));
    let mut t_start = 0.45f32;
    let max_t = desired_dist + 0.32;
    let mut wall_dist = desired_dist;
    for _ in 0..3 {
        if t_start >= max_t - 0.10 {
            break;
        }
        let s = Vec3::new(focus.x + back_xy.x * t_start, focus.y + back_xy.y * t_start, probe_z);
        let e = Vec3::new(focus.x + back_xy.x * max_t, focus.y + back_xy.y * max_t, probe_z);
        let Some(hit) = probe_world_ray(s, e, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            break;
        };
        let hit_t = ((hit.x - focus.x) * back_xy.x + (hit.y - focus.y) * back_xy.y).max(t_start);
        let is_brass_pole = hit.dist_2d(pole_pos) <= 0.26
            || stage_poles.iter().any(|sp| hit.dist_2d(*sp) <= 0.26)
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES
                .iter()
                .any(|sp| hit.dist_2d(*sp) <= 0.26);
        if is_brass_pole {
            t_start = hit_t + 0.28;
            continue;
        }
        let max_w = desired_dist.max(1.15);
        wall_dist = (hit_t - 0.28).clamp(1.15, max_w);
        break;
    }

    (ceiling_z, wall_dist)
}

fn stop_dance_inner(st: &mut EscortState, restore_outfit: bool) {
    POLE_CAM_ACTIVE.store(false, Ordering::Release);
    let prev_mode = st.dance_mode;
    if prev_mode != DanceMode::None {
        st.dance_mode = DanceMode::None;
        st.anim_req = None;
        st.pending_pole_renudge_at_ms = 0;
        st.pole_ground_next_ms = 0;
        st.pole_ground_samples_left = 0;
        st.pole_cam_last_probe_ms = 0;
        st.pole_cam_initialized = false;
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;
        if st.pole_cam_id >= 0 || st.pole_cam_rendering {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        if let Some(prev_anim) = st.active_anim.take() {
            st.pending_stop_anim = Some(prev_anim);
        }
        st.pending_clear_player_tasks = true;
        // Pole moves set `ANIM_FLAG_NOT_INTERRUPTABLE | ANIM_FLAG_OVERRIDE_PHYSICS` so they need
        // `CLEAR_PED_TASKS_IMMEDIATELY` at the safe `tid == 0` barrier; Street Twerk uses a normal
        // interruptable looping clip so `STOP_ANIM_TASK` + real `TASK::CLEAR_PED_TASKS` (`0x044F_74C0`)
        // blends back to idle cleanly without calling `aiTaskTree::DeleteTask`.
        st.pending_clear_force_idle = matches!(prev_mode, DanceMode::Pole { .. });
        if let DanceMode::Pole { pole_pos, exit_pos, exit_yaw, .. } = prev_mode {
            st.pending_pole_exit = Some((pole_pos, exit_pos, exit_yaw));
        }
        HAS_TID0_WORK.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
    sync_active_atomic(st);
    if restore_outfit && st.solo_outfit != SoloOutfitStage::Clothed {
        st.solo_outfit = SoloOutfitStage::Clothed;
        undress::request_restore_all();
    }
}

fn release_client_inner(st: &mut EscortState, add_cooldown: bool, now_ms: u64) {
    let ped = st.client_ped;
    let veh = st.client_veh;
    st.client_ped = 0;
    st.client_veh = 0;
    st.client_configured = false;
    st.client_exited_car_cmd_sent = false;
    if st.taxi_ride_flags_applied {
        st.pending_clear_player_ride_flags = true;
    }
    st.taxi_ride_flags_applied = false;
    st.driver_door_locked = false;
    st.client_enter_task_active = false;
    st.player_enter_task_active = false;
    st.pending_player_board_car = false;
    st.park_early_requested = false;
    st.spot_walked_out = false;
    st.spot_primary_target = None;
    st.spot_secondary_target = None;
    st.last_spot_group_check_ms = 0;
    st.pending_launch_scene = None;
    st.pending_walk_up = None;
    st.walk_up_launch_ready = false;
    st.both_seated_since_ms = 0;
    st.player_out_of_car_since_ms = 0;
    st.preboard_hold_cmd_ms = 0;
    st.spawn_target_veh = 0;
    st.spawn_look_checked = false;
    st.spawn_look12 = None;
    st.spawn_look_wait_ms = 0;
    if st.spawn_model_req.is_some() {
        st.pending_release_model_req = true;
    }
    st.desired_blip_pos = None;
    st.blip_wants_route = false;
    undress::clear_protected_escort_entities();
    if add_cooldown && veh != 0 {
        st.declined_vehs.retain(|&(_, until)| now_ms < until);
        st.declined_vehs.push((veh, now_ms.saturating_add(60_000)));
    }
    // Final exit point of the street client clothing flow: restore the entry baseline (if this
    // was the outermost active scope) and hand ownership back to Modmee.
    if ped != 0 {
        crate::outfit_scope::exit(ped, crate::outfit_scope::OutfitScopeKind::StreetEscort);
    }
    if let Some(player) = local_player_ped() {
        crate::outfit_scope::exit(player, crate::outfit_scope::OutfitScopeKind::StreetEscort);
    }
    let walk_up = st.walk_up_handle.take();
    if let Some(handle) = walk_up {
        if st.solicit == SolicitPhase::Negotiating {
            crate::native_ui::cancel_offer_modal(true);
        }
        if add_cooldown {
            st.ambient_declined_peds.record(handle, now_ms);
            st.ambient.defer(now_ms, 45_000);
        }
        // No permanent state to undo. In particular, never dismiss or retask
        // a recycled handle or a pedestrian now owned by a mission.
        tracing::info!("intimacy/ambient: released walk-up handle={handle:#x} phase={:?}", st.solicit);
    } else if ped != 0 {
        st.pending_dismiss_client = Some((ped, veh));
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

/// Returns `Some((pole_pos, floor_z, move_idx, outfit_stage))` while Lucia is actively dancing on a pole.
/// `outfit_stage`: `0` = Clothed/Shift, `1` = TopOff, `2` = FullNude.
pub fn is_pole_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
        let stage = match st.solo_outfit {
            SoloOutfitStage::Clothed => 0,
            SoloOutfitStage::TopOff => 1,
            SoloOutfitStage::FullNude => 2,
        };
        Some((pole_pos, floor_z, st.move_idx, stage))
    } else {
        None
    }
}

/// Returns `Some((player_pos, floor_z, move_idx, outfit_stage))` while Lucia is actively doing a
/// floor/twerk dance (`DanceMode::StreetTwerk`), used for Private Apartment Twerk & Strip Shows
/// when no stripper pole is present (or when Lucia prefers twerking for a paying client).
pub fn is_floor_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if st.dance_mode != DanceMode::StreetTwerk {
        return None;
    }
    let player = local_player_ped()?;
    let ppos = entity_world_pos(player)?;
    let floor_z = ppos.z - PED_STANDING_HALF_HEIGHT;
    let stage = match st.solo_outfit {
        SoloOutfitStage::Clothed => 0,
        SoloOutfitStage::TopOff => 1,
        SoloOutfitStage::FullNude => 2,
    };
    Some((ppos, floor_z, st.move_idx, stage))
}

/// Starts a private floor/twerk & strip dance show for an active paying incall client (works in
/// any apartment or house, with or without a stripper pole, without triggering street solicitation).
pub fn request_start_client_floor_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_lucia_ped(player)
        || is_ped_dead_or_dying(player)
        || ped_current_vehicle(player).is_some()
        || !crate::bootycall::is_paying_client_active_fast()
    {
        return false;
    }
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    st.dance_mode = DanceMode::StreetTwerk;
    st.move_idx = 0;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "PRIVATE DANCE SHOW",
        "Dancing for your client! [Y/E] Next Dance, [X/G] Strip, [B] Finish & Collect Cash",
        4.0,
    );
    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying incall client");
    true
}

/// Live gamepad / positioning nudge for an active pole dance (`RB + Sticks / D-Pad` and `RB + L3`
/// reset). Applies world-space XY/Z offset and yaw rotation around the pole, preserving the offset
/// when cycling pole moves. Returns `true` if a pole dance was active and updated.
pub fn nudge_active_pole_dance(dxyz_world: Vec3, dyaw: f32, reset: bool) -> bool {
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    let move_idx = st.move_idx;
    let DanceMode::Pole {
        pole_pos,
        floor_z,
        ref mut stand_pos,
        stand_yaw,
        ref mut nudge_pos,
        ref mut nudge_yaw,
        ..
    } = st.dance_mode
    else {
        return false;
    };
    if reset {
        *nudge_pos = Vec3::ZERO;
        *nudge_yaw = 0.0;
    } else {
        nudge_pos.x = (nudge_pos.x + dxyz_world.x).clamp(-1.5, 1.5);
        nudge_pos.y = (nudge_pos.y + dxyz_world.y).clamp(-1.5, 1.5);
        nudge_pos.z = (nudge_pos.z + dxyz_world.z).clamp(-0.85, 0.85);
        let ny = *nudge_yaw + dyaw;
        *nudge_yaw = ny.sin().atan2(ny.cos());
    }
    let ey = stand_yaw + *nudge_yaw;
    let eff_yaw = ey.sin().atan2(ey.cos());
    let mv = POLE_MOVES[move_idx % POLE_MOVES.len()];
    *stand_pos = compute_pole_move_anchor(
        pole_pos,
        floor_z,
        eff_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    )
    .add(*nudge_pos);
    let now = crate::now_ms();
    st.pending_pole_renudge_at_ms = if reset { now } else { now.saturating_add(140) };
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    true
}

/// True when Lucia is currently standing within interaction range of a real stripper pole.
pub fn is_near_pole() -> bool {
    STATE.lock().is_ok_and(|st| st.nearby_pole.is_some())
}

/// True when `escort.rs` is actively running a pole dance, street twerk, or street client loop.
pub fn is_active_dance_or_solicit() -> bool {
    STATE
        .lock()
        .is_ok_and(|st| st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle)
}

/// Starts dancing on the currently detected nearby stripper pole (called by `strip_club.rs` when
/// it owns the indoor club prompts and the player presses `[Y/E] Perform on Stage Pole`).
pub fn request_start_nearby_pole_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    let Some(pole) = st.nearby_pole else {
        return false;
    };
    let mv0 = POLE_MOVES[0];
    let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
        compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
    st.dance_mode = DanceMode::Pole {
        pole_pos: pole.world_pos,
        floor_z: pole.floor_z,
        stand_pos,
        stand_yaw,
        nudge_pos: Vec3::ZERO,
        nudge_yaw: 0.0,
        exit_pos,
        exit_yaw,
        locked_ped: player,
        started_ms: now,
    };
    st.move_idx = 0;
    st.pending_pole_exit = None;
    st.pending_pole_renudge_at_ms = 0;
    st.pending_clear_player_tasks = true;
    st.pending_clear_force_idle = false;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "STRIPPER POLE",
        "Dancing on the pole! [Y/E] Next Move, [X/G] Strip, [B] Stop | RB+Sticks: Move",
        3.5,
    );
    tracing::info!(
        "intimacy[pole]: started native Pole Dance via club prompt at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} yaw={:.2}",
        pole.world_pos.x,
        pole.world_pos.y,
        pole.world_pos.z,
        pole.floor_z,
        stand_yaw
    );
    true
}

/// Cleanly stops an active pole dance without restoring street clothes (used when strip club shift aborts).
#[allow(dead_code)]
pub fn request_stop_pole_dance(restore_outfit: bool) {
    let Ok(mut st) = STATE.lock() else { return };
    if matches!(st.dance_mode, DanceMode::Pole { .. }) {
        stop_dance_inner(&mut st, restore_outfit);
    }
}

/// Aborts any active dance or street solicitation cleanly (e.g. switch toggled off or protagonist switched).
pub fn request_abort(reason: &str) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    st.pending_walk_up = None;
    let had_pole = st.nearby_pole.take().is_some();
    NEAR_POLE_FAST.store(false, Ordering::Release);
    let had_prompts =
        st.prompt_primary.is_some() || st.prompt_secondary.is_some() || st.prompt_cancel.is_some();
    if st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle {
        if had_pole || had_prompts {
            set_desired_prompts(&mut st, None, None, None);
            crate::prompt::reset_escort_latches();
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }
    tracing::info!("intimacy[escort]: aborting ({reason})");
    stop_dance_inner(&mut st, true);
    release_client_inner(&mut st, false, now);
    st.solicit = SolicitPhase::Idle;
    sync_active_atomic(&st);
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    crate::prompt::reset_escort_latches();
}

/// Called by `lib.rs::stop_scene` when a VISF scene ends. If we were running a Street Escort car sex
/// session, credits the agreed cash payout into Lucia's real Wallet and sends the client on his way!
pub fn on_scene_stopped(user_exit: bool) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    if st.solicit != SolicitPhase::InScene {
        return;
    }
    let elapsed_ms = now.saturating_sub(st.client_entered_phase_ms);
    if !user_exit && elapsed_ms < 1_500 {
        tracing::warn!(
            "intimacy[escort]: car sex scene aborted early after {elapsed_ms}ms (user_exit=false) -> releasing cleanly without payout"
        );
        release_client_inner(&mut st, false, now);
        st.solicit = SolicitPhase::Idle;
        set_desired_objective(&mut st, None);
        set_desired_prompts(&mut st, None, None, None);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
        return;
    }
    let rate = st.agreed_rate_usd;
    tracing::info!(
        "intimacy[escort]: car sex scene finished (user_exit={user_exit}, elapsed={elapsed_ms}ms) -> crediting +${rate} real Wallet cash"
    );
    st.pending_payout_usd = rate;
    st.solicit = SolicitPhase::PayoutAndDismiss;
    st.client_entered_phase_ms = now;
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

// ============================================================================
// Frame Tick (Runs from `lib.rs::tick_frame` — Input + State Machine)
// ============================================================================

/// Runs once per frame from `lib.rs::tick_frame`.
/// `twerk_toggle_pressed`: `true` when the player pressed `T` (KB) or `LB + D-Pad Down` (Controller).
pub fn tick_frame(
    game_foreground: bool,
    game_paused: bool,
    scene_active: bool,
    twerk_toggle_pressed: bool,
) {
    let now = crate::now_ms();

    if !ENABLED.load(Ordering::Relaxed) || scene_active {
        // Hide prompts while a VISF scene is playing or mod disabled.
        if let Ok(mut st) = STATE.lock() {
            st.pending_walk_up = None;
            if scene_active && st.walk_up_handle.is_some() && st.solicit != SolicitPhase::InScene {
                cancel_walk_up(&mut st, now);
            }
            if !ENABLED.load(Ordering::Relaxed)
                && (st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle)
            {
                stop_dance_inner(&mut st, true);
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    let Some(player) = local_player_ped() else {
        return;
    };
    if !is_lucia_ped(player) || is_ped_dead_or_dying(player) {
        request_abort("not playing as Lucia/female cast or ped dead");
        return;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return;
    };
    let in_veh = ped_current_vehicle(player);
    let companion_active = crate::bootycall::active_companion_ped().is_some();
    let paying_client_active = companion_active && crate::bootycall::is_paying_client_active_fast();

    if let Ok(mut st) = STATE.lock()
        && st.walk_up_handle.is_some()
        && !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss)
        && (walk_up_lost(&st) || !crate::ambient::allowed() || in_veh.is_some()
            || companion_active || is_cellphone_active())
    {
        cancel_walk_up(&mut st, now);
    }

    // Handle native Street Escort negotiation modal result first (even while modal is closing).
    if let Some(choice) = crate::native_ui::take_street_escort_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.solicit == SolicitPhase::Negotiating {
                match choice {
                    KitchenChoice::Bikini | KitchenChoice::Nude => {
                        let naked = choice == KitchenChoice::Nude;
                        let rate = if naked { RATE_NAKED_USD } else { RATE_KEEP_OUTFIT_USD };
                        st.agreed_naked = naked;
                        st.agreed_rate_usd = rate;
                        // Stop twerking cleanly (keep outfit if they already stripped; restore on scene exit).
                        stop_dance_inner(&mut st, false);
                        st.client_entered_phase_ms = now;
                        st.last_drive_cmd_ms = 0;
                        st.client_enter_task_active = false;
                        st.player_enter_task_active = false;
                        st.both_seated_since_ms = 0;
                        st.player_out_of_car_since_ms = 0;
                        st.preboard_hold_cmd_ms = 0;
                        st.pending_player_board_car = false;
                        st.solicit = accepted_client_phase(st.walk_up_handle.is_some());
                        if st.solicit == SolicitPhase::FollowToCar {
                            set_desired_objective(
                                &mut st,
                                Some("Follow the ~COLOR_MISSION_SIDE~client~s~ back to his car and press [Y/E] to get in."),
                            );
                            undress::request_toast(
                                "STREET CLIENT",
                                &format!(
                                    "Deal agreed (${rate}, {}). Follow him back to his car!",
                                    if naked { "Naked" } else { "Keep Outfit" }
                                ),
                                4.0,
                            );
                        } else {
                            st.spot_walked_out = true;
                            st.spot_primary_target = None;
                            st.spot_secondary_target = None;
                            st.last_spot_group_check_ms = 0;
                            st.client_exited_car_cmd_sent = false;
                            set_desired_objective(
                                &mut st,
                                Some("Lead the ~COLOR_MISSION_SIDE~client~s~ to a wall, parked car, or quiet spot and press [Y/E]."),
                            );
                            undress::request_toast(
                                "STREET CLIENT",
                                &format!(
                                    "Deal agreed (${rate}, {}). He's following you - find a quiet spot!",
                                    if naked { "Naked" } else { "Keep Outfit" }
                                ),
                                4.0,
                            );
                        }
                        tracing::info!(
                            "intimacy[escort]: deal accepted (rate=${rate}, naked={naked}, client={:#x}, veh={:#x}) -> {:?}",
                            st.client_ped, st.client_veh, st.solicit
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    KitchenChoice::Decline => {
                        tracing::info!("intimacy[escort]: player waved off client in modal");
                        release_client_inner(&mut st, true, now);
                        if st.dance_mode == DanceMode::StreetTwerk && SOLICIT_ENABLED.load(Ordering::Relaxed) {
                            st.start_soliciting(now);
                            set_desired_objective(
                                &mut st,
                                Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                            );
                        } else {
                            st.solicit = SolicitPhase::Idle;
                            set_desired_objective(&mut st, None);
                        }
                    }
                }
            }
        }
    }

    if !game_foreground || game_paused || crate::native_ui::is_modal_open() {
        crate::prompt::reset_escort_latches();
        return;
    }

    // Check if an escort scene launch was requested (car seat, truck bed, hood/trunk/side, wall, or public).
    let launch_req: Option<(usize, usize, bool, Option<FurnitureTarget>)> = {
        if let Ok(mut st) = STATE.lock() {
            if st.walk_up_handle.is_some() && st.pending_launch_scene.is_some() {
                if !st.walk_up_launch_ready || walk_up_lost(&st) || !crate::ambient::allowed() {
                    return;
                }
                st.walk_up_launch_ready = false;
                // Defer model work until after player confirmation and the final ownership check.
                undress::register_ped_male_nude_profile(st.client_ped, MaleNudeProfile::tan_latino());
                undress::request_preload_male_files(st.client_ped);
            }
            st.pending_launch_scene
                .take()
                .map(|target| (st.client_ped, st.client_veh, st.agreed_naked, target))
        } else {
            None
        }
    };
    if let Some((c_ped, c_veh, naked, target)) = launch_req {
        // Entry point of the street client clothing flow: take ownership of both actors' outfits
        // before the scene strips anyone, so Modmee cannot rewrite them mid-encounter.
        if let Some(player) = local_player_ped() {
            crate::outfit_scope::enter(player, crate::outfit_scope::OutfitScopeKind::StreetEscort);
        }
        crate::outfit_scope::enter(c_ped, crate::outfit_scope::OutfitScopeKind::StreetEscort);
        if crate::start_escort_scene(c_ped, c_veh, naked, target) {
            if let Ok(mut st) = STATE.lock() {
                st.solicit = SolicitPhase::InScene;
                st.client_entered_phase_ms = now;
                st.spot_primary_target = None;
                st.spot_secondary_target = None;
                set_desired_objective(&mut st, None);
                set_desired_prompts(&mut st, None, None, None);
                st.desired_blip_pos = None;
                st.blip_wants_route = false;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            return;
        } else {
            tracing::warn!("intimacy[escort]: start_escort_scene failed -> staying at secluded spot");
        }
    }

    let club_owns_prompts = crate::strip_club::owns_escort_prompts();

    // Poll native CUiPrompt slots [6..9] ONLY when `strip_club` does not own them this frame.
    let (p_primary, p_secondary, p_cancel) = if club_owns_prompts {
        (false, false, false)
    } else {
        crate::prompt::poll_escort_triggered()
    };

    let Ok(mut st) = STATE.lock() else { return };

    // 1) Scan nearby stripper pole every 250ms when on foot & idle (allowed solo OR with a paying incall client!)
    if in_veh.is_none()
        && st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && (!companion_active || paying_client_active)
    {
        if now.saturating_sub(st.last_pole_scan_ms) >= 250 {
            st.last_pole_scan_ms = now;
            let pole = scan_nearby_stripper_pole(ppos, &mut st.snapped_stage_poles);
            if let Some(pt) = pole {
                let sig = (pt.entity, pt.key64);
                if st.last_logged_pole_sig != sig {
                    st.last_logged_pole_sig = sig;
                    tracing::info!(
                        "intimacy[pole]: detected real stripper pole ent={:#x} key={:#018x} bldg={} center=({:.3},{:.3},{:.3}) raw=({:.3},{:.3},{:.3}) bb_min=({:.3},{:.3},{:.3}) bb_max=({:.3},{:.3},{:.3}) floor_z={:.3} dist={:.2}m",
                        pt.entity,
                        pt.key64,
                        pt.is_building,
                        pt.world_pos.x,
                        pt.world_pos.y,
                        pt.world_pos.z,
                        pt.raw_pos.x,
                        pt.raw_pos.y,
                        pt.raw_pos.z,
                        pt.bb_min.x,
                        pt.bb_min.y,
                        pt.bb_min.z,
                        pt.bb_max.x,
                        pt.bb_max.y,
                        pt.bb_max.z,
                        pt.floor_z,
                        pt.dist_2d
                    );
                }
            }
            st.nearby_pole = pole;
        }
    } else if st.dance_mode != DanceMode::None || in_veh.is_some() || (companion_active && !paying_client_active) {
        st.nearby_pole = None;
    }
    NEAR_POLE_FAST.store(st.nearby_pole.is_some(), Ordering::Release);

    // 2) Handle Street Twerk / Private Client Floor Dance Toggle (`T` on KB or `LB + D-Pad Down` on Controller)
    if twerk_toggle_pressed && in_veh.is_none() && (!companion_active || paying_client_active) {
        match st.dance_mode {
            DanceMode::None if st.solicit == SolicitPhase::Idle => {
                st.dance_mode = DanceMode::StreetTwerk;
                st.move_idx = 0;
                queue_move_anim(&mut st, now);
                if paying_client_active {
                    undress::request_toast(
                        "PRIVATE DANCE SHOW",
                        "Dancing for your client! [Y/E] Next Dance, [X/G] Strip, [B] Finish & Collect Cash",
                        4.0,
                    );
                    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying client via toggle");
                } else {
                    let indoors = get_interior_at_coords(ppos) != 0;
                    if !indoors && SOLICIT_ENABLED.load(Ordering::Relaxed) {
                        st.start_soliciting(now);
                        set_desired_objective(
                            &mut st,
                            Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                        );
                        undress::request_toast(
                            "STREET SOLICITING",
                            "Keep twerking to attract a client. Stripping helps you get noticed faster.",
                            3.5,
                        );
                    } else {
                        undress::request_toast("TWERK", "Twerking! [Y/E] Next Style, [B] Stop", 3.0);
                    }
                    tracing::info!(
                        "intimacy[dance]: started Street Twerk (indoors={indoors}, solicit={:?})",
                        st.solicit
                    );
                }
            }
            DanceMode::StreetTwerk | DanceMode::Pole { .. } => {
                let was_soliciting = st.solicit == SolicitPhase::Soliciting;
                let restore_outfit = !crate::strip_club::is_on_shift();
                stop_dance_inner(&mut st, restore_outfit);
                if was_soliciting {
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                }
                tracing::info!("intimacy[dance]: stopped dancing via toggle");
            }
            _ => {}
        }
    }

    if st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle
        && in_veh.is_none() && !companion_active && !club_owns_prompts && !p_primary
        && !crate::strip_club::is_on_shift() && !crate::flirt::is_in_progress()
        && crate::ambient::enabled() && !is_cellphone_active() && crate::game_is_foreground()
    {
        let EscortState { ambient, ambient_declined_peds, .. } = &mut *st;
        if let Some(candidate) = ambient.poll(
            now, crate::rva::ActiveProtagonist::Lucia, player, ppos, ambient_declined_peds,
        ) {
            // Selection is provisional. No actor protection, prompts or tasks
            // until the script thread confirms the current generation and owner.
            st.pending_walk_up = Some(candidate);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    // 3) Handle Starting Pole Dance (`[Y / E] Dance on Pole` — solo OR for a paying incall client!)
    let mut just_started_pole = false;
    if st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && in_veh.is_none()
        && (!companion_active || paying_client_active)
    {
        if let Some(pole) = st.nearby_pole {
            if p_primary {
                let mv0 = POLE_MOVES[0];
                let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
                    compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
                st.dance_mode = DanceMode::Pole {
                    pole_pos: pole.world_pos,
                    floor_z: pole.floor_z,
                    stand_pos,
                    stand_yaw,
                    nudge_pos: Vec3::ZERO,
                    nudge_yaw: 0.0,
                    exit_pos,
                    exit_yaw,
                    locked_ped: player,
                    started_ms: now,
                };
                st.move_idx = 0;
                st.pending_pole_exit = None;
                st.pending_pole_renudge_at_ms = 0;
                st.pending_clear_player_tasks = true;
                st.pending_clear_force_idle = false;
                queue_move_anim(&mut st, now);
                just_started_pole = true;
                undress::request_toast(
                    "STRIPPER POLE",
                    "Dancing on the pole! [Y/E] Next Move, [X/G] Strip, [B] Stop | RB+Sticks: Move",
                    3.5,
                );
                tracing::info!(
                    "intimacy[pole]: started native Pole Dance at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                    pole.world_pos.x,
                    pole.world_pos.y,
                    pole.world_pos.z,
                    pole.floor_z,
                    exit_pos.x,
                    exit_pos.y,
                    exit_pos.z,
                    stand_yaw
                );
            }
        }
    }

    // 4) Handle In-Dance Controls (Cycle Move / Strip Outfit / Stop)
    if st.dance_mode != DanceMode::None && !just_started_pole {
        // Ensure script-thread native pole camera keeps ticking every frame while on a pole.
        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }

        // One-shot read-only bone alignment telemetry ~360ms after a pole move starts (once the
        // 0.28s blend-in completes). We deliberately do NOT lower `stand_pos.z` in a loop here:
        // `TASK_SCRIPTED_ANIMATION` + native Foot-IK already ground flat-stage clips cleanly onto
        // `floor_z`, whereas repeatedly pushing `ent.z` down fights Foot-IK and sinks the ped into
        // the stage floor.
        if st.pole_ground_samples_left > 0
            && st.pole_ground_next_ms != 0
            && now >= st.pole_ground_next_ms
        {
            st.pole_ground_samples_left = 0;
            st.pole_ground_next_ms = 0;
            if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
                let ent_d = ppos.sub(pole_pos);
                let pelv = entity_bone_world_pos(player, joaat32("SKEL_Pelvis")).map(|v| v.sub(pole_pos));
                let lhand_w = entity_bone_world_pos(player, joaat32("SKEL_L_Hand"));
                let rhand_w = entity_bone_world_pos(player, joaat32("SKEL_R_Hand"));
                let ltoe_w = entity_bone_world_pos(player, joaat32("SKEL_L_Toe0"));
                let rtoe_w = entity_bone_world_pos(player, joaat32("SKEL_R_Toe0"));
                let lfoot_w = entity_bone_world_pos(player, joaat32("SKEL_L_Foot"));
                let rfoot_w = entity_bone_world_pos(player, joaat32("SKEL_R_Foot"));
                let toe_min_z = match (ltoe_w, rtoe_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let foot_min_z = match (lfoot_w, rfoot_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let lhand = lhand_w.map(|v| v.sub(pole_pos));
                let rhand = rhand_w.map(|v| v.sub(pole_pos));
                let mv_label = POLE_MOVES.get(st.move_idx).map_or("?", |m| m.label);
                tracing::info!(
                    "intimacy[pole-align]: move='{}' ent_d=({:.3},{:.3},z={:.3} above_floor={:.3}) pelvis_d={:?} lhand_d={:?} rhand_d={:?} toe_above={:?} foot_above={:?}",
                    mv_label,
                    ent_d.x,
                    ent_d.y,
                    ent_d.z,
                    ppos.z - floor_z,
                    pelv.map(|v| (v.x, v.y, v.z)),
                    lhand.map(|v| (v.x, v.y, v.z)),
                    rhand.map(|v| (v.x, v.y, v.z)),
                    toe_min_z.map(|z| z - floor_z),
                    foot_min_z.map(|z| z - floor_z),
                );
            }
        }

        // Stop automatically if player got into a car.
        if in_veh.is_some() {
            stop_dance_inner(&mut st, false);
        } else {
            let near_waiting_client = st.solicit == SolicitPhase::ClientWaiting
                && ((st.client_ped != 0
                    && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 4.8))
                    || (st.client_veh != 0
                        && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 4.8)));

            if !near_waiting_client {
                if p_primary {
                    let bank_len = match st.dance_mode {
                        DanceMode::Pole { .. } => POLE_MOVES.len(),
                        DanceMode::StreetTwerk => TWERK_MOVES.len(),
                        DanceMode::None => 1,
                    };
                    if let Some(prev_anim) = st.active_anim.take() {
                        st.pending_stop_anim = Some(prev_anim);
                    }
                    let next_idx = (st.move_idx + 1) % bank_len.max(1);
                    st.move_idx = next_idx;
                    if let DanceMode::Pole {
                        pole_pos,
                        floor_z,
                        ref mut stand_pos,
                        stand_yaw,
                        nudge_pos,
                        nudge_yaw,
                        ..
                    } = st.dance_mode
                    {
                        let mv = POLE_MOVES[next_idx];
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        *stand_pos = compute_pole_move_anchor(
                            pole_pos,
                            floor_z,
                            eff_yaw,
                            mv.grip_right,
                            mv.grip_fwd,
                            mv.base_z_offset,
                        )
                        .add(nudge_pos);
                    }
                    st.pending_pole_renudge_at_ms = 0;
                    st.pole_ground_next_ms = 0;
                    st.pole_ground_samples_left = 0;
                    queue_move_anim(&mut st, now);
                } else if p_secondary {
                    // Cycle Clothed -> TopOff -> FullNude -> Clothed using VISF's 42-slot undress!
                    st.solo_outfit = match st.solo_outfit {
                        SoloOutfitStage::Clothed => SoloOutfitStage::TopOff,
                        SoloOutfitStage::TopOff => SoloOutfitStage::FullNude,
                        SoloOutfitStage::FullNude => SoloOutfitStage::Clothed,
                    };
                    match st.solo_outfit {
                        SoloOutfitStage::Clothed => {
                            if crate::strip_club::is_on_shift() {
                                crate::strip_club::reapply_shift_outfit(player);
                                undress::request_toast("OUTFIT", "Stage outfit restored", 2.0);
                            } else {
                                undress::request_restore_all();
                                undress::request_toast("OUTFIT", "Outfit restored", 2.0);
                            }
                        }
                        SoloOutfitStage::TopOff => {
                            undress::request_strip(player, StripLevel::Top, true);
                            undress::request_toast("OUTFIT", "Top removed", 2.0);
                        }
                        SoloOutfitStage::FullNude => {
                            undress::request_strip(player, StripLevel::Full, true);
                            undress::request_toast("OUTFIT", "Full nude", 2.0);
                        }
                    }
                } else if p_cancel {
                    // Stopping twerk cancels Soliciting only if no client has locked on yet; if a
                    // client is already pulling over or walking up, let Lucia stand normally to
                    // meet him! (Use `[X/G] Wave Client Off` to dismiss him.)
                    let was_scanning_only = st.solicit == SolicitPhase::Soliciting;
                    let restore_outfit =
                        (was_scanning_only || st.solicit == SolicitPhase::Idle) && !crate::strip_club::is_on_shift();
                    stop_dance_inner(&mut st, restore_outfit);
                    if was_scanning_only {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                    tracing::info!("intimacy[dance]: stopped dancing via [B] prompt");
                }
            }
        }
    }

    // 5) Street Solicitation & Client Lifecycle State Machine
    match st.solicit {
        SolicitPhase::Idle => {}
        SolicitPhase::Soliciting => {
            if st.dance_mode != DanceMode::StreetTwerk {
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(scan) = st.traffic_scan(now, |counter| {
                crate::flirt::roll_0_99(now, crate::rva::entity_handle(player).unwrap_or(0), counter)
            }) {
                let (found, stats) =
                    scan_passing_male_client(player, ppos, &st.declined_vehs, now);
                if let Some((driver, veh, vpos)) = found {
                    let pullup = compute_curb_pullup(ppos, vpos);
                    st.client_ped = driver;
                    st.client_veh = veh;
                    st.client_configured = false;
                    st.client_exited_car_cmd_sent = false;
                    st.pending_player_board_car = false;
                    st.pullup_pos = pullup;
                    st.solicit = SolicitPhase::ClientApproaching;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    st.car_still_since_ms = 0;
                    undress::set_protected_escort_entities(driver, veh);
                    // Register default male nude profile & preload genitals so car sex has full anatomy!
                    undress::register_ped_male_nude_profile(driver, MaleNudeProfile::tan_latino());
                    undress::request_preload_male_files(driver);
                    st.desired_blip_pos = Some((vpos, "Client", false));
                    set_desired_objective(
                        &mut st,
                        Some("A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over."),
                    );
                    undress::request_toast(
                        "CLIENT APPROACHING",
                        "A guy spotted you and is pulling over!",
                        3.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: locked onto male client ped={driver:#x} veh={veh:#x} dist={:.1}m pullup=({:.1},{:.1},{:.1}) [scan: total={} range={} size={} seats={} drv={} solo={} male={}]",
                        ppos.dist_2d(vpos),
                        pullup.x,
                        pullup.y,
                        pullup.z,
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo_front,
                        stats.male_ok,
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if scan == TrafficScan::PassingThenParked {
                    // No live solo male driver passing within 45m -> spawn a real persistent
                    // `POPTYPE_MISSION` male companion client into a nearby empty civilian car
                    // (exact `bootycall.rs` companion pipeline + `PED::SET_PED_INTO_VEHICLE`).
                    if let Some((veh, vpos)) =
                        scan_nearby_parked_client_car(ppos, &st.declined_vehs, now)
                    {
                        st.spawn_target_veh = veh;
                        st.spawn_look_checked = false;
                        st.spawn_look12 = None;
                        st.spawn_look_wait_ms = 0;
                        if st.spawn_model_req.is_none() {
                            st.spawn_model_req = Some(PinnedPedModelReq::new_boxed());
                        }
                        st.pending_release_model_req = false;
                        st.solicit = SolicitPhase::SpawningClient;
                        st.client_entered_phase_ms = now;
                        st.pullup_pos = compute_curb_pullup(ppos, vpos);
                        let arch = STREET_CLIENT_ROSTER
                            [st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
                        tracing::info!(
                            "intimacy[escort]: no live male driver within 45m -> spawning persistent companion '{}' into nearby car veh={veh:#x} dist={:.1}m",
                            arch.name,
                            ppos.dist_2d(vpos)
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                        st.last_scan_log_ms = now;
                        tracing::info!(
                            "intimacy[escort]: soliciting scan (no nearby male driver or empty car within 48m) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo_front={} male_ok={} sample_reject={:?}",
                            stats.total,
                            stats.in_range,
                            stats.size_ok,
                            stats.seats_ok,
                            stats.has_driver,
                            stats.solo_front,
                            stats.male_ok,
                            stats.sample_reject,
                        );
                    }
                } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                    st.last_scan_log_ms = now;
                    tracing::info!(
                        "intimacy[escort]: soliciting scan (no match yet) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo_front={} male_ok={} sample_reject={:?}",
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo_front,
                        stats.male_ok,
                        stats.sample_reject,
                    );
                }
            }
        }
        SolicitPhase::SpawningClient => {
            if st.dance_mode != DanceMode::StreetTwerk {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if st.spawn_target_veh == 0
                || !is_vehicle_live(st.spawn_target_veh)
                || now.saturating_sub(st.client_entered_phase_ms) >= 12_000
            {
                tracing::warn!("intimacy[escort]: SpawningClient target lost/timed out -> resuming Soliciting");
                st.spawn_target_veh = 0;
                if st.spawn_model_req.is_some() {
                    st.pending_release_model_req = true;
                }
                st.start_soliciting(now);
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            } else {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::ClientApproaching => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
            {
                tracing::info!("intimacy[escort]: approaching client lost -> resuming scan");
                release_client_inner(&mut st, false, now);
                if st.dance_mode == DanceMode::StreetTwerk {
                    st.start_soliciting(now);
                } else {
                    st.solicit = SolicitPhase::Idle;
                }
                if st.solicit == SolicitPhase::Idle {
                    set_desired_objective(&mut st, None);
                } else {
                    set_desired_objective(
                        &mut st,
                        Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                    );
                }
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d2 = ppos.dist_2d(vpos);
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((vpos, "Client", false));

                // Track car speed so if he is already parked/stopped near Lucia, he steps right out!
                if now.saturating_sub(st.last_car_check_ms) >= 300 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 1.2 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }
                let already_stopped_nearby = d2 <= 32.0
                    && st.car_still_since_ms != 0
                    && now.saturating_sub(st.car_still_since_ms) >= 1_200
                    && elapsed >= 2_500;
                let exited_early =
                    elapsed >= 1_500 && d2 <= 36.0 && ped_current_vehicle(st.client_ped).is_none();

                if d2 <= 15.0
                    || (d2 <= 32.0 && elapsed >= 5_500)
                    || already_stopped_nearby
                    || exited_early
                {
                    let cpos = entity_world_pos(st.client_ped).unwrap_or(vpos);
                    let (wpos, wyaw) = compute_client_walk_approach(ppos, cpos);
                    st.walk_target_pos = wpos;
                    st.walk_target_yaw = wyaw;
                    st.solicit = SolicitPhase::ClientWalkingToPlayer;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    st.car_still_since_ms = 0;
                    set_desired_objective(
                        &mut st,
                        Some("A ~COLOR_MISSION_SIDE~client~s~ pulled over and is walking over to you."),
                    );
                    undress::request_toast(
                        "CLIENT PULLED OVER",
                        "A guy stopped his car and is walking over to talk to you!",
                        4.0,
                    );
                    tracing::info!(
                        "intimacy[escort]: client pulled over at dist={d2:.1}m (stopped={already_stopped_nearby}, exited={exited_early}) -> ClientWalkingToPlayer"
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if elapsed >= 24_000 || d2 > 115.0 {
                    tracing::info!(
                        "intimacy[escort]: approaching client timed out/left at dist={d2:.1}m -> releasing"
                    );
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk {
                        st.start_soliciting(now);
                    } else {
                        st.solicit = SolicitPhase::Idle;
                    }
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                } else if now.saturating_sub(st.last_drive_cmd_ms) >= 3_500 {
                    st.pullup_pos = compute_curb_pullup(ppos, vpos);
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWalkingToPlayer => {
            let veh_lost = st.client_veh != 0 && !is_vehicle_live(st.client_veh);
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || veh_lost
            {
                tracing::info!("intimacy[escort]: walking client lost -> resuming scan if still twerking");
                release_client_inner(&mut st, false, now);
                if st.dance_mode == DanceMode::StreetTwerk {
                    st.start_soliciting(now);
                    set_desired_objective(
                        &mut st,
                        Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                    );
                } else {
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                }
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let vpos = (st.client_veh != 0).then(|| entity_world_pos(st.client_veh)).flatten();
                let d_ped = ppos.dist_2d(cpos);
                let d_veh = vpos.map_or(f32::INFINITY, |v| ppos.dist_2d(v));
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((cpos, "Client", false));

                // Track car deceleration so TASK_LEAVE_VEHICLE fires cleanly once stopped.
                if let Some(vpos) = vpos && ped_current_vehicle(st.client_ped) == Some(st.client_veh) {
                    if now.saturating_sub(st.last_car_check_ms) >= 250 {
                        let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                        let speed = vpos.dist(st.last_car_pos) / dt;
                        st.last_car_pos = vpos;
                        st.last_car_check_ms = now;
                        if speed <= 1.5 {
                            if st.car_still_since_ms == 0 {
                                st.car_still_since_ms = now;
                            }
                        } else {
                            st.car_still_since_ms = 0;
                        }
                    }
                } else if st.client_veh != 0 {
                    let (wpos, wyaw) = compute_client_walk_approach(ppos, cpos);
                    st.walk_target_pos = wpos;
                    st.walk_target_yaw = wyaw;
                }

                let arrived_on_foot = ped_current_vehicle(st.client_ped).is_none() && d_ped <= 3.6;
                let player_walked_up = d_ped <= 3.6 || d_veh <= 4.0 || in_veh == Some(st.client_veh);
                if arrived_on_foot || player_walked_up {
                    st.solicit = SolicitPhase::ClientWaiting;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    set_desired_objective(
                        &mut st,
                        Some("Talk to the ~COLOR_MISSION_SIDE~client~s~ to negotiate."),
                    );
                    undress::request_toast(
                        "CLIENT READY",
                        "Press [Y/E] to negotiate, or [X/G] to wave him off.",
                        4.0,
                    );
                    tracing::info!(
                        "intimacy[escort]: client reached Lucia (d_ped={d_ped:.1}m, d_veh={d_veh:.1}m, on_foot={}) -> ClientWaiting",
                        ped_current_vehicle(st.client_ped).is_none()
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if elapsed >= 32_000 || (d_ped > 85.0 && d_veh > 85.0) {
                    tracing::info!(
                        "intimacy[escort]: walking client timed out (d_ped={d_ped:.1}m, d_veh={d_veh:.1}m) -> releasing"
                    );
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk {
                        st.start_soliciting(now);
                    } else {
                        st.solicit = SolicitPhase::Idle;
                    }
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWaiting => {
            let veh_lost = st.client_veh != 0 && !is_vehicle_live(st.client_veh);
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || veh_lost
            {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let vpos_opt = if st.client_veh != 0 {
                    entity_world_pos(st.client_veh)
                } else {
                    None
                };
                let d_ped = ppos.dist_2d(cpos);
                let d_veh = vpos_opt.map_or(f32::INFINITY, |v| ppos.dist_2d(v));
                let d_near = d_ped.min(d_veh);
                st.desired_blip_pos = Some((cpos, "Client", false));
                if d_near > 50.0 || now.saturating_sub(st.client_entered_phase_ms) >= 90_000 {
                    tracing::info!("intimacy[escort]: waiting client left/timed out (dist={d_near:.1}m)");
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if (st.client_veh != 0 && in_veh == Some(st.client_veh))
                    || (d_near <= 4.8 && p_primary)
                {
                    st.solicit = SolicitPhase::Negotiating;
                    st.client_entered_phase_ms = now;
                    crate::native_ui::open_street_escort_modal(
                        RATE_KEEP_OUTFIT_USD,
                        RATE_NAKED_USD,
                        st.client_veh == 0,
                    );
                } else if d_near <= 4.8 && p_secondary {
                    tracing::info!("intimacy[escort]: player waved off waiting client");
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk && SOLICIT_ENABLED.load(Ordering::Relaxed) {
                        st.start_soliciting(now);
                        set_desired_objective(
                            &mut st,
                            Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                        );
                    } else {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                }
            }
        }
        SolicitPhase::Negotiating => {
            if now.saturating_sub(st.client_entered_phase_ms) >= 60_000 {
                st.solicit = SolicitPhase::ClientWaiting;
                st.client_entered_phase_ms = now;
            }
        }
        SolicitPhase::FollowToCar => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
            {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let (Some(cpos), Some(vpos)) =
                (entity_world_pos(st.client_ped), entity_world_pos(st.client_veh))
            {
                let client_in_car = ped_current_vehicle(st.client_ped) == Some(st.client_veh);
                let player_in_car = in_veh == Some(st.client_veh);
                let blip_pt = if client_in_car { vpos } else { cpos };
                st.desired_blip_pos = Some((blip_pt, "Client", false));

                // Native primary prompt `[Y / E] Get In Passenger Seat`. With the game's Taxi/RydeMe
                // flags (`veh lock flag 44` + `SET_VEHICLE_EXCLUSIVE_DRIVER` + driver door locked once
                // seated + player config flag `539`), `[Y / E]` boards the front passenger seat via
                // real `TASK_ENTER_VEHICLE` (`0x0580_3700`, `seat = 0`, `flags = 0x41`) with zero carjacking.
                if !player_in_car && ppos.dist_2d(vpos) <= 5.5 && p_primary {
                    st.pending_player_board_car = true;
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }

                let (driver_opt, pass_opt) = find_vehicle_front_occupants(st.client_veh);
                let player_entering = st.player_enter_task_active;
                let client_entering = st.client_enter_task_active;
                let both_fully_seated = player_in_car
                    && client_in_car
                    && !player_entering
                    && !client_entering
                    && driver_opt == Some(st.client_ped);
                let player_driving_ready = player_in_car
                    && !player_entering
                    && driver_opt == Some(player)
                    && (client_in_car || now.saturating_sub(st.client_entered_phase_ms) >= 12_000);

                // Wait 1.0s after BOTH enter animations finish (`tid 0x30` cleared, doors closed)
                // so the car never accelerates out from under Lucia mid-boarding.
                if both_fully_seated || player_driving_ready {
                    if st.both_seated_since_ms == 0 {
                        st.both_seated_since_ms = now;
                    }
                } else {
                    st.both_seated_since_ms = 0;
                }

                if st.both_seated_since_ms != 0
                    && now.saturating_sub(st.both_seated_since_ms) >= 1_000
                {
                    let (_, fwd, _, vpos_now) = entity_basis_and_pos(st.client_veh).unwrap_or((
                        Vec3::ZERO,
                        Vec3::new(0.0, 1.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        vpos,
                    ));
                    let (spot_name, spot) = pick_secluded_spot(vpos_now, fwd);
                    st.secluded_spot = spot;
                    st.secluded_spot_name = spot_name;
                    st.solicit = SolicitPhase::DrivingToSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.car_still_since_ms = 0;
                    st.player_out_of_car_since_ms = 0;
                    st.last_car_pos = vpos_now;
                    st.last_car_check_ms = now;
                    st.desired_blip_pos = Some((spot, spot_name, true));
                    if driver_opt == Some(player) {
                        set_desired_objective(
                            &mut st,
                            Some("Drive to a ~COLOR_MISSION_SIDE~secluded spot~s~ and park."),
                        );
                    } else {
                        set_desired_objective(
                            &mut st,
                            Some("Ride with the ~COLOR_MISSION_SIDE~client~s~ to a secluded spot."),
                        );
                    }
                    tracing::info!(
                        "intimacy[escort]: both fully seated in veh={:#x} (drv={driver_opt:#x?} pass={pass_opt:#x?} p_ent={player_entering} c_ent={client_entering}) -> DrivingToSpot '{}' ({:.1},{:.1},{:.1}) dist={:.0}m",
                        st.client_veh,
                        spot_name,
                        spot.x,
                        spot.y,
                        spot.z,
                        vpos_now.dist_2d(spot)
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if now.saturating_sub(st.client_entered_phase_ms) >= 180_000
                    || (ppos.dist_2d(vpos) > 110.0 && ppos.dist_2d(cpos) > 110.0)
                {
                    tracing::info!("intimacy[escort]: FollowToCar timed out -> releasing client");
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::DrivingToSpot => {
            let lost_entity = !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh);
            if in_veh != Some(st.client_veh) {
                if st.player_out_of_car_since_ms == 0 {
                    st.player_out_of_car_since_ms = now;
                }
            } else {
                st.player_out_of_car_since_ms = 0;
            }
            let exited_sustained = st.player_out_of_car_since_ms != 0
                && now.saturating_sub(st.player_out_of_car_since_ms) >= 600;
            if lost_entity || exited_sustained {
                let (d_opt, p_opt) = if is_vehicle_live(st.client_veh) {
                    find_vehicle_front_occupants(st.client_veh)
                } else {
                    (None, None)
                };
                tracing::info!(
                    "intimacy[escort]: exited client vehicle during ride -> cancelling job (lost={lost_entity} in_veh={in_veh:#x?} drv={d_opt:#x?} pass={p_opt:#x?} c_in_veh={:#x?})",
                    ped_current_vehicle(st.client_ped)
                );
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d_spot = vpos.dist_2d(st.secluded_spot);
                let (driver_opt, _) = find_vehicle_front_occupants(st.client_veh);
                let player_driving = driver_opt == Some(player);

                // Track vehicle speed for player-driven parking OR stall detection.
                if now.saturating_sub(st.last_car_check_ms) >= 250 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 0.45 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }

                if p_secondary {
                    st.park_early_requested = true;
                }

                let arrived_at_spot = d_spot <= 20.0;
                let player_parked = player_driving
                    && st.car_still_since_ms != 0
                    && now.saturating_sub(st.car_still_since_ms) >= 1_200
                    && now.saturating_sub(st.client_entered_phase_ms) >= 4_000;
                let ride_timeout = now.saturating_sub(st.client_entered_phase_ms) >= 90_000;

                if arrived_at_spot || st.park_early_requested || player_parked || ride_timeout {
                    st.solicit = SolicitPhase::Parking;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.car_still_since_ms = 0;
                    set_desired_objective(&mut st, Some("Parking for your session..."));
                    tracing::info!(
                        "intimacy[escort]: transitioning to Parking (arrived={arrived_at_spot}, early={}, player_parked={player_parked}, d={d_spot:.1}m)",
                        st.park_early_requested
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if !player_driving
                    && !is_ped_task_active(st.client_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    && now.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                {
                    // Only re-issue Taxi drive task if `tid 0xCD` actually dropped (never clobber active driving!).
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::Parking => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
                || in_veh != Some(st.client_veh)
            {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                if now.saturating_sub(st.last_car_check_ms) >= 200 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 0.45 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }
                let settled = st.car_still_since_ms != 0
                    && now.saturating_sub(st.car_still_since_ms) >= 600;
                let force_settle = now.saturating_sub(st.client_entered_phase_ms) >= 5_000;
                if settled || force_settle {
                    st.solicit = SolicitPhase::AtSecludedSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.spot_walked_out = false;
                    st.last_spot_group_check_ms = 0;
                    st.taxi_ride_flags_applied = false;
                    st.pending_clear_player_ride_flags = true;
                    st.desired_blip_pos = None;
                    st.blip_wants_route = false;
                    if let Some(cpos) = entity_world_pos(st.client_ped) {
                        if let Some((front, sec)) = furniture::solve_parked_car_targets_now(
                            st.client_veh,
                            player,
                            st.client_ped,
                            ppos,
                            cpos,
                        ) {
                            st.spot_primary_target = Some(front);
                            st.spot_secondary_target = sec;
                        }
                    }
                    set_desired_objective(
                        &mut st,
                        Some("Start inside the car, or step out and lead the ~COLOR_MISSION_SIDE~client~s~ to a spot (hood, wall, or street)."),
                    );
                    undress::request_toast(
                        "SECLUDED SPOT",
                        "Start in the car, or step out so he follows you to the hood, a wall, or the street!",
                        4.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: car parked cleanly (settled={settled}, force={force_settle}) -> AtSecludedSpot (secondary={:?})",
                        st.spot_secondary_target.map(|t| t.kind),
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::AtSecludedSpot => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let d_client = ppos.dist_2d(cpos);
                let client_veh_now = ped_current_vehicle(st.client_ped);

                if d_client > 65.0 {
                    tracing::info!("intimacy[escort]: Lucia walked >65m away at secluded spot -> releasing client");
                    release_client_inner(&mut st, true, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if in_veh == Some(st.client_veh) && is_vehicle_live(st.client_veh) {
                    // Inside the parked car: if Lucia stepped back in, wait until client is also inside
                    // before showing/launching inside-car scenes.
                    st.spot_walked_out = false;
                    st.desired_blip_pos = None;
                    if client_veh_now == Some(st.client_veh) {
                        if now.saturating_sub(st.last_car_check_ms) >= 400
                            || st.spot_primary_target.is_none()
                        {
                            st.last_car_check_ms = now;
                            if let Some((front, sec)) = furniture::solve_parked_car_targets_now(
                                st.client_veh,
                                player,
                                st.client_ped,
                                ppos,
                                cpos,
                            ) {
                                st.spot_primary_target = Some(front);
                                st.spot_secondary_target = sec;
                            }
                        }
                        if p_secondary {
                            if let Some(front) = st.spot_primary_target {
                                st.pending_launch_scene = Some(Some(front));
                            }
                        } else if p_cancel {
                            if let Some(sec) = st.spot_secondary_target {
                                st.pending_launch_scene = Some(Some(sec));
                            }
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                } else if in_veh.is_none() {
                    // Lucia walked out of the car -> client exits and follows her via native CPedGroup!
                    if !st.spot_walked_out {
                        st.spot_walked_out = true;
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                        st.client_exited_car_cmd_sent = false;
                        st.last_spot_group_check_ms = 0;
                        set_desired_objective(
                            &mut st,
                            Some("Lead the ~COLOR_MISSION_SIDE~client~s~ to the car hood, a wall, or any street spot and press [Y/E]."),
                        );
                        tracing::info!(
                            "intimacy[escort]: Lucia stepped out at secluded spot -> client exiting & following on foot"
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    // Keep client blip visible while walking around on foot so she never loses him.
                    st.desired_blip_pos = Some((cpos, "Client", false));

                    // Once client is on foot, scan real VISF context targets (Car Hood/Trunk/Truck Bed/Side, Wall, or indoor furniture).
                    if client_veh_now.is_none() {
                        let in_interior = get_interior_at_coords(ppos) != 0;
                        let ctx = furniture::scan_context_targets(
                            player,
                            st.client_ped,
                            ppos,
                            entity_yaw(player),
                            cpos,
                            in_interior,
                            None,
                            None,
                            now,
                        );
                        st.spot_primary_target = ctx.map(|(p, _)| p);
                        st.spot_secondary_target = ctx.and_then(|(_, s)| s);

                        if p_primary && d_client <= 6.5 {
                            // Launch matched Hood/Trunk/TruckBed/Side/Wall/Furniture target, or open public street scene (`None`).
                            st.walk_up_launch_ready = false;
                            st.pending_launch_scene = Some(st.spot_primary_target);
                        } else if p_cancel {
                            tracing::info!("intimacy[escort]: Lucia cancelled at secluded spot -> dismissing client without payout");
                            let walk_up = st.walk_up_handle.is_some();
                            release_client_inner(&mut st, true, now);
                            st.solicit = SolicitPhase::Idle;
                            set_desired_objective(&mut st, None);
                            undress::request_toast(
                                "STREET CLIENT",
                                if walk_up {
                                    "You called it off. The client is leaving."
                                } else {
                                    "You called it off. Client is heading back to his car."
                                },
                                3.0,
                            );
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                }
            }
        }
        SolicitPhase::InScene => {}
        SolicitPhase::PayoutAndDismiss => {
            // Wait ~1.8s after scene exit for outfit restoration to settle, then send client on his way.
            if st.pending_payout_usd == 0 && now.saturating_sub(st.client_entered_phase_ms) >= 1_800 {
                release_client_inner(&mut st, true, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
        }
    }

    // 6) Compute Desired Native Bottom-Right `CUiPrompt`s (`slot[6..9]`)
    // Only write prompt slots when `strip_club` is NOT currently owning them for indoor club actions.
    if !club_owns_prompts {
        let handed_back = st.was_club_owned;
        st.was_club_owned = false;
        let (want_p, want_s, want_c) =
            compute_desired_prompts(&st, ppos, in_veh, companion_active, paying_client_active);
        set_desired_prompts(&mut st, want_p, want_s, want_c);
        if handed_back {
            st.prompts_dirty = true;
        }
    } else {
        st.was_club_owned = true;
        // Clear cached labels so returning from club prompts always re-syncs cleanly.
        st.prompt_primary = None;
        st.prompt_secondary = None;
        st.prompt_cancel = None;
        st.prompts_dirty = false;
    }

    // Keep script & tid0 pumps alive whenever objective/blip/anim/client work is active.
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    if st.anim_req.is_some_and(|r| !r.dispatched && !r.dict_loaded)
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.pending_clear_player_ride_flags
        || st.pending_release_model_req
        || st.prompts_dirty
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
    {
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn compute_desired_prompts(
    st: &EscortState,
    ppos: Vec3,
    in_veh: Option<usize>,
    companion_active: bool,
    paying_client_active: bool,
) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
    if companion_active {
        if !paying_client_active {
            return (None, None, None);
        }
        return match st.dance_mode {
            DanceMode::Pole { .. } => (
                Some("Next Pole Move"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Stop Dancing"),
            ),
            DanceMode::StreetTwerk => (
                Some("Next Dance Style"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Finish Show"),
            ),
            DanceMode::None if in_veh.is_none() && st.nearby_pole.is_some() => {
                (Some("Dance on Pole for Client"), None, None)
            }
            _ => (None, None, None),
        };
    }
    match st.solicit {
        SolicitPhase::ClientWaiting => {
            let near_client = (st.client_ped != 0
                && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 4.8))
                || (st.client_veh != 0
                    && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 4.8));
            if in_veh.is_none() && near_client {
                return (Some("Negotiate with Client"), Some("Wave Client Off"), None);
            }
        }
        SolicitPhase::FollowToCar => {
            if in_veh.is_none()
                && st.client_veh != 0
                && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 5.5)
            {
                return (Some("Get In Passenger Seat"), None, None);
            }
            return (None, None, None);
        }
        SolicitPhase::DrivingToSpot => {
            if in_veh == Some(st.client_veh) && !st.park_early_requested {
                return (None, Some("Tell Client to Park Here"), None);
            }
            return (None, None, None);
        }
        SolicitPhase::AtSecludedSpot => {
            if in_veh == Some(st.client_veh)
                && st.client_ped != 0
                && ped_current_vehicle(st.client_ped) == Some(st.client_veh)
            {
                // Inside parked car: keep `[Y / F]` completely free so Lucia can step out normally!
                let sec_label = match st.spot_secondary_target.map(|t| t.kind) {
                    Some(FurnitureKind::TruckBed) => Some("Truck Bed with Client"),
                    Some(FurnitureKind::CarRear) => Some("Backseat with Client"),
                    _ => None,
                };
                return (None, Some("Front Seat with Client"), sec_label);
            }
            if in_veh.is_none()
                && st.client_ped != 0
                && ped_current_vehicle(st.client_ped).is_none()
                && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 6.5)
            {
                let prim_label = match st.spot_primary_target.map(|t| t.kind) {
                    Some(FurnitureKind::CarHood) => "Use Car Hood with Client",
                    Some(FurnitureKind::CarTrunk) => "Use Car Trunk with Client",
                    Some(FurnitureKind::TruckBed) => "Use Truck Bed with Client",
                    Some(FurnitureKind::CarSide) => "Use Car Side with Client",
                    Some(FurnitureKind::Wall) => "Use Wall with Client",
                    Some(FurnitureKind::Bed) => "Use Bed with Client",
                    Some(FurnitureKind::Couch) => "Use Couch with Client",
                    Some(FurnitureKind::Chair) => "Use Chair with Client",
                    Some(FurnitureKind::Table) => "Use Table with Client",
                    Some(FurnitureKind::Counter) => "Use Counter with Client",
                    _ => "Start with Client",
                };
                return (Some(prim_label), None, Some("Cancel & Send Client Away"));
            }
            return (None, None, None);
        }
        SolicitPhase::Negotiating | SolicitPhase::Parking | SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss => {
            return (None, None, None);
        }
        SolicitPhase::Idle
        | SolicitPhase::Soliciting
        | SolicitPhase::SpawningClient
        | SolicitPhase::ClientApproaching
        | SolicitPhase::ClientWalkingToPlayer => {}
    }

    match st.dance_mode {
        DanceMode::Pole { .. } => (
            Some("Next Pole Move"),
            Some(match st.solo_outfit {
                SoloOutfitStage::Clothed => "Strip Top",
                SoloOutfitStage::TopOff => "Strip Naked",
                SoloOutfitStage::FullNude => "Put Outfit Back On",
            }),
            Some("Stop Dancing"),
        ),
        DanceMode::StreetTwerk => (
            Some("Next Twerk Style"),
            Some(match st.solo_outfit {
                SoloOutfitStage::Clothed => "Strip Top",
                SoloOutfitStage::TopOff => "Strip Naked",
                SoloOutfitStage::FullNude => "Put Outfit Back On",
            }),
            Some("Stop Twerking"),
        ),
        DanceMode::None => {
            if in_veh.is_none() && st.nearby_pole.is_some() {
                (Some("Dance on Pole"), None, None)
            } else {
                (None, None, None)
            }
        }
    }
}

// ============================================================================
// Script-Thread Pump (Runs Inside `undress::pump_under_natives_lock` Under `RVA_NATIVES_LOCK`)
// ============================================================================

/// Executes all the Xbox title script-thread operations (anim dict streaming, `TASK_SCRIPTED_ANIMATION`,
/// `TASK_VEHICLE_*`, `CInventory::AddItemAutoResolve`, `CBlipManager`, `uiObjectivesDataProvider`,
/// and `CUiPrompt` updates). Caller MUST hold `RVA_NATIVES_LOCK`.
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let Ok(mut st) = STATE.lock() else {
        return;
    };

    unsafe { validate_walk_up_locked(&mut st, now_ms) };

    // 1) Sync native `CUiPrompt` slots [6..9] (only if `strip_club` does not currently own them)
    if st.prompts_dirty && !crate::strip_club::owns_escort_prompts() {
        if crate::prompt::set_escort_prompts(st.prompt_primary, st.prompt_secondary, st.prompt_cancel) {
            st.prompts_dirty = false;
        } else {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    // 2) Sync native bottom-center mission objective bar (`uiObjectivesDataProvider`)
    match st.desired_objective.as_deref() {
        Some(text) => {
            let changed = text != st.last_objective_sent;
            let refresh = now_ms.saturating_sub(st.last_objective_ms) >= 45_000;
            if changed || refresh {
                if set_native_objective_text(text, 90_000) {
                    st.last_objective_sent = text.to_owned();
                    st.last_objective_ms = now_ms;
                }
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

    // 3) Sync native companion map blip & GPS route (100% identical to live-verified `bootycall.rs`!)
    match st.desired_blip_pos {
        Some((pos, label, want_route)) => {
            if st.blip_handle == 0 {
                let sprite = joaat32("blip_ambient_partner");
                let id = unsafe {
                    create_native_blip_at_coords_locked(pos, BLIP_STYLE_OBJECTIVE, sprite, label)
                };
                if id != 0 {
                    st.blip_handle = id;
                    st.last_blip_update_ms = now_ms;
                    if want_route {
                        unsafe {
                            add_native_blip_modifier_locked(id, BLIP_MODIFIER_GPS_WAYPOINT);
                            set_native_gps_blip_locked(id);
                            set_native_blip_route_locked(id);
                        }
                        st.blip_wants_route = true;
                    }
                    tracing::info!(
                        "intimacy[escort]: created native companion blip_id={id} label='{label}' route={want_route} pos=({:.1},{:.1},{:.1})",
                        pos.x,
                        pos.y,
                        pos.z
                    );
                }
            } else if now_ms.saturating_sub(st.last_blip_update_ms) >= 250 {
                st.last_blip_update_ms = now_ms;
                unsafe { set_native_blip_coords_locked(st.blip_handle, pos) };
                if want_route && !st.blip_wants_route {
                    unsafe {
                        add_native_blip_modifier_locked(st.blip_handle, BLIP_MODIFIER_GPS_WAYPOINT);
                        set_native_gps_blip_locked(st.blip_handle);
                        set_native_blip_route_locked(st.blip_handle);
                    }
                    st.blip_wants_route = true;
                }
            }
        }
        None => {
            if st.blip_handle != 0 {
                let id = st.blip_handle;
                st.blip_handle = 0;
                st.blip_wants_route = false;
                unsafe {
                    clear_native_blip_route_locked();
                    set_native_gps_blip_locked(0);
                    remove_native_blip_locked(id);
                }
            }
        }
    }

    // 3b) Release any retired model streaming request cleanly on script thread
    if st.pending_release_model_req {
        st.pending_release_model_req = false;
        if let Some(ref mut req) = st.spawn_model_req {
            unsafe { req.release_locked() };
        }
        st.spawn_model_req = None;
    }

    // 3c) Persistent `POPTYPE_MISSION` companion client spawner (`bootycall.rs` pipeline + `SET_PED_INTO_VEHICLE`)
    if st.solicit == SolicitPhase::SpawningClient && st.spawn_target_veh != 0 {
        let target_veh = st.spawn_target_veh;
        if !is_vehicle_live(target_veh) {
            st.spawn_target_veh = 0;
            st.start_soliciting(now_ms);
        } else {
            let arch = STREET_CLIENT_ROSTER[st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
            let model_idx_opt = st
                .spawn_model_req
                .as_mut()
                .and_then(|req| unsafe { req.poll_ready_locked(arch.model_key) });
            if let Some(model_idx) = model_idx_opt {
                let mut look_ready = false;
                if !st.spawn_look_checked {
                    st.spawn_look_checked = true;
                    let look = find_model_look_by_outfit(model_idx, arch.outfit_id)
                        .or_else(|| default_model_look(model_idx, 0));
                    st.spawn_look12 = look;
                    if let Some(l) = look {
                        if has_look_loaded(model_idx, &l) {
                            look_ready = true;
                        } else {
                            undress::request_preload_look(model_idx, l);
                            st.spawn_look_wait_ms = 0;
                        }
                    } else {
                        look_ready = true;
                    }
                } else if let Some(l) = st.spawn_look12 {
                    if st.spawn_look_wait_ms == 0 {
                        if let Some((resolved, loaded_now)) = undress::take_preloaded_look(model_idx) {
                            st.spawn_look12 = Some(resolved);
                            if loaded_now {
                                look_ready = true;
                            } else {
                                st.spawn_look_wait_ms = now_ms.max(1);
                            }
                        }
                    } else if has_look_loaded(model_idx, &l)
                        || now_ms.saturating_sub(st.spawn_look_wait_ms) >= 1_500
                    {
                        look_ready = true;
                    }
                } else {
                    look_ready = true;
                }

                if look_ready {
                    if let Some(vpos) = entity_world_pos(target_veh) {
                        let vyaw = entity_yaw(target_veh);
                        let spawn_pt = Vec3::new(vpos.x, vpos.y, vpos.z + 0.5);
                        if let Some(ped) = unsafe {
                            spawn_world_ped_stock_locked(model_idx, spawn_pt, vyaw, st.spawn_look12)
                        } {
                            let unlocked = unsafe { unlock_vehicle_doors_locked(target_veh) };
                            let seated = unsafe { set_ped_into_vehicle_locked(ped, target_veh, -1) };
                            let (rb, ra, blk) = unsafe { configure_escort_client_ped_locked(ped, true) };
                            unsafe {
                                let _ = set_ped_config_flag_locked(ped, 180, false);
                            }
                            undress::set_protected_escort_entities(ped, target_veh);
                            undress::register_ped_male_nude_profile(ped, arch.nude_profile);
                            undress::request_preload_male_files(ped);

                            let ppos = local_player_ped()
                                .and_then(entity_world_pos)
                                .unwrap_or(vpos);
                            st.client_ped = ped;
                            st.client_veh = target_veh;
                            st.client_configured = true;
                            st.client_exited_car_cmd_sent = false;
                            st.pending_player_board_car = false;
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.pullup_pos = compute_curb_pullup(ppos, vpos);
                            st.solicit = SolicitPhase::ClientApproaching;
                            st.client_entered_phase_ms = now_ms;
                            st.last_drive_cmd_ms = 0;
                            st.last_car_pos = vpos;
                            st.last_car_check_ms = now_ms;
                            st.car_still_since_ms = 0;
                            st.desired_blip_pos = Some((vpos, "Client", false));
                            set_desired_objective(
                                &mut st,
                                Some("A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over."),
                            );
                            undress::request_toast(
                                "CLIENT APPROACHING",
                                &format!("{} spotted you and is pulling up!", arch.name),
                                3.5,
                            );
                            tracing::info!(
                                "intimacy[escort]: spawned persistent companion '{}' ped={ped:#x} into veh={target_veh:#x} dist={:.1}m unlocked={unlocked} seated={seated} rel={rb:#x}->{ra:#x} blk={blk}",
                                arch.name,
                                ppos.dist_2d(vpos)
                            );
                        } else {
                            tracing::warn!(
                                "intimacy[escort]: spawn_world_ped_stock_locked failed for '{}' (model_idx={model_idx}) -> resuming Soliciting",
                                arch.name
                            );
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.start_soliciting(now_ms);
                        }
                    }
                }
            }
        }
    }

    // 4) Player `aiTaskTree` / transform operations (`STOP_ANIM_TASK`, `CLEAR_PED_TASKS`,
    //    `CLEAR_PED_TASKS_IMMEDIATELY`, `TASK_SCRIPTED_ANIMATION`, pole dismount `SET_ENTITY_COORDS`)
    //    are executed exclusively at the main-thread `scrThread::UpdateAll` (`tid == 0`) barrier in
    //    `pump_tid0_locked` where zero parallel ped-task worker threads are running and `STATE` is
    //    never held across engine calls. Arm `HAS_TID0_WORK` here if any are pending.
    if st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
    {
        HAS_TID0_WORK.store(true, Ordering::Release);
    }

    // 4b) Debounced live nudge re-anchor for native pole dancing (`RB + Sticks` / `RB + L3`).
    if st.pending_pole_renudge_at_ms != 0 && now_ms >= st.pending_pole_renudge_at_ms {
        st.pending_pole_renudge_at_ms = 0;
        if matches!(st.dance_mode, DanceMode::Pole { .. })
            && !st.anim_req.is_some_and(|r| !r.dispatched)
        {
            queue_move_anim(&mut st, now_ms);
        }
    }

    // 4c) Native `camScriptDirector` Third-Person Pole Orbit Camera (`DEFAULT_SCRIPTED_CAMERA`).
    // Runs natively on the script thread so `camFollowPedCamera` + `camCollision` never slam into
    // low nightclub stage canopies or brass poles AND never trigger near-camera ped alpha fade/flashing.
    let want_pole_cam = if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
        if is_first_person_view_active() {
            None
        } else {
            local_player_ped()
                .filter(|&p| ped_current_vehicle(p).is_none())
                .map(|player| (player, pole_pos, floor_z))
        }
    } else {
        None
    };
    if let Some((player, pole_pos, floor_z)) = want_pole_cam {
        let ppos = entity_world_pos(player).unwrap_or(pole_pos);
        let body = entity_bone_world_pos(player, joaat32("SKEL_Spine2"))
            .or_else(|| entity_bone_world_pos(player, joaat32("SKEL_Pelvis")))
            .unwrap_or(Vec3::new(ppos.x, ppos.y, floor_z + 1.0));
        let target_focus = Vec3::new(
            pole_pos.x + (body.x - pole_pos.x) * 0.40,
            pole_pos.y + (body.y - pole_pos.y) * 0.40,
            body.z.clamp(floor_z + 0.50, floor_z + 2.35),
        );
        let is_club = crate::strip_club::is_on_shift()
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES
                .iter()
                .any(|sp| pole_pos.dist_2d(*sp) < 25.0);
        if !st.pole_cam_initialized {
            let default_dist = if is_club { 1.80 } else { 1.65 };
            let mut init_yaw = 0.0f32;
            let mut init_pitch = 0.08f32;
            let mut init_dist = default_dist;
            let mut init_fov = 45.0f32;
            if let Some((gpos, gfwd, gfov)) = gameplay_cam_frame() {
                let dx = gpos.x - target_focus.x;
                let dy = gpos.y - target_focus.y;
                let dz = gpos.z - target_focus.z;
                let hdist = dx.hypot(dy);
                if hdist > 0.25 && hdist < 10.0 {
                    init_yaw = dx.atan2(dy);
                    init_pitch = (dz / hdist.max(0.25)).atan().clamp(-0.35, 0.55);
                    init_dist = gpos.dist(target_focus).clamp(1.55, 1.95);
                } else if gfwd.x.hypot(gfwd.y) > 0.05 {
                    init_yaw = (-gfwd.x).atan2(-gfwd.y);
                }
                if gfov.is_finite() && gfov >= 35.0 && gfov <= 65.0 {
                    init_fov = gfov.clamp(44.0, 48.0);
                }
            }
            st.pole_cam_yaw = init_yaw;
            st.pole_cam_pitch = init_pitch;
            st.pole_cam_dist = init_dist;
            st.pole_cam_fov = init_fov;
            st.pole_cam_smooth_focus = target_focus;
            st.pole_cam_smooth_dist = init_dist;
            st.pole_cam_wall_dist = init_dist;
            st.pole_cam_ceiling_z = floor_z + 4.80;
            st.pole_cam_last_probe_ms = 0;
            st.pole_cam_delta_yaw = 0.0;
            st.pole_cam_delta_pitch = 0.0;
            st.pole_cam_delta_dist = 0.0;
            st.pole_cam_initialized = true;
        }

        st.pole_cam_yaw += st.pole_cam_delta_yaw;
        st.pole_cam_pitch = (st.pole_cam_pitch + st.pole_cam_delta_pitch).clamp(-0.42, 0.68);
        st.pole_cam_dist = (st.pole_cam_dist + st.pole_cam_delta_dist).clamp(1.20, 2.35);
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;

        // Smoothly track Lucia's spine/torso focus as she climbs up and slides down the pole.
        if st.pole_cam_smooth_focus.dist(target_focus) > 3.5 {
            st.pole_cam_smooth_focus = target_focus;
        } else {
            let f = st.pole_cam_smooth_focus;
            st.pole_cam_smooth_focus = Vec3::new(
                f.x + (target_focus.x - f.x) * 0.22,
                f.y + (target_focus.y - f.y) * 0.22,
                f.z + (target_focus.z - f.z) * 0.16,
            );
        }

        if st.pole_cam_last_probe_ms == 0 || now_ms.saturating_sub(st.pole_cam_last_probe_ms) >= 100
        {
            st.pole_cam_last_probe_ms = now_ms;
            let back_xy = Vec3::new(st.pole_cam_yaw.sin(), st.pole_cam_yaw.cos(), 0.0);
            let (ceil_z, wall_d) = probe_pole_cam_clearance(
                pole_pos,
                floor_z,
                st.pole_cam_smooth_focus,
                back_xy,
                st.pole_cam_dist,
            );
            st.pole_cam_ceiling_z = ceil_z;
            st.pole_cam_wall_dist = wall_d;
        }
        let target_dist = st.pole_cam_wall_dist.min(st.pole_cam_dist).clamp(1.15, 2.35);
        st.pole_cam_smooth_dist += (target_dist - st.pole_cam_smooth_dist) * 0.18;

        let cam_pos = compute_pole_script_cam_pose(
            st.pole_cam_smooth_focus,
            floor_z,
            st.pole_cam_ceiling_z,
            st.pole_cam_yaw,
            st.pole_cam_pitch,
            st.pole_cam_smooth_dist,
        );

        let mut newly_created = false;
        if st.pole_cam_id < 0 || !unsafe { script_cam_exists_locked(st.pole_cam_id) } {
            let id = unsafe { script_cam_create_locked() };
            if id >= 0 {
                st.pole_cam_id = id;
                newly_created = true;
            }
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_configure_locked(
                    st.pole_cam_id,
                    cam_pos,
                    st.pole_cam_smooth_focus,
                    st.pole_cam_fov,
                    0.08,
                );
            }
            if !st.pole_cam_rendering || newly_created {
                unsafe {
                    script_cam_set_active_locked(st.pole_cam_id, true);
                    script_cam_render_locked(true, true, 250);
                }
                st.pole_cam_rendering = true;
                POLE_CAM_ACTIVE.store(true, Ordering::Release);
                tracing::info!(
                    "intimacy[pole-cam]: activated native DEFAULT_SCRIPTED_CAMERA id={} dist={:.2}m fov={:.1} ceil_z={:.2} club={}",
                    st.pole_cam_id,
                    st.pole_cam_smooth_dist,
                    st.pole_cam_fov,
                    st.pole_cam_ceiling_z,
                    is_club
                );
            }
        }
    } else if st.pole_cam_id >= 0 || st.pole_cam_rendering {
        POLE_CAM_ACTIVE.store(false, Ordering::Release);
        if st.pole_cam_rendering {
            unsafe { script_cam_render_locked(false, true, 250) };
            st.pole_cam_rendering = false;
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_set_active_locked(st.pole_cam_id, false);
                script_cam_destroy_locked(st.pole_cam_id);
            }
            tracing::info!(
                "intimacy[pole-cam]: released native DEFAULT_SCRIPTED_CAMERA id={}",
                st.pole_cam_id
            );
            st.pole_cam_id = -1;
        }
        st.pole_cam_initialized = false;
    }

    // 5) Stream native anim dicts under live `scriptHandler` (`TLS + 0x1478 != 0`).
    //    Once loaded (`req.dict_loaded = true`), `pump_tid0_locked` dispatches
    //    `TASK_SCRIPTED_ANIMATION` safely at the `scrThread::UpdateAll` (`tid == 0`) barrier.
    if let Some(mut req) = st.anim_req {
        if !req.dispatched && !req.dict_loaded {
            let mut advance_to_next = false;
            if unsafe { has_current_script_handler_locked() } {
                if !req.dict_requested {
                    if !unsafe { does_anim_dict_exist_locked(req.dict_hash) } {
                        tracing::warn!(
                            "intimacy[dance]: anim dict '{}' ({:#010x}) not found in fwAnimManager — skipping to next move",
                            req.dict_name,
                            req.dict_hash
                        );
                        advance_to_next = true;
                    } else {
                        unsafe { request_anim_dict_locked(req.dict_hash) };
                        req.dict_requested = true;
                        req.requested_ms = now_ms;
                    }
                } else if unsafe { has_anim_dict_loaded_locked(req.dict_hash) } {
                    let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                    if clip_ptr == 0 {
                        tracing::warn!(
                            "intimacy[dance]: clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                            req.clip_name,
                            req.clip_hash,
                            req.dict_name
                        );
                        advance_to_next = true;
                    } else {
                        req.dict_loaded = true;
                        HAS_TID0_WORK.store(true, Ordering::Release);
                    }
                } else if now_ms.saturating_sub(req.requested_ms) >= 2_500 {
                    tracing::warn!(
                        "intimacy[dance]: timed out streaming dict '{}' — skipping to next move",
                        req.dict_name
                    );
                    advance_to_next = true;
                }
            }
            if advance_to_next {
                let rem = req.attempts_remaining.saturating_sub(1);
                if rem > 0 {
                    let bank = match st.dance_mode {
                        DanceMode::Pole { .. } => POLE_MOVES,
                        DanceMode::StreetTwerk => TWERK_MOVES,
                        DanceMode::None => &[],
                    };
                    if !bank.is_empty() {
                        st.move_idx = (st.move_idx + 1) % bank.len();
                        let mv = bank[st.move_idx];
                        st.anim_req = Some(AnimRequest {
                            dict_hash: mv.resolved_dict_hash(),
                            clip_hash: joaat32(mv.clip),
                            label: mv.label,
                            dict_name: mv.dict,
                            clip_name: mv.clip,
                            looping: mv.looping,
                            requested_ms: now_ms,
                            dispatched_ms: 0,
                            dict_requested: false,
                            dict_loaded: false,
                            dispatched: false,
                            attempts_remaining: rem,
                        });
                    } else {
                        st.anim_req = None;
                    }
                } else {
                    tracing::warn!("intimacy[dance]: exhausted all clips in bank without a live match");
                    st.anim_req = None;
                }
            } else {
                st.anim_req = Some(req);
            }
        } else if req.dispatched
            && !req.looping
            && matches!(st.dance_mode, DanceMode::Pole { .. })
            && now_ms.saturating_sub(req.dispatched_ms) >= 500
        {
            if let Some(player) = local_player_ped() {
                if !unsafe { is_script_task_active_locked(player, TASK_ID_SCRIPTED_ANIM) } {
                    let next_idx = (st.move_idx + 1) % POLE_MOVES.len();
                    tracing::info!(
                        "intimacy[pole]: non-looping move '{}' finished -> auto-advancing to '{}'",
                        req.label,
                        POLE_MOVES[next_idx].label
                    );
                    st.move_idx = next_idx;
                    queue_move_anim(&mut st, now_ms);
                }
            }
        }
    }

    // 7) Real Persisted Cash Payout (`CInventory::AddItemAutoResolve` + deferred native HUD refresh!)
    if st.pending_payout_usd > 0 {
        let amt = st.pending_payout_usd;
        st.pending_payout_usd = 0;
        let res = unsafe { add_player_cash_locked(amt) };
        play_text_alert_sound();
        if let Some(r) = res {
            st.pending_cash_verify = Some(PendingEscortCashVerify {
                before: r.before,
                added_usd: amt,
                op_id: r.op_id,
                verify_at_ms: now_ms.saturating_add(450),
            });
            let display_bal = if r.before.is_sp_inv {
                r.after_immediate.sp_96f2.max(r.before.sp_96f2 + amt as i64)
            } else {
                r.after_immediate.total.max(r.before.total + amt as i64)
            };
            undress::request_toast(
                "ESCORT PAYOUT",
                &format!("Client paid you +${amt} (Cash: ${display_bal})"),
                4.5,
            );
        } else {
            tracing::warn!("intimacy[escort]: add_player_cash_locked(+${amt}) returned None");
        }
    }

    // 7a) Deferred post-commit cash verification & native HUD cash refresh (~450ms after async
    //     `CInventory::AddItemAutoResolve`, matching `bootycall.rs` so the top-right cash counter
    //     updates once the transaction commits and logs the verified delta).
    if let Some(pv) = st.pending_cash_verify {
        if now_ms >= pv.verify_at_ms {
            st.pending_cash_verify = None;
            if local_player_ped().is_some_and(is_ped_live) {
                unsafe { refresh_native_hud_cash_locked() };
                if let Some(after) = unsafe { snapshot_player_cash_locked() } {
                    let d_wallet = after.sp_96f2 - pv.before.sp_96f2;
                    let d_total = after.total - pv.before.total;
                    tracing::info!(
                        "intimacy[cash]: verified escort payout (+${}, op_id=0x{:08X}): Wallet {} -> {} (delta={:+}), total {} -> {} (delta={:+}) is_sp={}",
                        pv.added_usd,
                        pv.op_id,
                        pv.before.sp_96f2,
                        after.sp_96f2,
                        d_wallet,
                        pv.before.total,
                        after.total,
                        d_total,
                        after.is_sp_inv,
                    );
                }
            }
        }
    }

    // 7b) Clear Taxi/RydeMe player passenger-ride config flags on release/abort so Lucia's normal
    //     vehicle entry/stealing behavior is 100% restored after the escort ride ends.
    if st.pending_clear_player_ride_flags {
        st.pending_clear_player_ride_flags = false;
        if let Some(player) = local_player_ped() {
            unsafe {
                let _ = set_ped_config_flag_locked(player, 539, false);
                let _ = set_ped_passenger_opt_locked(player, 3, false, 1);
            }
        }
    }

    // 8) Dismiss the client and restore any vehicle locks.
    if let Some((ped, veh)) = st.pending_dismiss_client.take() {
        if veh != 0 && is_vehicle_live(veh) {
            unsafe {
                let _ = set_vehicle_lock_flag_locked(veh, 44, false);
                let _ = set_vehicle_exclusive_driver_locked(veh, None, 0);
                let _ = set_vehicle_individual_door_lock_locked(veh, 0, 1);
                let _ = set_vehicle_individual_door_lock_locked(veh, 1, 1);
            }
        }
        if is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
            unsafe {
                let _ = remove_ped_from_group_locked(ped);
                let _ = set_ped_config_flag_locked(ped, 180, false);
            }
            if veh != 0 && is_vehicle_live(veh) {
                if ped_current_vehicle(ped) == Some(veh) {
                    unsafe {
                        let _ = clear_ped_tasks_real_locked(ped);
                        task_vehicle_drive_wander_locked(ped, veh, 15.0, DRIVING_MODE_TAXI);
                    }
                } else {
                    unsafe {
                        task_enter_vehicle_locked(ped, veh, 20_000, -1, 1.0, 0x1000);
                    }
                }
            } else {
                unsafe {
                    task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                }
            }
        }
    }

    // 9) Active Street Client AI Commands (`ClientApproaching`, `ClientWaiting`, `FollowToCar`, `DrivingToSpot`, `Parking`)
    let c_ped = st.client_ped;
    let c_veh = st.client_veh;
    if st.walk_up_handle.is_some() {
        unsafe { pump_walk_up_locked(&mut st, now_ms) };
    } else if c_ped != 0 && is_ped_live(c_ped) && c_veh != 0 && is_vehicle_live(c_veh) {
        if !st.client_configured {
            st.client_configured = true;
            let (rb, ra, blk) = unsafe {
                if c_veh != 0 {
                    let _ = unlock_vehicle_doors_locked(c_veh);
                }
                let rel = configure_escort_client_ped_locked(c_ped, true);
                // Keep Taxi driver config flag 180 = false while approaching/exiting/re-entering
                // (`d2601e252151e04b` `0x3d42a8`). Do NOT set lock flag 44 until the client is back
                // inside the driver seat so `CanPedEnterVehicle` never blocks him.
                let _ = set_ped_config_flag_locked(c_ped, 180, false);
                let _ = clear_ped_tasks_real_locked(c_ped);
                rel
            };
            tracing::info!(
                "intimacy[escort]: configured client ped={c_ped:#x} with Taxi neutral rel=0x{rb:08x}->0x{ra:08x} block_events={blk}"
            );
        }
        match st.solicit {
            SolicitPhase::ClientApproaching => {
                let driving = unsafe {
                    is_script_task_active_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                };
                if st.last_drive_cmd_ms == 0
                    || (!driving && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500)
                {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.pullup_pos,
                            11.0,
                            DRIVING_MODE_TAXI,
                            0,
                            12.0,
                            3.5,
                        )
                    };
                    let st_after = unsafe {
                        get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    };
                    tracing::info!(
                        "intimacy[escort]: Taxi TASK_VEHICLE_DRIVE_TO_COORD pullup client={c_ped:#x} veh={c_veh:#x} dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={st_after}",
                        st.pullup_pos.x,
                        st.pullup_pos.y,
                        st.pullup_pos.z
                    );
                }
            }
            SolicitPhase::ClientWalkingToPlayer => {
                if ped_current_vehicle(c_ped) == Some(c_veh) {
                    // First bring the car to a smooth stop; then task client out via TASK_LEAVE_VEHICLE.
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                    } else {
                        let car_slow = st.car_still_since_ms != 0
                            && now_ms.saturating_sub(st.car_still_since_ms) >= 350;
                        let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                        let ready_to_exit = car_slow || elapsed >= 1_600;
                        if ready_to_exit
                            && (!st.client_exited_car_cmd_sent
                                || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_800)
                        {
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe { task_leave_vehicle_locked(c_ped, c_veh, 0) };
                            tracing::info!(
                                "intimacy[escort]: TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} ok={ok}"
                            );
                        }
                    }
                } else {
                    // Client is on foot -> walk directly up to Lucia facing her (strictly throttled so
                    // `pump_under_natives_lock` never spams `TASK_FOLLOW_NAV_MESH_TO_COORD` multiple times per frame!).
                    let since = now_ms.saturating_sub(st.last_drive_cmd_ms);
                    let moving = is_ped_task_active(c_ped, TASK_ID_CONTROL_MOVEMENT);
                    if st.last_drive_cmd_ms == 0
                        || (!moving && since >= 900)
                        || since >= 2_500
                    {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            task_follow_nav_mesh_to_coord_locked(
                                c_ped,
                                st.walk_target_pos,
                                1.25,
                                -1,
                                1.5,
                                st.walk_target_yaw,
                            )
                        };
                        tracing::info!(
                            "intimacy[escort]: client walking to Lucia target=({:.1},{:.1},{:.1}) yaw={:.2} ok={ok}",
                            st.walk_target_pos.x,
                            st.walk_target_pos.y,
                            st.walk_target_pos.z,
                            st.walk_target_yaw
                        );
                    }
                }
            }
            SolicitPhase::ClientWaiting | SolicitPhase::Negotiating => {
                if ped_current_vehicle(c_ped) == Some(c_veh) {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 60.0, true);
                            }
                        }
                    }
                } else if let Some(player) = local_player_ped() {
                    // Keep the client standing right in front of Lucia facing her via verified
                    // `TASK_TURN_PED_TO_FACE_ENTITY` (`0x044E_C280`, `tid = 0x05`) so the game's
                    // idle ambient AI never wanders him away while negotiating!
                    let facing = unsafe {
                        is_script_task_active_locked(c_ped, TASK_ID_TURN_TO_FACE_ENTITY)
                    };
                    if st.last_drive_cmd_ms == 0
                        || (!facing && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 1_500)
                    {
                        let first_cmd = st.last_drive_cmd_ms == 0;
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            task_turn_ped_to_face_entity_locked(c_ped, player, 25_000)
                        };
                        if first_cmd {
                            tracing::info!(
                                "intimacy[escort]: client standing & facing Lucia ped={c_ped:#x} ok={ok}"
                            );
                        }
                    }
                }
            }
            SolicitPhase::FollowToCar => {
                // Poll real the Xbox title `GET_SCRIPT_TASK_STATUS(..., 0x30)` (`0x044F_5070`) for both peds.
                let client_enter_st = unsafe {
                    get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE)
                };
                let client_entering = matches!(client_enter_st, 0 | 1);
                st.client_enter_task_active = client_entering;

                let player_opt = local_player_ped();
                let player_enter_st = player_opt
                    .map(|p| unsafe { get_script_task_status_locked(p, TASK_ID_ENTER_VEHICLE) })
                    .unwrap_or(7);
                let player_entering = matches!(player_enter_st, 0 | 1);
                st.player_enter_task_active = player_entering;

                // Give a natural 1.8s beat after the deal closes (standing facing Lucia so he
                // doesn't wander off); then walk calmly (`speed = 1.0`) back to his driver seat
                // (`seat = -1`) using the Xbox title Taxi's exact driver re-entry flag `0x1000`
                // (`d2601e252151e04b` `0x3d4954`). Keep vehicle fully unlocked (`CARLOCK_UNLOCKED = 1`)
                // while he walks back so `CanPedEnterVehicle` never blocks him in neighborhood zones.
                let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                if ped_current_vehicle(c_ped) != Some(c_veh) {
                    if elapsed < 1_800 {
                        if let Some(player) = player_opt {
                            let facing = unsafe {
                                is_script_task_active_locked(c_ped, TASK_ID_TURN_TO_FACE_ENTITY)
                            };
                            if !facing {
                                unsafe {
                                    let _ = task_turn_ped_to_face_entity_locked(c_ped, player, 3_000);
                                }
                            }
                        }
                    } else if elapsed >= 28_000 {
                        // Safeguard if door geometry truly blocked his walk-in: seat him in driver seat.
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe { set_ped_into_vehicle_locked(c_ped, c_veh, -1) };
                        tracing::info!(
                            "intimacy[escort]: client door-blocked safeguard SET_PED_INTO_VEHICLE(-1) ok={ok}"
                        );
                    } else if !client_entering
                        && (st.last_drive_cmd_ms == 0
                            || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 3_000)
                    {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            let _ = unlock_vehicle_doors_locked(c_veh);
                            task_enter_vehicle_locked(c_ped, c_veh, 20_000, -1, 1.0, 0x1000)
                        };
                        let st_after = unsafe {
                            get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE)
                        };
                        st.client_enter_task_active = matches!(st_after, 0 | 1);
                        let d_to_veh = entity_world_pos(c_ped)
                            .zip(entity_world_pos(c_veh))
                            .map(|(cp, vp)| cp.dist_2d(vp))
                            .unwrap_or(-1.0);
                        let lock_st = vehicle_door_lock_state(c_veh).unwrap_or(99);
                        tracing::info!(
                            "intimacy[escort]: client walking back to driver seat ped={c_ped:#x} veh={c_veh:#x} d_veh={d_to_veh:.1}m lock={lock_st} ok={ok} status_0x30={client_enter_st}->{st_after}"
                        );
                    }
                } else if !client_entering {
                    // Client is seated in the driver seat -> NOW apply the game's Taxi/RydeMe
                    // passenger-boarding protection (`d2601e252151e04b` `0x4462c5..0x4463cf`,
                    // `0x3d4dff`, `0x3d4eb7`): keep ALL doors `CARLOCK_UNLOCKED (1)` (never set
                    // `door 0 = 2` so `classic-mode` never converts it to `door_lock = 7` stealable
                    // car-theft witness state!), set lock flag `44` + exclusive driver + driver flag
                    // `180 = true` + player flag `539 = true` + passenger opt `(3, true, 1)`, and
                    // park to hold the brakes patiently until Lucia climbs in.
                    let vpos_now = entity_world_pos(c_veh);
                    let drive_active = unsafe {
                        matches!(
                            get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD),
                            0 | 1
                        )
                    } || is_ped_task_active(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD);
                    let mut speed_mps = 0.0;
                    if st.last_car_check_ms == 0 {
                        if let Some(vp) = vpos_now {
                            st.last_car_pos = vp;
                            st.last_car_check_ms = now_ms;
                        }
                    } else if now_ms.saturating_sub(st.last_car_check_ms) >= 200 {
                        let dt =
                            (now_ms.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                        speed_mps = vpos_now
                            .map(|vp| vp.dist(st.last_car_pos) / dt)
                            .unwrap_or(0.0);
                        st.last_car_pos = vpos_now.unwrap_or(Vec3::ZERO);
                        st.last_car_check_ms = now_ms;
                    }
                    let hold_needed = client_preboard_hold_needed(
                        st.solicit,
                        true,
                        player_opt.and_then(ped_current_vehicle) == Some(c_veh),
                        driver,
                        c_ped,
                        drive_active,
                        speed_mps,
                    );
                    if !st.driver_door_locked {
                        st.driver_door_locked = true;
                        st.taxi_ride_flags_applied = true;
                        unsafe {
                            let _ = set_vehicle_lock_flag_locked(c_veh, 44, true);
                            let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 0, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 1, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 2, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 3, 1);
                            let _ = set_ped_config_flag_locked(c_ped, 180, true);
                            if let Some(player) = player_opt {
                                let _ = set_ped_config_flag_locked(player, 539, true);
                                let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                            }
                        }
                        if let Some(vpos) = vpos_now {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                        tracing::info!(
                            "intimacy[escort]: client seated & waiting patiently (Taxi lock flag 44 + exclusive driver, all doors unlocked, parked)"
                        );
                    }
                    // The native Taxi script keeps re-attaching `TASK_VEHICLE_DRIVE_TO_COORD`
                    // (or rolling the car) even after our one-shot park. Until Lucia is actually
                    // inside this vehicle, continuously abort that drive task and re-park.
                    let hold_throttle_ms = if drive_active { 180 } else { 250 };
                    if hold_needed
                        && (st.preboard_hold_cmd_ms == 0
                            || now_ms.saturating_sub(st.preboard_hold_cmd_ms) >= hold_throttle_ms)
                    {
                        st.preboard_hold_cmd_ms = now_ms;
                        unsafe {
                            let _ = unlock_vehicle_doors_locked(c_veh);
                            let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                            let _ = clear_ped_tasks_real_locked(c_ped);
                        }
                        if let Some(vpos) = vpos_now {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                        tracing::info!(
                            "intimacy[escort]: holding client car parked until Lucia boards ped={c_ped:#x} veh={c_veh:#x} drive_active={drive_active} speed={speed_mps:.2}m/s"
                        );
                    }
                }

                // If Lucia pressed `[Y / E] Get In Passenger Seat`, board front passenger seat (`seat = 0`)
                // via the game's real `TASK_ENTER_VEHICLE` (`0x0580_3700`, `tid = 0x30`, `flags = 0x41`).
                if st.pending_player_board_car {
                    st.pending_player_board_car = false;
                    if let Some(player) = player_opt {
                        if ped_current_vehicle(player) != Some(c_veh) && !player_entering {
                            if !st.taxi_ride_flags_applied {
                                st.taxi_ride_flags_applied = true;
                                unsafe {
                                    let _ = set_ped_config_flag_locked(player, 539, true);
                                    let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                                    let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                                }
                            }
                            let ok = unsafe {
                                task_enter_vehicle_locked(player, c_veh, 20_000, 0, 1.0, 0x41)
                            };
                            let st_after = unsafe {
                                get_script_task_status_locked(player, TASK_ID_ENTER_VEHICLE)
                            };
                            st.player_enter_task_active = matches!(st_after, 0 | 1);
                            tracing::info!(
                                "intimacy[escort]: Lucia boarding front passenger seat veh={c_veh:#x} ok={ok} status_0x30={player_enter_st}->{st_after}"
                            );
                        }
                    }
                }
            }
            SolicitPhase::DrivingToSpot => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                let drive_st = unsafe {
                    get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                };
                let drive_active = matches!(drive_st, 0 | 1);
                if driver_opt == Some(c_ped)
                    && (st.last_drive_cmd_ms == 0
                        || (!drive_active && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500))
                {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.secluded_spot,
                            16.0,
                            DRIVING_MODE_TAXI,
                            0,
                            20.0,
                            6.0,
                        )
                    };
                    let st_after = unsafe {
                        get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    };
                    tracing::info!(
                        "intimacy[escort]: DrivingToSpot Taxi TASK_VEHICLE_DRIVE_TO_COORD dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={drive_st}->{st_after}",
                        st.secluded_spot.x,
                        st.secluded_spot.y,
                        st.secluded_spot.z
                    );
                }
            }
            SolicitPhase::Parking => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                if driver_opt == Some(c_ped) && st.last_drive_cmd_ms == 0 {
                    st.last_drive_cmd_ms = now_ms;
                    if let Some(vpos) = entity_world_pos(c_veh) {
                        let vyaw = entity_yaw(c_veh);
                        unsafe {
                            task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 75.0, true);
                        }
                    }
                }
            }
            SolicitPhase::AtSecludedSpot => {
                let player_opt = local_player_ped();
                let player_in_veh = player_opt.and_then(ped_current_vehicle);
                let client_in_veh = ped_current_vehicle(c_ped);

                // Unlock Taxi lock flag 44 / exclusive-driver once arrived so Lucia & client can step out freely.
                if st.driver_door_locked {
                    st.driver_door_locked = false;
                    unsafe {
                        let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                        let _ = set_vehicle_exclusive_driver_locked(c_veh, None, 0);
                        let _ = set_ped_config_flag_locked(c_ped, 180, false);
                    }
                }

                if st.spot_walked_out && player_in_veh.is_none() {
                    if client_in_veh == Some(c_veh) {
                        if !st.client_exited_car_cmd_sent
                            || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                        {
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe {
                                let _ = clear_ped_tasks_real_locked(c_ped);
                                task_leave_vehicle_locked(c_ped, c_veh, 0)
                            };
                            tracing::info!(
                                "intimacy[escort]: AtSecludedSpot TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} ok={ok}"
                            );
                        }
                    } else if let Some(player) = player_opt {
                        // Client is on foot -> join Lucia's native `CPedGroup` so he follows her naturally
                        // to the car hood, trunk, truck bed, alley wall, or anywhere on the street!
                        if st.last_spot_group_check_ms == 0
                            || now_ms.saturating_sub(st.last_spot_group_check_ms) >= 1_500
                        {
                            st.last_spot_group_check_ms = now_ms;
                            let in_grp = unsafe {
                                if let Some(grp) = crate::bootycall::resolve_player_group_locked(player).0 {
                                    if is_ped_in_group_of_locked(c_ped, &grp, false) {
                                        true
                                    } else {
                                        let _ = set_group_separation_range_locked(&grp, 40.0);
                                        let _ = set_group_formation_locked(&grp, 0);
                                        let _ = set_ped_as_group_member_locked(c_ped, &grp);
                                        let _ = set_ped_never_leaves_group_locked(c_ped, &grp, true);
                                        tracing::info!(
                                            "intimacy[escort]: AtSecludedSpot joined client={c_ped:#x} to Lucia CPedGroup (following on foot)"
                                        );
                                        true
                                    }
                                } else {
                                    false
                                }
                            };
                            if !in_grp {
                                if let (Some(ppos), Some(cpos)) =
                                    (entity_world_pos(player), entity_world_pos(c_ped))
                                {
                                    if ppos.dist_2d(cpos) > 3.5 {
                                        let to_p = ppos.sub(cpos);
                                        let yaw = (-to_p.x).atan2(to_p.y);
                                        unsafe {
                                            let _ = task_follow_nav_mesh_to_coord_locked(
                                                c_ped, ppos, 1.25, 15_000, 1.8, yaw,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else if player_in_veh == Some(c_veh) && client_in_veh == Some(c_veh) {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Clear HAS_SCRIPT_WORK only when completely idle and all pump_under_natives_lock queues drained.
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    let still_busy = st.prompts_dirty
        || st.pending_pole_renudge_at_ms != 0
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.anim_req.is_some_and(|r| {
            (!r.dispatched && !r.dict_loaded)
                || (r.dispatched && !r.looping && matches!(st.dance_mode, DanceMode::Pole { .. }))
        })
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
        || (st.desired_objective.is_none() && !st.last_objective_sent.is_empty())
        || (st.desired_blip_pos.is_none() && st.blip_handle != 0);
    HAS_SCRIPT_WORK.store(still_busy, Ordering::Release);
}

/// Safe main-thread (`scrThread::UpdateAll`, `tid == 0`, zero parallel ped-task workers running)
/// executor for all player `aiTaskTree` and entity-transform natives (`STOP_ANIM_TASK`,
/// `TASK::CLEAR_PED_TASKS`, `TASK::CLEAR_PED_TASKS_IMMEDIATELY`, `TASK_SCRIPTED_ANIMATION`, and
/// pole dismount `SET_ENTITY_COORDS`).
///
/// Extracts pending commands under `STATE`, immediately releases `STATE`, invokes the game natives
/// while holding `RVA_NATIVES_LOCK` (with zero mutexes held across engine calls), and briefly
/// re-acquires `STATE` only to commit the result.
pub unsafe fn pump_tid0_locked(now_ms: u64) {
    let (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job) = {
        let Ok(mut st) = STATE.lock() else {
            return;
        };
        let stop_anim = st.pending_stop_anim.take();
        let clear_tasks = st.pending_clear_player_tasks;
        st.pending_clear_player_tasks = false;
        let force_idle = st.pending_clear_force_idle;
        st.pending_clear_force_idle = false;
        let pole_exit = st.pending_pole_exit.take();
        let dispatch_job = st
            .anim_req
            .filter(|r| !r.dispatched && r.dict_loaded)
            .map(|r| (r, st.dance_mode, st.move_idx));
        (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job)
    };

    // 1) Stop previous scripted anim cleanly at `tid == 0`.
    if let Some((dict_hash, clip_hash)) = stop_anim {
        if let Some(player) = local_player_ped() {
            let ok = unsafe { stop_anim_task_locked(player, dict_hash, clip_hash, -4.0) };
            tracing::info!(
                "intimacy[dance]: tid0 STOP_ANIM_TASK(0x044E_C5A0) dict={dict_hash:#010x} clip={clip_hash:#010x} ok={ok}"
            );
        }
    }

    // 2) Flush player tasks cleanly at `tid == 0` (zero parallel ped-task worker race!).
    if clear_tasks {
        if let Some(player) = local_player_ped() {
            let ok_clr = unsafe { clear_ped_tasks_primary_locked(player, true, true, true, true) };
            let ok_imm = if force_idle {
                unsafe { clear_ped_tasks_immediately_real_locked(player, true) }
            } else {
                false
            };
            tracing::info!(
                "intimacy[dance]: tid0 CLEAR_PED_TASKS(0x044F_74C0)={ok_clr} CLEAR_PED_TASKS_IMMEDIATELY(0x01C9_7670,force_idle={force_idle})={ok_imm} ped={player:#x}"
            );
        }
    }

    // 3) Pole dismount step-off teleport safely at `tid == 0`.
    if let Some((pole_pos, exit_pos, exit_yaw)) = pole_exit {
        if let Some(player) = local_player_ped() {
            if let Some(cur_pos) = entity_world_pos(player) {
                let d_pole = cur_pos.dist_2d(pole_pos);
                if d_pole < 0.50 {
                    unsafe { set_entity_coords_locked(player, exit_pos, exit_yaw) };
                    tracing::info!(
                        "intimacy[pole]: tid0 dismount step-off (d_pole={d_pole:.3}m < 0.50m) -> exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                        exit_pos.x,
                        exit_pos.y,
                        exit_pos.z,
                        exit_yaw
                    );
                } else {
                    tracing::info!(
                        "intimacy[pole]: tid0 clean dismount in-place (d_pole={d_pole:.3}m >= 0.50m)"
                    );
                }
            }
        }
    }

    // 4) Dispatch streamed dance clip via `TASK_SCRIPTED_ANIMATION` safely at `tid == 0`.
    let mut dispatch_outcome: Option<(u32, u32, bool, bool)> = None; // (dict, clip, ok, clip_missing)
    if let Some((req, dance_mode, move_idx)) = dispatch_job {
        if dance_mode != DanceMode::None {
            if let Some(player) = local_player_ped() {
                let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                if clip_ptr == 0 {
                    tracing::warn!(
                        "intimacy[dance]: tid0 clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                        req.clip_name,
                        req.clip_hash,
                        req.dict_name
                    );
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, false, true));
                } else {
                    let ok = if let DanceMode::Pole {
                        pole_pos,
                        floor_z,
                        stand_yaw,
                        nudge_pos,
                        nudge_yaw,
                        ..
                    } = dance_mode
                    {
                        let mv = POLE_MOVES[move_idx % POLE_MOVES.len()];
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        let clip_init_mover = unsafe { clip_initial_mover_pos_locked(clip_ptr) };
                        let (origin_pos, scene_yaw, use_extract) = compute_native_pole_origin(
                            pole_pos,
                            floor_z,
                            eff_yaw,
                            nudge_pos,
                            clip_init_mover,
                            mv,
                        );
                        let flags1 = ANIM_FLAG_OVERRIDE_PHYSICS
                            | ANIM_FLAG_USE_KINEMATIC_PHYSICS
                            | ANIM_FLAG_NOT_INTERRUPTABLE
                            | if req.looping { ANIM_FLAG_LOOPING } else { 0 }
                            | if use_extract {
                                ANIM_FLAG_EXTRACT_INITIAL_OFFSET
                            } else {
                                0
                            };
                        let ok = unsafe {
                            task_scripted_anim_at_origin_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.30,
                                0.35,
                                origin_pos,
                                scene_yaw,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[pole]: native dispatch '{}' ({} / {}) loop={} extract={} flags1={:#x} clip_init={:?} origin=({:.3},{:.3},{:.3}) eff_yaw={:.1}deg scene_yaw={:.1}deg",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping,
                                use_extract,
                                flags1,
                                clip_init_mover.map(|v| (v.x, v.y, v.z)),
                                origin_pos.x,
                                origin_pos.y,
                                origin_pos.z,
                                eff_yaw.to_degrees(),
                                scene_yaw.to_degrees()
                            );
                        }
                        ok
                    } else {
                        let flags1 = if req.looping { ANIM_FLAG_LOOPING } else { 0 };
                        let ok = unsafe {
                            task_scripted_anim_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.28,
                                0.35,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[dance]: playing native in-game clip '{}' ({} / {}) loop={}",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping
                            );
                        }
                        ok
                    };
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, ok, false));
                }
            }
        }
    }

    // 5) Commit dispatch result & recompute `HAS_TID0_WORK` under a brief lock.
    if let Ok(mut st) = STATE.lock() {
        if let Some((dict_hash, clip_hash, ok, clip_missing)) = dispatch_outcome {
            if let Some(mut req) = st.anim_req {
                if !req.dispatched && req.dict_hash == dict_hash && req.clip_hash == clip_hash {
                    if ok && st.dance_mode != DanceMode::None {
                        req.dispatched = true;
                        req.dispatched_ms = now_ms;
                        st.anim_req = Some(req);
                        st.active_anim = Some((dict_hash, clip_hash));
                        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
                            st.pole_ground_next_ms = now_ms.saturating_add(360);
                            st.pole_ground_samples_left = 1;
                            if !req.looping {
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            }
                        }
                    } else if clip_missing && st.dance_mode != DanceMode::None {
                        let rem = req.attempts_remaining.saturating_sub(1);
                        if rem > 0 {
                            let bank = match st.dance_mode {
                                DanceMode::Pole { .. } => POLE_MOVES,
                                DanceMode::StreetTwerk => TWERK_MOVES,
                                DanceMode::None => &[],
                            };
                            if !bank.is_empty() {
                                st.move_idx = (st.move_idx + 1) % bank.len();
                                let mv = bank[st.move_idx];
                                st.anim_req = Some(AnimRequest {
                                    dict_hash: mv.resolved_dict_hash(),
                                    clip_hash: joaat32(mv.clip),
                                    label: mv.label,
                                    dict_name: mv.dict,
                                    clip_name: mv.clip,
                                    looping: mv.looping,
                                    requested_ms: now_ms,
                                    dispatched_ms: 0,
                                    dict_requested: false,
                                    dict_loaded: false,
                                    dispatched: false,
                                    attempts_remaining: rem,
                                });
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            } else {
                                st.anim_req = None;
                            }
                        } else {
                            st.anim_req = None;
                        }
                    }
                }
            }
        }
        sync_tid0_work_atomic(&st);
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roadside_notice_checks_outfit_delays_and_exact_odds() {
        use TrafficScan::{PassingOnly, PassingThenParked};
        let mut st = EscortState::new();
        for (outfit, wait, chance, parked) in [
            (SoloOutfitStage::Clothed, 6_500, 12, 18_000),
            (SoloOutfitStage::TopOff, 4_000, 28, 12_000),
            (SoloOutfitStage::FullNude, 2_000, 45, 8_000),
        ] {
            st.solo_outfit = outfit;
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(wait - 1, |_| panic!("early roll")), None);
            for roll in 0..100 {
                st.start_soliciting(0);
                assert_eq!(st.traffic_scan(wait, |_| roll), (roll < chance).then_some(PassingOnly));
            }
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(parked - 1, |_| 0), Some(PassingOnly));
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(parked, |_| chance), None);
            assert_eq!(st.traffic_scan(parked + 600, |_| 0), Some(PassingThenParked));
        }
    }

    #[test]
    fn changing_outfit_keeps_time_but_resuming_solicitation_restarts_it() {
        let mut st = EscortState::new();
        st.start_soliciting(10_000);
        assert_eq!(st.traffic_scan(13_400, |_| panic!("early roll")), None);
        st.solo_outfit = SoloOutfitStage::TopOff;
        assert_eq!(st.traffic_scan(14_000, |_| 28), None);
        st.solo_outfit = SoloOutfitStage::FullNude;
        assert_eq!(st.traffic_scan(14_599, |_| panic!("duplicate roll")), None);
        assert_eq!(st.traffic_scan(14_600, |_| 28), Some(TrafficScan::PassingOnly));
        st.start_soliciting(20_000);
        assert_eq!(st.traffic_scan(21_400, |_| panic!("stale wait")), None);
        assert_eq!(st.traffic_scan(22_000, |_| 0), Some(TrafficScan::PassingOnly));
    }

    #[test]
    fn catalog_matches_50pct_save_apartment_stripper_pole() {
        assert!(is_catalog_stripper_pole(0x3224_D252_8650_0794));
        assert!(!is_catalog_stripper_pole(0));
        assert!(!is_catalog_stripper_pole(0x1234_5678_9ABC_DEF0));
    }

    #[test]
    fn walk_up_release_clears_handoff_without_queuing_driver_cleanup() {
        for phase in [SolicitPhase::ClientWalkingToPlayer, SolicitPhase::ClientWaiting,
                      SolicitPhase::AtSecludedSpot, SolicitPhase::InScene, SolicitPhase::PayoutAndDismiss] {
            for declined in [true, false] {
                let mut st = EscortState::new();
                st.solicit = phase;
                st.client_ped = 123;
                st.walk_up_handle = Some(42);
                st.walk_up_launch_ready = true;
                st.pending_launch_scene = Some(None);
                release_client_inner(&mut st, declined, 1000);
                assert_eq!(st.client_ped, 0);
                assert_eq!(st.walk_up_handle, None);
                assert!(st.pending_dismiss_client.is_none());
                assert!(!st.walk_up_launch_ready && st.pending_launch_scene.is_none());
                assert_eq!(st.ambient_declined_peds.is_cooled_down(42, 1001), declined);
            }
        }
        let mut driver = EscortState::new();
        driver.client_ped = 123;
        driver.client_veh = 456;
        release_client_inner(&mut driver, true, 1000);
        assert_eq!(driver.pending_dismiss_client, Some((123,456)));
    }

    #[test]
    fn ambient_deals_skip_the_car_and_driver_deals_keep_it() {
        assert_eq!(accepted_client_phase(true), SolicitPhase::AtSecludedSpot);
        assert_eq!(accepted_client_phase(false), SolicitPhase::FollowToCar);
    }

    #[test]
    fn geometric_indoor_pole_accepts_brass_poles_and_rejects_furniture() {
        // Real floor-to-ceiling dance pole: 0.14m x 0.14m x 3.1m upright
        assert!(is_geometric_indoor_pole(
            Vec3::new(-0.07, -0.07, 0.0),
            Vec3::new(0.07, 0.07, 3.10),
            1.0
        ));
        // Rejects couch (wide), lamp (too short), tilted prop
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-1.1, -0.4, 0.0),
            Vec3::new(1.1, 0.4, 0.9),
            1.0
        ));
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-0.10, -0.10, 0.0),
            Vec3::new(0.10, 0.10, 1.40),
            1.0
        ));
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-0.07, -0.07, 0.0),
            Vec3::new(0.07, 0.07, 3.10),
            0.80
        ));
    }

    #[test]
    fn pole_stand_transform_anchors_grips_on_pole_axis_and_exits_safely() {
        let pole = Vec3::new(10.0, 20.0, 5.0);
        let player = Vec3::new(10.0, 18.5, 5.965); // Approaching from south (-Y)
        let mv = POLE_MOVES[0]; // Pole Pose B (High): grip_right=0.0, grip_fwd=+0.36
        let (anchor, yaw, exit_pos, exit_yaw) = compute_pole_transforms(pole, 5.0, player, mv);
        // Facing north (+Y) => yaw == 0.0, fwd == (0, +1), right == (+1, 0)
        assert!(yaw.abs() < 1e-4);
        assert!(exit_yaw.abs() < 1e-4);
        // Lucia stands back by grip_fwd so her gripping hands land dead-center on pole (10, 20)
        // and starts grounded at `floor_z + PED_STANDING_HALF_HEIGHT + mv.base_z_offset`.
        assert!((anchor.x - (10.0 - mv.grip_right)).abs() < 1e-4);
        assert!((anchor.y - (20.0 - mv.grip_fwd)).abs() < 1e-4);
        assert!((anchor.z - (5.0 + PED_STANDING_HALF_HEIGHT + mv.base_z_offset)).abs() < 1e-4);
        // Verify arbitrary approach directions (all quadrants) still land gripping hand on pole axis
        for deg in [0.0f32, 37.0, 90.0, 145.0, 180.0, -125.0, -63.0] {
            let rad = deg.to_radians();
            let approach = Vec3::new(pole.x + rad.cos() * 1.4, pole.y + rad.sin() * 1.4, 5.965);
            for &m in POLE_MOVES {
                let (anc, y, _, _) = compute_pole_transforms(pole, 5.0, approach, m);
                let (sy, cy) = y.sin_cos();
                let grip_x = anc.x + cy * m.grip_right - sy * m.grip_fwd;
                let grip_y = anc.y + sy * m.grip_right + cy * m.grip_fwd;
                assert!((grip_x - pole.x).abs() < 1e-4, "move={} deg={deg}", m.label);
                assert!((grip_y - pole.y).abs() < 1e-4, "move={} deg={deg}", m.label);
            }
        }
        // Safe grounded exit clear of pole on south approach side
        assert!((exit_pos.x - 10.0).abs() < 1e-4);
        assert!((exit_pos.y - (20.0 - POLE_EXIT_STANDOFF_M)).abs() < 1e-4);
        assert!((exit_pos.z - (5.0 + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);
        // Composite apartment lounge pole uses exact levels.rpf cylinder center, not rug AABB
        let apt_mid = pole_local_cylinder_center(
            APT_LOUNGE_POLE_TIDY_KEY,
            Vec3::new(-3.0, -1.96, -1.44),
            Vec3::new(2.83, 2.38, 1.43),
        );
        assert!((apt_mid.x - 0.1163).abs() < 1e-4);
        assert!((apt_mid.y - 0.2332).abs() < 1e-4);
    }

    #[test]
    fn dance_banks_have_unique_valid_native_clip_names() {
        assert_eq!(POLE_MOVES.len(), 13);
        assert!(TWERK_MOVES.len() >= 4);
        let lucia_practice = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .expect("Lucia's native apartment pole practice clip must be present");
        assert_eq!(lucia_practice.resolved_dict_hash(), 0x3059_5318);
        assert_eq!(joaat32(lucia_practice.clip), 0x9411_FEF2);
        for (i, mv) in POLE_MOVES.iter().enumerate() {
            if !mv.looping {
                let next = POLE_MOVES[(i + 1) % POLE_MOVES.len()];
                assert!(
                    next.looping,
                    "non-looping pole spin '{}' must auto-advance into a looping pose",
                    mv.label
                );
            }
        }
        for mv in POLE_MOVES.iter().chain(TWERK_MOVES.iter()) {
            assert!(!mv.dict.is_empty() && !mv.clip.is_empty());
            assert_ne!(mv.resolved_dict_hash(), 0);
            assert_ne!(joaat32(mv.clip), 0);
            assert!(!mv.dict.contains("vip_pole_dancer@pose_x"));
            assert!(!mv.dict.contains("delights@single_pole_dancer"));
            assert!(!mv.clip.contains("e_low_base"));
            assert_eq!(mv.base_z_offset, 0.0, "move={} must anchor at standing height", mv.label);
        }
    }

    #[test]
    fn native_pole_origin_uses_extract_offset_when_clip_has_mover_and_falls_back_cleanly() {
        let pole = Vec3::new(-684.627, 1218.644, 4.487);
        let floor_z = 3.087;
        let nudge = Vec3::new(0.05, -0.02, 0.01);
        let mv = POLE_MOVES[0]; // Pose B (High)

        // Deck-origin authored clip (`m.z >= 0.45`, e.g. Pose B High): anchors at `floor_z` with
        // extract=true, and rotates `scene_yaw` so `clip_init.xy` lands directly on the open `away` ray!
        let m_pose_b = Vec3::new(0.1585, 0.3726, 0.8829);
        for deg in [-135.0f32, -45.0, 0.0, 60.0, 123.6, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) = compute_native_pole_origin(
                pole,
                floor_z,
                eff_yaw,
                nudge,
                Some(m_pose_b),
                mv,
            );
            assert!(extract);
            assert!((orig.x - (pole.x + nudge.x)).abs() < 1e-4);
            assert!((orig.y - (pole.y + nudge.y)).abs() < 1e-4);
            assert!((orig.z - (floor_z + nudge.z)).abs() < 1e-4);
            let (s, c) = scene_yaw.sin_cos();
            let rx = c * m_pose_b.x - s * m_pose_b.y;
            let ry = s * m_pose_b.x + c * m_pose_b.y;
            let rlen = m_pose_b.x.hypot(m_pose_b.y);
            let (sy, cy) = eff_yaw.sin_cos();
            // Expected open-space `away = (+sin(eff_yaw), -cos(eff_yaw)) * rlen`
            assert!((rx - sy * rlen).abs() < 1e-3, "deg={deg} rx={rx} exp={}", sy * rlen);
            assert!((ry - (-cy * rlen)).abs() < 1e-3, "deg={deg} ry={ry} exp={}", -cy * rlen);
        }

        // Standing-origin authored clip (`|xy| > 0.02`, `m.z ~ 0.0`): anchors at `floor_z + 0.965` with extract=true
        let (orig_stand, _, extract_stand) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(0.0, -0.36, 0.0)),
            mv,
        );
        assert!(extract_stand);
        assert!((orig_stand.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        // Floor-lying clip (`m.z = -0.50 < 0.45`): stays relative to standing height so it never sinks below floor
        let (orig_low, _, extract_low) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(0.0, -0.25, -0.50)),
            mv,
        );
        assert!(extract_low);
        assert!((orig_low.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        // Scenario base clip with zero horizontal mover `(0, 0, 1.0)` (verified on
        // `ambient@scenarios@prop@stripperpole` base clips): falls back to calibrated grip anchor
        // with extract=false so hands still land on the pole axis.
        let (orig_zero, yaw_zero, extract_zero) = compute_native_pole_origin(
            pole,
            floor_z,
            0.75,
            Vec3::ZERO,
            Some(Vec3::new(0.0, 0.0, 1.0)),
            mv,
        );
        assert!(!extract_zero);
        assert!((yaw_zero - 0.75).abs() < 1e-4);
        let expected_anchor = compute_pole_move_anchor(pole, floor_z, 0.75, mv.grip_right, mv.grip_fwd, 0.0);
        assert!((orig_zero.x - expected_anchor.x).abs() < 1e-4);
        assert!((orig_zero.y - expected_anchor.y).abs() < 1e-4);

        // Room-scale story cutscene mover WITHOUT `scene_pole_local` (`|xy| > 0.85`):
        // safely falls back to pole anchor instead of teleporting Lucia into an apartment wall!
        let (_, _, extract_far) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(2.1, -1.9, 0.90)),
            mv,
        );
        assert!(!extract_far);

        // Room-origin vignette WITH verified `scene_pole_local` (`Lucia Pole Practice`,
        // `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`): maps `P_local` dead-center
        // onto ANY target pole (apartment OR Jack of Hearts stage) with `extract=true`, and places
        // Lucia's frame-0 position cleanly on the open `away` ray at exact standing height!
        let lucia_mv = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .unwrap();
        assert_eq!(
            lucia_mv.dict,
            "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction"
        );
        assert_eq!(joaat32(lucia_mv.dict), 0x3059_5318);
        let p_local = lucia_mv.scene_pole_local.unwrap();
        let m_lucia = Vec3::new(-1.6188282, 2.215932, -0.8087859);
        let rel_len = (m_lucia.x - p_local[0]).hypot(m_lucia.y - p_local[1]);
        for deg in [-135.0f32, -50.18, 0.0, 45.0, 132.9, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) = compute_native_pole_origin(
                pole,
                floor_z,
                eff_yaw,
                nudge,
                Some(m_lucia),
                *lucia_mv,
            );
            assert!(extract);
            let (s, c) = scene_yaw.sin_cos();
            // 1) Authored pole `P_local` maps dead-center onto `pole + nudge` (at `floor_z + nudge.z`)!
            let mapped_pole_x = orig.x + c * p_local[0] - s * p_local[1];
            let mapped_pole_y = orig.y + s * p_local[0] + c * p_local[1];
            let mapped_pole_z = orig.z + p_local[2];
            assert!((mapped_pole_x - (pole.x + nudge.x)).abs() < 1e-3);
            assert!((mapped_pole_y - (pole.y + nudge.y)).abs() < 1e-3);
            assert!((mapped_pole_z - (floor_z + nudge.z)).abs() < 1e-3);
            // 2) Frame-0 Lucia lands along `away = (+sin(eff_yaw), -cos(eff_yaw)) * rel_len`!
            let w0_x = orig.x + c * m_lucia.x - s * m_lucia.y;
            let w0_y = orig.y + s * m_lucia.x + c * m_lucia.y;
            let w0_z = orig.z + m_lucia.z;
            let (sy, cy) = eff_yaw.sin_cos();
            assert!(((w0_x - (pole.x + nudge.x)) - sy * rel_len).abs() < 1e-3);
            assert!(((w0_y - (pole.y + nudge.y)) - (-cy * rel_len)).abs() < 1e-3);
            assert!((w0_z - (floor_z + nudge.z + 0.9442)).abs() < 0.01);
        }
    }

    #[test]
    fn pole_ground_z_adjustment_snaps_floating_or_sunken_feet_without_breaking_floor_or_aerial_poses() {
        let floor_z = 2.86;
        // Standing flush on floor (toes ~0.04m above floor) -> no adjustment
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.04), Some(floor_z + 0.11), Some(floor_z + 1.20)),
            0.0
        );
        // Floating 18cm above floor -> nudges down by -0.18m
        let dz_float = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z + 0.215),
            Some(floor_z + 0.285),
            Some(floor_z + 1.35),
        );
        assert!((dz_float - (-0.18)).abs() < 1e-3, "dz_float={dz_float}");
        // Sunken 10cm below floor -> lifts up by +0.10m
        let dz_sunk = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z - 0.065),
            Some(floor_z + 0.01),
            Some(floor_z + 1.00),
        );
        assert!((dz_sunk - 0.10).abs() < 1e-3, "dz_sunk={dz_sunk}");
        // Elevated crouched/flourish clip (e.g. Delights Pole Flourish: toe +0.40m, foot +0.50m)
        // is smoothly brought down flush onto floor_z instead of floating in mid-air.
        let dz_delights = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z + 0.40),
            Some(floor_z + 0.50),
            Some(floor_z + 0.62),
        );
        assert!((dz_delights - (-0.365)).abs() < 1e-3, "dz_delights={dz_delights}");
        // Floor-hand pose (Pose A High: left hand resting at +0.05m above floor) -> no adjustment
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.30), Some(floor_z + 0.35), Some(floor_z + 0.05)),
            0.0
        );
        // High aerial climb (>0.65m above floor) -> untouched
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.85), Some(floor_z + 0.92), Some(floor_z + 1.70)),
            0.0
        );
    }

    #[test]
    fn open_pole_yaw_preserves_open_approach_and_rotates_away_from_blocked_stage_edge() {
        // Open preferred angle is preserved verbatim
        let kept = select_open_pole_yaw(0.5, |_| true);
        assert!((kept - 0.5).abs() < 1e-4);
        // Blocked front-edge cone (-25..+25 deg around 0.0) rotates cleanly to nearest open angle (+30 deg)
        let rotated = select_open_pole_yaw(0.0, |y| y.abs() > 25.0f32.to_radians());
        assert!((rotated - 30.0f32.to_radians()).abs() < 1e-3, "rotated={rotated}");
    }

    #[test]
    fn snapped_stage_pole_cache_merges_same_cylinder_and_keeps_distinct_poles() {
        let mut cache = Vec::new();
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.57, 1218.83, 4.26), 2.86, 0.025);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.58, 1218.84, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 1);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-681.57, 1217.62, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn flat_pole_floor_z_rejects_coffee_table_and_couch_hits() {
        // Apartment floor at 3.20m; glass coffee table top at +0.45m (3.65m), couch cushion at +0.48m
        let player_floor_z = 3.20;
        let z = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.68, 3.21, 3.19]);
        assert!((z - 3.20).abs() < 1e-4, "must reject coffee table/couch and average true floor hits, got {z}");

        // Even if ALL surrounding probes hit elevated furniture around the pole, fall back cleanly
        // to `player_floor_z` instead of floating Lucia 45cm in the air!
        let z_all_high = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.70, 3.55]);
        assert!((z_all_high - player_floor_z).abs() < 1e-4, "all-high fallback got {z_all_high}");

        // Drop-off/basement ray (< player_floor_z - 0.22m) is also rejected
        let z_drop = select_flat_pole_floor_z(player_floor_z, &[1.10, 3.205, 3.65]);
        assert!((z_drop - 3.205).abs() < 1e-4, "drop-off hit should be rejected, got {z_drop}");

        // Verify calibrated native grip on Pose C (Low)
        let pose_c = POLE_MOVES.iter().find(|m| m.clip == "c_low_base_ped_00").unwrap();
        assert!((pose_c.grip_right - 0.21).abs() < 1e-4);
        assert!((pose_c.grip_fwd - (-0.10)).abs() < 1e-4);
    }

    #[test]
    fn pole_script_cam_pose_frames_high_climb_below_canopy_at_natural_distance() {
        let floor_z = 2.86;
        let ceiling_z = 5.30; // Low Jack of Hearts overhead canopy
        let focus = Vec3::new(-684.57, 1218.84, floor_z + 1.85); // Climbed high up pole (4.71m)
        let dist = 1.80;
        let pos = compute_pole_script_cam_pose(focus, floor_z, ceiling_z, 0.5, 0.45, dist);
        assert!(pos.z <= ceiling_z - 0.299, "cam_z={} exceeded ceiling!", pos.z);
        assert!(pos.z >= floor_z + 0.45);
        assert!((pos.dist(focus) - dist).abs() < 0.05, "dist={}", pos.dist(focus));
        // Natural indoor framing stays within 1.15m..2.45m even if extreme dist is passed
        let far = compute_pole_script_cam_pose(focus, floor_z, floor_z + 4.80, 0.0, 0.05, 5.0);
        assert!(far.dist(focus) <= 2.46);
    }
}

}
