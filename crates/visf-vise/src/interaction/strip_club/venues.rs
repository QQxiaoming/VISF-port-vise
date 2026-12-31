//! Data-driven strip club venue catalog: verified interiors, stage zones/poles and
//! VIP booth layouts used by the club state machine.

use super::*;

/// Verified raised stage zone inside a strip club MLO (`levels.rpf` `stage_blocking` polygons
/// + live stage dancer coordinates). Ensures stage dancers clear reliably across stepped 1st-floor
/// levels regardless of where Lucia clocks in, and provides each stage's exact surrounding lower-floor
/// standing height for off-stage tipping patrons.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClubStageZone {
    pub min: Vec3,
    pub max: Vec3,
    /// Standing ped-center Z (`physical_floor + 0.965 m`) of the lower patron floor directly
    /// surrounding this stage.
    pub surrounding_floor_ped_z: f32,
}

impl ClubStageZone {
    #[inline]
    pub(crate) fn contains_ped(&self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }

    #[inline]
    pub(crate) fn contains_xy_padded(&self, p: Vec3, pad: f32) -> bool {
        p.x >= self.min.x - pad
            && p.x <= self.max.x + pad
            && p.y >= self.min.y - pad
            && p.y <= self.max.y + pad
    }
}

/// Verified MLO private VIP booth banquette seat extracted from `levels.rpf` (`CScenarioPoint` +
/// VIP purchase zone polygon).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClubVipBoothSpec {
    pub label: &'static str,
    /// Seated banquette cushion XY + cushion top Z (`CScenarioPoint` world coordinate).
    pub seat_pos: Vec3,
    /// Physical 2nd-floor VIP booth floor surface Z (validated live via `WorldProbe`).
    pub floor_z: f32,
    /// Banquette cushion top surface Z (validated live via `WorldProbe`).
    pub surface_z: f32,
    /// Outward RAGE scenario heading in radians (`forward = (-sin(h), cos(h))` into booth center).
    pub heading_rad: f32,
}

/// Data-driven club definition so The Jack of Hearts launches first and additional strip clubs
/// plug into the exact same state machine cleanly.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClubVenue {
    pub id: &'static str,
    pub name: &'static str,
    /// Exact `CInteriorProxy[+0x00]` 64-bit `mm3_64` MLO archetype key from `levels.rpf`.
    pub arch_key: u64,
    /// Additional verified keys for the same interior, such as metadata hashes observed by
    /// another live extraction path.
    pub arch_key_aliases: &'static [u64],
    pub lap_dance_usd: u32,
    pub vip_happy_ending_usd: u32,
    pub upsell_bonus_usd: u32,
    /// Verified baseline main-floor ped-center Z (`Some(3.38)` for Jack of Hearts) so clocking in
    /// on a raised entry step or side landing can never poison `club_floor_z`.
    pub main_floor_ped_z: Option<f32>,
    /// Verified raised stage zones for dancer clearing & local off-stage patron floor heights.
    pub stage_zones: &'static [ClubStageZone],
    /// Verified native stage pole deck positions extracted from `levels.rpf` (`@0xfbabd7000 #76`
    /// + `story000_script.rpf@0x3127000 #727`) stored at standing ped Z (`deck_z + 0.965`).
    pub stage_poles: &'static [Vec3],
    /// Verified MLO private VIP booth seats. When non-empty, private dances strictly use these
    /// verified VIP booths (never falling back to random ground-floor or backstage couches).
    pub vip_booths: &'static [ClubVipBoothSpec],
}

/// Live-verified `CInteriorProxy[+0x00]` 64-bit `arch_key` of The Jack of Hearts (`proxy_idx=1103`).
pub(crate) const JACK_OF_HEARTS_ARCH_KEY: u64 = 0xA759_5277_6FFE_DEE3;

// Live-verified through ViceHook Custom LUA Script
pub(crate) const DELIGHTS_ARCH_KEY: u64 = 0x86D1_0D9D_9B90_027C;
pub(crate) const DELIGHTS_METADATA_ARCH_KEY: u64 = 0xCB58_FA30_4711_DF48;
pub(crate) const NINE_ONE_NINE_ARCH_KEY: u64 = 0x502E_30B4_2CAB_728D;

/// Verified Jack of Hearts raised stages (`levels.rpf@0xf8648000` `nm_19_jack_of_hearts_stage_blocking`
/// `row=571` + live stage dancer sweeps across both stepped 1st-floor levels).
pub(crate) const JACK_OF_HEARTS_STAGE_ZONES: &[ClubStageZone] = &[
    ClubStageZone {
        min: Vec3::new(-686.5, 1212.5, 3.65),
        max: Vec3::new(-676.0, 1222.5, 4.65),
        surrounding_floor_ped_z: 3.38,
    },
    ClubStageZone {
        min: Vec3::new(-703.0, 1202.0, 3.84),
        max: Vec3::new(-697.5, 1210.5, 4.65),
        surrounding_floor_ped_z: 3.56,
    },
];

/// Calibrated from live NINE1NINE clock-ins (`floor_z=3.63 from 6-7 male samples`): the lower
/// dance-floor ped-center surrounding the raised platform. The old `5.46` was near the platform
/// deck itself, so every real floor patron fell outside `is_patron_on_lower_floor`'s `0.70 m`
/// tolerance and no crowd could ever be recruited to tip the 919 stage dancer.
pub(crate) const NINE_ONE_NINE_STAGE_ZONES: &[ClubStageZone] = &[ClubStageZone {
    min: Vec3::new(-679.38, 497.18, 5.74),
    max: Vec3::new(-670.38, 506.18, 6.54),
    surrounding_floor_ped_z: 3.63,
}];

/// Verified Jack of Hearts Main Stage brass pole positions (`levels.rpf@0xfbabd7000 #76`,
/// `deck_z = 3.087`, cross-verified against `story000_script.rpf@0x3127000 #727` scene origins).
/// Stored at standing ped center Z (`3.087 + 0.965 = 4.052`) so `escort::scan_nearby_stripper_pole`
/// can refine each onto its exact physical brass cylinder immediately upon clock-in.
pub(crate) const JACK_OF_HEARTS_STAGE_POLES: &[Vec3] = &[
    Vec3::new(-684.627, 1218.644, 4.052),
    Vec3::new(-682.212, 1219.638, 4.052),
    Vec3::new(-683.259, 1218.784, 4.052),
];

/// Verified Jack of Hearts 2nd-floor U-shaped private VIP booths (`levels.rpf`
/// `nm_19_jack_of_hearts_vip_purchase_antigrief` z=`5.50..8.62` + seated `CScenarioPoint`s):
/// - Booth #1 (East 2F VIP booth): back banquette center `(-678.21, 1228.64, 6.12)` facing SSW
///   (`+2.79 rad`, `outward = (-0.344, -0.939)`) directly into open booth center `(-678.6, 1226.5)`.
/// - Booth #2 (West 2F VIP booth): back banquette center `(-684.06, 1231.40, 6.08)` facing SSW
///   (`+2.74 rad`, `outward = (-0.391, -0.920)`) directly into open booth center `(-684.0, 1229.3)`.
pub(crate) const JACK_OF_HEARTS_VIP_BOOTHS: &[ClubVipBoothSpec] = &[
    ClubVipBoothSpec {
        label: "2F VIP Booth #1",
        seat_pos: Vec3::new(-678.21, 1228.64, 6.12),
        floor_z: 5.62,
        surface_z: 6.12,
        heading_rad: 2.79,
    },
    ClubVipBoothSpec {
        label: "2F VIP Booth #2",
        seat_pos: Vec3::new(-684.06, 1231.40, 6.08),
        floor_z: 5.62,
        surface_z: 6.08,
        heading_rad: 2.74,
    },
];

/// RPF9-calibrated Delights Cabaret private VIP sofa (`prop_am_sofa_18a_2s_batchlod` seat matrix
/// at `(-6380.5664, 3557.4238, 6.68853)` in `tw10_metadata.rpf/868bea10f7b55504.zmap`).
/// The room's physical floor is z=`6.68853`; the banquette cushion top is ~`+0.42 m` (`7.11`).
/// The earlier `floor_z=7.12 / surface_z=7.62` mistook the cushion for the floor and the seated
/// ped center for the cushion, lifting the scene anchor ~0.51 m above the sofa.
pub(crate) const DELIGHTS_CABARET_VIP_BOOTHS: &[ClubVipBoothSpec] = &[ClubVipBoothSpec {
    label: "Private VIP Room",
    seat_pos: Vec3::new(-6380.75, 3557.48, 7.11),
    floor_z: 6.689,
    surface_z: 7.11,
    heading_rad: 0.0,
}];

/// RPF9-calibrated 919 2nd-floor VIP booth (`dn_metadata.rpf/5606d537c2b9bbe6.zmap` +
/// `dn_03b_hd_3_60_60.zmap`): the 2nd-floor slab is z=`6.63248` (shared by `prop_am_sofa_21a_2s_batchlod`,
/// `mint_door_39a`, `prop_am_chair_club_01a`), with wall sconces at z=`6.855` along the east wall
/// x≈-670.4..-671.1, y≈499.7..507.8. The banquette cushion top is ~`+0.42 m` (`7.05`), while the
/// live-captured `z=7.56` was the seated ped center, not the cushion. The earlier
/// `floor_z=7.06 / surface_z=7.56` therefore placed the couch scene anchor ~0.51 m above the sofa.
///
/// The `_0x7EE6CC43` instance matrix of `prop_am_sofa_21a_2s_batchlod` is
/// `(0.996189, 0.087222; -0.087222, 0.996189)` (+5.004 deg). Using the same "local -Y = forward"
/// convention validated by Delights against live seated peds, `forward = -row1 = (0.087222, -0.996189)`,
/// i.e. `heading_rad = -3.054` (SSE, ~175 deg away from the old +Y / `0.0` estimate). Live play
/// confirmed the old `0.0` faced the wrong way, so the heading is now calibrated to the sofa normal.
/// `seat_pos` XY remains the live-captured seat coordinate.
pub(crate) const NINE_ONE_NINE_VIP_BOOTHS: &[ClubVipBoothSpec] = &[ClubVipBoothSpec {
    label: "VIP Booth",
    seat_pos: Vec3::new(-671.88, 506.68, 7.05),
    floor_z: 6.632,
    surface_z: 7.05,
    heading_rad: -3.054,
}];

/// How a venue handles the club's existing stage dancers when Lucia clocks in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VenueStageMode {
    /// Jack of Hearts / Delights Cabaret: ask after the outfit choice.
    AskPlayer,
    /// NINE1NINE: never clear the other dancers; the central elevated stage still keeps its
    /// coordinate-based "Dance on Stage" teleport entry (that platform is unreachable on foot).
    AlwaysWithColleagues,
    /// Unknown venue: keep the historical solo-stage behavior.
    AlwaysSolo,
}

pub(crate) fn venue_stage_mode(venue_id: &str) -> VenueStageMode {
    match venue_id {
        "jack_of_hearts" | "delights_cabaret" => VenueStageMode::AskPlayer,
        "nine1nine" => VenueStageMode::AlwaysWithColleagues,
        _ => VenueStageMode::AlwaysSolo,
    }
}

/// Which routine Lucia takes over when she swaps shifts with a stage dancer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShiftSwapDance {
    Pole,
    CageStage,
    Nine1NineStage,
    /// Raised stage deck with no verified brass pole / cage podium (captured colleague).
    StageFloor,
}

/// A locked female colleague offered a shift swap. Executed on the script thread under
/// `RVA_NATIVES_LOCK` after the player confirms the swap.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PendingShiftSwap {
    pub(crate) ped: usize,
    pub(crate) handle: u32,
    pub(crate) spot: Vec3,
    pub(crate) yaw: f32,
    pub(crate) dance: ShiftSwapDance,
    /// Exact probed brass-pole centre when the colleague grips a physical pole.
    pub(crate) pole: Option<Vec3>,
}

/// A colleague temporarily stepped off stage for a shift swap. She stays alive but hidden,
/// frozen and collision-free at `stash_pos`; once Lucia's dance ends she is restored to her
/// exact original stage spot, visibility and animation.
#[derive(Clone, Debug)]
pub(crate) struct SwappedOutDancer {
    pub(crate) ped: usize,
    pub(crate) handle: u32,
    pub(crate) spot: Vec3,
    pub(crate) yaw: f32,
    pub(crate) restore_anims: Vec<(u32, u32)>,
    /// Captured stage slot id when the colleague belongs to the 7-dancer catalog.
    pub(crate) slot_id: Option<u8>,
    /// Rotation-shift replacements that the game spawned on the same slot while Lucia danced.
    /// They are hidden/frozen alongside the original colleague and restored when she finishes.
    pub(crate) replacements: Vec<(usize, u32, Vec3, f32)>,
}

/// Pure helper: where the swapped-out colleague waits while Lucia uses her stage spot.
pub(crate) fn shift_swap_stash_pos(spot: Vec3, yaw: f32) -> Vec3 {
    spot.add(Vec3::new(-8.0 * yaw.sin(), -8.0 * yaw.cos(), 0.0))
}

/// Pure helper: resolve the routine a colleague's stage spot belongs to.
pub(crate) fn shift_swap_dance_for(venue_id: &str, spot: Vec3) -> ShiftSwapDance {
    match venue_id {
        "delights_cabaret" if near_club_stage_dance(spot, &DELIGHTS_CAGE_STAGE_SPEC) => {
            ShiftSwapDance::CageStage
        }
        // A dancer stands ON the raised 919 platform (above `NINE1NINE_STAGE_DANCE_POS.z`),
        // whereas `near_club_stage_dance` requires Lucia to be below it.
        "nine1nine"
            if NINE_ONE_NINE_STAGE_ZONES
                .iter()
                .any(|z| z.contains_xy_padded(spot, 1.0))
                && (NINE1NINE_STAGE_DANCE_POS.z..=NINE1NINE_STAGE_DANCE_POS.z + 2.5)
                    .contains(&spot.z) =>
        {
            ShiftSwapDance::Nine1NineStage
        }
        _ => ShiftSwapDance::Pole,
    }
}

pub(crate) const CLUB_VENUES: &[ClubVenue] = &[
    ClubVenue {
        id: "jack_of_hearts",
        name: "The Jack of Hearts",
        arch_key: JACK_OF_HEARTS_ARCH_KEY,
        arch_key_aliases: &[],
        lap_dance_usd: 150,
        vip_happy_ending_usd: 400,
        upsell_bonus_usd: 250,
        main_floor_ped_z: Some(3.38),
        stage_zones: JACK_OF_HEARTS_STAGE_ZONES,
        stage_poles: JACK_OF_HEARTS_STAGE_POLES,
        vip_booths: JACK_OF_HEARTS_VIP_BOOTHS,
    },
    ClubVenue {
        id: "delights_cabaret",
        name: "Delights Cabaret",
        arch_key: DELIGHTS_ARCH_KEY,
        arch_key_aliases: &[DELIGHTS_METADATA_ARCH_KEY],

        // Temporary test values copied from Jack of Hearts.
        lap_dance_usd: 50,
        vip_happy_ending_usd: 275,
        upsell_bonus_usd: 150,

        // Let the existing code estimate the main floor from live patrons.
        main_floor_ped_z: None,

        // Initial automatic stage-dancer detection.
        stage_zones: &[],

        // Populate from live stage dancers during clock-in.
        stage_poles: &[],

        // Leave booth selection to the existing generic furniture scanner.
        vip_booths: DELIGHTS_CABARET_VIP_BOOTHS,
    },
    ClubVenue {
        id: "nine1nine",
        name: "NINE1NINE",
        arch_key: NINE_ONE_NINE_ARCH_KEY,
        arch_key_aliases: &[],

        // Temporary test values copied from Jack of Hearts.
        lap_dance_usd: 300,
        vip_happy_ending_usd: 800,
        upsell_bonus_usd: 500,

        // Let the existing code estimate the main floor from live patrons.
        main_floor_ped_z: None,

        // Initial automatic stage-dancer detection.
        stage_zones: NINE_ONE_NINE_STAGE_ZONES,

        // Populate from live stage dancers during clock-in.
        stage_poles: &[],

        // Leave booth selection to the existing generic furniture scanner.
        vip_booths: NINE_ONE_NINE_VIP_BOOTHS,
    },
];

pub(crate) const PED_STANDING_HALF_HEIGHT: f32 = 0.965;
pub(crate) const PATRON_OFFER_RANGE_M: f32 = 2.85;
pub(crate) const VIP_BOOTH_SCAN_RADIUS_M: f32 = 45.0;
pub(crate) const STAGE_CROWD_SCAN_RADIUS_M: f32 = 26.0;
pub(crate) const MAX_STAGE_CROWD: usize = 4;
pub(crate) const LEAVE_CLUB_GRACE_MS: u64 = 6_500;

/// Native fade-to-black timings for immersive private VIP booth entry & return transitions.
pub(crate) const BOOTH_FADE_OUT_MS: u32 = 500;
pub(crate) const BOOTH_FADE_IN_MS: u32 = 600;
pub(crate) const BOOTH_FADE_MIN_WAIT_MS: u64 = 350;
pub(crate) const BOOTH_FADE_OUT_TIMEOUT_MS: u64 = 950;
pub(crate) const BOOTH_HOLD_LAP_MIN_MS: u64 = 280;
pub(crate) const BOOTH_HOLD_LAP_MAX_MS: u64 = 900;
pub(crate) const BOOTH_HOLD_VISF_MIN_MS: u64 = 380;
pub(crate) const BOOTH_HOLD_VISF_MAX_MS: u64 = 1_100;
pub(crate) const BOOTH_HOLD_RETURN_MS: u64 = 240;
pub(crate) const BOOTH_FADE_FAILSAFE_MS: u64 = 3_500;

//NINEONENINE Stage Dance Position Coords, vectors are based on one of the dancers.
pub(crate) const NINE1NINE_STAGE_DANCE_POS: Vec3 = Vec3::new(-679.38, 497.18, 5.74);
pub(crate) const NINE1NINE_STAGE_DANCE_YAW_RAD: f32 = -0.79761547;
pub(crate) const NINE1NINE_STAGE_PROMPT_RADIUS_M: f32 = 1.95;

/// Delights Cabaret's cage stage is a walk-in raised area (no brass pole, no teleport needed).
/// XY is the midpoint of the two captured cage dancers; Z is the calibrated **standing ped-centre**
/// of the raised deck (`8.08`, from the 2026-12-28 capture of all 4 Delights stage workers at
/// `8.0286..8.1478` — the main floor ped centre is `7.44`). The old `7.63` was the main-floor
/// height and placed Lucia ~0.45 m below the cage deck during a paired duet.
/// 5.5 m covers the whole cage cluster plus its immediate surroundings; the bar POI
/// (-6378.70,3579.20) and the other captured stages keep their own prompts.
pub(crate) const DELIGHTS_CAGE_STAGE_POS: Vec3 = Vec3::new(-6370.29, 3587.88, 8.08);
pub(crate) const DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M: f32 = 5.5;
pub(crate) const DELIGHTS_CAGE_STAGE_Z_TOLERANCE_M: f32 = 2.5;

/// A venue's non-pole stage-dance entry (`DanceMode::Nine1NineStage`, 10 styles), deliberately
/// separate from `Perform on Stage Pole` / `request_start_nearby_pole_dance` (pole routines).
/// NINE1NINE's elevated platform needs a fade-to-black teleport; Delights' cage stage is
/// walk-in, so Lucia simply starts dancing where she stands.
#[derive(Clone, Copy)]
pub(crate) struct ClubStageDanceSpec {
    pub(crate) fixed_pos: Vec3,
    pub(crate) fixed_yaw_rad: f32,
    pub(crate) prompt_radius_m: f32,
    /// `true` = walk-in stage: no fade/teleport, start the stage dance in place.
    pub(crate) walk_in: bool,
    pub(crate) z_tolerance_m: f32,
    pub(crate) prompt_label: &'static str,
    pub(crate) toast_title: &'static str,
    /// Style label the stage rotation opens on (919 -> 5/10, cage -> 10/10).
    pub(crate) start_style: Option<&'static str>,
}

pub(crate) const NINE1NINE_STAGE_DANCE_SPEC: ClubStageDanceSpec = ClubStageDanceSpec {
    fixed_pos: NINE1NINE_STAGE_DANCE_POS,
    fixed_yaw_rad: NINE1NINE_STAGE_DANCE_YAW_RAD,
    prompt_radius_m: NINE1NINE_STAGE_PROMPT_RADIUS_M,
    walk_in: false,
    z_tolerance_m: 0.0,
    prompt_label: "Dance on Stage",
    toast_title: "NINE1NINE STAGE",
    // Open on 5/10 (the 5th style the player sees when cycling) instead of 1/10.
    start_style: Some("Delights Private Dance"),
};

pub(crate) const DELIGHTS_CAGE_STAGE_SPEC: ClubStageDanceSpec = ClubStageDanceSpec {
    fixed_pos: DELIGHTS_CAGE_STAGE_POS,
    fixed_yaw_rad: 0.0,
    prompt_radius_m: DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M,
    walk_in: true,
    z_tolerance_m: DELIGHTS_CAGE_STAGE_Z_TOLERANCE_M,
    prompt_label: "Dance in Cage Stage",
    toast_title: "DELIGHTS CAGE STAGE",
    start_style: Some("Delights Cage Dancers Set"),
};

pub(crate) fn club_stage_dance_spec(venue: &ClubVenue) -> Option<&'static ClubStageDanceSpec> {
    match venue.id {
        "nine1nine" => Some(&NINE1NINE_STAGE_DANCE_SPEC),
        "delights_cabaret" => Some(&DELIGHTS_CAGE_STAGE_SPEC),
        _ => None,
    }
}

/// Pure helper: is Lucia inside the stage area or its surroundings?
/// Walk-in stages (Delights cage) only need a generous horizontal radius plus a Z tolerance;
/// teleport stages (NINE1NINE) must be entered from *below* the raised platform.
pub(crate) fn near_club_stage_dance(ppos: Vec3, spec: &ClubStageDanceSpec) -> bool {
    if ppos.dist_2d(spec.fixed_pos) > spec.prompt_radius_m {
        return false;
    }
    if spec.walk_in {
        (ppos.z - spec.fixed_pos.z).abs() <= spec.z_tolerance_m
    } else {
        ppos.z < spec.fixed_pos.z
    }
}

/// Pure helper: is the coordinate-based non-pole stage-dance prompt allowed in this shift mode?
///
/// In "with colleagues" mode (`!clear_stage_dancers`) venue-coordinate dance prompts are disabled
/// so the player swaps shifts with a locked female dancer instead. NINE1NINE is the one exception:
/// its central elevated stage (`NINE1NINE_STAGE_DANCE_POS`) is reached by a fade-to-black teleport
/// from below and cannot be walked to, so its "Dance on Stage" entry must stay available even
/// while the stage dancers are kept. Other venues' coordinate prompts stay disabled.
pub(crate) fn stage_dance_prompt_allowed(
    venue_id: &str,
    spec: &ClubStageDanceSpec,
    clear_stage_dancers: bool,
) -> bool {
    clear_stage_dancers || (venue_id == "nine1nine" && !spec.walk_in)
}

/// Verified `anm_paper` (`data.rpf@0xb07000`, `fxlists.rpf` row 30) 3D flying dollar-bill PTFX!
/// Uses the game's real 3D cash-bill debris meshes (`ptfx_model_debris_paper_cash_01..04`).
pub(crate) const PTFX_ASSET_ANM_PAPER: u32 = 0x2F7E_8980; // joaat("anm_paper")
pub(crate) const FX_CASH_THROWN: u32 = 0xE5F4_3F86; // joaat("anm_paper_cash_thrown")
pub(crate) const FX_CASH_FALLING: u32 = 0x90BC_B53C; // joaat("anm_paper_cash_falling")
pub(crate) const FX_CASH_RAIN_VARIANTS: [u32; 3] = [
    0x154F_21C6, // joaat("anm_paper_cash_make_it_rain")
    0xD463_39FA, // joaat("anm_paper_cash_make_it_rain_v2")
    0xC0B0_1294, // joaat("anm_paper_cash_make_it_rain_v3")
];
