//! Known unambiguous male model-key skin tiers.
//!
//! Generated from the live-verified Phone, Pester, Fappages, and escort metadata. Mixed-skin model
//! keys are intentionally excluded: they require a head/body component lookup table built from
//! visually labeled captures.

pub const MALE_MODEL_SKIN_TABLE: &[(u64, u8)] = &[
    (0x0054_1A38_2367_6E19, 0), // Cole / local swim mid
    (0x0520_920F_DF95_1443, 2), // Raul
    (0x1AC3_3233_2A7E_7C3F, 1), // Boobie Ike
    (0x2A48_446C_69F9_D5FA, 0), // John
    (0x3197_48DE_90CE_237C, 2), // Mario
    (0x5811_C765_9F82_FBAB, 1), // Darius / Marcus
    (0x6711_F5AB_D530_E273, 0), // Luke / Dylan
    (0x67BD_B9CC_6A2F_38BD, 2), // Lucky
    (0x7412_52EF_7531_1613, 3), // Andre
    (0x78B2_6FDE_4636_0CD8, 0), // Cal
    (0x7BEC_E054_2858_499B, 1), // Dre'Quan
    (0x8137_9303_F4EC_ADD1, 2), // Omar
    (0x866A_F8FD_D10E_B866, 0), // Juicy
    (0x96D9_2D9F_2D39_D637, 0), // Rocco
    (0x97EB_860B_08D7_BFB4, 0), // Lance
    (0xB691_2A80_ED6C_91A8, 0), // Brian
    (0xBB81_32D8_0F85_861B, 1), // TipDollaz
    (0xFC9A_0835_7559_795F, 0), // Giorgio
];

#[inline]
pub fn lookup_model_skin_tier(model_key: u64) -> Option<u8> {
    MALE_MODEL_SKIN_TABLE
        .binary_search_by_key(&model_key, |&(key, _)| key)
        .ok()
        .map(|index| MALE_MODEL_SKIN_TABLE[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_skin_table_is_sorted_and_complete() {
        assert!(
            MALE_MODEL_SKIN_TABLE
                .windows(2)
                .all(|pair| pair[0].0 < pair[1].0),
            "male model skin table must remain strictly sorted"
        );
        assert_eq!(lookup_model_skin_tier(0x1AC3_3233_2A7E_7C3F), Some(1));
        assert_eq!(lookup_model_skin_tier(0x7412_52EF_7531_1613), Some(3));
        assert_eq!(lookup_model_skin_tier(0x4554_DD75_44D4_916D), None);
    }
}
