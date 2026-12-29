//! Verified club/bar interior keys, gesture clip lists, reaction toast strings and
//! rejection-chat lines for the flirting system.

use std::ffi::CStr;

use crate::util::math::Vec3;

pub(crate) const CLUB_INTERIORS: &[(u64, &str)] = &[
    (0xA759_5277_6FFE_DEE3, "Jack of Hearts"), // Jack of Hearts live CInteriorProxy arch_key
    (0xCE36_ABD4_777C_722A, "Jack of Hearts"), // NM19_CLB_1_BESPOKE metadata hash
    (0xCB58_FA30_4711_DF48, "Delights Cabaret"), // TW10_04_STP_1_GFA_BESPOKE
    (0xB72C_8E35_42D5_07EE, "NINE1NINE"),      // DN03B_CLB_1_GFA_BESPOKE
    (0x9121_A41E_2241_A178, "The Vault"),      // DN02B_CLB_1_GFA_BESPOKE
    (0xD808_06E8_9B85_D648, "Doigt d'Or"),     // SB01_CLB_1_GFA_BESPOKE (VYB)
    (0xED8C_B42A_1496_9AC2, "Doigt d'Or"),     // SB01_CLB_1_GFB_BESPOKE (VYB)
    (0x24F6_09C7_F42C_B049, "Malibu Club"),    // INT_CLB_1_GFA_BESPOKE
    (0x5A92_3C16_08FC_EFB5, "Vice Strip Club"), // SS07_STP_1_GFA_BESPOKE
    (0xD201_E42A_94E5_651A, "The Rusty Anchor"), // KY27B_BAR_1_GFA_BESPOKE
    (0x6B62_551D_63C5_D931, "Thirty Wolf"),    // LO_LKL04_BAR_1_GFA_BESPOKE
    (0x55ED_5E7D_9440_DA6C, "Jacob's Tavern"), // NB_NRB01_BAR_1_GFA_BESPOKE
];

/// Verified Shore Club exterior/interior proximity fallback (`common.rpf@132000`).
pub(crate) const SHORE_CLUB_CENTER: Vec3 = Vec3::new(-386.07, 1044.62, 3.30);
pub(crate) const SHORE_CLUB_RADIUS_M: f32 = 32.0;

/// Verified `anim.rpf` gesture dicts & clips (all checked `ok=true` via `sixng_core::anim`).
pub(crate) const DICT_JASON_GESTURES: &str = "gameplay@gestures@amb@jason@standing";
pub(crate) const JASON_SMOOTH_CLIPS: &[&str] = &[
    "j_pos_greet_fronthigh_r_001",
    "j_pos_openarms_sidemid_lr_001",
    "j_pos_punct_frontmid_r_003",
];
pub(crate) const JASON_BOLD_CLIPS: &[&str] = &[
    "j_pos_openarms_sidemid_lr_001",
    "j_pos_nod_002",
    "j_pos_wave_frontmid_r_001",
];

pub(crate) const DICT_FEMALE_GESTURES: &str = "gameplay@gestures@amb@female@common@standing";
pub(crate) const DICT_FEMALE_DISMISS: &str =
    "gameplay@gestures@amb@female@neutral@shouter@reacts@dismissive";
pub(crate) const DICT_FEMALE_FLIRT_IDLE: &str =
    "ambient@scenarios@stand@flirty@female_a@average@idles@idle_lo";

pub(crate) const FEMALE_ACCEPT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_GESTURES, "f_pos_laugh_004"),
    (DICT_FEMALE_GESTURES, "f_pos_greet_frontmid_r_001"),
    (DICT_FEMALE_FLIRT_IDLE, "idle_b"),
    (DICT_FEMALE_GESTURES, "f_pos_laugh_frontmid_r_002"),
];
pub(crate) const FEMALE_SOFT_REJECT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_DISMISS, "dismiss_02"),
    (DICT_FEMALE_GESTURES, "f_neg_shrug_frontmid_lr_001"),
    (DICT_FEMALE_DISMISS, "dismiss_03"),
    (DICT_FEMALE_GESTURES, "f_mock_wave_fronthigh_lr_001"),
];
pub(crate) const FEMALE_HARD_REJECT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_GESTURES, "f_frust_midfing_fronthigh_r_001"),
    (DICT_FEMALE_DISMISS, "dismiss_02"),
    (DICT_FEMALE_GESTURES, "f_mock_wave_fronthigh_lr_001"),
];

pub(crate) const CLUB_ACCEPT_TOASTS: &[&str] = &[
    "She's into you — she's leaving the club with you! Take her back to your place.",
    "Smooth work! She's following you out of the club — head to your car or crib.",
    "You charmed her right off the floor — lead her outside and take her home.",
];
pub(crate) const STREET_ACCEPT_TOASTS: &[&str] = &[
    "Smooth rizz! She's coming with you — take her back to your place (or find a quiet car/wall).",
    "She's all yours — lead her to your car and head back to your crib.",
    "Clean pickup! She's following you now — GPS set to your nearest safehouse.",
];
pub(crate) const CLUB_REJECT_TOASTS: &[&str] = &[
    "\"Not tonight, honey. Save the lines for someone else.\"",
    "She rolls her eyes and waves you off across the club floor.",
    "\"Nice try, big guy. I'm not leaving the club with you.\"",
    "Rejected! She laughs you off and turns back to the music.",
];
pub(crate) const STREET_REJECT_TOASTS: &[&str] = &[
    "\"Keep walking, pal. Not interested.\"",
    "She scoffs, shakes her head, and brushes right past you.",
    "\"Seriously? Try that line on someone else.\"",
    "Curved! She waves you off and keeps moving down the block.",
];
pub(crate) const BOLD_REJECT_TOASTS: &[&str] = &[
    "\"In your dreams, creep! Get lost!\"",
    "She flips you off and walks straight away.",
    "\"Way too forward. Back off!\"",
];

pub(crate) const BOLD_NOT_YET_TOASTS: &[&str] = &[
    "\"Wow. Try that again, slower.\"",
    "\"Straight to that? You'll have to do better.\"",
];
pub(crate) const NOT_YET_TOASTS: &[&str] = &[
    "\"Cute. But it's not going to be that easy.\"",
    "\"Hm. Not sold yet. What else you got?\"",
    "\"That line? Really? Okay, talk to me.\"",
];
pub(crate) const CHAT_RIGHT_TOASTS: &[&str] = &[
    "She smiles. That landed.",
    "She laughs. Keep going.",
    "She steps a little closer.",
];
pub(crate) const CHAT_WRONG_TOASTS: &[&str] = &[
    "She looks away. Wrong move.",
    "\"Uh... okay.\" That didn't land.",
    "She checks her phone. You're losing her.",
];

/// One thing she says in the chat after a rejection. Her words hint at which reply fits.
pub(crate) struct ChatLine {
    pub(crate) her: &'static CStr,
    pub(crate) right: &'static CStr,
    pub(crate) wrong: &'static CStr,
}

pub(crate) const CHAT_LINES: &[ChatLine] = &[
    ChatLine {
        her: c"\"Let me guess, you say that to every girl out here.\"",
        right: c"\"Only the ones who'd call me out on it.\"",
        wrong: c"\"Yeah, and it usually works.\"",
    },
    ChatLine {
        her: c"\"I've had a really long day. I'm not in the mood for games.\"",
        right: c"\"Fair. Want to tell me about it?\"",
        wrong: c"\"Come on, smile a little.\"",
    },
    ChatLine {
        her: c"\"So what do you even do?\" She sounds actually curious.",
        right: c"\"Odd jobs. Nothing I'd brag about.\"",
        wrong: c"\"I'm kind of a big deal around here.\"",
    },
    ChatLine {
        her: c"\"Okay, make me laugh. You've got one shot.\"",
        right: c"\"I practiced this in the mirror. It went better there.\"",
        wrong: c"\"I'm not really the funny type.\"",
    },
    ChatLine {
        her: c"She looks you up and down. \"You always dress like that?\"",
        right: c"\"This is me making an effort.\"",
        wrong: c"\"You're one to talk.\"",
    },
    ChatLine {
        her: c"\"My friends are waiting for me, you know.\"",
        right: c"\"Then I'll be quick. One minute, and you decide.\"",
        wrong: c"\"Forget them, they can wait.\"",
    },
    ChatLine {
        her: c"\"My ex had that same confidence. Didn't end well.\"",
        right: c"\"Then let's go slow. No pressure.\"",
        wrong: c"\"Sounds like he couldn't handle you.\"",
    },
    ChatLine {
        her: c"\"I just moved here. I barely know the city.\"",
        right: c"\"What made you pick Vice City?\"",
        wrong: c"\"It's easy. Just stick with me.\"",
    },
    ChatLine {
        her: c"She tries not to smile. \"You don't give up, do you?\"",
        right: c"\"Say the word and I'm gone. But you're smiling.\"",
        wrong: c"\"Never. I always get what I want.\"",
    },
    ChatLine {
        her: c"\"I like people who do crazy stuff. You look kind of safe.\"",
        right: c"\"Give me a day and I'll ruin that opinion.\"",
        wrong: c"\"Safe is good. I'm in bed by ten.\"",
    },
    ChatLine {
        her: c"\"I hate when guys only talk about themselves.\"",
        right: c"\"Then your turn. What are you into?\"",
        wrong: c"\"Same. Like this one time, I...\"",
    },
    ChatLine {
        her: c"\"You seem nervous.\" She says it kindly.",
        right: c"\"A little. You're kind of intimidating.\"",
        wrong: c"\"Me? Nervous? Please.\"",
    },
];
