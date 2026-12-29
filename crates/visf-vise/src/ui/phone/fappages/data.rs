//! Fappages classified-ad catalog: ad roster, portrait texture hashes, client request
//! metadata and male-escort stay listings for both Lucia modes.

use super::*;

pub(crate) const AD_COUNT: usize = 10;

pub(crate) const PORTRAIT_TEXTURE_NAME_HASHES: [u32; AD_COUNT] = [
    0x9401_2B48,
    0x5718_158D,
    0x75AE_AE10,
    0xF97A_2B0F,
    0x8AE3_DDD5,
    0xF363_71BC,
    0x8C90_FFB4,
    0x069D_2D1B,
    0xC595_68C3,
    0xE28D_877E,
];

/// One verified Fappages Backpage classified ad backed by a real the Xbox title `fr1` stripper ped.
#[derive(Clone, Copy)]
pub(crate) struct FappagesAd {
    pub(crate) display_name: &'static str,
    pub(crate) display_name_cstr: &'static CStr,
    pub(crate) rate_usd: u32,
    pub(crate) model_key: u64,
    pub(crate) outfit_id: Option<u32>,
    pub(crate) portrait_tex_id: u64,
    pub(crate) badge_tex_id: u64,
    pub(crate) pickup_pos: Vec3,
    pub(crate) pickup_area_name: &'static str,
    pub(crate) nude_profile: FemaleNudeProfile,
    pub(crate) headline_cstr: &'static CStr,
    pub(crate) subtitle_cstr: &'static CStr,
    pub(crate) body_cstr: &'static CStr,
    pub(crate) chat_opening_cstr: &'static CStr,
    pub(crate) chat_resp_cstr: &'static CStr,
    pub(crate) chat_reply_crib_cstr: &'static CStr,
    pub(crate) chat_reply_club_cstr: &'static CStr,
}

impl FappagesAd {
    pub const fn name_label_hash(&self, idx: usize) -> u32 {
        TXT_AD_NAME_BASE + idx as u32
    }

    pub const fn to_companion_spec(&self, idx: usize) -> CompanionSpec {
        CompanionSpec {
            display_name: self.display_name,
            model_key: self.model_key,
            outfit_id: self.outfit_id,
            prompt_name_hash: self.name_label_hash(idx),
            pickup_pos: self.pickup_pos,
            pickup_area_name: self.pickup_area_name,
            requires_pipework: false,
            is_mandy_bootycall: false,
            rate_usd: self.rate_usd,
            nude_profile: self.nude_profile,
            male_nude_profile: None,
            is_paying_client: false,
            client_request_kind: None,
        }
    }
}

pub(crate) const FAPPAGES_ADS: [FappagesAd; AD_COUNT] = [
    // [0] SPONSORED TOP AD — Pricilla Pace (Jack of Hearts, Light Caucasian, cs_pricilla_pace)
    FappagesAd {
        display_name: "Pricilla Pace",
        display_name_cstr: c"Pricilla Pace",
        rate_usd: 300,
        model_key: 0x60C2_ED33_168C_A0AB, // cs_pricilla_pace
        outfit_id: Some(0x8E5C_B42E),      // bikini bra + g-string + thigh-high boots + fishnet
        portrait_tex_id: PORTRAIT_PRICILLA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_PRICILLA, 0, ITEM_GENITALS_LIGHT_CAU),
        headline_cstr: c"TOP EARNER!! PRICILLA PACE - 25 (Crosstown) 100% REAL PICS",
        subtitle_cstr: c"Jack of Hearts  |  $300/hr  |  Incall & Outcall  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $300] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~Hey handsome ;) It's Pricilla — #1 Top Earner at Jack of Hearts (@PriscillaKilla637). Tired of fakes & catfish? 100% REAL PICS, fishnets, thigh-highs, and zero rush.~n~~n~~y~RATES:~s~ $300 Full Hour | Outcall to your crib OR scoop me outside Jack of Hearts.~n~~n~~r~RULES:~s~ TEXT ONLY — NO BLOCKED NUMBERS, NO COPS, SERIOUS GENTLEMEN ONLY.",
        chat_opening_cstr: c"Hey handsome ;) Saw you looking at my Fappages Top Ad. Want me to pull up to your place or scoop me at Jack of Hearts?",
        chat_resp_cstr: c"Book Pricilla Pace ($300) — let's meet up!",
        chat_reply_crib_cstr: c"Mmm say less babe. Heading right over to your crib now ;)",
        chat_reply_club_cstr: c"Bet ;) Meet me outside Jack of Hearts in Crosstown — I'm ready.",
    },
    // [1] MonaLi$a (Jack of Hearts, Deep Brown/Black, cs_monalisa)
    FappagesAd {
        display_name: "MonaLi$a",
        display_name_cstr: c"MonaLi$a",
        rate_usd: 250,
        model_key: 0x79E5_A547_7516_F1E9, // cs_monalisa
        outfit_id: Some(0xCEF1_74EC),      // pasties + bustier + g-string + stockings + heels
        portrait_tex_id: PORTRAIT_MONALISA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        headline_cstr: c"MONALI$A - 26 (Crosstown) MONEY MAKER * LATE NIGHT SPECIAL",
        subtitle_cstr: c"Jack of Hearts  |  $250/hr  |  Outcall / Pickup  |  Text Only",
        body_cstr: c"~g~[BOOK NOW - $250] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~Seduction Saturdays headliner at Jack of Hearts, now taking private after-hours bookings. Thick curves, silk bustier, and VIP energy from the second I walk through your door.~n~~n~~y~DONATION:~s~ $250/hr — Cash app or bills on the nightstand.~n~~n~~r~TEXT ONLY:~s~ Don't waste my time, I don't play games.",
        chat_opening_cstr: c"Hey baby, MonaLi$a from Fappages ;) You trying to book a private session tonight?",
        chat_resp_cstr: c"Book MonaLi$a ($250) — let's meet up!",
        chat_reply_crib_cstr: c"On my way to your place right now baby. Leave the door unlocked ;)",
        chat_reply_club_cstr: c"Pull up outside Jack of Hearts and I'll hop right in ;)",
    },
    // [2] Vicki (Delights Cabaret, Tanned Caucasian, cs_vicki — live-verified genitals!)
    FappagesAd {
        display_name: "Vicki",
        display_name_cstr: c"Vicki",
        rate_usd: 200,
        model_key: 0x6307_3D1E_E4A0_783A, // cs_vicki
        outfit_id: Some(0x369F_D089),      // bikini + g-string + combat boots
        portrait_tex_id: PORTRAIT_VICKI,
        badge_tex_id: TEX_CONTACT_VICKI,
        pickup_pos: CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret in Port Gellhorn",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_VICKI, STAGE_SKIN_VICKI, ITEM_GENITALS_VICKI_TAN),
        headline_cstr: c"VICKI - 24 (Port Gellhorn) ULTIMATE EXPERIENCE!! TONIGHT ONLY",
        subtitle_cstr: c"Delights Cabaret  |  $200/hr  |  Incall & Outcall  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $200] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES LEONIDA >> ESCORTS >> PORT GELLHORN~s~~n~~n~Hey y'all, it's Vicki from Delights Cabaret (@VickiSings)! Off stage early tonight and looking for some fun. Sun-kissed tan, wild attitude, and I promise I'm way more fun off the pole than on it.~n~~n~~y~RATES:~s~ $200/hr | Happy to drive over to your place or meet outside Delights.~n~~n~~r~NO DRAMA — TEXT TO BOOK!~s~",
        chat_opening_cstr: c"Hey cutie! Vicki from Fappages / Delights Cabaret ;) Ready for the ultimate experience?",
        chat_resp_cstr: c"Book Vicki ($200) — let's meet up!",
        chat_reply_crib_cstr: c"Hell yeah! Pulling up to your crib in a minute ;)",
        chat_reply_club_cstr: c"Awesome! Come grab me right outside Delights Cabaret in Port Gellhorn.",
    },
    // [3] Lexy Campbell (Jack of Hearts, Deep Brown/Black, cs_lexy_campbell)
    FappagesAd {
        display_name: "Lexy Campbell",
        display_name_cstr: c"Lexy Campbell",
        rate_usd: 250,
        model_key: 0xEF81_C48F_4BD4_0ADD, // cs_lexy_campbell
        outfit_id: Some(0x7D45_8995),      // bikini + g-string + thigh-high boots
        portrait_tex_id: PORTRAIT_LEXI,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        headline_cstr: c"FLEXY LEXY - 23 (Crosstown) SUPER FLEXIBLE * PRIVATE SHOW",
        subtitle_cstr: c"Jack of Hearts  |  $250/hr  |  Verified Pics  |  Available Now",
        body_cstr: c"~g~[BOOK NOW - $250] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~They call me @FlexyLexy_80085 for a reason ;) Gymnastics background, thigh-high boots, and I love trying every position in the book.~n~~n~~y~RATES:~s~ $250/hr | Available NOW for outcall or Crosstown pickup.~n~~n~~r~TEXT ONLY — SERIOUS INQUIRIES ONLY!~s~",
        chat_opening_cstr: c"Heyyy ;) Lexy from Fappages! Looking for a little flexibility tonight?",
        chat_resp_cstr: c"Book Lexy Campbell ($250) — let's meet up!",
        chat_reply_crib_cstr: c"Yay! Heading straight over to your crib now babe ;)",
        chat_reply_club_cstr: c"Come scoop me outside Jack of Hearts — I'm already out front!",
    },
    // [4] Zaria "RI RI" Luckett (Jack of Hearts, Deep Brown/Black, cs_zaria_luckett)
    FappagesAd {
        display_name: "Zaria",
        display_name_cstr: c"Zaria",
        rate_usd: 225,
        model_key: 0x8382_622E_1338_4057, // cs_zaria_luckett
        outfit_id: Some(0xE3E9_9158),      // bikini + g-string + heels
        portrait_tex_id: PORTRAIT_ZARIA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        headline_cstr: c"ZARIA 'RI RI' - 24 (Crosstown) VIP PRIVATE * NO RUSH",
        subtitle_cstr: c"Jack of Hearts  |  $225/hr  |  Incall & Outcall  |  New Ad",
        body_cstr: c"~g~[BOOK NOW - $225] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~Ri Ri here — fresh off the midnight shift at Jack of Hearts and still hyped up. Clean, discreet, smells like vanilla and bad decisions.~n~~n~~y~RATES:~s~ $225/hr | Outcall to your place or pickup in Crosstown.~n~~n~~r~DISCREET GENTLEMEN ONLY — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"What's up babe, it's Ri Ri from Fappages ;) Still looking for company?",
        chat_resp_cstr: c"Book Zaria ($225) — let's meet up!",
        chat_reply_crib_cstr: c"Say no more, I'm pulling up to your crib right now ;)",
        chat_reply_club_cstr: c"Meet me right outside Jack of Hearts and let's ride.",
    },
    // [5] Vanessa (Jack of Hearts, Olive/Latina, cs_vanessa)
    FappagesAd {
        display_name: "Vanessa",
        display_name_cstr: c"Vanessa",
        rate_usd: 225,
        model_key: 0xA1CB_1F3B_6345_36DA, // cs_vanessa
        outfit_id: Some(0x1042_9C6D),      // minidress + g-string + heels
        portrait_tex_id: PORTRAIT_VANESSA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        headline_cstr: c"SPICY LATINA VANESSA - 23 (Crosstown) 100% REAL * HOT",
        subtitle_cstr: c"Jack of Hearts  |  $225/hr  |  Latina  |  Available Now",
        body_cstr: c"~g~[BOOK NOW - $225] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~Hola papi ;) Vanessa here — Vice City born and raised, tight minidress, high heels, and all natural curves. Zero attitude, 100% girlfriend vibe.~n~~n~~y~RATES:~s~ $225/hr | Text me your spot or scoop me by Jack of Hearts.~n~~n~~r~NO BLOCKED CALLS — TEXT ONLY!~s~",
        chat_opening_cstr: c"Hola papi ;) Vanessa from Fappages! Want me to come keep you warm?",
        chat_resp_cstr: c"Book Vanessa ($225) — let's meet up!",
        chat_reply_crib_cstr: c"Si papi ;) Heading straight to your place right now!",
        chat_reply_club_cstr: c"Come pick me up outside Jack of Hearts papi ;)",
    },
    // [6] Jada Watts (Jack of Hearts, Deep Brown/Black, cs_jada_watts)
    FappagesAd {
        display_name: "Jada Watts",
        display_name_cstr: c"Jada Watts",
        rate_usd: 200,
        model_key: 0xFFC7_A298_FA5E_0088, // cs_jada_watts
        outfit_id: Some(0x1E93_D4A4),      // triangle bra + swim bottom + heels
        portrait_tex_id: PORTRAIT_JADA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        headline_cstr: c"JADA WATTS - 22 (Crosstown) YOUNG & WILD * LATE NIGHT",
        subtitle_cstr: c"Jack of Hearts  |  $200/hr  |  Outcall / Pickup  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $200] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~New to Fappages! Jada from Jack of Hearts — energetic, playful, and always down for a good time after my shift.~n~~n~~y~RATES:~s~ $200/hr | Outcall right to your house or Crosstown pickup.~n~~n~~r~BE RESPECTFUL — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey! Jada from Fappages ;) You up for some late night fun?",
        chat_resp_cstr: c"Book Jada Watts ($200) — let's meet up!",
        chat_reply_crib_cstr: c"On my way over to your crib now! See you in a sec ;)",
        chat_reply_club_cstr: c"I'm right outside Jack of Hearts — come scoop me!",
    },
    // [7] Malena (Jack of Hearts — Fair/Asian stage dancer, hc_stripper_joh_head_fr1_asi_005_m)
    FappagesAd {
        display_name: "Malena",
        display_name_cstr: c"Malena",
        rate_usd: 275,
        model_key: 0x4280_DAAF_AEE2_7BD2, // JOH main stage pool (@6f87010)
        outfit_id: Some(0xF1A6_EE80),      // look#83 hc_stripper_joh_head_fr1_asi_005_m
        portrait_tex_id: PORTRAIT_MALENA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        headline_cstr: c"EXOTIC ASIAN BEAUTY MALENA - 23 (Crosstown) VIP DOLL",
        subtitle_cstr: c"Jack of Hearts  |  $275/hr  |  Petite & Sweet  |  Text Only",
        body_cstr: c"~g~[BOOK NOW - $275] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> CROSSTOWN~s~~n~~n~Silky skin, petite body, and unforgettable private dances. Off the Jack of Hearts main stage tonight for select VIP guests only.~n~~n~~y~RATES:~s~ $275/hr | Outcall or Crosstown pickup.~n~~n~~r~100% REAL — TEXT ONLY, NO GAMES.~s~",
        chat_opening_cstr: c"Hi sweetie ;) Malena from Fappages! Ready for a VIP private session?",
        chat_resp_cstr: c"Book Malena ($275) — let's meet up!",
        chat_reply_crib_cstr: c"Heading over to your place now sweetie ;)",
        chat_reply_club_cstr: c"Come pick me up outside Jack of Hearts — waiting for you!",
    },
    // [8] Nicole (Delights Cabaret — Light Caucasian stage dancer, hc_stripper_delights_head_fr1_cau_000)
    FappagesAd {
        display_name: "Nicole",
        display_name_cstr: c"Nicole",
        rate_usd: 180,
        model_key: 0x56B0_67BC_55B5_3E42, // Delights main stage pool (@70ec010)
        outfit_id: Some(0x893F_BE0E),      // look#20 hc_stripper_delights_head_fr1_cau_000
        portrait_tex_id: PORTRAIT_NICOLE,
        badge_tex_id: TEX_CONTACT_NICOLE,
        pickup_pos: CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret in Port Gellhorn",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_VICKI, 0, ITEM_GENITALS_LIGHT_CAU),
        headline_cstr: c"NICOLE - 25 (Port Gellhorn) GIRL NEXT DOOR * AFTER HOURS",
        subtitle_cstr: c"Delights Cabaret  |  $180/hr  |  Best Deal  |  Available Now",
        body_cstr: c"~g~[BOOK NOW - $180] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES LEONIDA >> ESCORTS >> PORT GELLHORN~s~~n~~n~Sweet face, naughty mind ;) Dancer at Delights Cabaret looking to unwind with a cool guy tonight. Best rates in Leonida and zero clock-watching.~n~~n~~y~RATES:~s~ $180/hr | Outcall to your crib or meet me at Delights.~n~~n~~r~TEXT ONLY — SERIOUS GUYS ONLY!~s~",
        chat_opening_cstr: c"Hey! Nicole from Fappages ;) Saw you clicked my ad — wanna hang out?",
        chat_resp_cstr: c"Book Nicole ($180) — let's meet up!",
        chat_reply_crib_cstr: c"On my way to your place now! See you in a few ;)",
        chat_reply_club_cstr: c"Come grab me outside Delights Cabaret in Port Gellhorn!",
    },
    // [9] Serena (NINE1NINE — Olive/Latina stage dancer, hc_stripper_nine1nine_head_fr1_lat_007)
    FappagesAd {
        display_name: "Serena",
        display_name_cstr: c"Serena",
        rate_usd: 350,
        model_key: 0xE40E_6405_A4E8_DE3C, // NINE1NINE Latina stage pool (@731e010)
        outfit_id: Some(0x9F7C_D4AD),      // hc_stripper_nine1nine_head_fr1_lat_007
        portrait_tex_id: PORTRAIT_SERENA,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE in Downtown Vice City",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        headline_cstr: c"NINE1NINE VIP MODEL SERENA - 24 (Downtown) LUXURY ESCORT",
        subtitle_cstr: c"NINE1NINE  |  $350/hr  |  Downtown VIP  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $350] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> ESCORTS >> DOWNTOWN~s~~n~~n~Downtown's finest from NINE1NINE. High-end Latina stunner for gentlemen who appreciate class in public and absolute filth behind closed doors.~n~~n~~y~DONATION:~s~ $350/hr | Private outcall OR Downtown pickup at NINE1NINE.~n~~n~~r~HIGH ROLLERS ONLY — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey babe ;) Serena from NINE1NINE / Fappages. Ready for a luxury night?",
        chat_resp_cstr: c"Book Serena ($350) — let's meet up!",
        chat_reply_crib_cstr: c"My driver is dropping me at your place now babe ;)",
        chat_reply_club_cstr: c"Pull up outside NINE1NINE Downtown — I'll step right out.",
    },
];

// =================================================================================================
// Lucia's 10-Man Fappages Men's Edition Roster (Real the Xbox title `mr1` Male Strippers & Club VIPs)
// =================================================================================================

// Verified stock 128×128 male `CONTACT_*` portraits in `ttdb_ui.ttpf` (`mm3_64` seed=0):
pub(crate) const TEX_MALE_MARIO: u64 = 0x8718_D2E7_FC0D_5072; // contact_andres
pub(crate) const TEX_MALE_LANCE: u64 = 0x14CE_C0E2_43D2_E6FF; // contact_kevin
pub(crate) const TEX_MALE_LUCKY: u64 = 0xD3E4_1DD5_51E7_BFAD; // contact_diego
pub(crate) const TEX_MALE_ANDRE: u64 = 0x7E42_37A6_EA01_B407; // contact_kai
pub(crate) const TEX_MALE_JOHN: u64 = 0xDF3C_A0BC_2BB4_7F9F; // contact_kyle
pub(crate) const TEX_MALE_GIORGIO: u64 = 0x5C26_749D_6E6E_4E7F; // contact_giorgio
pub(crate) const TEX_MALE_OMAR: u64 = 0x23B6_670B_CC44_84D0; // contact_karim
pub(crate) const TEX_MALE_JUICY: u64 = 0x8354_75D2_46C0_D639; // contact_jalen
pub(crate) const TEX_MALE_TIPDOLLAZ: u64 = 0x9C05_25B9_1669_3BEA; // contact_tyrone
pub(crate) const TEX_MALE_ROCCO: u64 = 0xAAE0_F496_7225_2FDD; // contact_vinny

pub(crate) const FAPPAGES_MALE_ADS: [FappagesAd; AD_COUNT] = [
    // [0] Mario — `cs_mario_the_dancer` (`mr1_lat`, 11 outfits, canonical male stripper)
    FappagesAd {
        display_name: "Mario",
        display_name_cstr: c"Mario",
        rate_usd: 250,
        model_key: 0x3197_48DE_90CE_237C, // cs_mario_the_dancer (@38af010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_MARIO,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE in Downtown Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"*** MARIO THE DANCER *** NINE1NINE HEADLINER - LATINO STUD",
        subtitle_cstr: c"NINE1NINE  |  $250/hr  |  Incall & Outcall  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $250] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> DOWNTOWN~s~~n~~n~Vice City's #1 Latino stage dancer from NINE1NINE. Private lap dances, strong hands, and all-night stamina for ladies who know what they want.~n~~n~~y~DONATION:~s~ $250/hr | Private outcall to your crib OR Downtown pickup outside NINE1NINE.~n~~n~~r~LADIES ONLY — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hola mami ;) Mario from NINE1NINE / Fappages. Want a private show tonight?",
        chat_resp_cstr: c"Book Mario ($250) — come over!",
        chat_reply_crib_cstr: c"Grabbing my jacket now mami — walking right up to your place ;)",
        chat_reply_club_cstr: c"Pull up outside NINE1NINE Downtown — I'll hop right in.",
    },
    // [1] Lance — `cs_lance_the_dancer` (`mr1_cau`, canonical male stripper)
    FappagesAd {
        display_name: "Lance",
        display_name_cstr: c"Lance",
        rate_usd: 225,
        model_key: 0x97EB_860B_08D7_BFB4, // cs_lance_the_dancer (@37b7010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_LANCE,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE in Downtown Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"LANCE - 27 (Downtown) MALE STRIPPER & PRIVATE ENTERTAINER",
        subtitle_cstr: c"NINE1NINE  |  $225/hr  |  Outcall / Pickup  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $225] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> DOWNTOWN~s~~n~~n~VIP male dancer off shift from NINE1NINE. Built, attentive, and down for private house calls anywhere in Leonida.~n~~n~~y~DONATION:~s~ $225/hr | Straight to your place OR scoop me at NINE1NINE.~n~~n~~r~SERIOUS INQUIRIES — TEXT ONLY.~s~",
        chat_opening_cstr: c"Hey gorgeous ;) Lance from Fappages. Ready to unwind after my set?",
        chat_resp_cstr: c"Book Lance ($225) — let's meet up!",
        chat_reply_crib_cstr: c"On my way to your door right now babe ;)",
        chat_reply_club_cstr: c"I'm out front of NINE1NINE — pull up whenever you're ready.",
    },
    // [2] Lucky — `cs_lucky_the_dancer` (`mr1_lat`, 5 outfits, canonical male stripper)
    FappagesAd {
        display_name: "Lucky",
        display_name_cstr: c"Lucky",
        rate_usd: 200,
        model_key: 0x67BD_B9CC_6A2F_38BD, // cs_lucky_the_dancer (@3857010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_LUCKY,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret in Port Gellhorn",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"LUCKY - 25 (Port Gellhorn) DELIGHTS MALE DANCER - NO RUSH",
        subtitle_cstr: c"Delights Cabaret  |  $200/hr  |  Incall & Outcall  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $200] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> PORT GELLHORN~s~~n~~n~They call me Lucky for a reason ;) Main-stage dancer from Delights Cabaret. Slow hands, zero rush, and guaranteed to leave you breathless.~n~~n~~y~DONATION:~s~ $200/hr | Outcall to your crib OR Delights pickup.~n~~n~~r~100% REAL — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey mamacita ;) Lucky from Delights / Fappages. Ready to get lucky?",
        chat_resp_cstr: c"Book Lucky ($200) — let's hang out!",
        chat_reply_crib_cstr: c"Heading right over to your place now ;)",
        chat_reply_club_cstr: c"Meet me outside Delights Cabaret — I'm already out front.",
    },
    // [3] Andre — `cs_hotel_playboy` (`mr1_asi`, 5 outfits)
    FappagesAd {
        display_name: "Andre",
        display_name_cstr: c"Andre",
        rate_usd: 300,
        model_key: 0x7412_52EF_7531_1613, // cs_hotel_playboy (@364b010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_ANDRE,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_SHORE_CLUB_POS,
        pickup_area_name: "Shore Club in Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"ANDRE - 28 (Shore Club) LUXURY HOTEL PLAYBOY & ESCORT",
        subtitle_cstr: c"Shore Club  |  $300/hr  |  VIP Companion  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $300] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> SHORE CLUB~s~~n~~n~Upscale Vice Beach playboy & VIP companion. Smooth talker in public, completely devoted to your pleasure in private.~n~~n~~y~DONATION:~s~ $300/hr | Private outcall OR Shore Club pickup.~n~~n~~r~DISCREET LADIES ONLY — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey beautiful ;) Andre from Shore Club / Fappages. Looking for a VIP night?",
        chat_resp_cstr: c"Book Andre ($300) — come spend the night!",
        chat_reply_crib_cstr: c"On my way to your place now — leave the door unlocked ;)",
        chat_reply_club_cstr: c"Pull up outside Shore Club — I'll step straight out.",
    },
    // [4] John — `cs_naked_john` (`mr1_cau`, built-in `0xF0B4_20A0` male genitals)
    FappagesAd {
        display_name: "John",
        display_name_cstr: c"John",
        rate_usd: 150,
        model_key: 0x2A48_446C_69F9_D5FA, // cs_naked_john (@3947010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_JOHN,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret in Port Gellhorn",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"WILD JOHN - 29 (Port Gellhorn) EXHIBITIONIST & FULL SERVICE",
        subtitle_cstr: c"Delights Cabaret  |  $150/hr  |  Outcall / Pickup  |  New Ad",
        body_cstr: c"~g~[BOOK NOW - $150] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> PORT GELLHORN~s~~n~~n~No shyness, no limits. Ready to drop everything the second I walk through your door.~n~~n~~y~DONATION:~s~ $150/hr | Direct to your crib OR Delights pickup.~n~~n~~r~TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey ;) John from Fappages. You ready for zero clothes and zero limits?",
        chat_resp_cstr: c"Book John ($150) — get over here!",
        chat_reply_crib_cstr: c"Already walking up to your place ;)",
        chat_reply_club_cstr: c"I'm waiting outside Delights Cabaret — scoop me up.",
    },
    // [5] Giorgio — `cs_giorgio_gallo` (`mr1_cau`, 22 outfits, built-in `0xF0B4_20A0` male genitals)
    FappagesAd {
        display_name: "Giorgio",
        display_name_cstr: c"Giorgio",
        rate_usd: 275,
        model_key: 0xFC9A_0835_7559_795F, // cs_giorgio_gallo (@35ce010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_GIORGIO,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_SHORE_CLUB_POS,
        pickup_area_name: "Shore Club in Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"GIORGIO - 31 (Shore Club) ITALIAN CHARMER - PASSIONATE NIGHTS",
        subtitle_cstr: c"Shore Club  |  $275/hr  |  Incall & Outcall  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $275] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> SHORE CLUB~s~~n~~n~Old-school Italian charm with a filthy streak. I love taking my time and making sure you finish first.~n~~n~~y~DONATION:~s~ $275/hr | Outcall to your place OR Shore Club pickup.~n~~n~~r~TEXT ONLY.~s~",
        chat_opening_cstr: c"Ciao bella ;) Giorgio from Fappages. Ready to be treated right?",
        chat_resp_cstr: c"Book Giorgio ($275) — come over!",
        chat_reply_crib_cstr: c"On my way to your door right now bella ;)",
        chat_reply_club_cstr: c"Waiting right outside Shore Club for you.",
    },
    // [6] Omar — `cs_omar_dawoud` (`mr1_tan`, 10 outfits, built-in `0x1D30_F999` male genitals)
    FappagesAd {
        display_name: "Omar",
        display_name_cstr: c"Omar",
        rate_usd: 240,
        model_key: 0x8137_9303_F4EC_ADD1, // cs_omar_dawoud (@39b3010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_OMAR,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE in Downtown Vice City",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"OMAR - 28 (Downtown) TALL, DARK & HANDSOME VIP ESCORT",
        subtitle_cstr: c"NINE1NINE  |  $240/hr  |  Outcall / Pickup  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $240] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> DOWNTOWN~s~~n~~n~Tall, charismatic, and always down for late-night Downtown calls. No drama, pure chemistry.~n~~n~~y~DONATION:~s~ $240/hr | Outcall to your crib OR NINE1NINE pickup.~n~~n~~r~DISCREET — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey gorgeous ;) Omar from Fappages. Free for a private night?",
        chat_resp_cstr: c"Book Omar ($240) — let's link up!",
        chat_reply_crib_cstr: c"Heading over to your crib now ;)",
        chat_reply_club_cstr: c"Come grab me outside NINE1NINE Downtown.",
    },
    // [7] Juicy — `cs_sweat_juicy` (`mr1_cau`, 5 outfits, built-in `0xF0B4_20A0` male genitals)
    FappagesAd {
        display_name: "Juicy",
        display_name_cstr: c"Juicy",
        rate_usd: 175,
        model_key: 0x866A_F8FD_D10E_B866, // cs_sweat_juicy (@3bb7010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_JUICY,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"SWEAT JUICY - 26 (Crosstown) ALL NIGHT PARTY BOY",
        subtitle_cstr: c"The Jack of Hearts  |  $175/hr  |  Outcall / Pickup  |  New Ad",
        body_cstr: c"~g~[BOOK NOW - $175] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> CROSSTOWN~s~~n~~n~High energy, zero inhibitions, and ready to go all night. Catch me outside Jack of Hearts or invite me straight to your place.~n~~n~~y~DONATION:~s~ $175/hr | Crosstown pickup OR outcall.~n~~n~~r~TEXT ONLY.~s~",
        chat_opening_cstr: c"Yo sexy ;) Juicy from Fappages. Ready to turn up tonight?",
        chat_resp_cstr: c"Book Juicy ($175) — come through!",
        chat_reply_crib_cstr: c"Pulling up to your crib right now ;)",
        chat_reply_club_cstr: c"I'm outside Jack of Hearts Crosstown — swing by.",
    },
    // [8] TipDollaz — `cs_dj_tipdollaz` (`mr1_afr`, 8 outfits)
    FappagesAd {
        display_name: "TipDollaz",
        display_name_cstr: c"TipDollaz",
        rate_usd: 325,
        model_key: 0xBB81_32D8_0F85_861B, // cs_dj_tipdollaz (@3461010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_TIPDOLLAZ,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"DJ TIPDOLLAZ - 29 (Crosstown) VIP AFTERHOURS COMPANION",
        subtitle_cstr: c"The Jack of Hearts  |  $325/hr  |  VIP Afterhours  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $325] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> CROSSTOWN~s~~n~~n~Club DJ & VIP afterhours specialist. When the booth shuts down, the real party starts at your place.~n~~n~~y~DONATION:~s~ $325/hr | Private outcall OR Jack of Hearts pickup.~n~~n~~r~VIP ONLY — TEXT TO BOOK.~s~",
        chat_opening_cstr: c"What's good shawty ;) TipDollaz from Jack of Hearts. Ready for afterhours?",
        chat_resp_cstr: c"Book TipDollaz ($325) — slide through!",
        chat_reply_crib_cstr: c"Leaving the booth now — headed straight to your crib ;)",
        chat_reply_club_cstr: c"Scoop me outside Jack of Hearts Crosstown.",
    },
    // [9] Rocco — `cs_delights_bouncer` (`mr1_cau`, 2 outfits)
    FappagesAd {
        display_name: "Rocco",
        display_name_cstr: c"Rocco",
        rate_usd: 180,
        model_key: 0x96D9_2D9F_2D39_D637, // cs_delights_bouncer (@3417010)
        outfit_id: None,
        portrait_tex_id: TEX_MALE_ROCCO,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: CLUB_DELIGHTS_POS,
        pickup_area_name: "Delights Cabaret in Port Gellhorn",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"ROCCO - 33 (Port Gellhorn) BIG CLUB BOUNCER - ROUGH & READY",
        subtitle_cstr: c"Delights Cabaret  |  $180/hr  |  Outcall / Pickup  |  Verified",
        body_cstr: c"~g~[BOOK NOW - $180] Use the booking prompt to text and book!~s~~n~~n~~b~FAPPAGES VICE CITY >> MEN >> PORT GELLHORN~s~~n~~n~6'3\" Delights Cabaret head bouncer off the clock. Strong enough to pick you up against any wall.~n~~n~~y~DONATION:~s~ $180/hr | Outcall to your crib OR Delights pickup.~n~~n~~r~TEXT TO BOOK.~s~",
        chat_opening_cstr: c"Hey ;) Rocco from Delights. Shift just ended — want some big company?",
        chat_resp_cstr: c"Book Rocco ($180) — come over!",
        chat_reply_crib_cstr: c"Headed right up to your place now ;)",
        chat_reply_club_cstr: c"I'm out front of Delights Cabaret — pull up.",
    },
];

pub(crate) const FAPPAGES_MALE_NUDE_PROFILES: [MaleNudeProfile; AD_COUNT] = [
    MaleNudeProfile::tan_latino(), // [0] Mario
    MaleNudeProfile::caucasian(),  // [1] Lance
    MaleNudeProfile::tan_latino(), // [2] Lucky
    MaleNudeProfile::fair_asian(), // [3] Andre
    MaleNudeProfile::caucasian(),  // [4] John
    MaleNudeProfile::caucasian(),  // [5] Giorgio
    MaleNudeProfile::tan_latino(), // [6] Omar
    MaleNudeProfile::caucasian(),  // [7] Juicy
    MaleNudeProfile::deep_brown(), // [8] TipDollaz
    MaleNudeProfile::caucasian(),  // [9] Rocco
];

// =================================================================================================
// Lucia's Reversed Fappages "Take Paying Clients (Earn Cash)" Feed
// Row 0 = Lucia's Own Live Incall Listing; Rows 1..9 = 9 Verified Male Clients Requesting Lucia
// =================================================================================================

pub(crate) const FAPPAGES_LUCIA_CLIENT_ADS: [FappagesAd; AD_COUNT] = [
    // [0] HERO CARD — Lucia's Own Live Fappages Incall Listing (opens native listing tier modal!)
    FappagesAd {
        display_name: "My Listing",
        display_name_cstr: c"My Listing",
        rate_usd: 0,
        model_key: 0,
        outfit_id: None,
        portrait_tex_id: TEX_CONTACT_LUCIA_AVATAR,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your Crosstown Apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"YOUR AD IS PAUSED — LUCIA'S INCALL LISTING (OFFLINE)",
        subtitle_cstr: c"PAUSED  |  Incoming Alerts Off  |  Manage Listing",
        body_cstr: c"~y~[GO ONLINE] Use the action prompt to put your ad back online!~s~~n~~n~~b~FAPPAGES VICE CITY >> MY ESCORT LISTING >> PAUSED~s~~n~~n~Your Fappages listing is currently ~r~PAUSED~s~ so you won't receive random incoming client pings. You can still browse & accept any client request below anytime, or manage your listing to go back online!",
        chat_opening_cstr: c"",
        chat_resp_cstr: c"",
        chat_reply_crib_cstr: c"",
        chat_reply_club_cstr: c"",
    },
    // [1] Mateo — Private Pole Show ($250 Std / $400 VIP)
    FappagesAd {
        display_name: "Mateo",
        display_name_cstr: c"Mateo",
        rate_usd: 250,
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: Some(0x78E3_6BA3),
        portrait_tex_id: TEX_MALE_MARIO,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"MATEO (31) — PRIVATE POLE SHOW AT YOUR APT (+$250 + TIPS)",
        subtitle_cstr: c"Request: Pole Dance  |  Pays +$250 + 3D Cash Tips  |  Ready Now",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$250 + TIPS] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> PRIVATE APARTMENT POLE SHOW~s~~n~~n~Saw your Fappages listing — heard you have a real stripper pole in your Crosstown apartment. Bringing a stack of singles to throw while you work the pole, plus $250 cash for the show (and $250 extra if you're down for VIP after).",
        chat_opening_cstr: c"Hey Lucia ;) Saw your Fappages ad! Can I come over for a private pole show? Got $250 cash + a stack of tips.",
        chat_resp_cstr: c"Accept Mateo (+$250 + Tips) — Come to my apartment",
        chat_reply_crib_cstr: c"Bet ;) Walking up to your apartment door right now — get the pole ready!",
        chat_reply_club_cstr: c"Say less ;) Head back to your Crosstown apartment and I'll meet you at the door!",
    },
    // [2] Devon — Private Couch Lap Dance ($300 Std / $475 VIP)
    FappagesAd {
        display_name: "Devon",
        display_name_cstr: c"Devon",
        rate_usd: 300,
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0x1F9D_7095),
        portrait_tex_id: TEX_MALE_JUICY,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"DEVON (29) — PRIVATE COUCH LAP DANCE (+$300 + UPSELL)",
        subtitle_cstr: c"Request: Lap Dance  |  Pays +$300 (+$250 VIP Upsell)  |  Verified",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$300] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> PRIVATE APARTMENT LAP DANCE~s~~n~~n~Just got off a long shift in Vice City and don't feel like dealing with crowded clubs. Looking for a private 1-on-1 couch lap dance at your place — $300 cash in hand, and I'll drop another $250 if you want to upgrade to a full VIP session.",
        chat_opening_cstr: c"Hey gorgeous ;) Saw your Fappages listing. Down to give me a private couch lap dance at your place for $300?",
        chat_resp_cstr: c"Accept Devon (+$300) — Come to my apartment",
        chat_reply_crib_cstr: c"Omw up to your apartment right now with the cash ;)",
        chat_reply_club_cstr: c"Sounds good ;) Head home to your apartment and I'll pull right up.",
    },
    // [3] Andre — Full VIP Incall ($450 Std / $750 VIP)
    FappagesAd {
        display_name: "Andre",
        display_name_cstr: c"Andre",
        rate_usd: 450,
        model_key: 0x7412_52EF_7531_1613,
        outfit_id: None,
        portrait_tex_id: TEX_MALE_ANDRE,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"ANDRE (28) — HIGH-ROLLER FULL VIP INCALL (+$450 CASH)",
        subtitle_cstr: c"Request: Full VIP  |  Pays +$450 Cash  |  Discreet & Generous",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$450] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> FULL VIP APARTMENT INCALL~s~~n~~n~In town from Vice Beach looking for a discreet full-service VIP visit at your apartment. Clean, respectful, and paying $450 cash straight up (plus extra tips if you want to warm up on the pole first).",
        chat_opening_cstr: c"Hey Lucia ;) Andre from Fappages. Free for a discreet Full VIP incall at your apartment? Paying $450 cash.",
        chat_resp_cstr: c"Accept Andre (+$450) — Come to my apartment",
        chat_reply_crib_cstr: c"Perfect ;) Heading straight up to your door now.",
        chat_reply_club_cstr: c"Great — head back to your apartment and I'll meet you right there.",
    },
    // [4] Luke — Private Pole Show ($275 Std / $425 VIP)
    FappagesAd {
        display_name: "Luke",
        display_name_cstr: c"Luke",
        rate_usd: 275,
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: Some(0xF5A1_57D8),
        portrait_tex_id: TEX_MALE_JOHN,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"LUKE (33) — STRIP SHOW & MAKE IT RAIN (+$275 + TIPS)",
        subtitle_cstr: c"Request: Pole Dance  |  Pays +$275 + 3D Cash Tips  |  Verified",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$275 + TIPS] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> PRIVATE APARTMENT POLE SHOW~s~~n~~n~Saw your Fappages profile and had to hit you up. Want a private strip & pole show right in your living room — I'm bringing cash to throw while you strip down, plus $275 for the booking.",
        chat_opening_cstr: c"Hey ;) Luke from Fappages! Any chance you're free for a private pole & strip show at your apartment? $275 + tips.",
        chat_resp_cstr: c"Accept Luke (+$275 + Tips) — Come to my apartment",
        chat_reply_crib_cstr: c"Awesome! Coming straight up to your door now ;)",
        chat_reply_club_cstr: c"Bet! Head to your apartment and I'll meet you right outside.",
    },
    // [5] Giorgio — Full VIP Incall ($425 Std / $700 VIP) — `cs_giorgio_gallo` (verified `mr1_cau`)
    FappagesAd {
        display_name: "Giorgio",
        display_name_cstr: c"Giorgio",
        rate_usd: 425,
        model_key: 0xFC9A_0835_7559_795F, // cs_giorgio_gallo
        outfit_id: None,
        portrait_tex_id: TEX_MALE_GIORGIO,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"GIORGIO (36) — LUXURY VIP BOOKING (+$425 CASH)",
        subtitle_cstr: c"Request: Full VIP  |  Pays +$425 Cash  |  Repeat Spender",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$425] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> FULL VIP APARTMENT INCALL~s~~n~~n~Vice Beach importer looking for a full private hour at your place — bedroom, couch, or kitchen counter, your call. $425 crisp bills waiting for you.",
        chat_opening_cstr: c"Ciao bella ;) Giorgio from Fappages. Can I book a full private VIP hour at your apartment? $425 cash.",
        chat_resp_cstr: c"Accept Giorgio (+$425) — Come to my apartment",
        chat_reply_crib_cstr: c"Magnifico ;) Stepping right up to your apartment now.",
        chat_reply_club_cstr: c"Perfetto — head back to your apartment and I'll see you at the entrance.",
    },
    // [6] Omar — Private Couch Lap Dance ($325 Std / $500 VIP) — `cs_omar_dawoud` (verified `mr1_tan`)
    FappagesAd {
        display_name: "Omar",
        display_name_cstr: c"Omar",
        rate_usd: 325,
        model_key: 0x8137_9303_F4EC_ADD1, // cs_omar_dawoud
        outfit_id: None,
        portrait_tex_id: TEX_MALE_OMAR,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"OMAR (34) — YACHT OWNER LAP DANCE (+$325 + VIP UPSELL)",
        subtitle_cstr: c"Request: Lap Dance  |  Pays +$325 (+$250 VIP Upsell)  |  Verified",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$325] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> PRIVATE APARTMENT LAP DANCE~s~~n~~n~Just docked at Bayside Marina and saw your ad. Want a private VIP lap dance on your apartment couch — $325 cash upfront, and I'm more than happy to pay an extra $250 if things go further.",
        chat_opening_cstr: c"Hey habibi ;) Omar from Fappages. Free for a private lap dance at your apartment? Paying $325 cash.",
        chat_resp_cstr: c"Accept Omar (+$325) — Come to my apartment",
        chat_reply_crib_cstr: c"On my way right up to your place now ;)",
        chat_reply_club_cstr: c"Deal — head home to your apartment and I'll be right there.",
    },
    // [7] TipDollaz — Private Pole Show ($300 Std / $450 VIP)
    FappagesAd {
        display_name: "TipDollaz",
        display_name_cstr: c"TipDollaz",
        rate_usd: 300,
        model_key: 0xBB81_32D8_0F85_861B,
        outfit_id: None,
        portrait_tex_id: TEX_MALE_TIPDOLLAZ,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"TIPDOLLAZ (30) — BIG TIPPER POLE SHOW (+$300 + HEAVY TIPS)",
        subtitle_cstr: c"Request: Pole Dance  |  Pays +$300 + Heavy 3D Tips  |  VIP DJ",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$300 + TIPS] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> PRIVATE APARTMENT POLE SHOW~s~~n~~n~They don't call me TipDollaz for nothing. Saw you dancing at Jack of Hearts and found your Fappages ad — let me come watch you work your apartment pole and make it rain all over your floor. $300 + nonstop cash tips.",
        chat_opening_cstr: c"Yooo Lucia ;) TipDollaz from Fappages! Let me come make it rain at your apartment pole — $300 + heavy tips.",
        chat_resp_cstr: c"Accept TipDollaz (+$300 + Tips) — Come to my apartment",
        chat_reply_crib_cstr: c"Pulling up to your apartment right now with a fresh band ;)",
        chat_reply_club_cstr: c"Aight bet — head back to your apartment and I'm pulling up.",
    },
    // [8] Rafa — Full VIP Incall ($400 Std / $650 VIP)
    FappagesAd {
        display_name: "Rafa",
        display_name_cstr: c"Rafa",
        rate_usd: 400,
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0xA2A7_F6AC),
        portrait_tex_id: TEX_MALE_LUCKY,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"RAFA (27) — LATE NIGHT FULL VIP INCALL (+$400 CASH)",
        subtitle_cstr: c"Request: Full VIP  |  Pays +$400 Cash  |  Ready Now",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$400] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> FULL VIP APARTMENT INCALL~s~~n~~n~Saw your listing on Fappages and I'm right in the neighborhood. Ready to come over for a full VIP bedroom or couch session — $400 cash ready right now.",
        chat_opening_cstr: c"Hey mami ;) Rafa from Fappages. Can I slide through to your apartment for a full VIP session? Got $400 cash.",
        chat_resp_cstr: c"Accept Rafa (+$400) — Come to my apartment",
        chat_reply_crib_cstr: c"Say less mami — walking right up to your apartment now ;)",
        chat_reply_club_cstr: c"Bet — head back to your apartment and I'll meet you at the door.",
    },
    // [9] Nico — Private Couch Lap Dance ($275 Std / $450 VIP)
    FappagesAd {
        display_name: "Nico",
        display_name_cstr: c"Nico",
        rate_usd: 275,
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: Some(0xA3C1_5B42),
        portrait_tex_id: TEX_MALE_LANCE,
        badge_tex_id: TEX_APP_ICON_DATING_SMALL,
        pickup_pos: LUCIA_APARTMENT_POS,
        pickup_area_name: "your apartment",
        nude_profile: FemaleNudeProfile::lucia_default(),
        headline_cstr: c"NICO (26) — PRIVATE APARTMENT LAP DANCE (+$275 + UPSELL)",
        subtitle_cstr: c"Request: Lap Dance  |  Pays +$275 (+$250 VIP Upsell)  |  Verified",
        body_cstr: c"~g~[ACCEPT CLIENT — EARN +$275] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~INCOMING REQUEST >> PRIVATE APARTMENT LAP DANCE~s~~n~~n~First time booking through Fappages — looking for a chill private lap dance on your couch ($275 cash), and definitely open to upgrading to a full VIP session (+$250) once we get warmed up.",
        chat_opening_cstr: c"Hey Lucia ;) Nico from Fappages. Can I come over for a private lap dance at your place? Got $275 cash.",
        chat_resp_cstr: c"Accept Nico (+$275) — Come to my apartment",
        chat_reply_crib_cstr: c"Awesome, heading straight up to your apartment now ;)",
        chat_reply_club_cstr: c"Cool! Head to your apartment and I'll meet you right outside.",
    },
];

pub(crate) const FAPPAGES_LUCIA_CLIENT_PROFILES: [MaleNudeProfile; AD_COUNT] = [
    MaleNudeProfile::tan_latino(), // [0] Hero card (unused)
    MaleNudeProfile::tan_latino(), // [1] Mateo
    MaleNudeProfile::deep_brown(), // [2] Devon
    MaleNudeProfile::fair_asian(), // [3] Andre
    MaleNudeProfile::caucasian(),  // [4] Luke
    MaleNudeProfile::caucasian(),  // [5] Giorgio
    MaleNudeProfile::tan_latino(), // [6] Omar
    MaleNudeProfile::deep_brown(), // [7] TipDollaz
    MaleNudeProfile::tan_latino(), // [8] Rafa
    MaleNudeProfile::caucasian(),  // [9] Nico
];

pub(crate) const FAPPAGES_LUCIA_CLIENT_KINDS: [ClientRequestKind; AD_COUNT] = [
    ClientRequestKind::PoleShow, // [0] Hero card (unused)
    ClientRequestKind::PoleShow, // [1] Mateo
    ClientRequestKind::LapDance, // [2] Devon
    ClientRequestKind::FullVip,  // [3] Andre
    ClientRequestKind::PoleShow, // [4] Luke
    ClientRequestKind::FullVip,  // [5] Giorgio
    ClientRequestKind::LapDance, // [6] Omar
    ClientRequestKind::PoleShow, // [7] TipDollaz
    ClientRequestKind::FullVip,  // [8] Rafa
    ClientRequestKind::LapDance, // [9] Nico
];

pub(crate) const FAPPAGES_LUCIA_CLIENT_VIP_RATES: [u32; AD_COUNT] = [
    0,   // [0] Hero card
    400, // [1] Mateo
    475, // [2] Devon
    750, // [3] Andre
    425, // [4] Luke
    700, // [5] Giorgio
    500, // [6] Omar
    450, // [7] TipDollaz
    650, // [8] Rafa
    450, // [9] Nico
];
