//! Authoritative catalog of the 7 live-captured club stage dancers.
//!
//! Captured on 2026-12-28 with `intimacy.person_capture_debug` (`captured-persons.log`):
//! - Delights Cabaret (4): model `0x56B0_67BC_55B5_3E42` around `(-6370, 3580, 8.08)`;
//! - The Jack of Hearts (3): model `0x4280_DAAF_AEE2_7BD2` around `(-683, 1218, 4.05)`.
//!
//! These 7 entries are the **stage slots** that Lucia's "My Stage (Clear Stage)" mode clears,
//! and the **only** targets for shift-swap / duet. The game rotates strippers on these slots, so
//! the captured individual is not permanent: identification first tries the disjoint outfit
//! `item` signatures (13–33 pieces each) to pin an original colleague to her exact slot, then
//! falls back to the calibrated raised-stage slot itself. A rotation-shift dancer occupying one
//! of the 7 spots is therefore recognized even with a different model key and outfit, while
//! ordinary patrons on the lower floor and VIP customers upstairs are excluded by the stage Z
//! band and XY radius.
//!
//! `stage_stand` / `stage_yaw` are the calibrated standing ped-centre coordinates used for co-stage
//! placement: Delights' raised deck is `z ≈ 8.08` (main floor ped Z is `7.44`), Jack of Hearts'
//! main stage deck is `z = 4.052` (`3.087 + 0.965`). Pole slots (#3, #4 at Delights; #6, #7 at
//! Jack of Hearts) use the exact probed brass-pole cylinders rather than low-pose ped centres:
//! #3 `(-6365.285, 3573.392)`, #4 `(-6376.689, 3560.370)`, #6 `(-684.5675, 1218.8293)` and
//! #7 `(-682.150, 1219.664)`.

use crate::people::undress;
use crate::runtime::rva;
use crate::util::math::Vec3;

use super::compute_stage_block_aabb;
use super::venues::ShiftSwapDance;

/// Which routine a captured dancer performs and how Lucia aligns to her on stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CapturedStageKind {
    /// Delights cage podium: paired `dancer_a` / `dancer_b` cage poses.
    Cage,
    /// Exact physical brass pole: Lucia grips the cylinder (no low-pose offset).
    Pole,
    /// Raised stage deck with no verified brass pole: synced stage twerk.
    StageFloor,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CapturedDancer {
    pub(crate) id: u8,
    pub(crate) venue: &'static str,
    pub(crate) model_key: u64,
    /// Ped-centre position recorded during live capture (may be biased by a low pole pose).
    pub(crate) home: Vec3,
    /// Yaw recorded during live capture (kept for the calibration contract test).
    #[allow(dead_code)]
    pub(crate) yaw: f32,
    /// Calibrated standing ped-centre position for co-stage (swap / duet).
    pub(crate) stage_stand: Vec3,
    /// Calibrated heading for co-stage.
    pub(crate) stage_yaw: f32,
    pub(crate) kind: CapturedStageKind,
    /// Exact physical brass-pole centre when one was probed (JOH main stage dancers #6 and #7).
    pub(crate) pole: Option<Vec3>,
    /// Captured home plus other live-observed spawn / patrol spots used for respawn blockers.
    pub(crate) block_spots: &'static [Vec3],
    /// Outfit `item` hashes unique to this dancer among the 7 captures.
    pub(crate) signature: &'static [u32],
}

/// Max horizontal distance from any captured / live-observed spot of a stage slot to accept a
/// rotation-shift replacement for that slot. The 4 Delights / 3 Jack of Hearts slots are only
/// 2.5–3.5 m apart, so a 4 m radius let a floor dancer be misidentified as the neighbouring pole
/// slot; 1.6 m keeps the slot cells disjoint while still covering low pole poses and patrol drift.
const SLOT_MATCH_RADIUS_M: f32 = 1.6;

/// Max horizontal distance from a signature-matched dancer's own slot for her outfit signature to
/// override position-based slot matching. Native rotation can hand a stripper pieces from another
/// captured colleague's outfit; without this guard that cross-slot signature wins over the stage
/// position and puts Lucia on the wrong pole.
const SIGNATURE_POS_RADIUS_M: f32 = 2.6;

/// Vertical tolerance around the calibrated stage deck for a rotation-shift dancer. Covers low
/// pole-dance poses (`-0.24 m`) and raised cage stances (`+0.07 m`) while excluding the lower
/// patron floor (Delights `7.44` vs `8.08 - 0.45 = 7.63`; Jack of Hearts `3.38` vs `4.052 - 0.45 =
/// `3.602`) and the 2nd-floor VIP booths.
const SLOT_Z_TOLERANCE_M: f32 = 0.45;

impl CapturedDancer {
    pub(crate) fn dance(&self) -> ShiftSwapDance {
        match self.kind {
            CapturedStageKind::Cage => ShiftSwapDance::CageStage,
            CapturedStageKind::Pole => ShiftSwapDance::Pole,
            CapturedStageKind::StageFloor => ShiftSwapDance::StageFloor,
        }
    }

    /// Number of this dancer's unique outfit items currently worn by a candidate ped.
    pub(crate) fn match_score(&self, worn_items: &[u32]) -> usize {
        self.signature
            .iter()
            .filter(|item| worn_items.contains(item))
            .count()
    }

    /// True when `pos` stands on the calibrated raised deck of this stage slot.
    pub(crate) fn matches_stage_slot(&self, pos: Vec3) -> bool {
        (pos.z - self.stage_stand.z).abs() <= SLOT_Z_TOLERANCE_M
            && self.slot_distance(pos) <= SLOT_MATCH_RADIUS_M
    }

    /// Horizontal distance from `pos` to the nearest captured / observed spot of this slot.
    pub(crate) fn slot_distance(&self, pos: Vec3) -> f32 {
        self.block_spots
            .iter()
            .map(|s| pos.dist_2d(*s))
            .fold(f32::MAX, f32::min)
    }
}

/// Minimum unique outfit-item hits required to accept an exact captured-individual match.
pub(crate) const MIN_SIGNATURE_HITS: usize = 3;

pub(crate) const CAPTURED_DANCERS: &[CapturedDancer] = &[
    CapturedDancer {
        id: 1,
        venue: "delights_cabaret",
        model_key: 0x56B067BC55B53E42,
        home: Vec3::new(-6371.052000, 3589.447300, 8.147817),
        yaw: 2.570869,
        stage_stand: Vec3::new(-6371.052000, 3589.447300, 8.080000),
        stage_yaw: 2.570869,
        kind: CapturedStageKind::Cage,
        pole: None,
        block_spots: &[Vec3::new(-6371.052000, 3589.447300, 8.147817)],
        signature: &[
            0x00128E05, 0x01F83D44, 0x0246007A, 0x103632D5, 0x11A1BDCF, 0x35DC7E2B, 0x413C0F71,
            0x4A8DF156, 0x55BC168D, 0x5981B546, 0x75E70330, 0x88EB74E6, 0x8D0FAA4A, 0x9187134F,
            0x9A225740, 0x9CFC3E3D, 0x9D0B80C9, 0xAC0EE7D7, 0xBF10DD91, 0xC16B785B, 0xD0AC86AD,
            0xD1478B4F, 0xE3B0628B, 0xF34625B2, 0xFD36818C, 0xFE941CCF, 0xFEA8EF09,
        ],
    },
    CapturedDancer {
        id: 2,
        venue: "delights_cabaret",
        model_key: 0x56B067BC55B53E42,
        home: Vec3::new(-6371.043500, 3585.935000, 8.113789),
        yaw: -1.576223,
        stage_stand: Vec3::new(-6371.043500, 3585.935000, 8.080000),
        stage_yaw: -1.576223,
        kind: CapturedStageKind::Cage,
        pole: None,
        block_spots: &[Vec3::new(-6371.043500, 3585.935000, 8.113789)],
        signature: &[
            0x122DC43E, 0x33E66397, 0x4393B664, 0x9E2DD625, 0xA1137023, 0xA4DDBE6B, 0xA8F64E35,
            0xBC717A02, 0xBE62B43A, 0xC1F6739E, 0xD66CCDA3, 0xF3DA0652, 0xF7C8CD2E,
        ],
    },
    CapturedDancer {
        id: 3,
        venue: "delights_cabaret",
        model_key: 0x56B067BC55B53E42,
        home: Vec3::new(-6365.102500, 3573.126500, 8.030862),
        yaw: 0.6864539,
        stage_stand: Vec3::new(-6365.285000, 3573.392000, 8.080000),
        stage_yaw: 0.6864539,
        kind: CapturedStageKind::Pole,
        pole: Some(Vec3::new(-6365.285000, 3573.392000, 8.080000)),
        block_spots: &[Vec3::new(-6365.102500, 3573.126500, 8.030862)],
        signature: &[
            0x0CD814EF, 0x14BB0F21, 0x16F03509, 0x25D785A6, 0x2D338191, 0x44FC393D, 0x56311CED,
            0x68F26608, 0x6ABCD745, 0x77A82DB7, 0x806B7D17, 0xA03B91F9, 0xABF74D43, 0xB5D23A86,
            0xB614580D, 0xEB04F1EF, 0xF6941AB7, 0xF7BA7885, 0xFA9CD76B,
        ],
    },
    CapturedDancer {
        id: 4,
        venue: "delights_cabaret",
        model_key: 0x56B067BC55B53E42,
        home: Vec3::new(-6374.309000, 3558.713400, 8.028600),
        yaw: -2.801451,
        stage_stand: Vec3::new(-6376.689000, 3560.370000, 8.080000),
        stage_yaw: -2.801451,
        kind: CapturedStageKind::Pole,
        pole: Some(Vec3::new(-6376.689000, 3560.370000, 8.080000)),
        block_spots: &[
            Vec3::new(-6374.309000, 3558.713400, 8.028600),
            Vec3::new(-6376.070000, 3559.590000, 8.090000),
            Vec3::new(-6369.470000, 3559.720000, 8.090000),
        ],
        signature: &[
            0x0001DC74, 0x066D3A12, 0x17CC80D4, 0x191C995C, 0x1959E557, 0x31726CD6, 0x34CC1B2D,
            0x35305228, 0x3817D577, 0x3C70EF3C, 0x4CCF78C9, 0x50E95BC9, 0x653F28BB, 0x662D9BF7,
            0x66592C6A, 0x6B9514FE, 0x72F74860, 0x7921AF0D, 0x7FAB696D, 0x879CFD12, 0x91075D64,
            0x94BA9707, 0xA055C134, 0xB0360BC4, 0xC20C9A12, 0xCB9ABD05, 0xCF2D2CE2, 0xD0F86199,
            0xD1F69B2D, 0xDAAA9BAD, 0xE78DE371, 0xEF4F4A05, 0xF1622E88,
        ],
    },
    CapturedDancer {
        id: 5,
        venue: "jack_of_hearts",
        model_key: 0x4280DAAFAEE27BD2,
        home: Vec3::new(-681.637000, 1217.647000, 3.773463),
        yaw: 2.5,
        stage_stand: Vec3::new(-681.637000, 1217.647000, 4.052000),
        stage_yaw: 2.5,
        kind: CapturedStageKind::StageFloor,
        pole: None,
        block_spots: &[Vec3::new(-681.637000, 1217.647000, 3.773463)],
        signature: &[
            0x06BED6F8, 0x160B095D, 0x1912D33F, 0x1E92D37E, 0x5D9474EF, 0x6028AE50, 0x6675A3A8,
            0x776B20B8, 0x7A374B14, 0x7F1C2688, 0x80F6C29C, 0x8CB5BF2A, 0x96512A26, 0x9E17D49B,
            0xA28DF068, 0xA4894315, 0xB224B41C, 0xB754B838, 0xC0C1447F, 0xC9DCA028, 0xCFD182D1,
            0xDAFBDEE3, 0xDEB8E696, 0xE209D9C3, 0xE7A550E4, 0xED030E9A, 0xFEDC17FF,
        ],
    },
    CapturedDancer {
        id: 6,
        venue: "jack_of_hearts",
        model_key: 0x4280DAAFAEE27BD2,
        home: Vec3::new(-684.727400, 1218.462300, 3.812937),
        yaw: -0.4090088,
        stage_stand: Vec3::new(-684.567500, 1218.829300, 4.052000),
        stage_yaw: -0.4090088,
        kind: CapturedStageKind::Pole,
        pole: Some(Vec3::new(-684.567500, 1218.829300, 4.052000)),
        block_spots: &[Vec3::new(-684.727400, 1218.462300, 3.812937)],
        signature: &[
            0x096894DA, 0x0AEBFB2B, 0x0CD9BD13, 0x0FF1D707, 0x10AB62CB, 0x12EFF88F, 0x1432678A,
            0x15C40AB4, 0x178BB5F3, 0x22DF1F5D, 0x32175688, 0x3634ACA6, 0x3B65629C, 0x3E6C15D6,
            0x42D6759A, 0x4F020483, 0x56F19DF2, 0x67B8BAE1, 0x70A73B32, 0x7A55D8EA, 0x7AD9D1D3,
            0x8D8B4DF6, 0x933FD304, 0x9BADE3EF, 0xB5BE17ED, 0xB6EB5CA8, 0xBC186131, 0xE619434A,
            0xF1D12A9F,
        ],
    },
    CapturedDancer {
        id: 7,
        venue: "jack_of_hearts",
        model_key: 0x4280DAAFAEE27BD2,
        home: Vec3::new(-682.125370, 1220.142600, 3.782400),
        yaw: 2.963006,
        stage_stand: Vec3::new(-682.150000, 1219.664000, 4.052000),
        stage_yaw: 2.963006,
        kind: CapturedStageKind::Pole,
        pole: Some(Vec3::new(-682.150000, 1219.664000, 4.052000)),
        block_spots: &[Vec3::new(-682.125370, 1220.142600, 3.782400)],
        signature: &[
            0x09A9D095, 0x1D85B5C9, 0x2A819682, 0x2C95832E, 0x304B6DF1, 0x37186A06, 0x46CE4F3E,
            0x499DA9B2, 0x534012C7, 0x534A1046, 0x53F9A174, 0x55E755A9, 0x579E2058, 0x6FBA1254,
            0x8E800746, 0x969E1DEA, 0x9E8401FE, 0xA6533095, 0xA8CC4E50, 0xAF0801A6, 0xB8AC9D96,
            0xC0177E17, 0xC275D7B4, 0xC59EF8F3, 0xD86BD72A, 0xE602BD89, 0xEA47C581, 0xEC8EEAB8,
            0xEF691E9F, 0xF2C26CAF, 0xF944E496,
        ],
    },
];

/// All captured dancers belonging to `venue_id`.
pub(crate) fn for_venue(venue_id: &str) -> impl Iterator<Item = &'static CapturedDancer> {
    CAPTURED_DANCERS.iter().filter(move |d| d.venue == venue_id)
}

/// Pure identification from a ped's model key, position and currently worn outfit items.
///
/// Pass 1 pins an original captured individual via the pairwise-disjoint outfit signature and
/// model key, but only when she is actually standing near her own slot (rotation-shifted strippers
/// can wear pieces from another captured colleague's outfit). Pass 2 handles the game's native
/// stripper rotation: whoever currently stands on one of the 7 calibrated raised-stage slots is
/// that slot's dancer, regardless of model key or outfit.
pub(crate) fn identify_pure(
    venue_id: &str,
    model_key: u64,
    pos: Vec3,
    worn_items: &[u32],
) -> Option<&'static CapturedDancer> {
    let nearest_slot = for_venue(venue_id)
        .map(|d| d.slot_distance(pos))
        .fold(f32::MAX, f32::min);
    let mut best_sig: Option<(&'static CapturedDancer, usize, f32)> = None;
    for d in for_venue(venue_id) {
        // Never let a neighbouring slot's outfit signature win over the slot she is standing on.
        if d.model_key != model_key
            || d.slot_distance(pos) > SIGNATURE_POS_RADIUS_M
            || d.slot_distance(pos) > nearest_slot + 0.25
        {
            continue;
        }
        let score = d.match_score(worn_items);
        if score < MIN_SIGNATURE_HITS {
            continue;
        }
        let dist = pos.dist_2d(d.home);
        let better = best_sig.is_none_or(|(_, bs, bd)| score > bs || (score == bs && dist < bd));
        if better {
            best_sig = Some((d, score, dist));
        }
    }
    if let Some((d, _, _)) = best_sig {
        return Some(d);
    }

    let mut best_slot: Option<(&'static CapturedDancer, f32)> = None;
    for d in for_venue(venue_id) {
        if !d.matches_stage_slot(pos) {
            continue;
        }
        let dist = d.slot_distance(pos);
        if best_slot.is_none_or(|(_, bd)| dist < bd) {
            best_slot = Some((d, dist));
        }
    }
    best_slot.map(|(d, _)| d)
}

/// Live identification of `ped` using its 64-bit model key, position and worn-piece snapshot.
/// Excludes Lucia herself, dead/dying peds and peds in vehicles so a slot match can only ever
/// delete or target a real stage dancer, never a protagonist or patron.
pub(crate) fn identify_live(
    venue_id: &str,
    ped: usize,
    pos: Vec3,
) -> Option<&'static CapturedDancer> {
    if !rva::is_ped_female_human(ped)
        || rva::is_ped_dead_or_dying(ped)
        || rva::ped_current_vehicle(ped).is_some()
        || rva::is_lucia_ped(ped)
    {
        return None;
    }
    let model_key = rva::ped_model_key64(ped).unwrap_or(0);
    let worn = undress::worn_pieces(ped);
    let items: Vec<u32> = worn.into_iter().map(|p| p.item).collect();
    identify_pure(venue_id, model_key, pos, &items)
}

/// Tight scenario-blocking AABBs centred on the captured home spots of `venue_id` so the exact
/// 4 Delights / 3 Jack of Hearts stage workers do not respawn during Lucia's exclusive stage.
/// Uses the same cluster radius/padding as `compute_stage_block_aabb` and never covers the lower
/// patron floor (`lo_z` is clamped above `club_floor_z + 0.15`).
pub(crate) fn respawn_block_boxes(venue_id: &str, club_floor_z: f32) -> Vec<(Vec3, Vec3)> {
    let mut spots: Vec<Vec3> = for_venue(venue_id)
        .flat_map(|d| d.block_spots.iter().copied())
        .collect();
    let mut boxes = Vec::new();
    while !spots.is_empty() {
        let seed = spots.remove(0);
        let mut cluster = vec![seed];
        let mut i = 0;
        while i < spots.len() {
            if spots[i].dist_2d(seed) <= 7.5 {
                cluster.push(spots.remove(i));
            } else {
                i += 1;
            }
        }
        if let Some(b) = compute_stage_block_aabb(&cluster, club_floor_z) {
            boxes.push(b);
        }
    }
    boxes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_exact_four_delights_and_three_jack_of_hearts_dancers() {
        assert_eq!(CAPTURED_DANCERS.len(), 7);
        assert_eq!(for_venue("delights_cabaret").count(), 4);
        assert_eq!(for_venue("jack_of_hearts").count(), 3);
        assert_eq!(CAPTURED_DANCERS[0].model_key, 0x56B0_67BC_55B5_3E42);
        assert_eq!(CAPTURED_DANCERS[4].model_key, 0x4280_DAAF_AEE2_7BD2);
    }

    #[test]
    fn every_captured_dancer_has_a_disjoint_outfit_signature() {
        for (i, a) in CAPTURED_DANCERS.iter().enumerate() {
            assert!(a.signature.len() >= MIN_SIGNATURE_HITS * 4);
            for b in &CAPTURED_DANCERS[i + 1..] {
                let common = a
                    .signature
                    .iter()
                    .filter(|item| b.signature.contains(item))
                    .count();
                assert_eq!(
                    common, 0,
                    "signature collision between #{} and #{}",
                    a.id, b.id
                );
            }
        }
    }

    #[test]
    fn identifies_each_dancer_from_her_captured_position_and_outfit() {
        for d in CAPTURED_DANCERS {
            // Stage headings are kept at the captured headings until in-game calibration says otherwise.
            assert_eq!(
                d.stage_yaw, d.yaw,
                "unexpected heading calibration for #{}",
                d.id
            );
            let found = identify_pure(d.venue, d.model_key, d.home, d.signature);
            assert_eq!(found.map(|f| f.id), Some(d.id));
            // Small patrol drift from capture home still resolves the same colleague.
            assert_eq!(
                identify_pure(
                    d.venue,
                    d.model_key,
                    d.home.add(Vec3::new(1.2, 0.0, 0.0)),
                    d.signature
                )
                .map(|f| f.id),
                Some(d.id)
            );
        }
    }

    #[test]
    fn neighbouring_slot_outfit_never_overrides_the_occupied_stage_slot() {
        // A floor dancer at Jack of Hearts #5 must never inherit #6's outfit signature and drag
        // Lucia onto #6's brass pole. The same model key is shared by all 3 JOH colleagues.
        let floor = CAPTURED_DANCERS.iter().find(|d| d.id == 5).unwrap();
        let pole = CAPTURED_DANCERS.iter().find(|d| d.id == 6).unwrap();
        assert_eq!(floor.kind, CapturedStageKind::StageFloor);
        assert_eq!(pole.kind, CapturedStageKind::Pole);
        assert_eq!(
            identify_pure(floor.venue, floor.model_key, floor.home, pole.signature).map(|d| d.id),
            Some(floor.id)
        );
        // A rotated dancer near #6's pole still resolves to #6.
        assert_eq!(
            identify_pure(pole.venue, 0xDEAD_BEEF_CAFE_1234, pole.stage_stand, &[]).map(|d| d.id),
            Some(pole.id)
        );
    }

    #[test]
    fn rotated_shift_dancer_is_recognized_by_stage_slot_without_original_outfit() {
        // The game rotates strippers: a different model key and completely different outfit
        // standing on one of the calibrated stage slots must still be a swap/duet/deletion target.
        for d in CAPTURED_DANCERS {
            assert_eq!(
                identify_pure(
                    d.venue,
                    0xDEAD_BEEF_CAFE_1234,
                    d.stage_stand,
                    &[0xDEAD_BEEF]
                )
                .map(|f| f.id),
                Some(d.id),
                "rotated dancer on slot #{} was not recognized",
                d.id
            );
        }
        // Delights #4's live-observed patrol corridor is covered by her slot spots.
        for spot in [
            Vec3::new(-6376.07, 3559.59, 8.09),
            Vec3::new(-6369.47, 3559.72, 8.09),
        ] {
            assert_eq!(
                identify_pure("delights_cabaret", 0x1122_3344_5566_7788, spot, &[]).map(|f| f.id),
                Some(4)
            );
        }
        // Lower patron floor, upstairs VIP booths and unrelated locations are never stage dancers.
        assert!(
            identify_pure(
                "delights_cabaret",
                0x1122,
                Vec3::new(-6371.0, 3589.0, 7.44),
                &[]
            )
            .is_none()
        );
        assert!(
            identify_pure(
                "jack_of_hearts",
                0x1122,
                Vec3::new(-678.0, 1228.0, 6.58),
                &[]
            )
            .is_none()
        );
        assert!(
            identify_pure(
                "jack_of_hearts",
                0x1122,
                Vec3::new(-687.0, 1226.0, 3.56),
                &[]
            )
            .is_none()
        );
        assert!(identify_pure("jack_of_hearts", 0x1122, Vec3::new(0.0, 0.0, 4.052), &[]).is_none());
    }

    #[test]
    fn partial_outfit_still_identifies_with_three_unique_pieces() {
        let d = &CAPTURED_DANCERS[1];
        // 2.3 m from home: outside the rotation-slot fallback radius but still within signature
        // reach, with this dancer's own slot strictly nearer than any neighbour's.
        let drifted = d.home.add(Vec3::new(2.3, 0.0, 0.0));
        assert_eq!(
            identify_pure(d.venue, d.model_key, drifted, &d.signature[..3]).map(|f| f.id),
            Some(d.id)
        );
        assert!(identify_pure(d.venue, d.model_key, drifted, &d.signature[..2]).is_none());
        // Position guard: the same signature far off-stage must not claim a slot.
        assert!(
            identify_pure(
                d.venue,
                d.model_key,
                Vec3::new(0.0, 0.0, 100.0),
                d.signature
            )
            .is_none()
        );
    }

    #[test]
    fn co_stage_stands_use_calibrated_deck_height_and_exact_poles() {
        for d in for_venue("delights_cabaret") {
            assert!((d.stage_stand.z - 8.08).abs() < 0.001);
            assert_eq!(
                d.dance(),
                match d.kind {
                    CapturedStageKind::Cage => ShiftSwapDance::CageStage,
                    CapturedStageKind::Pole => ShiftSwapDance::Pole,
                    CapturedStageKind::StageFloor => ShiftSwapDance::StageFloor,
                }
            );
        }
        for d in for_venue("jack_of_hearts") {
            assert!((d.stage_stand.z - 4.052).abs() < 0.001);
        }
        let delights_poles: Vec<&CapturedDancer> = for_venue("delights_cabaret")
            .filter(|d| d.kind == CapturedStageKind::Pole)
            .collect();
        assert_eq!(
            delights_poles.len(),
            2,
            "Delights has two brass-pole stage slots"
        );
        assert_eq!(delights_poles[0].id, 3);
        assert_eq!(delights_poles[1].id, 4);
        for &pole_dancer in &delights_poles {
            assert_eq!(pole_dancer.dance(), ShiftSwapDance::Pole);
            assert_eq!(pole_dancer.pole, Some(pole_dancer.stage_stand));
            assert!(pole_dancer.slot_distance(pole_dancer.stage_stand) < 3.0);
        }
        assert!(
            delights_poles[0]
                .stage_stand
                .dist_2d(delights_poles[1].stage_stand)
                > 10.0
        );

        let poles: Vec<&CapturedDancer> = for_venue("jack_of_hearts")
            .filter(|d| d.kind == CapturedStageKind::Pole)
            .collect();
        assert_eq!(poles.len(), 2, "JOH has two brass-pole stage slots");
        for &pole_dancer in &poles {
            assert_eq!(pole_dancer.dance(), ShiftSwapDance::Pole);
            assert_eq!(pole_dancer.pole, Some(pole_dancer.stage_stand));
            assert!(pole_dancer.stage_stand.dist_2d(pole_dancer.home) < 0.6);
        }
        assert!(poles[0].stage_stand.dist_2d(poles[1].stage_stand) > 2.0);
    }

    #[test]
    fn respawn_boxes_cover_all_captured_dancers_without_touching_patron_floor() {
        let delights = respawn_block_boxes("delights_cabaret", 7.44);
        assert_eq!(delights.len(), 3);
        for d in for_venue("delights_cabaret") {
            assert!(delights.iter().any(|&(lo, hi)| {
                d.home.x >= lo.x && d.home.x <= hi.x && d.home.y >= lo.y && d.home.y <= hi.y
            }));
        }
        assert!(delights.iter().all(|&(lo, _)| lo.z > 7.44));
        // Dancer #4's full live-observed patrol corridor is covered by one blocker.
        for spot in [
            Vec3::new(-6376.07, 3559.59, 8.09),
            Vec3::new(-6369.47, 3559.72, 8.09),
        ] {
            assert!(delights.iter().any(|&(lo, hi)| {
                spot.x >= lo.x && spot.x <= hi.x && spot.y >= lo.y && spot.y <= hi.y
            }));
        }
        let joh = respawn_block_boxes("jack_of_hearts", 3.38);
        assert_eq!(joh.len(), 1);
        assert!(joh[0].0.z > 3.38);
    }
}
