//! Pester dating-app profile catalog: photo texture slots, 50-woman roster and
//! 12-man Lucia-mode roster with their companion/nude-profile metadata.

use super::*;

pub(crate) const HOME_APP_ICON_PESTER: &[u8] =
    include_bytes!("../../../../../../assets/apps/pester.rgba");
pub(crate) const HOME_APP_ICON_STRANGERS: &[u8] =
    include_bytes!("../../../../../../assets/apps/strangers.rgba");
/// Jason's contact avatar (`CONTACT_JASON`, 128×128) for Match screen rear avatar.
pub(crate) const TEX_CONTACT_JASON: u64 = 0x5D6B_EE33_AE68_1F21;
/// Lucia's contact avatar (`CONTACT_LUCIA`, 128×128, chunk 2559 in stock `ttdb_ui.ttpf`) for Match screen rear avatar.
pub(crate) const TEX_CONTACT_LUCIA: u64 = 0x36EE_9397_EF89_C669;

// 20 dedicated 512×1024 BC1_64K slots patched with our AI-generated Vice City Pester portraits
// (`GRID_SML_P_CARD_ANTH_S1_C01_BACK` .. `GRID_SML_P_CARD_BASEB_T1_C08_V01_BACK`).
pub(crate) const PHOTO_VALERIA: u64 = 0xD89C_EA28_CDE7_8996;
pub(crate) const PHOTO_IMANI: u64 = 0xE420_B45D_ECA6_6029;
pub(crate) const PHOTO_KIRA: u64 = 0x5808_51F8_DC99_DBC6;
pub(crate) const PHOTO_CHLOE: u64 = 0x7B4B_5D72_D4B7_AABB;
pub(crate) const PHOTO_BRIANNA: u64 = 0x6C67_3BEB_519B_2C94;
pub(crate) const PHOTO_CAMILA: u64 = 0x5529_89EC_0CD7_B4E1;
pub(crate) const PHOTO_BAILEY: u64 = 0x8EDB_D76D_D2D8_E9B1;
pub(crate) const PHOTO_KAT: u64 = 0x7C89_B210_A118_526F;
pub(crate) const PHOTO_ANDY: u64 = 0x344C_26D6_0C4D_D8C4;
pub(crate) const PHOTO_PRIYA: u64 = 0x6154_01C9_5FF4_1D95;
pub(crate) const PHOTO_MEI: u64 = 0xB069_D4A0_4439_FDCC;
pub(crate) const PHOTO_ELENA: u64 = 0xA948_5BBC_AA19_490C;
pub(crate) const PHOTO_NIA: u64 = 0xB34B_5315_DA67_8F4F;
pub(crate) const PHOTO_SOFIA: u64 = 0xCA24_6EE9_29D8_9486;
pub(crate) const PHOTO_GABRIELA: u64 = 0x1561_9556_266A_4D66;
pub(crate) const PHOTO_SKYLAR: u64 = 0x2E04_10DC_39D4_3C86;
pub(crate) const PHOTO_TASHA: u64 = 0x53DB_CCF2_E741_743B;
pub(crate) const PHOTO_ZOE: u64 = 0x39EF_4D2F_DFF9_80E8;
pub(crate) const PHOTO_MONIQUE: u64 = 0x18CA_296F_941C_DE1A;
pub(crate) const PHOTO_AANYA: u64 = 0x2BAA_4EE4_A7F5_D3AA;

// 30 additional dedicated 512×1024 BC1_64K slots patched with Day Release & Club AI Pester portraits
// (`GRID_SML_P_CARD_BASEB_T1_C09_BACK` .. `GRID_SML_P_CARD_FOOTB_T1_C04_BACK`).
pub(crate) const PHOTO_NICKY: u64 = 0xA5C5_7DDB_6B93_653A; // grid_sml_p_card_baseb_t1_c09_back
pub(crate) const PHOTO_TESSA: u64 = 0xFE23_0230_39B2_87AF; // grid_sml_p_card_baseb_t1_c10_back
pub(crate) const PHOTO_MARISOL: u64 = 0x864E_55B3_63A2_1B40; // grid_sml_p_card_baseb_t1_c11_back
pub(crate) const PHOTO_LOLA: u64 = 0x4B9F_1525_99F6_C578; // grid_sml_p_card_baseb_t1_c12_back
pub(crate) const PHOTO_SIENNA: u64 = 0x492C_D223_C8B9_14B4; // grid_sml_p_card_baseb_t2_c01_back
pub(crate) const PHOTO_AMARA: u64 = 0x183C_6E1B_9941_2E0E; // grid_sml_p_card_baseb_t2_c02_back
pub(crate) const PHOTO_HAILEY: u64 = 0x9C7B_08E8_1A42_4BC8; // grid_sml_p_card_baseb_t2_c03_back
pub(crate) const PHOTO_NAOMI: u64 = 0xDFDB_E0B3_4ED8_2619; // grid_sml_p_card_baseb_t2_c04_back
pub(crate) const PHOTO_YUKI: u64 = 0xA078_6BB7_95BE_096F; // grid_sml_p_card_baseb_t2_c05_back
pub(crate) const PHOTO_CARMEN: u64 = 0xCC95_4C68_C41C_4573; // grid_sml_p_card_baseb_t2_c06_back
pub(crate) const PHOTO_ISABELLA: u64 = 0x4492_873F_90DF_2AD7; // grid_sml_p_card_baseb_t2_c07_back
pub(crate) const PHOTO_HANNAH: u64 = 0x22EE_5F01_355D_6A04; // grid_sml_p_card_baseb_t2_c08_back
pub(crate) const PHOTO_HANA: u64 = 0x3AD0_CA8C_C3AD_8758; // grid_sml_p_card_baseb_t2_c09_back
pub(crate) const PHOTO_MINA: u64 = 0x0DC7_813B_3F12_36F5; // grid_sml_p_card_baseb_t2_c10_back
pub(crate) const PHOTO_ROXY: u64 = 0x9458_C059_98BA_23C1; // grid_sml_p_card_baseb_t2_c11_back
pub(crate) const PHOTO_BAE_LUXE: u64 = 0xE363_13D0_B55D_918E; // grid_sml_p_card_baseb_t2_c12_back
pub(crate) const PHOTO_CERISE: u64 = 0x5D8D_3658_6AED_D93F; // grid_sml_p_card_baseb_t3_c02_back
pub(crate) const PHOTO_GISELLE: u64 = 0xDC31_6F1A_0A3E_2764; // grid_sml_p_card_baseb_t3_c04_back
pub(crate) const PHOTO_SORA: u64 = 0x2171_8CEE_7B3D_A135; // grid_sml_p_card_baseb_t3_c05_back
pub(crate) const PHOTO_BIANCA: u64 = 0x15BF_35EE_B355_5009; // grid_sml_p_card_baseb_t3_c06_back
pub(crate) const PHOTO_AMBER: u64 = 0xCEC4_215B_E84D_A143; // grid_sml_p_card_baseb_t3_c07_back
pub(crate) const PHOTO_SIMONE: u64 = 0xD3A4_05A9_FEC7_11E7; // grid_sml_p_card_baseb_t3_c08_back
pub(crate) const PHOTO_RAVEN: u64 = 0xB235_3DC9_9CB7_8C43; // grid_sml_p_card_baseb_t3_c09_back
pub(crate) const PHOTO_JADE: u64 = 0xB39F_FA78_96C6_49F2; // grid_sml_p_card_baseb_t3_c10_back
pub(crate) const PHOTO_KENDRA: u64 = 0x5AB1_6AA8_654E_D423; // grid_sml_p_card_baseb_t3_c11_back
pub(crate) const PHOTO_NYLA: u64 = 0xAC61_F672_2B2E_4959; // grid_sml_p_card_baseb_t3_c12_back
pub(crate) const PHOTO_PALOMA: u64 = 0x400F_5BD8_7E4B_FD1F; // grid_sml_p_card_footb_t1_c01_back
pub(crate) const PHOTO_CELESTE: u64 = 0x5D22_FC3D_1621_2FF3; // grid_sml_p_card_footb_t1_c02_back
pub(crate) const PHOTO_CHANEL: u64 = 0x8CE8_ECB8_3589_EF2F; // grid_sml_p_card_footb_t1_c03_back
pub(crate) const PHOTO_AUDREY: u64 = 0x9E1C_A69D_BE12_7EC8; // grid_sml_p_card_footb_t1_c04_back

// Verified `BODYNIPPLES` / `AREOLAS` / `STAGE_SKIN` item hashes from `packs.rpf`:
pub(crate) const NIP_LIGHT_CAU: u32 = 0x768F_20FB;
pub(crate) const NIP_VICKI: u32 = 0xC4F3_ABEA;
pub(crate) const NIP_DEEP_BROWN: u32 = 0x42D6_759A;
pub(crate) const NIP_OLIVE_LATINA: u32 = 0xC132_81A0;
pub(crate) const NIP_FAIR_ASIAN: u32 = 0x1E03_60B1;

pub(crate) const AREO_LIGHT: u32 = 0x5B0D_65BE;
pub(crate) const AREO_TAN: u32 = 0xB6EB_5CA8;
pub(crate) const AREO_DEEP_A: u32 = 0xB3AC_D627;
pub(crate) const AREO_DEEP_B: u32 = 0xB333_9615;
pub(crate) const AREO_WARM: u32 = 0x7998_A2D4;

// =================================================================================================
// Curated 50-Woman Vice City Gym, Beach, Day Release & Club Pester Roster (Zero Duplicates)
// =================================================================================================

pub(crate) const PROFILE_COUNT: usize = 50;

/// CS-JOAAT texture names paired with `portrait_tex_id`. Native WhatUp! image cards resolve
/// texture dictionaries through `_primaryTxd` + `_primaryTxn`, not through the profile card's
/// tiled-texture-only binding.
pub(crate) const PORTRAIT_TEXTURE_NAME_HASHES: [u32; PROFILE_COUNT] = [
    0xB824_BF99,
    0xCDBA_1E30,
    0x5EC9_C5F0,
    0x86FC_6016,
    0x8468_16A0,
    0x8D70_B726,
    0xA3DA_9D22,
    0x82BF_BFC3,
    0x3D5D_EB85,
    0x833A_09FE,
    0x1DC3_8D24,
    0x786A_19A2,
    0x2EB2_F885,
    0xE40F_90A6,
    0xAA1D_F873,
    0x2C97_3D0F,
    0x8DF2_B1DB,
    0x3A5B_BF23,
    0x0130_809C,
    0xD940_A5F8,
    0x6FEA_4586,
    0xAFB6_1423,
    0x539E_E2F1,
    0xF831_D76B,
    0x6BD7_B543,
    0xF604_BC60,
    0x8692_671A,
    0xC5EB_07E9,
    0x6C36_27B5,
    0xCB0F_632E,
    0xCF2C_2399,
    0xB4BB_9EA6,
    0xD41A_68C0,
    0x6700_BBC8,
    0x51D4_AB85,
    0x125F_EA53,
    0x8026_42E9,
    0xB353_E3A3,
    0x88D7_3A70,
    0x125B_57C1,
    0x2B33_26C4,
    0x73C0_E1A5,
    0x84FE_5C54,
    0x4581_B280,
    0x69FE_E6F1,
    0xB768_28FA,
    0x0E2A_70FF,
    0xCCA8_4D4F,
    0x188D_E036,
    0x2F62_FCD5,
];

#[derive(Clone, Copy)]
pub(crate) struct PesterProfile {
    pub(crate) display_name: &'static str,
    pub(crate) display_name_cstr: &'static CStr,
    pub(crate) card_name_cstr: &'static CStr,
    pub(crate) occupation_cstr: &'static CStr,
    pub(crate) bio_cstr: &'static CStr,
    pub(crate) matched_cstr: &'static CStr,
    pub(crate) model_key: u64,
    pub(crate) outfit_id: Option<u32>,
    pub(crate) portrait_tex_id: u64,
    pub(crate) pickup_pos: Vec3,
    pub(crate) pickup_area_name: &'static str,
    pub(crate) nude_profile: FemaleNudeProfile,
    pub(crate) chat_opening_cstr: &'static CStr,
    pub(crate) chat_resp_cstr: &'static CStr,
    pub(crate) chat_reply_crib_cstr: &'static CStr,
    pub(crate) chat_reply_spot_cstr: &'static CStr,
}

impl PesterProfile {
    /// Row in the label tables. Saved strangers have rows of their own, by photo slot, so a name on
    /// screen never changes when the app list does.
    pub(crate) fn label_row(&self, idx: usize) -> u32 {
        crate::people::strangers::slot_of_tex(self.portrait_tex_id)
            .map_or(idx as u32, |s| STRANGER_LABEL_ROW + s as u32)
    }

    pub(crate) fn name_label_hash(&self, idx: usize) -> u32 {
        TXT_PESTER_NAME_BASE + self.label_row(idx)
    }

    pub(crate) fn to_companion_spec(&self, idx: usize) -> CompanionSpec {
        CompanionSpec {
            display_name: self.display_name,
            model_key: self.model_key,
            outfit_id: self.outfit_id,
            prompt_name_hash: self.name_label_hash(idx),
            pickup_pos: self.pickup_pos,
            pickup_area_name: self.pickup_area_name,
            requires_pipework: false,
            is_mandy_bootycall: false,
            rate_usd: 0, // Free Pester dating match!
            nude_profile: self.nude_profile,
            male_nude_profile: None,
            is_paying_client: false,
            client_request_kind: None,
        }
    }
}

pub(crate) const PESTER_PROFILES: [PesterProfile; PROFILE_COUNT] = [
    // [0] Valeria — Latina, Ajax Gym (blue sports bra + turquoise leggings + visor)
    PesterProfile {
        display_name: "Valeria",
        display_name_cstr: c"Valeria",
        card_name_cstr: c"Valeria, 24",
        occupation_cstr: c"Fitness Coach  |  Ajax Gym (Vice Beach)",
        bio_cstr: c"Never skip leg day. Looking for a strong Vice City guy who can spot my squats and keep up with my cardio after dark.",
        matched_cstr: c"You and Valeria matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x34AC_974D_6DDD_663E,
        outfit_id: Some(0x4727_7F21),
        portrait_tex_id: PHOTO_VALERIA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym in Vice Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey handsome ;) Saw we matched on Pester! Just finished legs at Ajax Gym — wanna come scoop me or should I head to your place?",
        chat_resp_cstr: c"Meet up with Valeria!",
        chat_reply_crib_cstr: c"Say less papi ;) Heading straight over to your crib right now!",
        chat_reply_spot_cstr: c"Bet ;) I'm right outside Ajax Gym on Vice Beach — come pick me up!",
    },
    // [1] Imani — Black, Venus Fitness (grey halter sports bra + glossy black leggings + glasses)
    PesterProfile {
        display_name: "Imani",
        display_name_cstr: c"Imani",
        card_name_cstr: c"Imani, 25",
        occupation_cstr: c"Pilates & Glute Coach  |  Venus Fitness",
        bio_cstr: c"Glasses stay on, stress stays off. Swipe right if you know how to drive fast and treat a curvy baddie right.",
        matched_cstr: c"You and Imani matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xD02D_DECB_51E0_265D,
        outfit_id: Some(0x3E27_7AEC),
        portrait_tex_id: PHOTO_IMANI,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "Venus Fitness in Ocean Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Heyyy ;) Imani from Pester! Wrapping up at Venus Fitness — you trying to link up tonight?",
        chat_resp_cstr: c"Meet up with Imani!",
        chat_reply_crib_cstr: c"Ooh say no more. Pulling up to your place in a sec ;)",
        chat_reply_spot_cstr: c"Come grab me outside Venus Fitness in Ocean Beach — I'm ready!",
    },
    // [2] Kira — Asian, Zenith Gym (pink/purple tie-dye set + glasses)
    PesterProfile {
        display_name: "Kira",
        display_name_cstr: c"Kira",
        card_name_cstr: c"Kira, 23",
        occupation_cstr: c"Personal Trainer  |  Zenith Gym",
        bio_cstr: c"Tie-dye sets, iced matcha, and zero small talk. Let's skip the awkward coffee date and go straight to the fun part.",
        matched_cstr: c"You and Kira matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0x8EAA_AB96),
        portrait_tex_id: PHOTO_KIRA,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "Zenith Gym in Downtown Vice City",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hi cutie ;) Kira from Pester! Just got off the floor at Zenith Gym — free right now?",
        chat_resp_cstr: c"Meet up with Kira!",
        chat_reply_crib_cstr: c"Yay! Heading right over to your place now ;)",
        chat_reply_spot_cstr: c"Pull up outside Zenith Gym Downtown — I'll hop right in!",
    },
    // [3] Chloe — Caucasian, Ocean Beach (hot-pink cross-strap bikini)
    PesterProfile {
        display_name: "Chloe",
        display_name_cstr: c"Chloe",
        card_name_cstr: c"Chloe, 22",
        occupation_cstr: c"Swimwear Model  |  Ocean Beach",
        bio_cstr: c"Sun, saltwater, and terrible decisions in Vice City. Swipe right if you've got AC at your place and strong hands.",
        matched_cstr: c"You and Chloe matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xAC4B_AF73_C30F_4990,
        outfit_id: Some(0x2656_DF1A),
        portrait_tex_id: PHOTO_CHLOE,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach Boardwalk",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"Hey handsome ;) Chloe from Pester! Still down at Ocean Beach in my bikini — wanna hang out?",
        chat_resp_cstr: c"Meet up with Chloe!",
        chat_reply_crib_cstr: c"Mmm yes please! On my way over to your crib right now ;)",
        chat_reply_spot_cstr: c"Come scoop me by Sixth & Harper on Ocean Beach — see you in a min!",
    },
    // [4] Brianna — Black, Ocean Beach (cream bikini + gold body chain)
    PesterProfile {
        display_name: "Brianna",
        display_name_cstr: c"Brianna",
        card_name_cstr: c"Brianna, 25",
        occupation_cstr: c"Poolside Promoter  |  Vice Beach",
        bio_cstr: c"Gold body chains and sunset vibes. Thick in all the right places and definitely not looking for a pen pal.",
        matched_cstr: c"You and Brianna matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x21B7_0666_A251_1C22,
        outfit_id: Some(0x327B_71AD),
        portrait_tex_id: PHOTO_BRIANNA,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach in Vice Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"What's good handsome ;) Brianna from Pester. Just left the pool party — wanna link up?",
        chat_resp_cstr: c"Meet up with Brianna!",
        chat_reply_crib_cstr: c"On my way to your place right now baby. Leave the door open ;)",
        chat_reply_spot_cstr: c"Meet me by Ocean Beach Sixth & Harper — I'm right out front!",
    },
    // [5] Camila — Latina, Ocean Beach (ivory cutout bikini + floral thigh tattoo)
    PesterProfile {
        display_name: "Camila",
        display_name_cstr: c"Camila",
        card_name_cstr: c"Camila, 26",
        occupation_cstr: c"Yacht Hostess  |  Vice Marina",
        bio_cstr: c"Off the boat early and looking for trouble. Curves, ink, and zero filter — message me if you can handle it.",
        matched_cstr: c"You and Camila matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x21B7_0666_A251_1C22,
        outfit_id: Some(0xCA18_20E8),
        portrait_tex_id: PHOTO_CAMILA,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach Promenade",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola guapo ;) Camila from Pester! Ready to show me a good time tonight?",
        chat_resp_cstr: c"Meet up with Camila!",
        chat_reply_crib_cstr: c"Si papi ;) Heading straight to your place right now!",
        chat_reply_spot_cstr: c"Come pick me up by Ocean Beach — waiting for you!",
    },
    // [6] Bailey — Caucasian, Venus Fitness (`cs_bailey`, white halter + teal marble leggings)
    PesterProfile {
        display_name: "Bailey",
        display_name_cstr: c"Bailey",
        card_name_cstr: c"Bailey, 24",
        occupation_cstr: c"Yoga & Wellness  |  Venus Fitness",
        bio_cstr: c"Good energy, flexible body, and bad intentions. Always down for a post-workout hangout at your place.",
        matched_cstr: c"You and Bailey matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x34E7_08A2_3009_DDB6,
        outfit_id: Some(0x3D54_1106),
        portrait_tex_id: PHOTO_BAILEY,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "Venus Fitness in Ocean Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Hey! Bailey from Pester ;) Just got out of yoga at Venus Fitness — wanna hang out?",
        chat_resp_cstr: c"Meet up with Bailey!",
        chat_reply_crib_cstr: c"Awesome, heading straight over to your crib now ;)",
        chat_reply_spot_cstr: c"Come grab me outside Venus Fitness — I'm stretching out front!",
    },
    // [7] Kat — Caucasian, Zenith Gym (`cs_kat`, retro white glasses + hot-pink leggings)
    PesterProfile {
        display_name: "Kat",
        display_name_cstr: c"Kat",
        card_name_cstr: c"Kat, 25",
        occupation_cstr: c"Spin Instructor  |  Zenith Gym",
        bio_cstr: c"High cadence, loud playlists, and zero patience for boring guys. Swipe right if you like a girl with attitude.",
        matched_cstr: c"You and Kat matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xC109_B0FC_FA93_4AE2,
        outfit_id: Some(0x93AA_80BD),
        portrait_tex_id: PHOTO_KAT,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "Zenith Gym in Downtown Vice City",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"Hey trouble ;) Kat from Pester! Done teaching spin at Zenith — you free?",
        chat_resp_cstr: c"Meet up with Kat!",
        chat_reply_crib_cstr: c"Hell yeah, pulling up to your place right now ;)",
        chat_reply_spot_cstr: c"Scoop me outside Zenith Gym Downtown — don't keep me waiting!",
    },
    // [8] Andy — Asian, Dynamix Fitness (`cs_andy`, tattooed bob + white halter + sage leggings)
    PesterProfile {
        display_name: "Andy",
        display_name_cstr: c"Andy",
        card_name_cstr: c"Andy, 23",
        occupation_cstr: c"Cross-Training  |  Dynamix Fitness",
        bio_cstr: c"Tattoos, heavy lifts, and late-night drives through Vice City. Come see if you can out-lift me.",
        matched_cstr: c"You and Andy matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF2E1_4BD4_FCEB_B54F,
        outfit_id: Some(0x052B_863A),
        portrait_tex_id: PHOTO_ANDY,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "Dynamix Fitness in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Yo ;) Andy from Pester! Just wrapped my session at Dynamix — down to chill?",
        chat_resp_cstr: c"Meet up with Andy!",
        chat_reply_crib_cstr: c"Cool, heading straight over to your crib now!",
        chat_reply_spot_cstr: c"I'm outside Dynamix Fitness in Crosstown — pull up!",
    },
    // [9] Priya — South Asian, Dynamix Fitness (thick curves + plunging black halter + leopard leggings)
    PesterProfile {
        display_name: "Priya",
        display_name_cstr: c"Priya",
        card_name_cstr: c"Priya, 27",
        occupation_cstr: c"Dance Cardio  |  Dynamix Fitness",
        bio_cstr: c"Leopard print, full curves, and Vice City nightlife energy. Looking for a real man who appreciates thickness.",
        matched_cstr: c"You and Priya matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x2916_A0D4_8994_052D,
        outfit_id: Some(0x5B3B_9255),
        portrait_tex_id: PHOTO_PRIYA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "Dynamix Fitness in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey handsome ;) Priya from Pester! Ready for a wild night in Vice City?",
        chat_resp_cstr: c"Meet up with Priya!",
        chat_reply_crib_cstr: c"Mmm I'm on my way to your place right now babe ;)",
        chat_reply_spot_cstr: c"Come pick me up outside Dynamix Fitness in Crosstown!",
    },
    // [10] Mei — Asian, Zenith Gym (burgundy visor + AirPods + grey bra + black leggings)
    PesterProfile {
        display_name: "Mei",
        display_name_cstr: c"Mei",
        card_name_cstr: c"Mei, 24",
        occupation_cstr: c"Strength Coach  |  Zenith Gym",
        bio_cstr: c"Quiet in the gym, definitely not quiet behind closed doors. Swipe right if you don't waste time.",
        matched_cstr: c"You and Mei matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x5398_651F_C7A6_673A,
        outfit_id: Some(0xAEBB_37D0),
        portrait_tex_id: PHOTO_MEI,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "Zenith Gym in Downtown Vice City",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hey ;) Mei from Pester! Just finished training at Zenith Gym — wanna meet up?",
        chat_resp_cstr: c"Meet up with Mei!",
        chat_reply_crib_cstr: c"Heading straight over to your crib now ;)",
        chat_reply_spot_cstr: c"Come grab me outside Zenith Gym Downtown!",
    },
    // [11] Elena — Latina, Ajax Gym (turquoise matching gym set + gold chain + neon nails)
    PesterProfile {
        display_name: "Elena",
        display_name_cstr: c"Elena",
        card_name_cstr: c"Elena, 24",
        occupation_cstr: c"HIIT Trainer  |  Ajax Gym (Vice Beach)",
        bio_cstr: c"Vice Beach born and raised. Matching sets, gold hoops, and enough stamina to wear you out twice.",
        matched_cstr: c"You and Elena matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x9958_2C97_4D63_C7FF,
        outfit_id: Some(0x6A27_3432),
        portrait_tex_id: PHOTO_ELENA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym in Vice Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola babe ;) Elena from Pester! Just got done at Ajax Gym — wanna link?",
        chat_resp_cstr: c"Meet up with Elena!",
        chat_reply_crib_cstr: c"Say less! Heading right over to your place now ;)",
        chat_reply_spot_cstr: c"Pull up outside Ajax Gym on Vice Beach — I'm out front!",
    },
    // [12] Nia — Black, Venus Fitness (long braids + baby-blue matching gym set)
    PesterProfile {
        display_name: "Nia",
        display_name_cstr: c"Nia",
        card_name_cstr: c"Nia, 23",
        occupation_cstr: c"Athletic Model  |  Venus Fitness",
        bio_cstr: c"Thick thighs save lives. Fresh out of Venus Fitness looking for a guy who knows how to unwind properly.",
        matched_cstr: c"You and Nia matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0xDF92_C984),
        portrait_tex_id: PHOTO_NIA,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "Venus Fitness in Ocean Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Hey cutie ;) Nia from Pester! Still in my gym set at Venus Fitness — wanna hang?",
        chat_resp_cstr: c"Meet up with Nia!",
        chat_reply_crib_cstr: c"Ooh bet ;) On my way to your place right now!",
        chat_reply_spot_cstr: c"Come scoop me outside Venus Fitness in Ocean Beach!",
    },
    // [13] Sofia — Latina, Ajax Gym (white cap + glasses + white sports bra + burgundy leggings)
    PesterProfile {
        display_name: "Sofia",
        display_name_cstr: c"Sofia",
        card_name_cstr: c"Sofia, 25",
        occupation_cstr: c"Leg-Day Regular  |  Ajax Gym (Vice Beach)",
        bio_cstr: c"Post-workout glow and zero drama. Message me if you've got cold drinks and a comfortable bed.",
        matched_cstr: c"You and Sofia matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0x776B_7E8C),
        portrait_tex_id: PHOTO_SOFIA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym in Vice Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey handsome ;) Sofia from Pester! Just finished my workout at Ajax Gym — free?",
        chat_resp_cstr: c"Meet up with Sofia!",
        chat_reply_crib_cstr: c"Heading right over to your crib now babe ;)",
        chat_reply_spot_cstr: c"Meet me outside Ajax Gym on Vice Beach — ready when you are!",
    },
    // [14] Gabriela — Latina, Venus Fitness (curly brunette + hot-pink cross-strap matching set)
    PesterProfile {
        display_name: "Gabriela",
        display_name_cstr: c"Gabriela",
        card_name_cstr: c"Gabriela, 24",
        occupation_cstr: c"Zumba & Sculpt  |  Venus Fitness",
        bio_cstr: c"Spicy, curvy, and always dressed in neon pink. Let's get a second workout in back at your place.",
        matched_cstr: c"You and Gabriela matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x4693_EC1A_4F1D_EA29,
        outfit_id: Some(0x01DC_9805),
        portrait_tex_id: PHOTO_GABRIELA,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "Venus Fitness in Ocean Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola ;) Gabriela from Pester! Ready for a private cardio session?",
        chat_resp_cstr: c"Meet up with Gabriela!",
        chat_reply_crib_cstr: c"Yes!! Pulling up to your crib in a minute ;)",
        chat_reply_spot_cstr: c"Come pick me up outside Venus Fitness in Ocean Beach!",
    },
    // [15] Skylar — Caucasian, Ocean Beach (pastel pink hair + boho yoga leggings)
    PesterProfile {
        display_name: "Skylar",
        display_name_cstr: c"Skylar",
        card_name_cstr: c"Skylar, 23",
        occupation_cstr: c"Beach Yoga  |  Ocean Beach",
        bio_cstr: c"Pink hair, ocean breeze, and ridiculous flexibility. Looking for someone spontaneous tonight.",
        matched_cstr: c"You and Skylar matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x2018_23EA_D37C_AABA,
        outfit_id: Some(0x5D79_8C88),
        portrait_tex_id: PHOTO_SKYLAR,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach Boardwalk",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Heyyy ;) Skylar from Pester! Just wrapped beach yoga — wanna hang out?",
        chat_resp_cstr: c"Meet up with Skylar!",
        chat_reply_crib_cstr: c"Ooh yes! Heading over to your place right now ;)",
        chat_reply_spot_cstr: c"Come grab me by Ocean Beach Sixth & Harper!",
    },
    // [16] Tasha — Black, Dynamix Fitness (honey curls + coral frames + hot-pink gym set)
    PesterProfile {
        display_name: "Tasha",
        display_name_cstr: c"Tasha",
        card_name_cstr: c"Tasha, 24",
        occupation_cstr: c"Bootcamp Coach  |  Dynamix Fitness",
        bio_cstr: c"Curly crown, pearl choker, and serious curves. Swipe right if you can keep up with a real Vice City baddie.",
        matched_cstr: c"You and Tasha matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x2018_23EA_D37C_AABA,
        outfit_id: Some(0x4A27_24E1),
        portrait_tex_id: PHOTO_TASHA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "Dynamix Fitness in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Hey handsome ;) Tasha from Pester! Done coaching at Dynamix — trying to link?",
        chat_resp_cstr: c"Meet up with Tasha!",
        chat_reply_crib_cstr: c"Say no more baby, on my way to your crib now ;)",
        chat_reply_spot_cstr: c"Pull up outside Dynamix Fitness in Crosstown — I'm right out front!",
    },
    // [17] Zoe — Black, Ajax Gym (red curls + septum ring + black sports bra + streetwear cargos)
    PesterProfile {
        display_name: "Zoe",
        display_name_cstr: c"Zoe",
        card_name_cstr: c"Zoe, 23",
        occupation_cstr: c"Streetwear & Fitness  |  Ajax Gym",
        bio_cstr: c"Red curls, gold hoops, and zero chill. Down to ride around Vice City or go straight back to yours.",
        matched_cstr: c"You and Zoe matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x3E2B_31C1_5C7B_D04D,
        outfit_id: Some(0x8003_9B09),
        portrait_tex_id: PHOTO_ZOE,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym in Vice Beach",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Yo handsome ;) Zoe from Pester. Chilling outside Ajax Gym — what's the move?",
        chat_resp_cstr: c"Meet up with Zoe!",
        chat_reply_crib_cstr: c"Bet ;) Heading right over to your place now!",
        chat_reply_spot_cstr: c"Scoop me outside Ajax Gym on Vice Beach — let's ride!",
    },
    // [18] Monique — Black, Dynamix Fitness (thick curvy + purple cropped tank + black leggings)
    PesterProfile {
        display_name: "Monique",
        display_name_cstr: c"Monique",
        card_name_cstr: c"Monique, 26",
        occupation_cstr: c"Powerlifting  |  Dynamix Fitness",
        bio_cstr: c"Heavy squats, thick hips, and sweet smile. Looking for a real one who loves curves and late nights.",
        matched_cstr: c"You and Monique matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x5813_0CFE_9073_CD8A,
        outfit_id: Some(0x79B9_6817),
        portrait_tex_id: PHOTO_MONIQUE,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "Dynamix Fitness in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Hey baby ;) Monique from Pester! Just got done lifting at Dynamix — wanna chill?",
        chat_resp_cstr: c"Meet up with Monique!",
        chat_reply_crib_cstr: c"Mmm on my way over to your crib right now ;)",
        chat_reply_spot_cstr: c"Come pick me up outside Dynamix Fitness in Crosstown!",
    },
    // [19] Aanya — South Asian, Zenith Gym (long dark hair + electric royal-blue matching set)
    PesterProfile {
        display_name: "Aanya",
        display_name_cstr: c"Aanya",
        card_name_cstr: c"Aanya, 24",
        occupation_cstr: c"Physio & Pilates  |  Zenith Gym",
        bio_cstr: c"Great with my hands and even better company after hours. Swipe right if you need some tension relieved.",
        matched_cstr: c"You and Aanya matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x5398_651F_C7A6_673A,
        outfit_id: Some(0xD214_FE83),
        portrait_tex_id: PHOTO_AANYA,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "Zenith Gym in Downtown Vice City",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey handsome ;) Aanya from Pester! Just wrapped up at Zenith Gym — wanna meet up?",
        chat_resp_cstr: c"Meet up with Aanya!",
        chat_reply_crib_cstr: c"Heading straight over to your place now ;)",
        chat_reply_spot_cstr: c"Come scoop me outside Zenith Gym Downtown — see you soon!",
    },
    // [20] Nicole Park — Asian, Rico Huxley Hotel (`cs_nicole`, pants cargo, tanktop casual)
    PesterProfile {
        display_name: "Nicole Park",
        display_name_cstr: c"Nicole Park",
        card_name_cstr: c"Nicole Park, 25",
        occupation_cstr: c"VIP Coordinator  |  Rico Huxley Hotel",
        bio_cstr: c"Running guest lists at the Rico Huxley all day, looking for a Vice City guy worth sneaking off shift for.",
        matched_cstr: c"You and Nicole Park matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x2D01_873C_887F_0976,
        outfit_id: Some(0x91FC_CFA0),
        portrait_tex_id: PHOTO_NICKY,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hey ;) Nicole Park from Pester! Just got off VIP duty at the Rico Huxley — wanna get out of here?",
        chat_resp_cstr: c"Meet up with Nicole Park!",
        chat_reply_crib_cstr: c"Say less ;) Slipping out the back and heading straight to your place now!",
        chat_reply_spot_cstr: c"Pull up outside the Rico Huxley Hotel — I'll hop right in!",
    },
    // [21] Tessa — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies gstring)
    PesterProfile {
        display_name: "Tessa",
        display_name_cstr: c"Tessa",
        card_name_cstr: c"Tessa, 26",
        occupation_cstr: c"VIP Hostess  |  Rico Huxley Penthouse",
        bio_cstr: c"Thigh-high boots, champagne splits, and zero interest in boring small talk. Swipe right if you can keep up.",
        matched_cstr: c"You and Tessa matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0x2DF7_A80A),
        portrait_tex_id: PHOTO_TESSA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Hey handsome ;) Tessa from Pester! Wrapping up a penthouse party at the Rico Huxley — you up?",
        chat_resp_cstr: c"Meet up with Tessa!",
        chat_reply_crib_cstr: c"Mmm yes ;) Heading straight over to your crib right now!",
        chat_reply_spot_cstr: c"Meet me out front of the Rico Huxley Hotel — I'm already in my heels!",
    },
    // [22] Marisol — Latina, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Marisol",
        display_name_cstr: c"Marisol",
        card_name_cstr: c"Marisol, 24",
        occupation_cstr: c"Poolside Model  |  Rico Huxley",
        bio_cstr: c"Sun visor on, inhibitions off. Looking for a strong Vice City local to take me out of this cabana tonight.",
        matched_cstr: c"You and Marisol matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0xEF76_E397),
        portrait_tex_id: PHOTO_MARISOL,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola guapo ;) Marisol from Pester! Still lounging by the Rico Huxley pool — wanna scoop me?",
        chat_resp_cstr: c"Meet up with Marisol!",
        chat_reply_crib_cstr: c"Si papi ;) Grabbing my bag and heading to your place right now!",
        chat_reply_spot_cstr: c"Come grab me outside the Rico Huxley Hotel — I'm right by the valet!",
    },
    // [23] Lola — Latina, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Lola",
        display_name_cstr: c"Lola",
        card_name_cstr: c"Lola, 23",
        occupation_cstr: c"Cabana Bartender  |  Rico Huxley",
        bio_cstr: c"Yellow bikini, cute frames, and stiff Vice City rum punches. Message me if you want the VIP treatment.",
        matched_cstr: c"You and Lola matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0x2C67_EBB2),
        portrait_tex_id: PHOTO_LOLA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Heyyy ;) Lola from Pester! Just clocked out from the Rico Huxley pool bar — free tonight?",
        chat_resp_cstr: c"Meet up with Lola!",
        chat_reply_crib_cstr: c"Bet ;) Heading right over to your place now — don't lock the door!",
        chat_reply_spot_cstr: c"Pull up outside the Rico Huxley Hotel — I'm waiting out front!",
    },
    // [24] Sienna — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies swimming, dress mini)
    PesterProfile {
        display_name: "Sienna",
        display_name_cstr: c"Sienna",
        card_name_cstr: c"Sienna, 25",
        occupation_cstr: c"Rooftop Promoter  |  Rico Huxley",
        bio_cstr: c"Blonde waves, sheer dresses, and late-night Vice City drives. Skip the dinner reservation and come get me.",
        matched_cstr: c"You and Sienna matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xEF8E_1690),
        portrait_tex_id: PHOTO_SIENNA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"Hey trouble ;) Sienna from Pester! Done hosting the rooftop at Rico Huxley — wanna hang?",
        chat_resp_cstr: c"Meet up with Sienna!",
        chat_reply_crib_cstr: c"Ooh say no more ;) Coming straight to your place right now!",
        chat_reply_spot_cstr: c"Scoop me outside the Rico Huxley Hotel — see you in a minute!",
    },
    // [25] Amara — Black, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Amara",
        display_name_cstr: c"Amara",
        card_name_cstr: c"Amara, 24",
        occupation_cstr: c"Dayclub DJ  |  Rico Huxley Pool",
        bio_cstr: c"Spinning house sets by the infinity pool all afternoon. Looking for a handsome distraction after my set.",
        matched_cstr: c"You and Amara matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0xDEDF_59D1),
        portrait_tex_id: PHOTO_AMARA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Hey handsome ;) Amara from Pester! Just wrapped my pool set at Rico Huxley — you free?",
        chat_resp_cstr: c"Meet up with Amara!",
        chat_reply_crib_cstr: c"Say less babe ;) Heading over to your crib right now!",
        chat_reply_spot_cstr: c"Come pick me up outside the Rico Huxley Hotel — I'm ready!",
    },
    // [26] Hailey — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies gstring, bra bikini)
    PesterProfile {
        display_name: "Hailey",
        display_name_cstr: c"Hailey",
        card_name_cstr: c"Hailey, 22",
        occupation_cstr: c"Yacht Crew  |  Rico Huxley Marina",
        bio_cstr: c"Neon swimwear, saltwater hair, and zero filter. Swipe right if you know how to show a blonde a wild night.",
        matched_cstr: c"You and Hailey matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0x2063_70EE),
        portrait_tex_id: PHOTO_HAILEY,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Heyy ;) Hailey from Pester! Just stepped off the yacht by the Rico Huxley — wanna link up?",
        chat_resp_cstr: c"Meet up with Hailey!",
        chat_reply_crib_cstr: c"Hell yeah ;) Heading straight to your place right now!",
        chat_reply_spot_cstr: c"Pull up by the Rico Huxley Hotel — I'll be right out front!",
    },
    // [27] Naomi — Black, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies swimming)
    PesterProfile {
        display_name: "Naomi",
        display_name_cstr: c"Naomi",
        card_name_cstr: c"Naomi, 26",
        occupation_cstr: c"VIP Bottle Host  |  Rico Huxley",
        bio_cstr: c"Gold jewelry, sun-kissed melanin, and white bikinis. Looking for a confident guy who doesn't waste time.",
        matched_cstr: c"You and Naomi matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xF858_25E4),
        portrait_tex_id: PHOTO_NAOMI,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"What's good handsome ;) Naomi from Pester. Just left the cabanas at Rico Huxley — wanna hang?",
        chat_resp_cstr: c"Meet up with Naomi!",
        chat_reply_crib_cstr: c"On my way to your crib right now baby ;) Keep the AC on!",
        chat_reply_spot_cstr: c"Meet me right outside the Rico Huxley Hotel — don't be late!",
    },
    // [28] Yuki — Asian, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Yuki",
        display_name_cstr: c"Yuki",
        card_name_cstr: c"Yuki, 23",
        occupation_cstr: c"Swimwear Stylist  |  Rico Huxley",
        bio_cstr: c"Styled a pool shoot all morning and now I'm bored. Come rescue me from these tourists and take me home.",
        matched_cstr: c"You and Yuki matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0x7571_8503),
        portrait_tex_id: PHOTO_YUKI,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hi cutie ;) Yuki from Pester! Wrapped my shoot at the Rico Huxley pool — free right now?",
        chat_resp_cstr: c"Meet up with Yuki!",
        chat_reply_crib_cstr: c"Yay! Heading straight over to your place now ;)",
        chat_reply_spot_cstr: c"Come scoop me outside the Rico Huxley Hotel — I'm waiting!",
    },
    // [29] Carmen — Latina, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Carmen",
        display_name_cstr: c"Carmen",
        card_name_cstr: c"Carmen, 25",
        occupation_cstr: c"Poolside Hostess  |  Rico Huxley",
        bio_cstr: c"Tan lines, white lace swimwear, and Vice City heat. Swipe right if you've got strong hands and a fast car.",
        matched_cstr: c"You and Carmen matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xE15D_6B24),
        portrait_tex_id: PHOTO_CARMEN,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola handsome ;) Carmen from Pester! Just got off the pool deck at Rico Huxley — wanna meet?",
        chat_resp_cstr: c"Meet up with Carmen!",
        chat_reply_crib_cstr: c"Si ;) Heading right over to your place now papi!",
        chat_reply_spot_cstr: c"Pull up outside the Rico Huxley Hotel — I'll spot your ride!",
    },
    // [30] Isabella — Latina, Rico Huxley Hotel (`ped_0x7e5c4925`, undies swimming, bra bikini)
    PesterProfile {
        display_name: "Isabella",
        display_name_cstr: c"Isabella",
        card_name_cstr: c"Isabella, 26",
        occupation_cstr: c"Charter Hostess  |  Rico Huxley",
        bio_cstr: c"Sun hat on the boat, troublemaker off the boat. Let's ditch the marina crowd and head back to yours.",
        matched_cstr: c"You and Isabella matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xE81F_045C_EE87_19B0,
        outfit_id: Some(0x1CFC_0749),
        portrait_tex_id: PHOTO_ISABELLA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey handsome ;) Isabella from Pester! Just docked by the Rico Huxley — want some company?",
        chat_resp_cstr: c"Meet up with Isabella!",
        chat_reply_crib_cstr: c"Mmm yes ;) Heading straight over to your crib right now!",
        chat_reply_spot_cstr: c"Come pick me up outside the Rico Huxley Hotel — I'm ready!",
    },
    // [31] Hannah — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, swimsuit plunge)
    PesterProfile {
        display_name: "Hannah",
        display_name_cstr: c"Hannah",
        card_name_cstr: c"Hannah, 24",
        occupation_cstr: c"Luxury Concierge  |  Rico Huxley",
        bio_cstr: c"Smart in glasses, naughty out of them. Swipe right if you want a girl who knows every suite in Vice City.",
        matched_cstr: c"You and Hannah matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xBBF9_3053),
        portrait_tex_id: PHOTO_HANNAH,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Hey ;) Hannah from Pester! Done with my shift at the Rico Huxley — wanna sneak away?",
        chat_resp_cstr: c"Meet up with Hannah!",
        chat_reply_crib_cstr: c"Awesome, heading straight to your place right now ;)",
        chat_reply_spot_cstr: c"Meet me right outside the Rico Huxley Hotel — see you soon!",
    },
    // [32] Hana — Asian, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Hana",
        display_name_cstr: c"Hana",
        card_name_cstr: c"Hana, 22",
        occupation_cstr: c"Influencer  |  Rico Huxley Rooftop",
        bio_cstr: c"Hot-pink bikini, zero filter, and definitely not looking for a pen pal. Tell me when to come over.",
        matched_cstr: c"You and Hana matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xB77B_22D7),
        portrait_tex_id: PHOTO_HANA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Heyyy ;) Hana from Pester! Still chilling by the Rico Huxley roof pool — wanna link up?",
        chat_resp_cstr: c"Meet up with Hana!",
        chat_reply_crib_cstr: c"On my way to your place right now cutie ;)",
        chat_reply_spot_cstr: c"Come grab me out front of the Rico Huxley Hotel!",
    },
    // [33] Mina — Asian, Rico Huxley Hotel (`ped_0xbc84385f`, skirt tube, undies swimming, tanktop cropped)
    PesterProfile {
        display_name: "Mina",
        display_name_cstr: c"Mina",
        card_name_cstr: c"Mina, 24",
        occupation_cstr: c"Event Producer  |  Rico Huxley",
        bio_cstr: c"Throwing private VIP parties all week — now I want a private afterparty for two. Message me first.",
        matched_cstr: c"You and Mina matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xAD1E_0CA1),
        portrait_tex_id: PHOTO_MINA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "Rico Huxley Hotel",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hey handsome ;) Mina from Pester! Just wrapped an event at the Rico Huxley — you free?",
        chat_resp_cstr: c"Meet up with Mina!",
        chat_reply_crib_cstr: c"Perfect ;) Heading straight over to your crib now!",
        chat_reply_spot_cstr: c"Pull up outside the Rico Huxley Hotel — I'll hop right in!",
    },
    // [34] Roxy — Black, The Jack of Hearts (`cs_nastydimez_roxyrashad`, pants cargo, undies gstring, bra bikini, basetops tights)
    PesterProfile {
        display_name: "Roxy",
        display_name_cstr: c"Roxy",
        card_name_cstr: c"Roxy, 25",
        occupation_cstr: c"Real Dimez  |  Jack of Hearts VIP",
        bio_cstr: c"Loud bass, stacked curves, and VIP tables in Crosstown. Swipe right if you can handle real Vice City energy.",
        matched_cstr: c"You and Roxy matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x607D_06DA_3E30_8A2C,
        outfit_id: Some(0x0646_CDD4),
        portrait_tex_id: PHOTO_ROXY,
        pickup_pos: crate::ui::phone::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Yo handsome ;) Roxy from Pester! Chilling at Jack of Hearts VIP — wanna slide out with me?",
        chat_resp_cstr: c"Meet up with Roxy!",
        chat_reply_crib_cstr: c"Say less ;) Heading straight to your crib right now baby!",
        chat_reply_spot_cstr: c"Pull up outside Jack of Hearts in Crosstown — I'm stepping out!",
    },
    // [35] Bae-Luxe — Black, NINE1NINE Nightclub (`cs_nastydimez_baelux`, undies gstring, basebottoms tights, dress mini)
    PesterProfile {
        display_name: "Bae-Luxe",
        display_name_cstr: c"Bae-Luxe",
        card_name_cstr: c"Bae-Luxe, 24",
        occupation_cstr: c"Real Dimez  |  NINE1NINE VIP",
        bio_cstr: c"Metallic dress, thigh-high boots, and all eyes on me. Looking for a real one to spoil me after the club.",
        matched_cstr: c"You and Bae-Luxe matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x83B2_F7D6_6155_D398,
        outfit_id: Some(0x184A_4384),
        portrait_tex_id: PHOTO_BAE_LUXE,
        pickup_pos: crate::ui::phone::fappages::CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE Nightclub",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Heyyy ;) Bae-Luxe from Pester! Wrapping up my night at NINE1NINE — you tryna link?",
        chat_resp_cstr: c"Meet up with Bae-Luxe!",
        chat_reply_crib_cstr: c"Ooh bet ;) Pulling up to your place right now!",
        chat_reply_spot_cstr: c"Come scoop me outside NINE1NINE — I'm right by the velvet rope!",
    },
    // [36] Cerise — Black, The Vault Nightclub (`cs_cerise`, undies gstring, dress mini)
    PesterProfile {
        display_name: "Cerise",
        display_name_cstr: c"Cerise",
        card_name_cstr: c"Cerise, 26",
        occupation_cstr: c"VIP Host  |  The Vault",
        bio_cstr: c"Long braids, fitted denim, and zero drama. Let's ditch the loud bass at The Vault and go somewhere quieter.",
        matched_cstr: c"You and Cerise matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x7D47_5B71_31A0_25B2,
        outfit_id: Some(0x4580_13A6),
        portrait_tex_id: PHOTO_CERISE,
        pickup_pos: CLUB_THE_VAULT_POS,
        pickup_area_name: "The Vault Nightclub",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Hey handsome ;) Cerise from Pester! Just got a break at The Vault — wanna hang tonight?",
        chat_resp_cstr: c"Meet up with Cerise!",
        chat_reply_crib_cstr: c"Say no more ;) Heading straight over to your crib now!",
        chat_reply_spot_cstr: c"Pull up outside The Vault — I'll meet you at the curb!",
    },
    // [37] Camila Fuentes — Latina, Doigt d'Or (VYB Club) (`cs_camila_fuentes`, swimsuit longsleeve)
    PesterProfile {
        display_name: "Camila Fuentes",
        display_name_cstr: c"Camila Fuentes",
        card_name_cstr: c"Camila Fuentes, 25",
        occupation_cstr: c"Bottle Service  |  Doigt d'Or (VYB)",
        bio_cstr: c"All-white fit, thigh-high boots, and Vice Beach nightlife. Swipe right if you know how to treat a queen.",
        matched_cstr: c"You and Camila Fuentes matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xEBC2_6226_A6AC_6C9E,
        outfit_id: Some(0x745D_96BE),
        portrait_tex_id: PHOTO_GISELLE,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "Doigt d'Or (VYB Club)",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola guapo ;) Camila Fuentes from Pester! Done with VIP tables at Doigt d'Or — wanna come get me?",
        chat_resp_cstr: c"Meet up with Camila Fuentes!",
        chat_reply_crib_cstr: c"Si papi ;) Heading straight to your place right now!",
        chat_reply_spot_cstr: c"Come pick me up outside Doigt d'Or on Vice Beach — waiting on you!",
    },
    // [38] Sora — Asian, Shore Club (`cs_party_exassist`, undies swimming, dress cocktail)
    PesterProfile {
        display_name: "Sora",
        display_name_cstr: c"Sora",
        card_name_cstr: c"Sora, 24",
        occupation_cstr: c"VIP Concierge  |  Shore Club",
        bio_cstr: c"Red leather dress, cute glasses, and bad intentions after midnight. Message me if you're still awake.",
        matched_cstr: c"You and Sora matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x6E4E_EF2F_33F4_1EEB,
        outfit_id: Some(0x775C_458B),
        portrait_tex_id: PHOTO_SORA,
        pickup_pos: crate::ui::phone::fappages::CLUB_SHORE_CLUB_POS,
        pickup_area_name: "Shore Club",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hey cutie ;) Sora from Pester! Just wrapped at Shore Club — want to head back to yours?",
        chat_resp_cstr: c"Meet up with Sora!",
        chat_reply_crib_cstr: c"Mmm yes ;) Heading straight over to your place right now!",
        chat_reply_spot_cstr: c"Scoop me right outside Shore Club — I'll hop right in!",
    },
    // [39] Bianca — Latina, Delights Cabaret (`ped_0x778938c0`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Bianca",
        display_name_cstr: c"Bianca",
        card_name_cstr: c"Bianca, 23",
        occupation_cstr: c"VIP Dancer  |  Delights Cabaret",
        bio_cstr: c"Emerald lace, Latin curves, and midnight shifts at Delights. Always down for a private afterparty.",
        matched_cstr: c"You and Bianca matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x2519_027D),
        portrait_tex_id: PHOTO_BIANCA,
        pickup_pos: crate::ui::phone::fappages::CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey papi ;) Bianca from Pester! Just finished my set at Delights — wanna hang out?",
        chat_resp_cstr: c"Meet up with Bianca!",
        chat_reply_crib_cstr: c"Ooh yes ;) Heading straight over to your crib right now!",
        chat_reply_spot_cstr: c"Come grab me outside Delights Cabaret — I'm ready to bounce!",
    },
    // [40] Amber — Caucasian, Delights Cabaret (`ped_0x778938c0`, bra bikini, undies gstring, basebottoms tights)
    PesterProfile {
        display_name: "Amber",
        display_name_cstr: c"Amber",
        card_name_cstr: c"Amber, 24",
        occupation_cstr: c"VIP Entertainer  |  Delights Cabaret",
        bio_cstr: c"Strawberry-blonde waves, neon cyan sets, and zero shyness. Swipe right if you want an unforgettable night.",
        matched_cstr: c"You and Amber matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x125F_61F6),
        portrait_tex_id: PHOTO_AMBER,
        pickup_pos: crate::ui::phone::fappages::CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Hey handsome ;) Amber from Pester! Off stage early at Delights — free right now?",
        chat_resp_cstr: c"Meet up with Amber!",
        chat_reply_crib_cstr: c"Hell yeah ;) On my way to your place right now!",
        chat_reply_spot_cstr: c"Pull up outside Delights Cabaret — I'll be right out front!",
    },
    // [41] Simone — Black, The Jack of Hearts (`ped_0x778938c0`, bra balcony, undies gstring)
    PesterProfile {
        display_name: "Simone",
        display_name_cstr: c"Simone",
        card_name_cstr: c"Simone, 25",
        occupation_cstr: c"VIP Hostess  |  Jack of Hearts",
        bio_cstr: c"White thigh-highs, velvet booths, and late nights in Crosstown. Message me if you're ready to play.",
        matched_cstr: c"You and Simone matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0xDEDC_FAEE),
        portrait_tex_id: PHOTO_SIMONE,
        pickup_pos: crate::ui::phone::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Heyyy ;) Simone from Pester! Wrapping up at Jack of Hearts — wanna take me home?",
        chat_resp_cstr: c"Meet up with Simone!",
        chat_reply_crib_cstr: c"Say less baby ;) Heading straight over to your crib now!",
        chat_reply_spot_cstr: c"Come scoop me outside Jack of Hearts in Crosstown!",
    },
    // [42] Raven — Latina, The Vault Nightclub (`ped_0x778938c0`, bra balcony, undies gstring, basebottoms tights)
    PesterProfile {
        display_name: "Raven",
        display_name_cstr: c"Raven",
        card_name_cstr: c"Raven, 24",
        occupation_cstr: c"Late-Night Host  |  The Vault",
        bio_cstr: c"Jet-black hair, fishnets, and dark neon nights. Looking for a dangerous Vice City guy to keep me up.",
        matched_cstr: c"You and Raven matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x0192_46EF),
        portrait_tex_id: PHOTO_RAVEN,
        pickup_pos: CLUB_THE_VAULT_POS,
        pickup_area_name: "The Vault Nightclub",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey trouble ;) Raven from Pester! Just got off at The Vault — still awake?",
        chat_resp_cstr: c"Meet up with Raven!",
        chat_reply_crib_cstr: c"Mmm bet ;) Heading straight to your place right now!",
        chat_reply_spot_cstr: c"Meet me outside The Vault — I'm stepping out the side door!",
    },
    // [43] Jade — Asian, NINE1NINE Nightclub (`a_f_x_aa_tourist_nightlife_mixed_mid_00`, dress mini, undies gstring)
    PesterProfile {
        display_name: "Jade",
        display_name_cstr: c"Jade",
        card_name_cstr: c"Jade, 25",
        occupation_cstr: c"Nightlife Stylist  |  NINE1NINE",
        bio_cstr: c"Satin mini dress, thigh ink, and VIP wristbands. Let's leave the dance floor and make our own fun.",
        matched_cstr: c"You and Jade matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xD4CB_29AF_7A2C_9401,
        outfit_id: Some(0xC00A_13BA),
        portrait_tex_id: PHOTO_JADE,
        pickup_pos: crate::ui::phone::fappages::CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE Nightclub",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"Hey handsome ;) Jade from Pester! At NINE1NINE right now — wanna come steal me away?",
        chat_resp_cstr: c"Meet up with Jade!",
        chat_reply_crib_cstr: c"Yes please ;) Heading straight over to your crib now!",
        chat_reply_spot_cstr: c"Pull up outside NINE1NINE — I'm right out front!",
    },
    // [44] Kendra — Black, Shore Club (`a_f_x_aa_tourist_nightlife_mixed_mid_00`, dress mini, undies swimming)
    PesterProfile {
        display_name: "Kendra",
        display_name_cstr: c"Kendra",
        card_name_cstr: c"Kendra, 26",
        occupation_cstr: c"Club Promoter  |  Shore Club",
        bio_cstr: c"Glossy black leather dress and thick curves. Swipe right if you know how to keep a Vice City baddie happy.",
        matched_cstr: c"You and Kendra matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xD4CB_29AF_7A2C_9401,
        outfit_id: Some(0xD4C0_5EAD),
        portrait_tex_id: PHOTO_KENDRA,
        pickup_pos: crate::ui::phone::fappages::CLUB_SHORE_CLUB_POS,
        pickup_area_name: "Shore Club",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"What's up handsome ;) Kendra from Pester! Wrapping up at Shore Club — wanna link?",
        chat_resp_cstr: c"Meet up with Kendra!",
        chat_reply_crib_cstr: c"On my way to your place right now baby ;)",
        chat_reply_spot_cstr: c"Come pick me up outside Shore Club — I'm ready!",
    },
    // [45] Nyla — Black, The Jack of Hearts (`a_f_x_aa_hiphop_nightlife_mixed_mid_00`, undies swimming, dress mini)
    PesterProfile {
        display_name: "Nyla",
        display_name_cstr: c"Nyla",
        card_name_cstr: c"Nyla, 23",
        occupation_cstr: c"VIP Party Girl  |  Jack of Hearts",
        bio_cstr: c"Fiery orange waves, loud music, and zero filter. Come scoop me from Crosstown and let's get wild.",
        matched_cstr: c"You and Nyla matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0xD7BE_F0BF_9AED_C957,
        outfit_id: Some(0x8AF0_8A54),
        portrait_tex_id: PHOTO_NYLA,
        pickup_pos: crate::ui::phone::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Heyyy ;) Nyla from Pester! Just left the dance floor at Jack of Hearts — you free?",
        chat_resp_cstr: c"Meet up with Nyla!",
        chat_reply_crib_cstr: c"Bet ;) Heading straight to your crib right now!",
        chat_reply_spot_cstr: c"Scoop me outside Jack of Hearts in Crosstown!",
    },
    // [46] Paloma — Latina, The Jack of Hearts (`ped_0xfff7eaf4`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Paloma",
        display_name_cstr: c"Paloma",
        card_name_cstr: c"Paloma, 25",
        occupation_cstr: c"VIP Dancer  |  Jack of Hearts",
        bio_cstr: c"Thigh-high boots, inked curves, and Vice City heat. Swipe right if you want the after-hours experience.",
        matched_cstr: c"You and Paloma matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x355C_5AF5_D2E8_76C4,
        outfit_id: Some(0xAE54_EED9),
        portrait_tex_id: PHOTO_PALOMA,
        pickup_pos: crate::ui::phone::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hola papi ;) Paloma from Pester! Just got off shift at Jack of Hearts — wanna chill?",
        chat_resp_cstr: c"Meet up with Paloma!",
        chat_reply_crib_cstr: c"Si ;) Heading right over to your place now baby!",
        chat_reply_spot_cstr: c"Pull up outside Jack of Hearts in Crosstown — waiting on you!",
    },
    // [47] Celeste — Latina, Doigt d'Or (VYB Club) (`ped_0xfff7eaf4`, swimsuit halter, basebottoms tights)
    PesterProfile {
        display_name: "Celeste",
        display_name_cstr: c"Celeste",
        card_name_cstr: c"Celeste, 24",
        occupation_cstr: c"Go-Go Dancer  |  Doigt d'Or (VYB)",
        bio_cstr: c"Crimson thigh-high boots, fishnets, and zero chill. Message me if you can keep up past 3 AM.",
        matched_cstr: c"You and Celeste matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x355C_5AF5_D2E8_76C4,
        outfit_id: Some(0x4254_241F),
        portrait_tex_id: PHOTO_CELESTE,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "Doigt d'Or (VYB Club)",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"Hey handsome ;) Celeste from Pester! Done dancing at Doigt d'Or — wanna take me home?",
        chat_resp_cstr: c"Meet up with Celeste!",
        chat_reply_crib_cstr: c"Mmm yes ;) Heading straight over to your crib right now!",
        chat_reply_spot_cstr: c"Come grab me outside Doigt d'Or on Vice Beach!",
    },
    // [48] Chanel — Black, Doigt d'Or (VYB Club) (`ped_0x29847b11`, bra bikini, undies swimming)
    PesterProfile {
        display_name: "Chanel",
        display_name_cstr: c"Chanel",
        card_name_cstr: c"Chanel, 26",
        occupation_cstr: c"VIP Bottle Girl  |  Doigt d'Or (VYB)",
        bio_cstr: c"Gold choker, thick curves, and Vice Beach bottle service. Ready to ditch this club for a real man.",
        matched_cstr: c"You and Chanel matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x88A5_307E_98ED_8A22,
        outfit_id: Some(0x45A7_DDC1),
        portrait_tex_id: PHOTO_CHANEL,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "Doigt d'Or (VYB Club)",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"Hey fine thing ;) Chanel from Pester! Off shift at Doigt d'Or — wanna hang tonight?",
        chat_resp_cstr: c"Meet up with Chanel!",
        chat_reply_crib_cstr: c"Say less ;) Coming straight over to your place right now!",
        chat_reply_spot_cstr: c"Meet me right outside Doigt d'Or on Vice Beach!",
    },
    // [49] Audrey — Caucasian, Doigt d'Or (VYB Club) (`ped_0x29847b11`, skirt pencil, undies swimming, bra bikini)
    PesterProfile {
        display_name: "Audrey",
        display_name_cstr: c"Audrey",
        card_name_cstr: c"Audrey, 24",
        occupation_cstr: c"Lounge Hostess  |  Doigt d'Or (VYB)",
        bio_cstr: c"Classy on the guest list, naughty behind closed doors. Swipe right if you want to skip the line.",
        matched_cstr: c"You and Audrey matched on Pester! Use the message prompt to contact her on WhatUp!",
        model_key: 0x88A5_307E_98ED_8A22,
        outfit_id: Some(0x20E8_151A),
        portrait_tex_id: PHOTO_AUDREY,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "Doigt d'Or (VYB Club)",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"Hey ;) Audrey from Pester! Just closed out the guest list at Doigt d'Or — free tonight?",
        chat_resp_cstr: c"Meet up with Audrey!",
        chat_reply_crib_cstr: c"Awesome ;) Heading straight over to your crib now!",
        chat_reply_spot_cstr: c"Pull up outside Doigt d'Or on Vice Beach — see you in a sec!",
    },
];

// =================================================================================================
// Lucia's 12-Man Vice City Gym & Ocean Beach Pester Roster (Real `a_m_x_*` `mr1` Models)
// =================================================================================================

pub(crate) const MALE_PROFILE_COUNT: usize = 12;

// Verified stock male `CONTACT_*` portraits in `ttdb_ui.ttpf` (`mm3_64` seed=0):
pub(crate) const TEX_PESTER_M_MATEO: u64 = 0xC19C_356A_95CF_B8EC; // contact_cesar
pub(crate) const TEX_PESTER_M_DEVON: u64 = 0x8A7E_BB31_A66F_5013; // contact_kordell
pub(crate) const TEX_PESTER_M_LUKE: u64 = 0x0D99_3CE6_8188_A297; // contact_danny
pub(crate) const TEX_PESTER_M_RAFA: u64 = 0xD182_B8F6_821F_BE9B; // contact_yago
pub(crate) const TEX_PESTER_M_DARIUS: u64 = 0x9C05_25B9_1669_3BEA; // contact_tyrone
pub(crate) const TEX_PESTER_M_KENJI: u64 = 0x7E42_37A6_EA01_B407; // contact_kai
pub(crate) const TEX_PESTER_M_COLE: u64 = 0x4A8E_76C1_7338_CF83; // contact_zach
pub(crate) const TEX_PESTER_M_SANTI: u64 = 0x6A59_47F1_F51D_2737; // contact_santino
pub(crate) const TEX_PESTER_M_MARCUS: u64 = 0x8354_75D2_46C0_D639; // contact_jalen
pub(crate) const TEX_PESTER_M_NICO: u64 = 0xA626_B444_5A94_76A5; // contact_mattia
pub(crate) const TEX_PESTER_M_TARIQ: u64 = 0x23B6_670B_CC44_84D0; // contact_karim
pub(crate) const TEX_PESTER_M_DYLAN: u64 = 0xD5D1_4631_0BE1_155C; // contact_levi

pub(crate) const PESTER_MALE_PROFILES: [PesterProfile; MALE_PROFILE_COUNT] = [
    // [0] Mateo — Latino, Ocean Beach Swim (`a_m_x_aa_local_swim_mixed_high_00`, outfit 0x78E36BA3)
    PesterProfile {
        display_name: "Mateo",
        display_name_cstr: c"Mateo",
        card_name_cstr: c"Mateo, 26",
        occupation_cstr: c"Surf Instructor  |  Ocean Beach",
        bio_cstr: c"Morning waves, sunset drinks, and late-night company. Swipe right if you don't mind saltwater and strong hands.",
        matched_cstr: c"You and Mateo matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x7138_15A9_15DB_4A0A, // a_m_x_aa_local_swim_mixed_high_00
        outfit_id: Some(0x78E3_6BA3),
        portrait_tex_id: TEX_PESTER_M_MATEO,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach Promenade",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hola guapa ;) Mateo from Pester! Just got off the water at Ocean Beach — wanna link up?",
        chat_resp_cstr: c"Meet up with Mateo!",
        chat_reply_crib_cstr: c"Grabbing a towel and heading straight to your place ;)",
        chat_reply_spot_cstr: c"Come scoop me on Ocean Beach Promenade — I'm right by the boardwalk!",
    },
    // [1] Devon — Black, Ajax Gym (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0x1F9D7095)
    PesterProfile {
        display_name: "Devon",
        display_name_cstr: c"Devon",
        card_name_cstr: c"Devon, 27",
        occupation_cstr: c"Personal Trainer  |  Ajax Gym",
        bio_cstr: c"6'2\" Vice Beach trainer. I'll push you past your limits in the gym and keep you up all night after.",
        matched_cstr: c"You and Devon matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x4554_DD75_44D4_916D, // a_m_x_aa_activewear_sport_mixed_mid_00
        outfit_id: Some(0x1F9D_7095),
        portrait_tex_id: TEX_PESTER_M_DEVON,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym on Vice Beach",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey gorgeous ;) Devon from Pester. Just wrapped up my last session at Ajax Gym — free tonight?",
        chat_resp_cstr: c"Meet up with Devon!",
        chat_reply_crib_cstr: c"On my way to your place right now babe ;)",
        chat_reply_spot_cstr: c"Pull up outside Ajax Gym on Vice Beach — I'll hop right in.",
    },
    // [2] Luke — Caucasian, Venus Fitness (`a_m_x_aa_tourist_swim_mixed_high_00`, outfit 0xF5A157D8)
    PesterProfile {
        display_name: "Luke",
        display_name_cstr: c"Luke",
        card_name_cstr: c"Luke, 25",
        occupation_cstr: c"Lifeguard  |  South Beach",
        bio_cstr: c"Sun-tanned, laid-back, and off shift at sundown. Looking for a fiery Vice City local to show me around.",
        matched_cstr: c"You and Luke matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x6711_F5AB_D530_E273, // a_m_x_aa_tourist_swim_mixed_high_00
        outfit_id: Some(0xF5A1_57D8),
        portrait_tex_id: TEX_PESTER_M_LUKE,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "Venus Fitness on South Beach",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey ;) Luke from Pester! Just finished up near Venus Fitness — want some company?",
        chat_resp_cstr: c"Meet up with Luke!",
        chat_reply_crib_cstr: c"Heading over to your crib now ;)",
        chat_reply_spot_cstr: c"I'm out front of Venus Fitness on South Beach — come grab me!",
    },
    // [3] Rafa — Latino, Dynamix Fitness (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0xA2A7F6AC)
    PesterProfile {
        display_name: "Rafa",
        display_name_cstr: c"Rafa",
        card_name_cstr: c"Rafa, 28",
        occupation_cstr: c"Boxing Coach  |  Dynamix Fitness",
        bio_cstr: c"Crosstown boxer with heavy hands and a soft spot for Latina trouble. Let's skip the small talk.",
        matched_cstr: c"You and Rafa matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0xA2A7_F6AC),
        portrait_tex_id: TEX_PESTER_M_RAFA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "Dynamix Fitness in Crosstown",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Que pasa mami ;) Rafa from Pester. Just wrapped sparring at Dynamix — wanna link?",
        chat_resp_cstr: c"Meet up with Rafa!",
        chat_reply_crib_cstr: c"Headed straight to your door right now ;)",
        chat_reply_spot_cstr: c"Pull up outside Dynamix Fitness in Crosstown — waiting on you.",
    },
    // [4] Darius — Black, Hip-Hop Nightlife (`a_m_x_aa_hiphop_nightlife_mixed_mid_00`, outfit 0xCEAA4480)
    PesterProfile {
        display_name: "Darius",
        display_name_cstr: c"Darius",
        card_name_cstr: c"Darius, 29",
        occupation_cstr: c"Music Producer  |  Downtown",
        bio_cstr: c"Late studio nights, fast cars, and zero drama. Swipe right if you want a real man who knows how to please you.",
        matched_cstr: c"You and Darius matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x5811_C765_9F82_FBAB, // a_m_x_aa_hiphop_nightlife_mixed_mid_00
        outfit_id: Some(0xCEAA_4480),
        portrait_tex_id: TEX_PESTER_M_DARIUS,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "Zenith Gym in Downtown Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey fine thing ;) Darius from Pester. Just left the studio Downtown — wanna chill?",
        chat_resp_cstr: c"Meet up with Darius!",
        chat_reply_crib_cstr: c"Sliding over to your place right now ;)",
        chat_reply_spot_cstr: c"Catch me right outside Zenith Gym Downtown.",
    },
    // [5] Kenji — Asian, Local Swim (`a_m_x_aa_local_swim_mixed_high_00`, outfit 0x239FC11D)
    PesterProfile {
        display_name: "Kenji",
        display_name_cstr: c"Kenji",
        card_name_cstr: c"Kenji, 26",
        occupation_cstr: c"Yacht Captain  |  Vice Beach",
        bio_cstr: c"Spent all day on the bay, now looking for somebody to spend the night with. Good vibes only.",
        matched_cstr: c"You and Kenji matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: Some(0x239F_C11D),
        portrait_tex_id: TEX_PESTER_M_KENJI,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach Promenade",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey ;) Kenji from Pester! Just docked by Ocean Beach — want to hang out?",
        chat_resp_cstr: c"Meet up with Kenji!",
        chat_reply_crib_cstr: c"Walking over to your crib now ;)",
        chat_reply_spot_cstr: c"I'm right on Ocean Beach Promenade — pull up!",
    },
    // [6] Cole — Caucasian, Local Swim Mid (`a_m_x_aa_local_swim_mixed_mid_00`, outfit 0x95D25BB2)
    PesterProfile {
        display_name: "Cole",
        display_name_cstr: c"Cole",
        card_name_cstr: c"Cole, 27",
        occupation_cstr: c"Jet Ski Guide  |  South Beach",
        bio_cstr: c"Sun, adrenaline, and zero strings attached. Tell me where to meet and I'm there.",
        matched_cstr: c"You and Cole matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x0054_1A38_2367_6E19, // a_m_x_aa_local_swim_mixed_mid_00
        outfit_id: Some(0x95D2_5BB2),
        portrait_tex_id: TEX_PESTER_M_COLE,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "Venus Fitness on South Beach",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey gorgeous ;) Cole from Pester. Off the water early — wanna meet up?",
        chat_resp_cstr: c"Meet up with Cole!",
        chat_reply_crib_cstr: c"On my way to your place right now ;)",
        chat_reply_spot_cstr: c"Come scoop me outside Venus Fitness South Beach.",
    },
    // [7] Santi — Latino, Tourist Nightlife (`a_m_x_aa_tourist_nightlife_mixed_mid_00`, outfit 0xD5933EE5)
    PesterProfile {
        display_name: "Santi",
        display_name_cstr: c"Santi",
        card_name_cstr: c"Santi, 30",
        occupation_cstr: c"Club Promoter  |  Vice Beach",
        bio_cstr: c"VIP tables all night, private afterparties till sunrise. Let's make bad decisions together.",
        matched_cstr: c"You and Santi matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x91D8_F38C_8213_4E06, // a_m_x_aa_tourist_nightlife_mixed_mid_00
        outfit_id: Some(0xD593_3EE5),
        portrait_tex_id: TEX_PESTER_M_SANTI,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym on Vice Beach",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hola linda ;) Santi from Pester. Ready to ditch the crowd and head to yours?",
        chat_resp_cstr: c"Meet up with Santi!",
        chat_reply_crib_cstr: c"Heading right over to your place now ;)",
        chat_reply_spot_cstr: c"Meet me right outside Ajax Gym on Vice Beach.",
    },
    // [8] Marcus — Black, Hip-Hop Nightlife (`a_m_x_aa_hiphop_nightlife_mixed_mid_00`, outfit 0xDCF8E11D)
    PesterProfile {
        display_name: "Marcus",
        display_name_cstr: c"Marcus",
        card_name_cstr: c"Marcus, 28",
        occupation_cstr: c"Bartender  |  Crosstown",
        bio_cstr: c"I pour stiff drinks and I don't miss. Swipe right if you want to get spoiled tonight.",
        matched_cstr: c"You and Marcus matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x5811_C765_9F82_FBAB,
        outfit_id: Some(0xDCF8_E11D),
        portrait_tex_id: TEX_PESTER_M_MARCUS,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "Dynamix Fitness in Crosstown",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"What's up beautiful ;) Marcus from Pester. Just got off shift — wanna link up?",
        chat_resp_cstr: c"Meet up with Marcus!",
        chat_reply_crib_cstr: c"On my way to your door now ;)",
        chat_reply_spot_cstr: c"Pull up outside Dynamix Fitness Crosstown.",
    },
    // [9] Nico — Caucasian/Med, Tourist Nightlife (`a_m_x_aa_tourist_nightlife_mixed_mid_00`, outfit 0xA3C15B42)
    PesterProfile {
        display_name: "Nico",
        display_name_cstr: c"Nico",
        card_name_cstr: c"Nico, 29",
        occupation_cstr: c"Model & Photographer  |  Ocean Beach",
        bio_cstr: c"In Vice City for the week and looking for a gorgeous woman to keep me busy.",
        matched_cstr: c"You and Nico matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: Some(0xA3C1_5B42),
        portrait_tex_id: TEX_PESTER_M_NICO,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "Ocean Beach Promenade",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey ;) Nico from Pester! Walking Ocean Beach right now — want to meet up?",
        chat_resp_cstr: c"Meet up with Nico!",
        chat_reply_crib_cstr: c"Heading straight to your place now ;)",
        chat_reply_spot_cstr: c"Come scoop me on Ocean Beach Promenade.",
    },
    // [10] Tariq — Middle Eastern/Tan, Activewear (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0x7C45A9E8)
    PesterProfile {
        display_name: "Tariq",
        display_name_cstr: c"Tariq",
        card_name_cstr: c"Tariq, 31",
        occupation_cstr: c"Architect  |  Downtown",
        bio_cstr: c"Work hard, lift heavy, play harder. Let's grab a drink or head straight back to your place.",
        matched_cstr: c"You and Tariq matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0x7C45_A9E8),
        portrait_tex_id: TEX_PESTER_M_TARIQ,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "Zenith Gym in Downtown Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey stunning ;) Tariq from Pester. Just wrapped up at Zenith Gym — free now?",
        chat_resp_cstr: c"Meet up with Tariq!",
        chat_reply_crib_cstr: c"Headed straight over to your place now ;)",
        chat_reply_spot_cstr: c"Pull up outside Zenith Gym Downtown — I'll step right out.",
    },
    // [11] Dylan — Caucasian, Tourist Swim (`a_m_x_aa_tourist_swim_mixed_high_00`, outfit 0x23DD344F)
    PesterProfile {
        display_name: "Dylan",
        display_name_cstr: c"Dylan",
        card_name_cstr: c"Dylan, 24",
        occupation_cstr: c"Pro Wakeboarder  |  Vice Beach",
        bio_cstr: c"Endless stamina and always down for spontaneous nights. Message me first ;)",
        matched_cstr: c"You and Dylan matched on Pester! Use the message prompt to contact him on WhatUp!",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: Some(0x23DD_344F),
        portrait_tex_id: TEX_PESTER_M_DYLAN,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "Ajax Gym on Vice Beach",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"Hey ;) Dylan from Pester! Just got off the beach — want to spend tonight together?",
        chat_resp_cstr: c"Meet up with Dylan!",
        chat_reply_crib_cstr: c"On my way to your crib right now ;)",
        chat_reply_spot_cstr: c"Come pick me up outside Ajax Gym on Vice Beach!",
    },
];

pub(crate) const PESTER_MALE_NUDE_PROFILES: [MaleNudeProfile; MALE_PROFILE_COUNT] = [
    MaleNudeProfile::tan_latino(), // [0] Mateo
    MaleNudeProfile::deep_brown(), // [1] Devon
    MaleNudeProfile::caucasian(),  // [2] Luke
    MaleNudeProfile::tan_latino(), // [3] Rafa
    MaleNudeProfile::deep_brown(), // [4] Darius
    MaleNudeProfile::fair_asian(), // [5] Kenji
    MaleNudeProfile::caucasian(),  // [6] Cole
    MaleNudeProfile::tan_latino(), // [7] Santi
    MaleNudeProfile::deep_brown(), // [8] Marcus
    MaleNudeProfile::caucasian(),  // [9] Nico
    MaleNudeProfile::tan_latino(), // [10] Tariq
    MaleNudeProfile::caucasian(),  // [11] Dylan
];
