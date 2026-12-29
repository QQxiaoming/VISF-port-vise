//! Shared "perform together with a club dancer" helpers.
//!
//! Upstream Kino141 supports two distinct ways to interact with a female club dancer a player
//! locks onto:
//! - **Swap Shift**: the dancer steps off and Lucia takes over her exact stage spot and routine;
//! - **Dance Together**: both stay on stage and perform a paired routine.
//!
//! For paired routines, Delights Cabaret uses the game's real `dancer_a` / `dancer_b` cage poses
//! (both actors share one clip hash, each in its own dictionary). On the other venues' poles and
//! elevated stages, Lucia stands beside the locked dancer and both play the same club twerk
//! sequence in sync. Both protagonists' perspectives share this module so the two options behave
//! identically whether playing Lucia or Jason.

use crate::interaction::escort;
use crate::runtime::rva;
use crate::util::math::{Vec3, joaat32};

use super::venues::{
    DELIGHTS_CAGE_STAGE_POS, DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M, DELIGHTS_CAGE_STAGE_Z_TOLERANCE_M,
};

/// Ped-centre half height of the club stages.
pub(crate) const PED_HALF_HEIGHT: f32 = 0.965;

/// Kino141 Delights Cabaret paired cage routine: Lucia is `dancer_a`, the club's cage dancer is
/// `dancer_b`; both play the same clip hash so their poses stay synchronized. Hashes match
/// `escort/catalog.rs`'s "Delights Cage Dancers Set".
pub(crate) const CAGE_DICTS: [u32; 2] = [0x19A0_C51F, 0x0B56_A88B];
pub(crate) const DELIGHTS_CAGE_MOVE_CLIPS: &[(u32, &'static str)] = &[
    (0x526A_4891, "pose_a_idle_v1_ped_00"),
    (0x2305_379D, "pose_b_idle_v1_ped_00"),
    (0x2BEC_8165, "pose_c_idle_v1_ped_00"),
];

/// Authored Kino141 `strip_club.rs` animation-content names (the dance assets themselves, not its
/// `CageShow` flow/prompt mechanics). Kept as named constants so tests can verify our hashed
/// catalog points at the exact same dance dictionaries and clips as upstream; all runtime
/// mechanics remain ours.
#[allow(dead_code)]
pub(crate) const CAGE_DICT_NAMES: [&str; 2] = [
    "scripted@businesses@strip_club@delights@cage_dancers@dancer_a",
    "scripted@businesses@strip_club@delights@cage_dancers@dancer_b",
];
#[allow(dead_code)]
pub(crate) const CAGE_CLIP_NAMES: [&str; 3] = [
    "pose_a_idle_v1_ped_00",
    "pose_b_idle_v1_ped_00",
    "pose_c_idle_v1_ped_00",
];
/// Upstream single-performer stage twerk loop, equivalent to our `TWERK_MOVES[0]`.
#[allow(dead_code)]
pub(crate) const STAGE_DICT: &str = "scripted@non_interactive_events@ped_twerk@showoff_twerk";
#[allow(dead_code)]
pub(crate) const STAGE_CLIP: &str = "1f_standing_loop_ped_00";

/// How far beside a pole / elevated-stage dancer Lucia stands for a synced duet.
const STAGE_DUET_OFFSET_M: f32 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DuetKind {
    /// Delights Cabaret's cage: real paired `dancer_a` / `dancer_b` poses.
    Cage,
    /// Pole or elevated stage: both actors play the same clip beside each other.
    Stage,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DuetLayout {
    pub(crate) kind: DuetKind,
    /// Where Lucia stands (opposite the cage dancer, or beside the stage dancer).
    pub(crate) stand: Vec3,
    /// Lucia's heading for the routine.
    pub(crate) yaw: f32,
    /// Routine center (cage center for cage, dancer's spot otherwise).
    pub(crate) spot: Vec3,
    /// Floor height under the routine.
    pub(crate) floor_z: f32,
}

/// Where Lucia stands in the cage: opposite the club's dancer across the centre, at most 1.5 m out.
pub(crate) fn cage_stand(centre: Vec3, partner: Vec3) -> Vec3 {
    let (dx, dy) = (centre.x - partner.x, centre.y - partner.y);
    let len = (dx * dx + dy * dy).sqrt();
    let (ox, oy) = if len < 0.2 {
        (0.8, 0.0)
    } else {
        let k = len.min(1.5) / len;
        (dx * k, dy * k)
    };
    Vec3::new(centre.x + ox, centre.y + oy, centre.z)
}

/// True when `pos` is inside Delights Cabaret's cage stage area.
pub(crate) fn is_cage_dancer(venue_id: &str, pos: Vec3) -> bool {
    venue_id == "delights_cabaret"
        && pos.dist_2d(DELIGHTS_CAGE_STAGE_POS) <= DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M
        && (pos.z - DELIGHTS_CAGE_STAGE_POS.z).abs() <= DELIGHTS_CAGE_STAGE_Z_TOLERANCE_M
}

/// Build the paired-performance layout for a locked dancer at `partner_pos` / `partner_yaw`.
pub(crate) fn duet_layout(venue_id: &str, partner_pos: Vec3, partner_yaw: f32) -> DuetLayout {
    if is_cage_dancer(venue_id, partner_pos) {
        return DuetLayout {
            kind: DuetKind::Cage,
            stand: cage_stand(DELIGHTS_CAGE_STAGE_POS, partner_pos),
            yaw: partner_yaw,
            spot: DELIGHTS_CAGE_STAGE_POS,
            floor_z: DELIGHTS_CAGE_STAGE_POS.z - PED_HALF_HEIGHT,
        };
    }
    let (sin, cos) = partner_yaw.sin_cos();
    DuetLayout {
        kind: DuetKind::Stage,
        stand: Vec3::new(
            partner_pos.x + cos * STAGE_DUET_OFFSET_M,
            partner_pos.y + sin * STAGE_DUET_OFFSET_M,
            partner_pos.z,
        ),
        yaw: partner_yaw,
        spot: partner_pos,
        floor_z: partner_pos.z - PED_HALF_HEIGHT,
    }
}

/// Whether an authored paired "Dance Together" routine exists at `pos` in `venue_id`.
///
/// Only Delights Cabaret's cage has real paired `dancer_a` / `dancer_b` choreography (captured
/// slots #1 and #2). The remaining 5 calibrated slots (#3, #4 on Delights' stage floor and #5,
/// #6, #7 at Jack of Hearts) fall through to `DuetKind::Stage`, which merely replays the
/// single-performer twerk clip on both actors and was observed in-game to abort immediately
/// without dancing. Do not offer the "Dance Together" choice at those slots until a real paired
/// routine is authored — extend both `duet_layout` and this predicate together.
pub(crate) fn has_duet_routine(venue_id: &str, pos: Vec3) -> bool {
    duet_layout(venue_id, pos, 0.0).kind == DuetKind::Cage
}

/// How many moves the paired routine offers.
pub(crate) fn duet_moves(layout: DuetLayout) -> usize {
    match layout.kind {
        DuetKind::Cage => DELIGHTS_CAGE_MOVE_CLIPS.len(),
        DuetKind::Stage => escort::TWERK_MOVES.len(),
    }
}

/// `(lucia_dict, partner_dict, clip, label, looping)` for paired move `idx`.
pub(crate) fn duet_move(layout: DuetLayout, idx: usize) -> (u32, u32, u32, &'static str, bool) {
    match layout.kind {
        DuetKind::Cage => {
            let (clip, label) = DELIGHTS_CAGE_MOVE_CLIPS[idx % DELIGHTS_CAGE_MOVE_CLIPS.len()];
            (CAGE_DICTS[0], CAGE_DICTS[1], clip, label, true)
        }
        DuetKind::Stage => {
            let mv = escort::TWERK_MOVES[idx % escort::TWERK_MOVES.len()];
            let dict = mv.resolved_dict_hash();
            (dict, dict, joaat32(mv.clip), mv.label, false)
        }
    }
}

/// Hand the paired dancer back to the club's own scenario after a duet.
pub(crate) fn release_partner(partner: usize, handle: u32, kind: DuetKind) {
    if !rva::is_ped_live(partner) || rva::entity_handle(partner) != Some(handle) {
        return;
    }
    unsafe {
        if kind == DuetKind::Stage {
            // Our synced twerk task replaced her native scenario animation.
            rva::clear_ped_tasks_real_locked(partner);
        }
        rva::set_ped_blocking_non_temp_events_locked(partner, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cage_dancer_uses_paired_cage_dicts_and_stands_opposite() {
        let centre = DELIGHTS_CAGE_STAGE_POS;
        let partner = Vec3::new(centre.x + 0.9, centre.y, centre.z);
        let layout = duet_layout("delights_cabaret", partner, 0.0);
        assert_eq!(layout.kind, DuetKind::Cage);
        assert_eq!(layout.spot, centre);
        assert!(layout.stand.x < centre.x);
        assert!(layout.stand.dist_2d(centre) <= 1.5);
        assert!(layout.stand.dist_2d(partner) <= 3.0);
        let (dict_a, dict_b, _, _, looping) = duet_move(layout, 0);
        assert_eq!([dict_a, dict_b], CAGE_DICTS);
        assert!(looping);
    }

    #[test]
    fn pole_dancer_stands_beside_her_and_shares_twerk_dict() {
        let spot = Vec3::new(100.0, 200.0, 5.0);
        let layout = duet_layout("jack_of_hearts", spot, 0.0);
        assert_eq!(layout.kind, DuetKind::Stage);
        assert!((layout.stand.x - spot.x - STAGE_DUET_OFFSET_M).abs() < 0.001);
        assert!((layout.stand.y - spot.y).abs() < 0.001);
        let (dict_a, dict_b, _, _, looping) = duet_move(layout, 0);
        assert_eq!(dict_a, dict_b);
        assert!(!looping);
        assert_eq!(duet_moves(layout), escort::TWERK_MOVES.len());
    }

    #[test]
    fn only_delights_cage_slots_have_an_authored_duet() {
        for d in super::super::captured_dancers::CAPTURED_DANCERS {
            assert_eq!(
                has_duet_routine(d.venue, d.stage_stand),
                matches!(d.id, 1 | 2),
                "unexpected duet availability for captured slot #{}",
                d.id
            );
        }
    }

    #[test]
    fn upstream_kino141_dance_content_matches_our_catalog() {
        for (name, hash) in CAGE_DICT_NAMES.iter().zip(CAGE_DICTS) {
            assert_eq!(joaat32(name), hash, "cage dict mismatch for {name}");
        }
        for (name, (hash, label)) in CAGE_CLIP_NAMES.iter().zip(DELIGHTS_CAGE_MOVE_CLIPS) {
            assert_eq!(joaat32(name), *hash, "cage clip mismatch for {name}");
            assert_eq!(name, label);
        }
        assert_eq!(
            joaat32(STAGE_DICT),
            escort::TWERK_MOVES[0].resolved_dict_hash()
        );
        assert_eq!(joaat32(STAGE_CLIP), joaat32(escort::TWERK_MOVES[0].clip));
    }
}
