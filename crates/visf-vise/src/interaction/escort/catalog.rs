//! Static escort catalogs: street-client archetypes, native pole/twerk move tables,
//! club-dance sequences, pole routines and curated secluded car spots.
//!
//! Data-only sibling of `escort::mod`; every table is authored/verified against 1.0.2.1 assets.

use crate::people::undress::MaleNudeProfile;
use crate::util::math::joaat32;

/// Verified adult male street client archetypes (reused from live-verified `phone/pester.rs` male cast,
/// spawned via `companion.rs`'s `POPTYPE_MISSION` pipeline so clients never despawn mid-encounter).
#[derive(Clone, Copy)]
pub(crate) struct StreetClientArchetype {
    pub(crate) name: &'static str,
    pub(crate) model_key: u64,
    pub(crate) outfit_id: u32,
    pub(crate) nude_profile: MaleNudeProfile,
}

pub(crate) const STREET_CLIENT_ROSTER: &[StreetClientArchetype] = &[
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

/// Verified native in-game animation move definition (`dict_name` + `clip_name` from `anim.rpf` / `story000.rpf`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NativeDanceMove {
    pub(crate) label: &'static str,
    pub(crate) dict: &'static str,
    /// Optional pre-resolved 32-bit `fwAnimManager` dictionary hash (`0` = compute `joaat32(dict)`).
    pub(crate) dict_hash_override: u32,
    pub(crate) clip: &'static str,
    /// Optional pre-resolved clip name hash for captured clips whose exact `crClip` name has not
    /// been recovered yet (`0` = compute `joaat32(clip)`). `FindClip` / `TASK_SCRIPTED_ANIMATION`
    /// only ever consume the hash, so a descriptive placeholder `clip` stays safe for logging
    /// while the observed hash dispatches the real animation.
    pub(crate) clip_hash_override: u32,
    pub(crate) looping: bool,
    /// Optional pole cylinder base `(x, y, floor_z)` in this clip's authored scene space when the
    /// scene origin is offset from the pole (e.g. `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`
    /// in Crosstown Story Apartment `nm16_apt_1_gfa_bespoke`, where `S_world = (-468.140, 1237.740, 8.850)`
    /// at `0°` yaw and the pole base sits at `(-469.003, 1240.586, 7.097)` -> `(-0.863, +2.846, -1.753)`).
    /// When `Some([px, py, pz])`, `compute_native_pole_origin` places `origin_pos = pole_pos - R(scene_yaw) * P_local`
    /// with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` so the authored pole maps dead-center onto any pole in the world.
    pub(crate) scene_pole_local: Option<[f32; 3]>,
    /// Measured local `(right, fwd)` coordinates in Lucia's frame where this clip's gripping
    /// hand(s) hold the virtual pole; used only when a clip lacks a pole-local authored mover.
    pub(crate) grip_right: f32,
    pub(crate) grip_fwd: f32,
    /// Measured vertical Z offset applied on top of `floor_z + PED_STANDING_HALF_HEIGHT` on frame 0
    /// so each clip lands flush on the stage deck without mid-air spawning.
    pub(crate) base_z_offset: f32,
    /// Marks a multi-pole vignette anchor (Delights big stage) whose clips are authored around
    /// different poles, so no single `scene_pole_local` can serve them all. For these anchors the
    /// dispatch path looks up `clip_pole_grips` by the live clip name and derives a per-clip
    /// `scene_pole_local` from the clip's own `clip_init_mover`.
    pub(crate) scene_pole_from_clip_init: bool,
    /// Per-clip `(grip_hand_local_x, grip_hand_local_y)`: the gripping hand's offset from the
    /// clip's authored initial origin `m` in local scene space. Used only for
    /// `scene_pole_from_clip_init` anchors: `P_local = m + grip_local` puts the gripping hand
    /// dead-center on the world pole via the verified `scene_pole_local` branch. Measured from
    /// `intimacy[pole-align]` `rhand_d` (right hand at ~floor+1.50m) over two live sessions.
    pub(crate) clip_pole_grips: &'static [(&'static str, f32, f32)],
    /// Extra vertical offset applied to the scene origin (extract path AND grip-anchor path).
    /// Authored "high" hangs (`a_high_base_ped_00`) otherwise start with the pelvis ~1.36m
    /// below the stage deck, i.e. clipping straight through the floor.
    pub(crate) origin_z_offset: f32,
}

impl NativeDanceMove {
    #[inline]
    pub(crate) fn resolved_dict_hash(self) -> u32 {
        if self.dict_hash_override != 0 {
            self.dict_hash_override
        } else {
            joaat32(self.dict)
        }
    }

    #[inline]
    pub(crate) fn resolved_clip_hash(self) -> u32 {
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
/// `tools/panim/pole_grip_from_rpf.py`. Anchors verified within 2..5cm in-game (pose A/C/B-low,
/// VIP low/CCW/high-C spins) are preserved; Lucia's apartment practice uses its 1mm-verified
/// `scene_pole_local` and is never altered by grip calibration.
/// Authored grip offset `g = hand_local - m` for each of the six `delights@big_stage` clips,
/// recovered from live `intimacy[pole-align]` `rhand_d` over two yaw-different sessions
/// (agreement <0.02m). Shared by the base anchor and the grounded D variant.
const DELIGHTS_BIG_STAGE_GRIPS: &[(&str, f32, f32)] = &[
    ("polea_flourish_1_ped_00", 0.3181, 0.0730),
    ("polea_to_poleb_ped_00", 0.3291, 0.1081),
    ("poleb_flourish_1_ped_00", -0.2905, 0.1946),
    ("poleb_to_poled1_ped_00", -0.3173, 0.1646),
    ("poled1_flourish_1_ped_00", 0.3546, -0.3137),
    ("poled1_to_polea_ped_00", 0.3550, -0.3143),
];

/// Native `16830c8aa8e08d0b.zas` places the big-stage scene root at `z = floor_z = 7.09` (the
/// stage deck), while all authored clips share `mover.z = 1.0256` as the *ped-centre height above
/// that deck* — not the pole's deck offset. `pole_grip_scene_local` therefore keeps `P_local.z = 0`
/// and the dedicated 6-step loop (plus the single-pole A/B entries) anchors at `z = 7.09`.
///
/// The standalone low-floor D move (`poled1_flourish_1_ped_00`) is different: skinning Lucia's
/// actual `.zdd` body mesh (874 vertices, fr1 skeleton from `ambient_femalebody_head.zft`) over
/// every frame of the `.zcd` playback window shows its **mesh sole** sits `-0.0907..-0.0137 m`
/// relative to the native scene root (median `-0.034 m`), while its hands sit `+0.010..+0.019 m`
/// — i.e. the bone-level `toe0 ≈ -1.016` understates the sole penetration because the foot is
/// rotated heel-down. The three high-pole flourishes clear the same root by `+0.071..+0.093 m`.
/// Live telemetry proved `origin_pos.z` never reaches the scripted bone root: raising it by
/// `+0.20 m` lifted only the ped cache (`ent.z 8.197 -> 8.397`) while pelvis/hand/foot bones were
/// bit-identical. So `origin_pos.z` stays at the authored native scene height (`0.0` offset plus
/// `m.z` to cancel disabled extraction): `origin.z = 7.09 + 1.0256 = 8.1156`, matching the
/// extraction-enabled ped height. The actual bone/mesh clearance comes from `BIG_STAGE_D_BONE_LIFT`
/// applied at pose time in `crSkeleton::PoseAndUpdateFused`.
pub(crate) const BIG_STAGE_D_Z_LIFT: f32 = 0.0;

/// Rigid pose-time Z lift (metres) applied to the rendered skeleton only while
/// `poled1_flourish_1_ped_00` plays, so its low grip and rotated shoe soles clear the `7.09` deck.
/// Offsetting every valid bone object's `trans.z` by the same amount preserves all rotations,
/// scales and relative bone offsets; native recomputes these matrices on the next pose pass.
pub(crate) const BIG_STAGE_D_BONE_LIFT: f32 = 0.20;

pub(crate) const POLE_MOVES: &[NativeDanceMove] = &[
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
    // gripping hand (see `tools/panim/pole_grip_from_rpf.py`): `d_low_*` shares the `low_d`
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
        clip_pole_grips: DELIGHTS_BIG_STAGE_GRIPS,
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
    // Standalone single-pole rotation entry for `poled1_flourish_1_ped_00`. Shares the native
    // `.zas` deck-level anchor (`P_local.z = 0`) with the big-stage loop, plus the model-skinned
    // `BIG_STAGE_D_Z_LIFT` so the rotated low-floor foot mesh clears the deck instead of sinking.
    NativeDanceMove {
        label: "Delights Big Stage Pole D (Grounded)",
        dict: "scripted@businesses@strip_club@delights@big_stage",
        dict_hash_override: 0,
        clip_hash_override: 0,
        clip: "poled1_flourish_1_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.09,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
        scene_pole_from_clip_init: true,
        origin_z_offset: BIG_STAGE_D_Z_LIFT,
        clip_pole_grips: DELIGHTS_BIG_STAGE_GRIPS,
    },
];

/// Exact frame-0 gripping-hand XY for native authored transitions, derived from the `.zcd`
/// bone tracks (`tools/panim/pole_grip_from_rpf.py`). Each entry starts in one VIP pole
/// state (`low_a/b/d`, `high_b/c`, `pose_x`) and ends in the next, so consecutive entries in a
/// native state-cycle carry continuous root motion and a pole-centred hand instead of snapping
/// between unrelated pose families. Applied as a per-clip override on the step's `pole_move`.
pub(crate) const NATIVE_CLIP_GRIPS: &[(&str, f32, f32)] = &[
    (
        "high_b_pole_main_trans_high_c_pole_cw_long_ped_00",
        -0.068,
        0.408,
    ),
    (
        "high_b_pole_main_trans_high_c_pole_main_long_ped_00",
        0.148,
        0.345,
    ),
    (
        "high_b_pole_main_trans_pose_x_pole_main_short_ped_00",
        -0.068,
        0.408,
    ),
    ("high_c_pole_main_trans_high_b_pole_cw_ped_00", 0.032, 0.395),
    (
        "high_c_pole_main_trans_pose_x_pole_main_ped_00",
        0.140,
        0.333,
    ),
    (
        "low_a_pole_main_trans_low_b_pole_180_long_ped_00",
        0.059,
        -0.058,
    ),
    ("low_a_pole_main_trans_low_b_pole_cw_ped_00", 0.059, -0.058),
    ("low_b_pole_main_trans_low_d_pole_ccw_ped_00", -0.022, 0.371),
    ("low_b_pole_main_trans_low_d_pole_cw_ped_00", -0.022, 0.371),
    ("low_d_pole_main_trans_low_a_pole_cw_ped_00", -0.105, 0.427),
    (
        "low_d_pole_main_trans_low_a_pole_main_long_ped_00",
        -0.052,
        0.368,
    ),
    ("pose_x_base_ped_00", -0.045, 0.616),
    ("pose_x_flourish_01_ped_00", -0.045, 0.616),
    (
        "pose_x_pole_main_trans_high_b_pole_cw_ped_00",
        -0.045,
        0.617,
    ),
    (
        "pose_x_pole_main_trans_high_b_pole_main_short_ped_00",
        0.006,
        0.639,
    ),
    (
        "pose_x_pole_main_trans_low_d_pole_main_long_ped_00",
        -0.045,
        0.616,
    ),
    (
        "low_a_pole_main_trans_pose_x_pole_main_short_ped_00",
        0.059,
        -0.058,
    ),
    ("pose_x_pole_main_trans_low_b_pole_cw_ped_00", -0.045, 0.617),
    ("low_b_pole_cw_trans_pose_x_pole_main_ped_00", -0.022, 0.371),
    (
        "pose_x_pole_main_trans_low_a_pole_ccw_ped_00",
        -0.045,
        0.616,
    ),
    ("low_a_pole_ccw_trans_low_d_pole_main_ped_00", 0.059, -0.058),
    ("low_d_pole_main_trans_low_a_pole_cw_ped_00", -0.105, 0.427),
    ("low_a_pole_cw_trans_pose_x_pole_main_ped_00", 0.059, -0.058),
    ("pose_x_no_contact_04_ped_00", -0.045, 0.616),
    ("pose_x_pole_main_trans_low_d_pole_cw_ped_00", -0.045, 0.616),
    ("low_d_pole_cw_trans_low_a_pole_main_ped_00", -0.105, 0.427),
    (
        "high_b_pole_ccw_trans_pose_x_pole_main_ped_00",
        -0.068,
        0.408,
    ),
    (
        "pose_x_pole_main_trans_high_b_pole_ccw_ped_00",
        0.006,
        0.638,
    ),
    (
        "high_b_pole_ccw_trans_high_c_pole_main_ped_00",
        -0.068,
        0.408,
    ),
    (
        "high_c_pole_180_trans_high_b_pole_main_ped_00",
        0.140,
        0.333,
    ),
    (
        "high_b_pole_180_trans_high_c_pole_main_ped_00",
        -0.068,
        0.408,
    ),
    (
        "high_c_pole_main_trans_high_b_pole_ccw_ped_00",
        0.140,
        0.333,
    ),
    (
        "pose_x_pole_main_trans_low_a_pole_main_long_ped_00",
        -0.045,
        0.616,
    ),
    ("pose_x_flourish_02_ped_00", -0.045, 0.617),
];

pub(crate) fn native_grip_for_clip(mv: NativeDanceMove, clip_name: &str) -> NativeDanceMove {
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
pub(crate) const TWERK_MOVES: &[NativeDanceMove] = &[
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
pub(crate) struct FixedDanceMove {
    pub(crate) label: &'static str,
    pub(crate) dict_hash: u32,
    pub(crate) clip_hash: u32,
}

/// Delights Cabaret (快感歌舞) stage / pole dictionaries recovered from the RPF9 name tables
/// with standard `joaat32`. These are **anchors only** (no clip hash): `findclip_candidates()`
/// uses their dict hashes to keep unconfirmed `crClipDict::FindClip` pairs seen at Delights,
/// so a capture there can surface brand-new stage / pole clips that no known move references yet.
/// The private-dance dict `0xCDF5_8064` is already covered by `NINE1NINE_STAGE_MOVES` below.
pub(crate) const DELIGHTS_DANCE_DICT_ANCHORS: &[&str] = &[
    "scripted@businesses@strip_club@delights@big_stage",
    "scripted@businesses@strip_club@delights@small_stage@pole_dancer",
    "scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise",
];

/// Full decoded-name-table expansion of club / stage / scene / story dance dictionaries that
/// are not yet wired into a routine. All 255 names come from the 1.0.2.1 `names.txt` and carry
/// `joaat32`-verified dict hashes; `clip_hash = 0` dictionary-only anchors let
/// `findclip_candidates()` surface their real `pack:/<clip>.clip` names during live capture so
/// future routines can be authored from confirmed clip hashes instead of guesses.
pub(crate) const EXPANDED_CLUB_DANCE_DICT_ANCHORS: &[&str] = &[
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
pub(crate) const NINE1NINE_STAGE_MOVES: &[FixedDanceMove] = &[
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
pub(crate) struct DanceStep {
    pub(crate) dict_hash: u32,
    pub(crate) clip_hash: u32,
    pub(crate) dict_name: &'static str,
    pub(crate) clip_name: &'static str,
    pub(crate) looping: bool,
    pub(crate) hold_ms: u64,
    /// Pole routines only: the calibrated `NativeDanceMove` whose grip / authored pole origin
    /// `compute_native_pole_origin` uses for this clip (`None` for street/stage routines).
    pub(crate) pole_move: Option<NativeDanceMove>,
}

#[derive(Clone, Copy)]
pub(crate) struct DanceSequence {
    pub(crate) label: &'static str,
    pub(crate) steps: &'static [DanceStep],
}

/// Club-dancer groups recovered from `anim.rpf` name tables: instead of one independent
/// dance per clip, each entry is a *continuous routine* that chains same-family poses
/// through the authored `*_to_*` / `*_trans_*` transition clips and the dedicated
/// `@pole_dancer@transitions_and_positionloops` dictionary. Every clip name and hash was
/// verified against the dict's own name-table block (see reverse-lookup/dict-clip-map.tsv).
pub(crate) const CLUB_DANCE_SEQUENCES: &[DanceSequence] = &[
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
pub(crate) const POLE_ROUTINES: &[DanceSequence] = &[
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
        steps: &[DanceStep {
            dict_hash: 0xF606B268,
            clip_hash: 0x3EAD0955,
            dict_name: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
            clip_name: "a_high_base_ped_00",
            looping: true,
            hold_ms: 2770,
            pole_move: Some(POLE_MOVES[19]),
        }],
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
        steps: &[DanceStep {
            dict_hash: 0x30595318,
            clip_hash: 0x9411FEF2,
            dict_name: "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction",
            clip_name: "pole_dance_practice_lucia",
            looping: true,
            hold_ms: 4200,
            pole_move: Some(POLE_MOVES[1]),
        }],
    },
    DanceSequence {
        label: "Stripper Pole Front Twerk",
        steps: &[DanceStep {
            dict_hash: 0x1AF750EA,
            clip_hash: 0x44E21C90,
            dict_name: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
            clip_name: "base",
            looping: true,
            hold_ms: 4200,
            pole_move: Some(POLE_MOVES[11]),
        }],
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
    // Single-pole rotation: only the three authored in-place flourish clips. Cross-pole
    // transitions are intentionally excluded here — on one world pole they would walk Lucia to a
    // different pole and then snap her back on the next step. The full 6-step closed loop lives in
    // `DELIGHTS_BIG_STAGE_ROUTINE` and is only used on Delights' three-pole big stage, where one
    // locked scene origin lets all six clips flow continuously without teleporting.
    DanceSequence {
        label: "Delights Big Stage Pole A",
        steps: &[DanceStep {
            dict_hash: 0xDD9C7F84,
            clip_hash: 0xF68CA7FA,
            dict_name: "scripted@businesses@strip_club@delights@big_stage",
            clip_name: "polea_flourish_1_ped_00",
            looping: true,
            hold_ms: 26333,
            pole_move: Some(POLE_MOVES[18]),
        }],
    },
    DanceSequence {
        label: "Delights Big Stage Pole B",
        steps: &[DanceStep {
            dict_hash: 0xDD9C7F84,
            clip_hash: 0x7B9891C8,
            dict_name: "scripted@businesses@strip_club@delights@big_stage",
            clip_name: "poleb_flourish_1_ped_00",
            looping: true,
            hold_ms: 15733,
            pole_move: Some(POLE_MOVES[18]),
        }],
    },
    DanceSequence {
        label: "Delights Big Stage Pole D",
        steps: &[DanceStep {
            dict_hash: 0xDD9C7F84,
            clip_hash: 0xECB610C9,
            dict_name: "scripted@businesses@strip_club@delights@big_stage",
            clip_name: "poled1_flourish_1_ped_00",
            looping: true,
            hold_ms: 12933,
            pole_move: Some(POLE_MOVES[20]),
        }],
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

/// Delights Cabaret's native three-pole big-stage closed loop (6 authored clips, 78.633 s total),
/// transcribed from `anim.rpf/.../16830c8aa8e08d0b.zas` step keys `0x8A493E52`, `0xE15163ED`,
/// `0x8A6A92A5`, `0x4FD0ADB5`, `0xD4CCA0F2`, `0xB99EC501`. The three physical brass poles are
/// `polea`, `poleb`, `polec` (the native `poled1` flourish is a floor spot at `mover = (-1.859,
/// +0.049)` with hands at deck height, not a vertical pole). Every step shares one fixed native
/// scene transform (origin `(-6374.585, 3558.525, 7.09)`, yaw `-90 deg`) and `mover.z = 1.0256`;
/// consecutive `mover` endpoints match to <0.001 m, so the authored `_to_` clips carry the dancer
/// continuously from pole to pole with zero custom origin drift or snap.
pub(crate) const DELIGHTS_BIG_STAGE_ROUTINE: DanceSequence = DanceSequence {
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
            clip_hash: 0xE63F5CEC,
            dict_name: "scripted@businesses@strip_club@delights@big_stage",
            clip_name: "poleb_to_polec_ped_00",
            looping: false,
            hold_ms: 4500,
            pole_move: Some(POLE_MOVES[18]),
        },
        DanceStep {
            dict_hash: 0xDD9C7F84,
            clip_hash: 0x0EA37BED,
            dict_name: "scripted@businesses@strip_club@delights@big_stage",
            clip_name: "polec_flourish_2_ped_00",
            looping: true,
            hold_ms: 25500,
            pole_move: Some(POLE_MOVES[18]),
        },
        DanceStep {
            dict_hash: 0xDD9C7F84,
            clip_hash: 0x013EDE59,
            dict_name: "scripted@businesses@strip_club@delights@big_stage",
            clip_name: "polec_to_polea_ped_00",
            looping: false,
            hold_ms: 10000,
            pole_move: Some(POLE_MOVES[18]),
        },
    ],
};

/// Curated quiet Leonida pull-offs / beach lots / motels used as preferred secluded car-sex spots
/// when within `100m..650m` of pickup (and clear of dense/hostile NPC clusters); falls back to a
/// `WorldProbe`-validated, low-NPC-density off-axis quiet spot `~220m` away if outside range.
pub(crate) const SECLUDED_SPOTS: &[(&str, [f32; 3])] = &[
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
