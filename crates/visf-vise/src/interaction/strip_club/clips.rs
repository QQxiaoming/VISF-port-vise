//! Verified native lap-dance, make-it-rain and crowd clip catalogs for the strip club
//! state machine.

use super::*;

/// Paired native `1m_1f` VIP lap dance move (`ped_00` = Lucia, `ped_01` = Seated Customer),
/// with exact synchronized-scene relative mover transforms (`movertranslation` `0x7e58c0a0` &
/// `moverrotation` `0x103ca38a`) decoded directly from `anim.rpf` in `ped_01`'s local frame
/// (`+X = right`, `+Y = fwd`, `+Z = up`, `dyaw = CCW rad around +Z`).
/// Required because `TASK_SCRIPTED_ANIMATION` plays each clip at the ped's own world transform
/// without applying the synchronized-scene initial mover offset & rotation.
#[derive(Clone, Copy)]
pub(crate) struct PairedLapMove {
    pub(crate) label: &'static str,
    pub(crate) dict: &'static str,
    pub(crate) clip_female: &'static str,
    pub(crate) clip_male: &'static str,
    pub(crate) female_right: f32,
    pub(crate) female_fwd: f32,
    pub(crate) female_dz: f32,
    pub(crate) female_dyaw_deg: f32,
}

pub(crate) const LAP_DANCE_MOVES: &[PairedLapMove] = &[
    PairedLapMove {
        label: "Front Lap Dance",
        dict: "scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance",
        clip_female: "loop_front_1m_1f_ped_00",
        clip_male: "loop_front_1m_1f_ped_01",
        female_right: -0.019,
        female_fwd: 0.680,
        female_dz: -0.001,
        female_dyaw_deg: 179.3,
    },
    PairedLapMove {
        label: "Front Tease Flourish",
        dict: "scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance",
        clip_female: "flourish_front_1_1m_1f_ped_00",
        clip_male: "flourish_front_1_1m_1f_ped_01",
        female_right: -0.020,
        female_fwd: 0.570,
        female_dz: -0.001,
        female_dyaw_deg: 179.3,
    },
    PairedLapMove {
        label: "Rear Lap Grind",
        dict: "scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance",
        clip_female: "loop_rear_1m_1f_ped_00",
        clip_male: "loop_rear_1m_1f_ped_01",
        female_right: -0.012,
        female_fwd: 0.601,
        female_dz: -0.001,
        female_dyaw_deg: 4.8,
    },
    PairedLapMove {
        label: "Rear Twerk Flourish",
        dict: "scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance",
        clip_female: "flourish_rear_1_1m_1f_ped_00",
        clip_male: "flourish_rear_1_1m_1f_ped_01",
        female_right: -0.012,
        female_fwd: 0.601,
        female_dz: -0.001,
        female_dyaw_deg: 4.8,
    },
    PairedLapMove {
        label: "On-Top Straddle",
        dict: "scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance",
        clip_female: "loop_top_1m_1f_ped_00",
        clip_male: "loop_top_1m_1f_ped_01",
        female_right: -0.236,
        female_fwd: 0.231,
        female_dz: -0.001,
        female_dyaw_deg: -127.7,
    },
    PairedLapMove {
        label: "On-Top Flourish",
        dict: "scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance",
        clip_female: "flourish_top_1_1m_1f_ped_00",
        clip_male: "flourish_top_1_1m_1f_ped_01",
        female_right: -0.236,
        female_fwd: 0.231,
        female_dz: -0.001,
        female_dyaw_deg: -127.7,
    },
    PairedLapMove {
        label: "VIP Hands-On Tease",
        dict: "scripted@non_interactive_events@club@vip@hangout@handsy",
        clip_female: "handsy_sitting_loop_ped_00",
        clip_male: "handsy_sitting_loop_ped_01",
        female_right: 0.235,
        female_fwd: 0.218,
        female_dz: -0.035,
        female_dyaw_deg: 92.9,
    },
];

pub(crate) fn capture_dance_candidates()
-> impl Iterator<Item = crate::people::person_capture::AnimCandidate> {
    LAP_DANCE_MOVES.iter().flat_map(|mv| {
        [mv.clip_female, mv.clip_male].into_iter().map(move |clip| {
            crate::people::person_capture::AnimCandidate {
                dict: Some(mv.dict),
                clip: Some(clip),
                dict_hash: joaat32(mv.dict),
                clip_hash: joaat32(clip),
            }
        })
    })
}

/// Verified Jack of Hearts standing patron "Make It Rain" & cheering clips (`anim.rpf`).
#[derive(Clone, Copy)]
pub(crate) struct CrowdRainClip {
    pub(crate) dict: &'static str,
    pub(crate) clip: &'static str,
}

pub(crate) const CROWD_RAIN_CLIPS: &[CrowdRainClip] = &[
    CrowdRainClip {
        dict: "ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_prop",
        clip: "idle_g",
    },
    CrowdRainClip {
        dict: "ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@base",
        clip: "base",
    },
    CrowdRainClip {
        dict: "ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_prop",
        clip: "idle_h",
    },
    CrowdRainClip {
        dict: "ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_med",
        clip: "idle_e",
    },
    CrowdRainClip {
        dict: "ambient@scenarios@lite@stand@joh@makeitrain@near@male_b@average@base",
        clip: "base",
    },
];
