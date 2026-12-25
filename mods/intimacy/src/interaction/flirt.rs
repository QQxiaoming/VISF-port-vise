//! Native in-game Club & Street Flirting ("Rizz") System for Jason.
//!
//! 100% native in-game integration (Keyboard+Mouse & Controller):
//! - Resolves the live adult female `CPed` selected by the title's native player-interaction target
//!   system, so no prompt appears merely from proximity or facing alone.
//! - Displays the game's native bottom-right `CUiPrompt` (`"Flirt"` / `"Flirt (Club)"`) via `prompt.rs`.
//! - Opens the VISE 3-choice alert page (`native_ui.rs`):
//!   - **Smooth Line** (higher acceptance odds)
//!   - **Bold Invite Home** (riskier, harsher rejection if declined)
//!   - **Walk Away**
//! - Plays verified native in-game `anim.rpf` gestures (`gameplay@gestures@amb@jason@standing`,
//!   `gameplay@gestures@amb@female@common@standing`, `ambient@scenarios@stand@flirty@female_a@...`,
//!   `gameplay@gestures@amb@female@neutral@shouter@reacts@dismissive`) and verified `audio.rpf`
//!   `Schema 18` ambient speech (`GREET_FRIENDLY`, `GET_LOST`, `GENERIC_CURSE_HIGH`, `GENERIC_SHOCKED`).
//! - **On Acceptance**: hands the live woman's `CPed*` directly to `bootycall::request_adopt_live_companion`
//!   with despawn protection + auto-detected skin-tone `FemaleNudeProfile` (613-head lookup table),
//!   so she leaves the club / street with Jason, boards his car natively, GPS-routes to his nearest
//!   safehouse, and works with all VISF crib/furniture/car/wall intimacy scenes!
//! - **On Rejection**: she isn't sold yet, so a short chat opens (`Chat`): each round she says something
//!   and Jason picks one of two replies. Reading her right raises her interest, reading her wrong lowers
//!   it; full interest is a yes, none left is a final no.
//! - **On a final no (or when Jason leaves the chat)**: dismissive gesture + rejection speech line, her
//!   `entity_handle` goes on a 3-minute cooldown so she cannot be spammed, and she walks off.

use std::ffi::CStr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use crate::audio::{CTX_GENERIC_CURSE_HIGH, CTX_GENERIC_SHOCKED, CTX_GET_LOST, CTX_GREET_FRIENDLY};
use crate::math::{Vec3, joaat32};
use crate::native_ui::FlirtApproach;
use crate::rva::{
    ActiveProtagonist, DEFAULT_NAVMESH_FINAL_HEADING, clear_ped_tasks_real_locked,
    does_anim_dict_exist_locked, entity_handle, entity_world_pos, entity_yaw, for_each_live_ped,
    freeze_entity_locked, get_anim_clip_locked, get_interior_at_coords, has_anim_dict_loaded_locked,
    interior_proxy_info, is_cellphone_active, is_jason_ped, is_lucia_ped, is_mandy_ped,
    is_on_mission, is_ped_dead_or_dying, is_ped_female_human, is_ped_live, is_ped_male_human,
    local_player_ped, ped_current_vehicle, request_anim_dict_locked,
    set_ped_blocking_non_temp_events_locked, task_follow_nav_mesh_to_coord_locked,
    task_scripted_anim_locked, task_turn_ped_to_face_entity_locked, task_wander_standard_locked,
};

// ============================================================================
// Verified the Xbox title Club & Bar `CInteriorProxy` Archetype Keys (`levels.rpf` / `common.rpf`)
// ============================================================================

const CLUB_INTERIORS: &[(u64, &str)] = &[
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
const SHORE_CLUB_CENTER: Vec3 = Vec3::new(-386.07, 1044.62, 3.30);
const SHORE_CLUB_RADIUS_M: f32 = 32.0;

/// Verified `anim.rpf` gesture dicts & clips (all checked `ok=true` via `sixng_core::anim`).
const DICT_JASON_GESTURES: &str = "gameplay@gestures@amb@jason@standing";
const JASON_SMOOTH_CLIPS: &[&str] = &[
    "j_pos_greet_fronthigh_r_001",
    "j_pos_openarms_sidemid_lr_001",
    "j_pos_punct_frontmid_r_003",
];
const JASON_BOLD_CLIPS: &[&str] = &[
    "j_pos_openarms_sidemid_lr_001",
    "j_pos_nod_002",
    "j_pos_wave_frontmid_r_001",
];

const DICT_FEMALE_GESTURES: &str = "gameplay@gestures@amb@female@common@standing";
const DICT_FEMALE_DISMISS: &str = "gameplay@gestures@amb@female@neutral@shouter@reacts@dismissive";
const DICT_FEMALE_FLIRT_IDLE: &str =
    "ambient@scenarios@stand@flirty@female_a@average@idles@idle_lo";

const FEMALE_ACCEPT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_GESTURES, "f_pos_laugh_004"),
    (DICT_FEMALE_GESTURES, "f_pos_greet_frontmid_r_001"),
    (DICT_FEMALE_FLIRT_IDLE, "idle_b"),
    (DICT_FEMALE_GESTURES, "f_pos_laugh_frontmid_r_002"),
];
const FEMALE_SOFT_REJECT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_DISMISS, "dismiss_02"),
    (DICT_FEMALE_GESTURES, "f_neg_shrug_frontmid_lr_001"),
    (DICT_FEMALE_DISMISS, "dismiss_03"),
    (DICT_FEMALE_GESTURES, "f_mock_wave_fronthigh_lr_001"),
];
const FEMALE_HARD_REJECT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_GESTURES, "f_frust_midfing_fronthigh_r_001"),
    (DICT_FEMALE_DISMISS, "dismiss_02"),
    (DICT_FEMALE_GESTURES, "f_mock_wave_fronthigh_lr_001"),
];

const CLUB_ACCEPT_TOASTS: &[&str] = &[
    "She's into you — she's leaving the club with you! Take her back to your place.",
    "Smooth work! She's following you out of the club — head to your car or crib.",
    "You charmed her right off the floor — lead her outside and take her home.",
];
const STREET_ACCEPT_TOASTS: &[&str] = &[
    "Smooth rizz! She's coming with you — take her back to your place (or find a quiet car/wall).",
    "She's all yours — lead her to your car and head back to your crib.",
    "Clean pickup! She's following you now — GPS set to your nearest safehouse.",
];
const CLUB_REJECT_TOASTS: &[&str] = &[
    "\"Not tonight, honey. Save the lines for someone else.\"",
    "She rolls her eyes and waves you off across the club floor.",
    "\"Nice try, big guy. I'm not leaving the club with you.\"",
    "Rejected! She laughs you off and turns back to the music.",
];
const STREET_REJECT_TOASTS: &[&str] = &[
    "\"Keep walking, pal. Not interested.\"",
    "She scoffs, shakes her head, and brushes right past you.",
    "\"Seriously? Try that line on someone else.\"",
    "Curved! She waves you off and keeps moving down the block.",
];
const BOLD_REJECT_TOASTS: &[&str] = &[
    "\"In your dreams, creep! Get lost!\"",
    "She flips you off and walks straight away.",
    "\"Way too forward. Back off!\"",
];

const BOLD_NOT_YET_TOASTS: &[&str] = &[
    "\"Wow. Try that again, slower.\"",
    "\"Straight to that? You'll have to do better.\"",
];
const NOT_YET_TOASTS: &[&str] = &[
    "\"Cute. But it's not going to be that easy.\"",
    "\"Hm. Not sold yet. What else you got?\"",
    "\"That line? Really? Okay, talk to me.\"",
];
const CHAT_RIGHT_TOASTS: &[&str] = &[
    "She smiles. That landed.",
    "She laughs. Keep going.",
    "She steps a little closer.",
];
const CHAT_WRONG_TOASTS: &[&str] = &[
    "She looks away. Wrong move.",
    "\"Uh... okay.\" That didn't land.",
    "She checks her phone. You're losing her.",
];

/// One thing she says in the chat after a rejection. Her words hint at which reply fits.
struct ChatLine {
    her: &'static CStr,
    right: &'static CStr,
    wrong: &'static CStr,
}

const CHAT_LINES: &[ChatLine] = &[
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

/// Interest she needs for a yes; at 0 it's a final no.
const CHAT_INTEREST_GOAL: u8 = 4;
const CHAT_REFACE_MS: u64 = 1_500;

/// Opt-in ambient NPC approaches (mirrors upstream VISF v0.1.29-wip).
const AMBIENT_APPROACH_ABORT_DIST_M: f32 = 25.0;
const AMBIENT_APPROACH_TIMEOUT_MS: u64 = 12_000;
const AMBIENT_ACCEPT_BONUS_PCT: u32 = 15;

pub(super) fn is_flirt_target(flirter: ActiveProtagonist, ped: usize) -> bool {
    match flirter {
        ActiveProtagonist::Jason => {
            is_ped_female_human(ped) && !is_lucia_ped(ped) && !is_mandy_ped(ped)
        }
        ActiveProtagonist::Lucia => is_ped_male_human(ped) && !is_jason_ped(ped),
    }
}

const FLIRT_MAX_DIST_M: f32 = 3.2;
const FLIRT_MAX_DZ_M: f32 = 1.8;
const FLIRT_MIN_FACING_DOT: f32 = 0.35;
const FLIRT_COLD_START_GRACE_MS: u64 = 5_000;
const FLIRT_ABORT_DIST_M: f32 = 6.5;
/// No wait: Jason can try the same woman again right after a no.
const REJECT_COOLDOWN_MS: u64 = 0;
/// She is held in place once she has had this long to turn to Jason.
const HOLD_AFTER_MS: u64 = 1_200;
const REACTION_ACCEPT_DURATION_MS: u64 = 3_200;
/// When her photo is taken after she says yes: she stands still, turned to Jason, by then.
const PHOTO_AT_MS: u64 = 900;
/// Her happy gesture waits until the photo is done.
const ACCEPT_ANIM_AT_MS: u64 = 2_100;
const REACTION_REJECT_DURATION_MS: u64 = 2_400;
const SCAN_INTERVAL_MS: u64 = 180;

// ============================================================================
// Settings & Difficulty Presets (Pause Menu)
// ============================================================================

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlirtDifficulty {
    /// ~40% average rejection in clubs, ~50% average rejection on streets.
    Normal = 0,
    /// ~20% average rejection in clubs, ~25% average rejection on streets.
    Easy = 1,
    /// ~60% average rejection in clubs, ~70% average rejection on streets.
    Hard = 2,
    /// 0% rejection everywhere (always accepts).
    AlwaysYes = 3,
}

fn should_retain_visible_candidate(
    target_lock_held: bool,
    prompt_visible: bool,
    candidate_live: bool,
    candidate_dying: bool,
    candidate_in_range: bool,
    missing_ms: u64,
) -> bool {
    prompt_visible
        && candidate_live
        && !candidate_dying
        && candidate_in_range
        && (target_lock_held || missing_ms <= 750)
}

impl FlirtDifficulty {
    pub fn from_idx(idx: usize) -> Self {
        match idx {
            1 => Self::Easy,
            2 => Self::Hard,
            3 => Self::AlwaysYes,
            _ => Self::Normal,
        }
    }

    pub const fn labels() -> &'static [&'static str] {
        &[
            "Normal (40% Club / 50% Street Reject)",
            "Easy (20% Club / 25% Street Reject)",
            "Hard (60% Club / 70% Street Reject)",
            "Always Yes (0% Rejection)",
        ]
    }
}

static FLIRT_ENABLED: AtomicBool = AtomicBool::new(true);
static FLIRT_DIFFICULTY: AtomicU8 = AtomicU8::new(FlirtDifficulty::Normal as u8);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static LAST_PUMP_MS: AtomicU64 = AtomicU64::new(0);
static LAST_TARGET_DIAG_MS: AtomicU64 = AtomicU64::new(0);


pub fn is_enabled() -> bool {
    FLIRT_ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    FLIRT_ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("flirt toggle disabled");
    }
}

pub fn difficulty_idx() -> usize {
    FLIRT_DIFFICULTY.load(Ordering::Relaxed) as usize
}

pub fn set_difficulty_idx(idx: usize) {
    FLIRT_DIFFICULTY.store(FlirtDifficulty::from_idx(idx) as u8, Ordering::Relaxed);
}

#[inline]
pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

/// Pure helper returning the club/bar venue name if `arch_key` is a verified club/bar MLO.
pub fn club_name_for_arch_key(arch_key: u64) -> Option<&'static str> {
    if arch_key == 0 {
        return None;
    }
    CLUB_INTERIORS
        .iter()
        .find_map(|&(k, name)| (k == arch_key).then_some(name))
}

/// Live club context check: returns `Some(venue_name)` inside any verified club/bar interior
/// (or inside Shore Club proximity), or `None` on Vice City streets.
pub fn detect_club_context(pos: Vec3) -> Option<&'static str> {
    let h = get_interior_at_coords(pos);
    if h > 0 {
        if let Some((arch_key, _, _)) = interior_proxy_info(h) {
            if let Some(name) = club_name_for_arch_key(arch_key) {
                return Some(name);
            }
        }
    }
    if pos.dist_2d(SHORE_CLUB_CENTER) <= SHORE_CLUB_RADIUS_M
        && (pos.z - SHORE_CLUB_CENTER.z).abs() <= 10.0
    {
        return Some("Shore Club");
    }
    None
}

/// Pure helper returning acceptance probability in `0..=100` for `(difficulty, is_club, approach)`.
pub fn acceptance_chance_pct(diff: FlirtDifficulty, is_club: bool, approach: FlirtApproach) -> u32 {
    if approach == FlirtApproach::WalkAway {
        return 0;
    }
    match (diff, is_club, approach) {
        (FlirtDifficulty::AlwaysYes, _, _) => 100,
        (FlirtDifficulty::Normal, true, FlirtApproach::Smooth) => 68,
        (FlirtDifficulty::Normal, true, FlirtApproach::Bold) => 52,
        (FlirtDifficulty::Normal, false, FlirtApproach::Smooth) => 56,
        (FlirtDifficulty::Normal, false, FlirtApproach::Bold) => 42,
        (FlirtDifficulty::Easy, true, FlirtApproach::Smooth) => 86,
        (FlirtDifficulty::Easy, true, FlirtApproach::Bold) => 74,
        (FlirtDifficulty::Easy, false, FlirtApproach::Smooth) => 80,
        (FlirtDifficulty::Easy, false, FlirtApproach::Bold) => 66,
        (FlirtDifficulty::Hard, true, FlirtApproach::Smooth) => 46,
        (FlirtDifficulty::Hard, true, FlirtApproach::Bold) => 32,
        (FlirtDifficulty::Hard, false, FlirtApproach::Smooth) => 36,
        (FlirtDifficulty::Hard, false, FlirtApproach::Bold) => 22,
        (_, _, FlirtApproach::WalkAway) => 0,
    }
}

fn effective_acceptance_chance_pct(
    diff: FlirtDifficulty,
    is_club: bool,
    approach: FlirtApproach,
    initiated_by_her: bool,
) -> u32 {
    let base = acceptance_chance_pct(diff, is_club, approach);
    if is_club && initiated_by_her && approach != FlirtApproach::WalkAway {
        (base + AMBIENT_ACCEPT_BONUS_PCT).min(100)
    } else {
        base
    }
}

/// Pure deterministic mixer producing `0..100` from live session entropy (`now_ms`, `handle`, `salt`).
#[inline]
pub(crate) fn roll_0_99(now_ms: u64, handle: u32, salt: u64) -> u32 {
    let mut x = now_ms
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((handle as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(salt.wrapping_mul(0x94D0_49BB_1331_11EB));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x % 100) as u32
}

// ============================================================================
// Runtime State Machine
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct PendingAnim {
    ped: usize,
    dict: &'static str,
    clip: &'static str,
    dict_hash: u32,
    clip_hash: u32,
    requested: bool,
    dispatched: bool,
    attempts: u8,
}

impl PendingAnim {
    fn new(ped: usize, dict: &'static str, clip: &'static str) -> Self {
        Self {
            ped,
            dict,
            clip,
            dict_hash: joaat32(dict),
            clip_hash: joaat32(clip),
            requested: false,
            dispatched: false,
            attempts: 18,
        }
    }
}

/// Jason winning her over after she said no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chat {
    interest: u8,
    /// Bit per `CHAT_LINES` entry already used, so she never repeats herself.
    used: u32,
    line: usize,
    /// Which button holds the fitting reply this round.
    right_is_accept: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChatResult {
    Continue,
    Won,
    Lost,
}

impl Chat {
    fn new(diff: FlirtDifficulty, opener: FlirtApproach) -> Self {
        let interest = if opener == FlirtApproach::Bold || diff == FlirtDifficulty::Hard {
            1
        } else {
            2
        };
        Self {
            interest,
            used: 0,
            line: 0,
            right_is_accept: true,
        }
    }

    /// Picks her next line. `false` when she has nothing left to say.
    fn next_round(&mut self, roll: u32) -> bool {
        let left: Vec<usize> = (0..CHAT_LINES.len())
            .filter(|&i| self.used & (1 << i) == 0)
            .collect();
        if left.is_empty() {
            return false;
        }
        self.line = left[(roll / 2) as usize % left.len()];
        self.used |= 1 << self.line;
        self.right_is_accept = roll % 2 == 0;
        true
    }

    fn answer(&mut self, approach: FlirtApproach) -> (bool, ChatResult) {
        let right = (approach == FlirtApproach::Smooth) == self.right_is_accept;
        self.interest = if right {
            self.interest.saturating_add(1)
        } else {
            self.interest.saturating_sub(1)
        };
        let result = match self.interest {
            0 => ChatResult::Lost,
            CHAT_INTEREST_GOAL.. => ChatResult::Won,
            _ => ChatResult::Continue,
        };
        (right, result)
    }

    fn title(&self) -> &'static CStr {
        match self.interest {
            0 | 1 => c"INTEREST 1 / 4",
            2 => c"INTEREST 2 / 4",
            _ => c"INTEREST 3 / 4",
        }
    }

    fn open(&self) {
        let l = &CHAT_LINES[self.line];
        let (accept, option) = if self.right_is_accept {
            (l.right, l.wrong)
        } else {
            (l.wrong, l.right)
        };
        crate::native_ui::open_flirt_chat_modal(self.title(), l.her, accept, option);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlirtPhase {
    Idle,
    /// Opt-in ambient club approach: she is walking over to Jason.
    Approaching { started_ms: u64 },
    /// VISE 3-choice alert page is open while Jason & the woman face each other.
    Choosing {
        started_ms: u64,
    },
    /// Reaction animation + native speech playing; transitions to `bootycall` adoption or walk-away.
    Reacting {
        accepted: bool,
        started_ms: u64,
    },
}

pub(crate) struct CooldownList {
    entries: Vec<(u32, u64)>, // (entity_handle, expires_at_ms)
}

impl CooldownList {
    pub(crate) const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub(crate) fn is_cooled_down(&mut self, handle: u32, now_ms: u64) -> bool {
        self.entries.retain(|&(_, exp)| exp > now_ms);
        self.entries.iter().any(|&(h, _)| h == handle)
    }

    pub(crate) fn record(&mut self, handle: u32, now_ms: u64) {
        self.record_for(handle, now_ms, REJECT_COOLDOWN_MS);
    }

    /// Records a handle with an explicit TTL (used by ambient scheduling, whose cooldown
    /// is independent of the manual flirt "try again right after a no" policy).
    pub(crate) fn record_for(&mut self, handle: u32, now_ms: u64, ttl_ms: u64) {
        self.entries.retain(|&(h, exp)| h != handle && exp > now_ms);
        if self.entries.len() >= 32 {
            self.entries.remove(0);
        }
        self.entries
            .push((handle, now_ms.saturating_add(ttl_ms)));
    }
}

struct FlirtState {
    phase: FlirtPhase,
    candidate_ped: usize,
    candidate_handle: u32,
    candidate_club: Option<&'static str>,
    target_ped: usize,
    target_handle: u32,
    target_club: Option<&'static str>,
    prompt_visible: bool,
    pending_start_flirt: bool,
    pending_approach: Option<FlirtApproach>,
    pending_abort: bool,
    last_scan_ms: u64,
    native_target_missing_since_ms: u64,
    target_lock_held: bool,
    roll_counter: u64,
    jason_anim: Option<PendingAnim>,
    target_anim: Option<PendingAnim>,
    photo_taken: bool,
    chat: Option<Chat>,
    /// Her yes gesture, held back until after the photo.
    accept_anim: Option<PendingAnim>,
    last_face_ms: u64,
    /// She is frozen in place (`FREEZE_ENTITY_POSITION`) for the rest of the talk.
    held: bool,
    ambient: crate::ambient::Schedule,
    ambient_initiated: bool,
    ambient_last_cmd_ms: u64,
    cooldowns: CooldownList,
}

impl FlirtState {
    const fn new() -> Self {
        Self {
            phase: FlirtPhase::Idle,
            candidate_ped: 0,
            candidate_handle: 0,
            candidate_club: None,
            target_ped: 0,
            target_handle: 0,
            target_club: None,
            prompt_visible: false,
            pending_start_flirt: false,
            pending_approach: None,
            pending_abort: false,
            last_scan_ms: 0,
            native_target_missing_since_ms: 0,
            target_lock_held: false,
            roll_counter: 0,
            jason_anim: None,
            target_anim: None,
            photo_taken: false,
            chat: None,
            accept_anim: None,
            last_face_ms: 0,
            held: false,
            ambient: crate::ambient::Schedule::new(),
            ambient_initiated: false,
            ambient_last_cmd_ms: 0,
            cooldowns: CooldownList::new(),
        }
    }
}

static STATE: Mutex<FlirtState> = Mutex::new(FlirtState::new());

pub fn is_in_progress() -> bool {
    STATE
        .try_lock()
        .map_or(true, |st| st.phase != FlirtPhase::Idle || st.pending_start_flirt)
}

pub fn request_abort(reason: &str) {
    if let Ok(mut st) = STATE.lock() {
        let busy = st.phase != FlirtPhase::Idle || st.prompt_visible || st.pending_start_flirt;
        if busy {
            st.pending_abort = true;
            st.pending_start_flirt = false;
            st.pending_approach = None;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::info!("intimacy/flirt: abort requested ({reason})");
        }
    }
}

/// Frame-tick entry (called from `lib.rs::tick_frame` on every camera frame).
/// Arms script-thread resolution of the native interaction target, polls the native `CUiPrompt`,
/// and consumes the player's choice from the VISE choice alert page.
pub fn tick_frame(
    foreground: bool,
    game_paused: bool,
    scene_active: bool,
    target_lock_held: bool,
) {
    if !crate::is_enabled() || !is_enabled() {
        if HAS_SCRIPT_WORK.load(Ordering::Acquire) {
            request_abort("mod or flirt disabled");
        }
        return;
    }

    let Ok(mut st) = STATE.try_lock() else { return };
    st.target_lock_held = target_lock_held;

    // Always consume any pending VISE flirt choice alert page first so it never lingers.
    if matches!(st.phase, FlirtPhase::Choosing { .. }) {
        if let Some(approach) = crate::native_ui::take_flirt_choice() {
            st.pending_approach = Some(approach);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::info!("intimacy/flirt: player chose approach {approach:?}");
        }
    }

    if !foreground || game_paused || scene_active {
        if st.prompt_visible {
            st.candidate_ped = 0;
            st.candidate_handle = 0;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        crate::targeted_interaction::reset_entry(
            crate::targeted_interaction::TargetedOwner::StreetFlirt,
        );
        return;
    }

    let Some(player) = local_player_ped().filter(|&p| is_ped_live(p)) else {
        if st.phase != FlirtPhase::Idle || st.prompt_visible {
            st.pending_abort = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::warn!(
                "intimacy/flirt: aborting interaction because the local player ped is unavailable"
            );
        }
        return;
    };

    // Jason-only free-roam on-foot feature. With an active *female* companion the StreetFlirt
    // entry is reused as her outfit-cycle prompt instead of an invitation to flirt a stranger;
    // male companions have no outfit-cycle entry, so StreetFlirt stays closed while one is active.
    let companion_busy = crate::bootycall::active_companion_ped().is_some();
    let outfit_companion = crate::bootycall::active_outfit_companion_ped();
    let club_targeted_invite = crate::strip_club::owns_targeted_private_dance_prompt();
    let eligible_now = is_jason_ped(player)
        && !is_on_mission()
        && !is_ped_dead_or_dying(player)
        && ped_current_vehicle(player).is_none()
        && !is_cellphone_active()
        && (!companion_busy || outfit_companion.is_some());

    if !eligible_now {
        if st.phase != FlirtPhase::Idle || st.prompt_visible {
            st.pending_abort = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::warn!(
                "intimacy/flirt: aborting interaction because eligibility changed (jason={} mission={} dead={} vehicle={} phone={} companion_busy={})",
                is_jason_ped(player),
                is_on_mission(),
                is_ped_dead_or_dying(player),
                ped_current_vehicle(player).is_some(),
                is_cellphone_active(),
                companion_busy,
            );
        }
        if !club_targeted_invite {
            crate::targeted_interaction::release_entry(
                crate::targeted_interaction::TargetedOwner::StreetFlirt,
            );
        }
        return;
    }

    if st.phase != FlirtPhase::Idle {
        // Active Approaching / Choosing / Reacting phases run on script thread; abort if
        // player walks far away. Ambient approaches allow a wider leash while she walks over.
        let limit = if matches!(st.phase, FlirtPhase::Approaching { .. }) {
            AMBIENT_APPROACH_ABORT_DIST_M
        } else {
            FLIRT_ABORT_DIST_M
        };
        if let (Some(ppos), Some(tpos)) =
            (entity_world_pos(player), entity_world_pos(st.target_ped))
        {
            let distance = ppos.dist(tpos);
            if distance > limit
                || !is_ped_live(st.target_ped)
                || is_ped_dead_or_dying(st.target_ped)
            {
                st.pending_abort = true;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                tracing::warn!(
                    "intimacy/flirt: aborting interaction after target left valid range/state (distance={distance:.2}m, live={}, dying={})",
                    is_ped_live(st.target_ped),
                    is_ped_dead_or_dying(st.target_ped),
                );
            }
        } else {
            st.pending_abort = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::warn!(
                "intimacy/flirt: aborting interaction because player/target position is unavailable"
            );
        }
        return;
    }

    // Idle: poll native `CUiPrompt` trigger if prompt is visible.
    let triggered = crate::targeted_interaction::consume_entry(
        crate::targeted_interaction::TargetedOwner::StreetFlirt,
    );
    if triggered {
        tracing::info!(
            "intimacy[flirt-input]: VISE prompt trigger prompt_visible={} modal={} candidate={:#x} live={}",
            st.prompt_visible,
            crate::native_ui::is_modal_open(),
            st.candidate_ped,
            is_ped_live(st.candidate_ped),
        );
    }
    if st.prompt_visible && st.target_lock_held && !crate::native_ui::is_modal_open() && triggered {
        if outfit_companion.is_some_and(|ped| ped == st.candidate_ped) {
            if target_lock_held && crate::bootycall::cycle_flirt_companion_outfit() {
                crate::targeted_interaction::reset_entry(
                    crate::targeted_interaction::TargetedOwner::StreetFlirt,
                );
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                return;
            }
        } else if st.candidate_ped != 0 && is_ped_live(st.candidate_ped) {
            st.target_ped = st.candidate_ped;
            st.target_handle = st.candidate_handle;
            st.target_club = st.candidate_club;
            st.pending_start_flirt = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            return;
        }
    }

    if crate::native_ui::is_modal_open() {
        if st.prompt_visible {
            st.candidate_ped = 0;
            st.candidate_handle = 0;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }

    // Opt-in ambient club approaches: only when no manual candidate/prompt is active.
    // Manual proximity/locked-target interaction always takes priority (upstream parity).
    if st.candidate_ped == 0
        && !st.prompt_visible
        && !st.pending_start_flirt
        && !st.pending_abort
        && crate::ambient::enabled()
        && crate::game_is_foreground()
    {
        if let Some(ppos) = entity_world_pos(player) {
            let now = crate::now_ms();
            let FlirtState {
                ambient, cooldowns, ..
            } = &mut *st;
            if let Some(candidate) =
                ambient.poll(now, ActiveProtagonist::Jason, player, ppos, cooldowns)
            {
                crate::targeted_interaction::release_entry(
                    crate::targeted_interaction::TargetedOwner::StreetFlirt,
                );
                st.candidate_ped = 0;
                st.candidate_handle = 0;
                st.candidate_club = None;
                st.target_ped = candidate.ped;
                st.target_handle = candidate.handle;
                st.target_club = candidate.club;
                st.ambient_initiated = true;
                st.ambient_last_cmd_ms = 0;
                st.last_face_ms = 0;
                st.phase = FlirtPhase::Approaching { started_ms: now };
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                return;
            }
        }
    }

    // Resolving the native interaction target requires the script-thread natives lock.
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn score_cold_start_candidate(player_pos: Vec3, player_yaw: f32, target_pos: Vec3) -> Option<f32> {
    let dz = (target_pos.z - player_pos.z).abs();
    if dz > FLIRT_MAX_DZ_M {
        return None;
    }
    let dx = target_pos.x - player_pos.x;
    let dy = target_pos.y - player_pos.y;
    let dist_sq = dx * dx + dy * dy;
    if dist_sq < 0.09 || dist_sq > FLIRT_MAX_DIST_M * FLIRT_MAX_DIST_M {
        return None;
    }
    let dist = dist_sq.sqrt();
    let (sy, cy) = player_yaw.sin_cos();
    let dot = (dx * -sy + dy * cy) / dist;
    if dot < FLIRT_MIN_FACING_DOT {
        return None;
    }
    Some(dist - dot * 0.65)
}

unsafe fn pump_anim_req_locked(req_opt: &mut Option<PendingAnim>) {
    let Some(req) = req_opt.as_mut() else { return };
    if req.dispatched {
        return;
    }
    if !is_ped_live(req.ped) || req.attempts == 0 {
        *req_opt = None;
        return;
    }
    req.attempts -= 1;
    unsafe {
        if !does_anim_dict_exist_locked(req.dict_hash) {
            tracing::warn!(
                "intimacy/flirt: anim dict '{}' ({:#x}) not found",
                req.dict,
                req.dict_hash
            );
            *req_opt = None;
            return;
        }
        if !req.requested {
            request_anim_dict_locked(req.dict_hash);
            req.requested = true;
        }
        if !has_anim_dict_loaded_locked(req.dict_hash) {
            return;
        }
        let clip_ptr = get_anim_clip_locked(req.dict_hash, req.clip_hash);
        if clip_ptr == 0 {
            tracing::warn!(
                "intimacy/flirt: anim clip '{}' ({:#x}) not found in '{}'",
                req.clip,
                req.clip_hash,
                req.dict
            );
            *req_opt = None;
            return;
        }
        // Full-clip (`-1`), non-looping (`flags1 = 0`), primary standing (`flags2 = 0`), smooth 0.25 s blend.
        let task_ptr =
            task_scripted_anim_locked(req.ped, req.dict_hash, req.clip_hash, -1, 0, 0, 0.25, 0.25);
        tracing::info!(
            "intimacy/flirt: dispatched native anim '{}:{}' on ped={:#x} (ok={})",
            req.dict,
            req.clip,
            req.ped,
            task_ptr.is_some()
        );
        req.dispatched = true;
    }
}

fn finish_cleanup_locked(st: &mut FlirtState, clear_protection: bool) {
    crate::targeted_interaction::release_entry(
        crate::targeted_interaction::TargetedOwner::StreetFlirt,
    );
    st.prompt_visible = false;
    if clear_protection {
        crate::undress::set_protected_companion_ped(0);
        if is_ped_live(st.target_ped) {
            unsafe {
                let _ = set_ped_blocking_non_temp_events_locked(st.target_ped, false);
            }
        }
    }
    st.accept_anim = None;
    // Let her walk again (on a yes she follows Jason, on a no she leaves).
    if st.held {
        st.held = false;
        if is_ped_live(st.target_ped) {
            unsafe { freeze_entity_locked(st.target_ped, false) };
        }
    }
    if matches!(st.phase, FlirtPhase::Choosing { .. }) {
        crate::native_ui::cancel_offer_modal(false);
    }
    // A chat that ends without a yes, however it ended, is a no for now.
    if st.chat.take().is_some() {
        let handle = st.target_handle;
        st.cooldowns.record(handle, crate::now_ms());
    }
    st.phase = FlirtPhase::Idle;
    st.target_ped = 0;
    st.target_handle = 0;
    st.target_club = None;
    st.pending_start_flirt = false;
    st.pending_approach = None;
    st.pending_abort = false;
    st.jason_anim = None;
    st.target_anim = None;
    st.ambient_initiated = false;
    st.ambient_last_cmd_ms = 0;
    st.last_face_ms = 0;
}

/// Script-thread pump called from `undress::pump_under_natives_lock` under `RVA_NATIVES_LOCK`.
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let Ok(mut st) = STATE.try_lock() else { return };

    if st.phase == FlirtPhase::Idle && now_ms.saturating_sub(st.last_scan_ms) >= SCAN_INTERVAL_MS {
        st.last_scan_ms = now_ms;
        let now = crate::now_ms();
        let player = local_player_ped().filter(|&p| is_ped_live(p));
        let ppos = player.and_then(entity_world_pos);
        let mut candidate = None;
        let native_target = if let (Some(_player), Some(ppos), Some(target)) =
            (player, ppos, unsafe {
                crate::targeted_interaction::resolve_native_target_locked()
            }) {
            let ped = target.ped;
            if let (Some(tpos), Some(handle)) = (entity_world_pos(ped), entity_handle(ped)) {
                let dist = ppos.dist(tpos);
                let dz = (ppos.z - tpos.z).abs();
                let in_vehicle = ped_current_vehicle(ped).is_some();
                let female = is_ped_female_human(ped);
                let dying = is_ped_dead_or_dying(ped);
                let excluded = is_lucia_ped(ped) || is_mandy_ped(ped);
                let cooled = st.cooldowns.is_cooled_down(handle, now);
                let dismissing = crate::bootycall::is_dismissing_ped(ped, handle);
                // Any active female date companion (not only a flirt-adopted world woman) is
                // a valid outfit-cycle target; a stranger is only a flirt candidate when no
                // companion is active. Male companions are never outfit-cycle targets.
                let outfit_companion_target =
                    crate::bootycall::active_outfit_companion_ped() == Some(ped);
                let valid = !is_ped_dead_or_dying(ped)
                    && !in_vehicle
                    && (female || outfit_companion_target)
                    && dist <= FLIRT_MAX_DIST_M
                    && dz <= FLIRT_MAX_DZ_M
                    && !dismissing
                    && if outfit_companion_target {
                        st.target_lock_held
                    } else {
                        crate::bootycall::active_companion_ped().is_none() && !excluded && !cooled
                    };
                if valid {
                    candidate = Some((ped, handle, detect_club_context(ppos)));
                } else if now_ms.saturating_sub(LAST_TARGET_DIAG_MS.load(Ordering::Relaxed))
                    >= 1_000
                {
                    LAST_TARGET_DIAG_MS.store(now_ms, Ordering::Relaxed);
                    tracing::info!(
                        "intimacy[flirt-diag]: native target rejected ped={ped:#x} handle={handle:#x} dist={dist:.2}m dz={dz:.2}m vehicle={in_vehicle} female={female} dying={dying} excluded={excluded} cooldown={cooled} dismissing={dismissing}"
                    );
                }
            } else if now_ms.saturating_sub(LAST_TARGET_DIAG_MS.load(Ordering::Relaxed)) >= 1_000 {
                LAST_TARGET_DIAG_MS.store(now_ms, Ordering::Relaxed);
                tracing::info!(
                    "intimacy[flirt-diag]: native target resolved ped={ped:#x}, but position/handle is unavailable"
                );
            }
            st.native_target_missing_since_ms = 0;
            true
        } else {
            if st.native_target_missing_since_ms == 0 {
                st.native_target_missing_since_ms = now_ms.max(1);
            }
            false
        };
        let candidate_in_range =
            ppos.zip(entity_world_pos(st.candidate_ped))
                .is_some_and(|(player_pos, target_pos)| {
                    player_pos.dist(target_pos) <= FLIRT_MAX_DIST_M
                        && (player_pos.z - target_pos.z).abs() <= FLIRT_MAX_DZ_M
                });
        let retain_visible_candidate = should_retain_visible_candidate(
            st.target_lock_held,
            st.prompt_visible,
            is_ped_live(st.candidate_ped),
            is_ped_dead_or_dying(st.candidate_ped),
            candidate_in_range,
            now_ms.saturating_sub(st.native_target_missing_since_ms),
        );
        if retain_visible_candidate {
            candidate = Some((st.candidate_ped, st.candidate_handle, st.candidate_club));
        }
        if !native_target
            && st.target_lock_held
            && now_ms.saturating_sub(st.native_target_missing_since_ms) >= FLIRT_COLD_START_GRACE_MS
        {
            if let (Some(player), Some(ppos)) = (player, ppos) {
                let pyaw = entity_yaw(player);
                let mut best: Option<(f32, usize, u32)> = None;
                let outfit_companion = crate::bootycall::active_outfit_companion_ped();
                for_each_live_ped(player, |ped, tpos, _| {
                    let is_outfit_companion = Some(ped) == outfit_companion;
                    if is_ped_dead_or_dying(ped)
                        || ped_current_vehicle(ped).is_some()
                        || (!is_outfit_companion && !is_ped_female_human(ped))
                        || (!is_outfit_companion && (is_lucia_ped(ped) || is_mandy_ped(ped)))
                        // With a date companion active, never cold-start a flirt on a stranger.
                        || (outfit_companion.is_some() && !is_outfit_companion)
                    {
                        return;
                    }
                    let Some(handle) = entity_handle(ped) else {
                        return;
                    };
                    if (!is_outfit_companion && st.cooldowns.is_cooled_down(handle, now))
                        || crate::bootycall::is_dismissing_ped(ped, handle)
                    {
                        return;
                    }
                    let Some(score) = score_cold_start_candidate(ppos, pyaw, tpos) else {
                        return;
                    };
                    if best.is_none_or(|(best_score, _, _)| score < best_score) {
                        best = Some((score, ped, handle));
                    }
                });
                if let Some((score, ped, handle)) = best {
                    candidate = Some((ped, handle, detect_club_context(ppos)));
                    if now_ms.saturating_sub(LAST_TARGET_DIAG_MS.load(Ordering::Relaxed)) >= 1_000 {
                        LAST_TARGET_DIAG_MS.store(now_ms, Ordering::Relaxed);
                        tracing::warn!(
                            "intimacy[flirt-diag]: cold-start fallback candidate ped={ped:#x} score={score:.2}; native interaction target absent for {}ms",
                            now_ms.saturating_sub(st.native_target_missing_since_ms),
                        );
                    }
                }
            }
        } else if !native_target
            && now_ms.saturating_sub(LAST_TARGET_DIAG_MS.load(Ordering::Relaxed)) >= 5_000
        {
            LAST_TARGET_DIAG_MS.store(now_ms, Ordering::Relaxed);
            tracing::info!(
                "intimacy[flirt-diag]: no native interaction target (player_live={} player_pos={} lock_held={} missing_ms={})",
                player.is_some(),
                ppos.is_some(),
                st.target_lock_held,
                now_ms.saturating_sub(st.native_target_missing_since_ms),
            );
        }
        // Spawned female date companions (Mandy, Fappages strippers, Pester dates, paying
        // clients) are not always reported as the title's native interaction target. While Jason
        // holds the aim/lock input and the companion is in range, point the StreetFlirt entry at
        // that companion directly so her outfit-cycle option is never silently omitted.
        if st.target_lock_held {
            if let (Some(ppos), Some(ped)) = (
                ppos,
                crate::bootycall::active_outfit_companion_ped(),
            ) {
                if let (Some(tpos), Some(handle)) = (entity_world_pos(ped), entity_handle(ped))
                    && ppos.dist(tpos) <= FLIRT_MAX_DIST_M
                    && (ppos.z - tpos.z).abs() <= FLIRT_MAX_DZ_M
                    && !is_ped_dead_or_dying(ped)
                    && ped_current_vehicle(ped).is_none()
                    && !crate::bootycall::is_dismissing_ped(ped, handle)
                {
                    candidate = Some((ped, handle, detect_club_context(ppos)));
                }
            }
        }
        let (new_ped, new_handle, new_club) = candidate.map_or((0, 0, None), |v| v);
        if new_ped != st.candidate_ped
            || new_handle != st.candidate_handle
            || new_club != st.candidate_club
        {
            let old_ped = st.candidate_ped;
            st.candidate_ped = new_ped;
            st.candidate_handle = new_handle;
            st.candidate_club = new_club;
            tracing::info!(
                "intimacy[flirt-diag]: candidate changed old={old_ped:#x} new={new_ped:#x} handle={new_handle:#x} club={new_club:?}"
            );
        }
    }

    // Atomically pull any VISE choice answer directly on the script thread too so a choice
    // dispatched between `tick_frame` calls can never be lost as an "external modal dismiss".
    if matches!(st.phase, FlirtPhase::Choosing { .. }) && st.pending_approach.is_none() {
        if let Some(approach) = crate::native_ui::take_flirt_choice() {
            st.pending_approach = Some(approach);
            tracing::info!("intimacy/flirt: player chose approach {approach:?} (script-thread)");
        }
    }

    let immediate = st.pending_abort || st.pending_start_flirt || st.pending_approach.is_some();
    if !immediate && now_ms.saturating_sub(LAST_PUMP_MS.load(Ordering::Relaxed)) < 80 {
        return;
    }
    LAST_PUMP_MS.store(now_ms, Ordering::Relaxed);

    // 0. Abort / disable cleanup
    if st.pending_abort
        || !crate::is_enabled()
        || !is_enabled()
        || (st.ambient_initiated && (!crate::ambient::enabled() || crate::is_scene_active()))
    {
        let should_clear_prot = crate::bootycall::active_companion_ped().is_none();
        finish_cleanup_locked(&mut st, should_clear_prot);
        st.candidate_ped = 0;
        st.candidate_handle = 0;
        HAS_SCRIPT_WORK.store(false, Ordering::Release);
        return;
    }

    // A candidate is only a pointer and generation until this script-thread check.
    // Repeat on every pump, including dialog choices and companion handoff.
    if st.ambient_initiated {
        let handle = st.target_handle;
        if !unsafe { crate::ambient::eligible_locked(ActiveProtagonist::Jason, st.target_ped, handle) }
        {
            st.ambient.skip(handle, now_ms);
            tracing::info!("intimacy/ambient: skipped ineligible club approach handle={handle:#x}");
            finish_cleanup_locked(&mut st, crate::bootycall::active_companion_ped().is_none());
            HAS_SCRIPT_WORK.store(false, Ordering::Release);
            return;
        }
        if matches!(st.phase, FlirtPhase::Approaching { .. }) && st.ambient_last_cmd_ms == 0 {
            st.ambient.started(now_ms, ActiveProtagonist::Jason);
            crate::undress::set_protected_companion_ped(st.target_ped);
            tracing::info!("intimacy/ambient: started club approach handle={handle:#x}");
        }
    }

    // A despawned NPC's address may already have been reused while the modal was open.
    if st.phase != FlirtPhase::Idle && (!is_ped_live(st.target_ped)
        || entity_handle(st.target_ped) != Some(st.target_handle)
        || is_ped_dead_or_dying(st.target_ped) || ped_current_vehicle(st.target_ped).is_some())
    {
        finish_cleanup_locked(&mut st, true);
        HAS_SCRIPT_WORK.store(false, Ordering::Release);
        return;
    }

    // 1. Start Flirt -> turn face-to-face, protect target ped, open VISE 3-choice alert page
    if st.pending_start_flirt {
        st.pending_start_flirt = false;
        let player = match local_player_ped().filter(|&p| is_ped_live(p)) {
            Some(p) => p,
            None => {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            }
        };
        let target = st.target_ped;
        if !is_ped_live(target)
            || is_ped_dead_or_dying(target)
            || entity_handle(target) != Some(st.target_handle)
        {
            finish_cleanup_locked(&mut st, true);
            HAS_SCRIPT_WORK.store(false, Ordering::Release);
            return;
        }
        crate::targeted_interaction::release_entry(
            crate::targeted_interaction::TargetedOwner::StreetFlirt,
        );
        st.prompt_visible = false;
        crate::undress::set_protected_companion_ped(target);
        unsafe {
            // She ignores fire, gunshots, police and the rest while they talk.
            let _ = set_ped_blocking_non_temp_events_locked(target, true);
            clear_ped_tasks_real_locked(target);
            let _ = task_turn_ped_to_face_entity_locked(player, target, 2500);
            let _ = task_turn_ped_to_face_entity_locked(target, player, 4000);
        }
        let is_club = st.target_club.is_some();
        crate::native_ui::open_flirt_choice_modal(is_club, st.target_club, false);
        st.phase = FlirtPhase::Choosing { started_ms: now_ms };
        tracing::info!(
            "intimacy/flirt: started interaction with ped={target:#x} (handle={:#x}, club={:?})",
            st.target_handle,
            st.target_club
        );
        return;
    }

    // 2. Process chosen approach from the VISE choice alert page
    if let Some(approach) = st.pending_approach.take() {
        let player = match local_player_ped().filter(|&p| is_ped_live(p)) {
            Some(p) => p,
            None => {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            }
        };
        let target = st.target_ped;
        if approach == FlirtApproach::WalkAway
            || !is_ped_live(target)
            || is_ped_dead_or_dying(target)
            || entity_handle(target) != Some(st.target_handle)
        {
            if is_ped_live(target) && entity_handle(target) == Some(st.target_handle) && !is_ped_dead_or_dying(target) {
                if st.ambient_initiated {
                    let handle = st.target_handle;
                    st.cooldowns
                        .record_for(handle, now_ms, crate::ambient::AMBIENT_COOLDOWN_MS);
                } else {
                    unsafe {
                        let _ = task_wander_standard_locked(target, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                    }
                }
            }
            finish_cleanup_locked(&mut st, true);
            HAS_SCRIPT_WORK.store(false, Ordering::Release);
            return;
        }

        let is_club = st.target_club.is_some();
        let diff = FlirtDifficulty::from_idx(difficulty_idx());
        // Only the opener rolls for acceptance. Chat replies use the interest meter.
        let chat_answer = st.chat.as_mut().map(|c| c.answer(approach));
        let chance = match chat_answer {
            Some((_, ChatResult::Won)) => 100,
            Some(_) => 0,
            None => effective_acceptance_chance_pct(diff, is_club, approach, st.ambient_initiated),
        };
        st.roll_counter = st.roll_counter.wrapping_add(1);
        let roll = roll_0_99(now_ms, st.target_handle, st.roll_counter);
        let accepted = roll < chance;
        let final_no = matches!(chat_answer, Some((_, ChatResult::Lost)));
        if accepted {
            st.chat = None;
        } else if st.chat.is_none() {
            st.chat = Some(Chat::new(diff, approach));
        }

        // Jason opener gesture + native greet speech
        let j_clips = match approach {
            FlirtApproach::Bold => JASON_BOLD_CLIPS,
            _ => JASON_SMOOTH_CLIPS,
        };
        let j_clip = j_clips[(roll as usize) % j_clips.len()];
        st.jason_anim = Some(PendingAnim::new(player, DICT_JASON_GESTURES, j_clip));
        crate::audio::request_ambient_speech(player, &[CTX_GREET_FRIENDLY]);

        if accepted {
            let (f_dict, f_clip) = FEMALE_ACCEPT_CLIPS[(roll as usize) % FEMALE_ACCEPT_CLIPS.len()];
            // Stand still and face Jason for the photo; the happy gesture comes after it.
            st.target_anim = None;
            st.accept_anim = Some(PendingAnim::new(target, f_dict, f_clip));
            unsafe {
                clear_ped_tasks_real_locked(target);
                let _ = task_turn_ped_to_face_entity_locked(target, player, 3000);
            }
            crate::audio::request_ambient_speech(target, &[CTX_GREET_FRIENDLY]);
            let pool = if is_club {
                CLUB_ACCEPT_TOASTS
            } else {
                STREET_ACCEPT_TOASTS
            };
            let msg = pool[(roll as usize) % pool.len()];
            let title = st.target_club.unwrap_or("VICE CITY FLIRT");
            crate::undress::request_toast(&title.to_uppercase(), msg, 5.5);
            crate::haptics::trigger_accent_pulse(0.70);
            crate::trigger_pad_rumble_fallback(110, 120.0);
        } else if !final_no {
            let right = matches!(chat_answer, Some((true, _)));
            let clips = if right {
                FEMALE_ACCEPT_CLIPS
            } else {
                FEMALE_SOFT_REJECT_CLIPS
            };
            let (f_dict, f_clip) = clips[(roll as usize) % clips.len()];
            st.target_anim = Some(PendingAnim::new(target, f_dict, f_clip));
            if right {
                crate::audio::request_ambient_speech(target, &[CTX_GREET_FRIENDLY]);
            }
            let pool = match (chat_answer, approach) {
                (Some((true, _)), _) => CHAT_RIGHT_TOASTS,
                (Some(_), _) => CHAT_WRONG_TOASTS,
                (None, FlirtApproach::Bold) => BOLD_NOT_YET_TOASTS,
                (None, _) => NOT_YET_TOASTS,
            };
            crate::undress::request_toast("FLIRT", pool[(roll as usize) % pool.len()], 2.5);
        } else {
            // Which button she was lost on says nothing about how hard Jason came on.
            let approach = FlirtApproach::Smooth;
            let r_clips = match approach {
                FlirtApproach::Bold => FEMALE_HARD_REJECT_CLIPS,
                _ => FEMALE_SOFT_REJECT_CLIPS,
            };
            let (f_dict, f_clip) = r_clips[(roll as usize) % r_clips.len()];
            st.target_anim = Some(PendingAnim::new(target, f_dict, f_clip));
            match approach {
                FlirtApproach::Bold => {
                    crate::audio::request_ambient_speech(
                        target,
                        &[CTX_GENERIC_CURSE_HIGH, CTX_GET_LOST, CTX_GENERIC_SHOCKED],
                    );
                }
                _ => {
                    crate::audio::request_ambient_speech(
                        target,
                        &[CTX_GET_LOST, CTX_GENERIC_CURSE_HIGH, CTX_GENERIC_SHOCKED],
                    );
                }
            }
            let pool = if approach == FlirtApproach::Bold {
                BOLD_REJECT_TOASTS
            } else if is_club {
                CLUB_REJECT_TOASTS
            } else {
                STREET_REJECT_TOASTS
            };
            let msg = pool[(roll as usize) % pool.len()];
            let title = if is_club {
                "REJECTED AT THE CLUB"
            } else {
                "REJECTED"
            };
            crate::undress::request_toast(title, msg, 4.5);
        }

        tracing::info!(
            "intimacy/flirt: roll={roll} vs chance={chance}% ({diff:?}, is_club={is_club}, approach={approach:?}) -> accepted={accepted} (ped={target:#x}, chat={:?})",
            st.chat
        );
        st.photo_taken = false;
        st.phase = FlirtPhase::Reacting {
            accepted,
            started_ms: now_ms,
        };
        tracing::info!(
            "intimacy[flirt-diag]: reaction started ped={target:#x} accepted={accepted} duration={:.1}s",
            if accepted {
                REACTION_ACCEPT_DURATION_MS as f32 / 1000.0
            } else {
                REACTION_REJECT_DURATION_MS as f32 / 1000.0
            },
        );
        return;
    }

    // 3. Advance active phase
    match st.phase {
        FlirtPhase::Idle => {
            let outfit_companion = crate::bootycall::active_outfit_companion_ped();
            let companion_busy = crate::bootycall::active_companion_ped().is_some();
            let outfit_label = outfit_companion
                .is_some_and(|ped| ped == st.candidate_ped)
                .then(|| crate::bootycall::flirt_companion_outfit_action_label())
                .flatten();
            // Any active female date companion gets the outfit-cycle prompt; meanwhile a
            // companion must never leave a stale "Flirt" invitation on a different NPC.
            if outfit_entry_visible(
                st.target_lock_held,
                st.candidate_ped != 0 && is_ped_live(st.candidate_ped),
                companion_busy,
                outfit_label.is_some(),
                crate::prompt::native_context_prompt_occupied(),
            ) {
                // Keep the outfit key untranslated here: `pump_targeted_prompt` translates it
                // once and uses the English key to route it to INPUT_CONTEXT_A.
                let lbl = if let Some(outfit) = outfit_label {
                    outfit.to_string()
                } else {
                    match st.candidate_club {
                        Some(club) => bbc_mods::i18n::translate_owned(&format!("Flirt ({club})")),
                        None => bbc_mods::i18n::translate("Flirt").to_string(),
                    }
                };
                st.prompt_visible = crate::targeted_interaction::show_entry(
                    crate::targeted_interaction::TargetedOwner::StreetFlirt,
                    Some(&lbl),
                );
            } else if st.prompt_visible {
                crate::targeted_interaction::release_entry(
                    crate::targeted_interaction::TargetedOwner::StreetFlirt,
                );
                st.prompt_visible = false;
            }
            if !st.prompt_visible {
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
            }
        }
        FlirtPhase::Approaching { started_ms } => {
            let player = match local_player_ped().filter(|&p| is_ped_live(p)) {
                Some(p) => p,
                None => {
                    finish_cleanup_locked(&mut st, true);
                    HAS_SCRIPT_WORK.store(false, Ordering::Release);
                    return;
                }
            };
            let target = st.target_ped;
            let (Some(ppos), Some(tpos)) = (entity_world_pos(player), entity_world_pos(target))
            else {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            };
            let dist = ppos.dist_2d(tpos);
            let elapsed = now_ms.saturating_sub(started_ms);
            if dist > AMBIENT_APPROACH_ABORT_DIST_M || elapsed >= AMBIENT_APPROACH_TIMEOUT_MS {
                tracing::info!(
                    "intimacy/flirt: ambient woman approach timed out/aborted (dist={dist:.1}m, elapsed={elapsed}ms)"
                );
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            }
            if dist <= 3.6 && !crate::native_ui::is_modal_open() {
                // Don't interrupt the player's input to force a turn.
                unsafe {
                    let _ = task_turn_ped_to_face_entity_locked(
                        target,
                        player,
                        crate::ambient::COMMAND_MS,
                    );
                }
                st.last_face_ms = now_ms;
                crate::native_ui::open_flirt_choice_modal(true, st.target_club, true);
                st.phase = FlirtPhase::Choosing { started_ms: now_ms };
                tracing::info!(
                    "intimacy/flirt: ambient woman reached Jason (handle={:#x}, club={:?}) -> modal",
                    st.target_handle,
                    st.target_club
                );
                return;
            }
            if st.ambient_last_cmd_ms == 0
                || now_ms.saturating_sub(st.ambient_last_cmd_ms) >= 1_200
            {
                let Some((wpos, wyaw)) =
                    crate::ambient::walk_target(ppos, tpos, crate::rva::probe_clear_floor)
                else {
                    tracing::warn!(
                        "intimacy/flirt: no clear approach floor near {ppos:?}, NPC at {tpos:?}"
                    );
                    finish_cleanup_locked(&mut st, true);
                    HAS_SCRIPT_WORK.store(false, Ordering::Release);
                    return;
                };
                let remaining = AMBIENT_APPROACH_TIMEOUT_MS.saturating_sub(elapsed) as i32;
                let ok = unsafe {
                    task_follow_nav_mesh_to_coord_locked(
                        target,
                        wpos,
                        1.25,
                        remaining.min(crate::ambient::COMMAND_MS),
                        1.5,
                        wyaw,
                    )
                };
                if !ok {
                    finish_cleanup_locked(&mut st, true);
                    HAS_SCRIPT_WORK.store(false, Ordering::Release);
                    return;
                }
                if st.ambient_last_cmd_ms == 0 {
                    crate::undress::request_toast(
                        "SHE'S INTERESTED",
                        "A woman is walking over to you...",
                        3.0,
                    );
                }
                st.ambient_last_cmd_ms = now_ms;
            }
        }
        FlirtPhase::Choosing { started_ms } => {
            // Ambient women keep walking/turning naturally until the talk ends; only freeze
            // manually initiated targets that Jason approached face-to-face.
            if !st.ambient_initiated
                && !st.held
                && now_ms.saturating_sub(started_ms) >= HOLD_AFTER_MS
                && is_ped_live(st.target_ped)
            {
                unsafe { freeze_entity_locked(st.target_ped, true) };
                st.held = true;
            }
            // Keep her facing Jason while he thinks about his reply.
            let reface_ms = if st.ambient_initiated {
                1_200
            } else {
                CHAT_REFACE_MS
            };
            if (st.chat.is_some() || st.ambient_initiated)
                && now_ms.saturating_sub(st.last_face_ms) >= reface_ms
            {
                st.last_face_ms = now_ms;
                if let Some(player) =
                    local_player_ped().filter(|&p| is_ped_live(p) && is_ped_live(st.target_ped))
                {
                    unsafe {
                        let _ = task_turn_ped_to_face_entity_locked(
                            st.target_ped,
                            player,
                            crate::ambient::COMMAND_MS,
                        );
                    }
                }
            }
            // Allow 600 ms grace for the VISE choice alert page to open before checking external dismiss.
            if now_ms.saturating_sub(started_ms) >= 600
                && !crate::native_ui::is_modal_open()
                && st.pending_approach.is_none()
            {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
            }
        }
        FlirtPhase::Reacting {
            accepted,
            started_ms,
        } => {
            unsafe {
                pump_anim_req_locked(&mut st.jason_anim);
                pump_anim_req_locked(&mut st.target_anim);
            }
            if accepted && st.photo_taken && now_ms.saturating_sub(started_ms) >= ACCEPT_ANIM_AT_MS
            {
                if let Some(a) = st.accept_anim.take() {
                    st.target_anim = Some(a);
                }
            }
            if accepted && !st.photo_taken && now_ms.saturating_sub(started_ms) >= PHOTO_AT_MS {
                st.photo_taken = true;
            }
            let dur = if accepted {
                REACTION_ACCEPT_DURATION_MS
            } else if st.chat.is_some_and(|c| c.interest > 0) {
                1_200
            } else {
                REACTION_REJECT_DURATION_MS
            };
            if now_ms.saturating_sub(started_ms) >= dur {
                let target = st.target_ped;
                let handle = st.target_handle;
                let club = st.target_club;
                let alive = is_ped_live(target) && entity_handle(target) == Some(handle);
                // The last round's dialog may still be closing.
                if !accepted
                    && st.chat.is_some()
                    && crate::native_ui::is_modal_open()
                    && now_ms.saturating_sub(started_ms) < dur + 2_000
                {
                    return;
                }
                if !accepted && alive && !crate::native_ui::is_modal_open() {
                    st.roll_counter = st.roll_counter.wrapping_add(1);
                    let roll = roll_0_99(now_ms, handle, st.roll_counter);
                    if let Some(chat) = st.chat.as_mut().filter(|c| c.interest > 0) {
                        if chat.next_round(roll) {
                            chat.open();
                            st.jason_anim = None;
                            st.target_anim = None;
                            st.last_face_ms = 0;
                            st.phase = FlirtPhase::Choosing { started_ms: now_ms };
                            return;
                        }
                    }
                }
                if accepted && alive {
                    let display_name = match club {
                        Some(_) => "Club Date",
                        None => "Vice City Date",
                    };
                    // Keep protection active across handoff to `bootycall::request_adopt_live_companion`!
                    finish_cleanup_locked(&mut st, false);
                    crate::bootycall::request_adopt_live_companion(
                        target,
                        display_name,
                        club.is_some(),
                    );
                    tracing::info!(
                        "intimacy/flirt: reaction complete -> handed ped={target:#x} to bootycall as '{display_name}'"
                    );
                } else {
                    // Never retask an ambient NPC that may now be owned by a mission.
                    if !st.ambient_initiated
                        && is_ped_live(target)
                        && entity_handle(target) == Some(handle)
                    {
                        unsafe {
                            clear_ped_tasks_real_locked(target);
                            let _ = task_wander_standard_locked(
                                target,
                                DEFAULT_NAVMESH_FINAL_HEADING,
                                0,
                            );
                        }
                    }
                    finish_cleanup_locked(&mut st, true);
                }
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
            }
        }
    }
}

/// Pure decision helper for the StreetFlirt entry: with a date companion active the entry is
/// exclusively that companion's outfit-cycle prompt, never an invitation to flirt a stranger.
/// A vanilla context prompt (hold-to-activate `INPUT_ENTER` / `INPUT_PICKUP`) sharing the same
/// physical key always wins: the entry stays hidden so the native long-press can complete.
#[inline]
fn outfit_entry_visible(
    target_lock_held: bool,
    candidate_valid: bool,
    companion_busy: bool,
    outfit_label_present: bool,
    native_prompt_occupied: bool,
) -> bool {
    crate::targeted_interaction::entry_visible(
        target_lock_held && !native_prompt_occupied,
        candidate_valid && (!companion_busy || outfit_label_present),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_date_companion_only_shows_the_outfit_cycle_entry() {
        // No companion: normal flirt invitation.
        assert!(outfit_entry_visible(true, true, false, false, false));
        // Companion active and targeted: her outfit-cycle label is shown.
        assert!(outfit_entry_visible(true, true, true, true, false));
        // Companion active but a different NPC is targeted: never offer "Flirt".
        // This is also the male-companion case (no outfit label is ever produced for them),
        // so StreetFlirt stays closed instead of showing an empty/orphaned entry.
        assert!(!outfit_entry_visible(true, true, true, false, false));
        // Lock released or target gone: no entry in any case.
        assert!(!outfit_entry_visible(false, true, true, true, false));
        assert!(!outfit_entry_visible(true, false, true, true, false));
    }

    #[test]
    fn vanilla_hold_prompt_hides_the_street_flirt_entry() {
        // Same F key as a native hold-to-enter-vehicle / hold-to-pickup prompt: vanilla wins.
        assert!(!outfit_entry_visible(true, true, false, false, true));
        assert!(!outfit_entry_visible(true, true, true, true, true));
        // As soon as the vanilla prompt disappears, the entry is available again.
        assert!(outfit_entry_visible(true, true, false, false, false));
    }

    #[test]
    fn displayed_flirt_survives_temporary_native_target_loss_while_locked() {
        assert!(should_retain_visible_candidate(
            true, true, true, false, true, 0
        ));
        assert!(should_retain_visible_candidate(
            true, true, true, false, true, 5_000
        ));
        assert!(should_retain_visible_candidate(
            false, true, true, false, true, 750
        ));
        assert!(!should_retain_visible_candidate(
            false, true, true, false, true, 751
        ));
        assert!(!should_retain_visible_candidate(
            true, false, true, false, true, 0
        ));
        assert!(!should_retain_visible_candidate(
            true, true, false, false, true, 0
        ));
        assert!(!should_retain_visible_candidate(
            true, true, true, true, true, 0
        ));
        assert!(!should_retain_visible_candidate(
            true, true, true, false, false, 0
        ));
    }

    #[test]
    fn club_arch_keys_match_verified_interiors() {
        assert_eq!(
            club_name_for_arch_key(0xA759_5277_6FFE_DEE3),
            Some("Jack of Hearts")
        );
        assert_eq!(
            club_name_for_arch_key(0xCE36_ABD4_777C_722A),
            Some("Jack of Hearts")
        );
        assert_eq!(
            club_name_for_arch_key(0xCB58_FA30_4711_DF48),
            Some("Delights Cabaret")
        );
        assert_eq!(
            club_name_for_arch_key(0xB72C_8E35_42D5_07EE),
            Some("NINE1NINE")
        );
        assert_eq!(
            club_name_for_arch_key(0x9121_A41E_2241_A178),
            Some("The Vault")
        );
        assert_eq!(
            club_name_for_arch_key(0xD808_06E8_9B85_D648),
            Some("Doigt d'Or")
        );
        assert_eq!(
            club_name_for_arch_key(0x5A92_3C16_08FC_EFB5),
            Some("Vice Strip Club")
        );
        assert_eq!(club_name_for_arch_key(0), None);
        assert_eq!(club_name_for_arch_key(0x1234_5678), None);
    }

    #[test]
    fn cancelled_approach_forgets_target_and_pending_choice() {
        let mut st = FlirtState::new();
        st.phase = FlirtPhase::Approaching { started_ms: 100 };
        st.target_ped = 123;
        st.target_handle = 42;
        st.pending_approach = Some(FlirtApproach::Bold);
        st.ambient_initiated = true;
        st.ambient_last_cmd_ms = 120;
        finish_cleanup_locked(&mut st, true);
        assert_eq!(st.phase, FlirtPhase::Idle);
        assert_eq!(
            (st.target_ped, st.target_handle, st.ambient_last_cmd_ms),
            (0, 0, 0)
        );
        assert!(st.pending_approach.is_none() && !st.ambient_initiated);
    }

    #[test]
    fn ambient_initiated_bonus_increases_acceptance_capped_at_100() {
        for opener in [FlirtApproach::Smooth, FlirtApproach::Bold] {
            let base = acceptance_chance_pct(FlirtDifficulty::Normal, true, opener);
            assert_eq!(
                effective_acceptance_chance_pct(FlirtDifficulty::Normal, true, opener, false),
                base
            );
            assert_eq!(
                effective_acceptance_chance_pct(FlirtDifficulty::Normal, true, opener, true),
                base + AMBIENT_ACCEPT_BONUS_PCT
            );
            assert_eq!(
                effective_acceptance_chance_pct(FlirtDifficulty::Normal, false, opener, true),
                acceptance_chance_pct(FlirtDifficulty::Normal, false, opener)
            );
        }
        assert_eq!(
            effective_acceptance_chance_pct(
                FlirtDifficulty::AlwaysYes,
                true,
                FlirtApproach::Bold,
                true
            ),
            100
        );
        assert_eq!(
            effective_acceptance_chance_pct(
                FlirtDifficulty::Normal,
                true,
                FlirtApproach::WalkAway,
                true
            ),
            0
        );
    }

    #[test]
    fn acceptance_curve_favors_clubs_and_smooth_approach() {
        for diff in [
            FlirtDifficulty::Normal,
            FlirtDifficulty::Easy,
            FlirtDifficulty::Hard,
        ] {
            let cs = acceptance_chance_pct(diff, true, FlirtApproach::Smooth);
            let cb = acceptance_chance_pct(diff, true, FlirtApproach::Bold);
            let ss = acceptance_chance_pct(diff, false, FlirtApproach::Smooth);
            let sb = acceptance_chance_pct(diff, false, FlirtApproach::Bold);
            assert!(cs > cb, "club smooth ({cs}) > club bold ({cb})");
            assert!(ss > sb, "street smooth ({ss}) > street bold ({sb})");
            assert!(cs > ss, "club ({cs}) > street ({ss})");
            assert!(cb > sb, "club bold ({cb}) > street bold ({sb})");
        }
        assert_eq!(
            acceptance_chance_pct(FlirtDifficulty::AlwaysYes, false, FlirtApproach::Bold),
            100
        );
        assert_eq!(
            acceptance_chance_pct(FlirtDifficulty::AlwaysYes, true, FlirtApproach::WalkAway),
            0
        );
    }

    #[test]
    fn chinese_chat_rounds_and_reactions_are_translated() {
        for line in CHAT_LINES {
            for text in [line.her, line.right, line.wrong] {
                let source = text.to_str().unwrap();
                assert_ne!(
                    bbc_mods::i18n::translate_for("zh-CN", source),
                    source,
                    "untranslated flirt chat line: {source}"
                );
            }
        }
        for source in ["INTEREST 1 / 4", "INTEREST 2 / 4", "INTEREST 3 / 4"] {
            assert_ne!(
                bbc_mods::i18n::translate_for("zh-CN", source),
                source,
                "untranslated flirt interest label: {source}"
            );
        }
        for source in CLUB_ACCEPT_TOASTS
            .iter()
            .chain(STREET_ACCEPT_TOASTS)
            .chain(CLUB_REJECT_TOASTS)
            .chain(STREET_REJECT_TOASTS)
            .chain(BOLD_REJECT_TOASTS)
            .chain(BOLD_NOT_YET_TOASTS)
            .chain(NOT_YET_TOASTS)
            .chain(CHAT_RIGHT_TOASTS)
            .chain(CHAT_WRONG_TOASTS)
        {
            assert_ne!(
                bbc_mods::i18n::translate_for("zh-CN", source),
                *source,
                "untranslated flirt reaction: {source}"
            );
        }
    }

    #[test]
    fn cold_start_target_fallback_requires_forward_cone_and_range() {
        let player = Vec3::new(0.0, 0.0, 0.0);
        assert!(score_cold_start_candidate(player, 0.0, Vec3::new(0.0, 2.0, 0.2)).is_some());
        assert!(score_cold_start_candidate(player, 0.0, Vec3::new(0.0, -2.0, 0.2)).is_none());
        assert!(score_cold_start_candidate(player, 0.0, Vec3::new(0.0, 4.0, 0.2)).is_none());
    }

    #[test]
    fn she_can_be_flirted_with_again_right_away() {
        let mut cd = CooldownList::new();
        assert!(!cd.is_cooled_down(0x1111, 1000));
        cd.record(0x1111, 1000);
        assert!(!cd.is_cooled_down(0x1111, 1000));
        assert!(!cd.is_cooled_down(0x1111, 1001));
    }

    #[test]
    fn chat_is_won_by_reading_her_right() {
        use FlirtApproach::{Bold, Smooth};
        let play = |diff, opener, right: &[bool]| {
            let mut c = Chat::new(diff, opener);
            let mut last = ChatResult::Continue;
            for (i, &r) in right.iter().enumerate() {
                assert_eq!(last, ChatResult::Continue);
                assert!(c.next_round(i as u32 * 7));
                let pick = if c.right_is_accept == r { Smooth } else { Bold };
                let (was_right, res) = c.answer(pick);
                assert_eq!(was_right, r);
                last = res;
            }
            last
        };
        let n = FlirtDifficulty::Normal;
        assert_eq!(play(n, Smooth, &[true, true]), ChatResult::Won);
        assert_eq!(play(n, Smooth, &[false, false]), ChatResult::Lost);
        assert_eq!(play(n, Smooth, &[false, true, true, true]), ChatResult::Won);
        assert_eq!(play(n, Bold, &[true, true, true]), ChatResult::Won);
        assert_eq!(play(n, Bold, &[false]), ChatResult::Lost);
        assert_eq!(
            play(FlirtDifficulty::Hard, Smooth, &[false]),
            ChatResult::Lost
        );
    }

    #[test]
    fn she_never_repeats_herself_and_buttons_vary() {
        let mut c = Chat::new(FlirtDifficulty::Normal, FlirtApproach::Smooth);
        let mut seen = std::collections::HashSet::new();
        let mut sides = std::collections::HashSet::new();
        for i in 0..CHAT_LINES.len() as u32 {
            assert!(c.next_round(i * 13 % 100));
            assert!(seen.insert(c.line));
            sides.insert(c.right_is_accept);
        }
        assert_eq!(sides.len(), 2);
        assert!(!c.next_round(5));
    }

    #[test]
    fn forward_cone_filters_behind_and_distant_peds() {
        // Yaw = 0 => forward is +Y (0, 1)
        let p = Vec3::new(0.0, 0.0, 5.0);
        assert!(score_cold_start_candidate(p, 0.0, Vec3::new(0.0, 2.0, 5.0)).is_some());
        assert!(score_cold_start_candidate(p, 0.0, Vec3::new(0.0, -2.0, 5.0)).is_none()); // behind
        assert!(score_cold_start_candidate(p, 0.0, Vec3::new(0.0, 4.5, 5.0)).is_none()); // too far
        assert!(score_cold_start_candidate(p, 0.0, Vec3::new(0.0, 2.0, 8.0)).is_none()); // wrong floor
    }
}

// -------------------------------------------------------------------------------------
// `upstream/main` (VISF v0.1.27..v0.1.30) version of this module, retained verbatim
// while rebasing the VISE port. The VISE implementation above replaces the standalone
// hook/state architecture, so this reference copy is compiled out.
// -------------------------------------------------------------------------------------
#[cfg(any())]
mod upstream_visf_flirt {
//! Native in-game Club & Street Flirting ("Rizz") System for Jason.
//!
//! 100% native in-game integration (Keyboard+Mouse & Controller):
//! - Detects nearby live adult female `CPed`s (`is_ped_female_human`) in Vice City clubs
//!   (`CInteriorProxy` archetype keys for Jack of Hearts, Delights Cabaret, NINE1NINE, The Vault,
//!   Doigt d'Or / VYB, Malibu Club, SS07 Strip Club, Shore Club & bars) and outdoors on the streets.
//! - Displays the game's native bottom-right `CUiPrompt` (`"Flirt"` / `"Flirt (Club)"`) via `prompt.rs`.
//! - Opens the VISE 3-choice alert page (`native_ui.rs`):
//!   - **Smooth Line** (higher acceptance odds)
//!   - **Bold Invite Home** (riskier, harsher rejection if declined)
//!   - **Walk Away**
//! - Plays verified native in-game `anim.rpf` gestures (`gameplay@gestures@amb@jason@standing`,
//!   `gameplay@gestures@amb@female@common@standing`, `ambient@scenarios@stand@flirty@female_a@...`,
//!   `gameplay@gestures@amb@female@neutral@shouter@reacts@dismissive`) and verified `audio.rpf`
//!   `Schema 18` ambient speech (`GREET_FRIENDLY`, `GET_LOST`, `GENERIC_CURSE_HIGH`, `GENERIC_SHOCKED`).
//! - **On Acceptance**: hands the live woman's `CPed*` directly to `bootycall::request_adopt_live_companion`
//!   with despawn protection + auto-detected skin-tone `FemaleNudeProfile` (613-head lookup table),
//!   so she leaves the club / street with Jason, boards his car natively, GPS-routes to his nearest
//!   safehouse, and works with all VISF crib/furniture/car/wall intimacy scenes!
//! - **On Rejection**: she isn't sold yet, so a short chat opens (`Chat`): each round she says something
//!   and Jason picks one of two replies. Reading her right raises her interest, reading her wrong lowers
//!   it; full interest is a yes, none left is a final no.
//! - **On a final no (or when Jason leaves the chat)**: dismissive gesture + rejection speech line, her
//!   `entity_handle` goes on a 3-minute cooldown so she cannot be spammed, and she walks off.

use std::ffi::CStr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use crate::audio::{CTX_GENERIC_CURSE_HIGH, CTX_GENERIC_SHOCKED, CTX_GET_LOST, CTX_GREET_FRIENDLY};
use crate::math::{Vec3, joaat32};
use crate::native_ui::FlirtApproach;
use crate::rva::{
    DEFAULT_NAVMESH_FINAL_HEADING, clear_ped_tasks_real_locked, does_anim_dict_exist_locked, entity_handle,
    entity_world_pos, entity_yaw, for_each_live_ped, get_anim_clip_locked, get_interior_at_coords,
    has_anim_dict_loaded_locked, interior_proxy_info, is_cellphone_active, is_jason_ped, is_lucia_ped, is_mandy_ped,
    is_on_mission, is_ped_dead_or_dying, is_ped_female_human, is_ped_live, local_player_ped, ped_current_vehicle,
    ActiveProtagonist, is_ped_male_human, task_follow_nav_mesh_to_coord_locked,
    request_anim_dict_locked, task_scripted_anim_locked, task_turn_ped_to_face_entity_locked,
    task_wander_standard_locked,
};

// ============================================================================
// Verified the Xbox title Club & Bar `CInteriorProxy` Archetype Keys (`levels.rpf` / `common.rpf`)
// ============================================================================

const CLUB_INTERIORS: &[(u64, &str)] = &[
    (0xA759_5277_6FFE_DEE3, "Jack of Hearts"),   // Jack of Hearts live CInteriorProxy arch_key
    (0xCE36_ABD4_777C_722A, "Jack of Hearts"),   // NM19_CLB_1_BESPOKE metadata hash
    (0xCB58_FA30_4711_DF48, "Delights Cabaret"), // TW10_04_STP_1_GFA_BESPOKE
    (0xB72C_8E35_42D5_07EE, "NINE1NINE"),        // DN03B_CLB_1_GFA_BESPOKE
    (0x9121_A41E_2241_A178, "The Vault"),        // DN02B_CLB_1_GFA_BESPOKE
    (0xD808_06E8_9B85_D648, "Doigt d'Or"),       // SB01_CLB_1_GFA_BESPOKE (VYB)
    (0xED8C_B42A_1496_9AC2, "Doigt d'Or"),       // SB01_CLB_1_GFB_BESPOKE (VYB)
    (0x24F6_09C7_F42C_B049, "Malibu Club"),      // INT_CLB_1_GFA_BESPOKE
    (0x5A92_3C16_08FC_EFB5, "Vice Strip Club"),  // SS07_STP_1_GFA_BESPOKE
    (0xD201_E42A_94E5_651A, "The Rusty Anchor"), // KY27B_BAR_1_GFA_BESPOKE
    (0x6B62_551D_63C5_D931, "Thirty Wolf"),      // LO_LKL04_BAR_1_GFA_BESPOKE
    (0x55ED_5E7D_9440_DA6C, "Jacob's Tavern"),   // NB_NRB01_BAR_1_GFA_BESPOKE
];

/// Verified Shore Club exterior/interior proximity fallback (`common.rpf@132000`).
const SHORE_CLUB_CENTER: Vec3 = Vec3::new(-386.07, 1044.62, 3.30);
const SHORE_CLUB_RADIUS_M: f32 = 32.0;

/// Verified `anim.rpf` gesture dicts & clips (all checked `ok=true` via `sixng_core::anim`).
const DICT_JASON_GESTURES: &str = "gameplay@gestures@amb@jason@standing";
const JASON_SMOOTH_CLIPS: &[&str] = &[
    "j_pos_greet_fronthigh_r_001",
    "j_pos_openarms_sidemid_lr_001",
    "j_pos_punct_frontmid_r_003",
];
const JASON_BOLD_CLIPS: &[&str] = &[
    "j_pos_openarms_sidemid_lr_001",
    "j_pos_nod_002",
    "j_pos_wave_frontmid_r_001",
];

const DICT_FEMALE_GESTURES: &str = "gameplay@gestures@amb@female@common@standing";
const DICT_FEMALE_DISMISS: &str = "gameplay@gestures@amb@female@neutral@shouter@reacts@dismissive";
const DICT_FEMALE_FLIRT_IDLE: &str = "ambient@scenarios@stand@flirty@female_a@average@idles@idle_lo";

const FEMALE_ACCEPT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_GESTURES, "f_pos_laugh_004"),
    (DICT_FEMALE_GESTURES, "f_pos_greet_frontmid_r_001"),
    (DICT_FEMALE_FLIRT_IDLE, "idle_b"),
    (DICT_FEMALE_GESTURES, "f_pos_laugh_frontmid_r_002"),
];
const FEMALE_SOFT_REJECT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_DISMISS, "dismiss_02"),
    (DICT_FEMALE_GESTURES, "f_neg_shrug_frontmid_lr_001"),
    (DICT_FEMALE_DISMISS, "dismiss_03"),
    (DICT_FEMALE_GESTURES, "f_mock_wave_fronthigh_lr_001"),
];
const FEMALE_HARD_REJECT_CLIPS: &[(&str, &str)] = &[
    (DICT_FEMALE_GESTURES, "f_frust_midfing_fronthigh_r_001"),
    (DICT_FEMALE_DISMISS, "dismiss_02"),
    (DICT_FEMALE_GESTURES, "f_mock_wave_fronthigh_lr_001"),
];

const CLUB_ACCEPT_TOASTS: &[&str] = &[
    "She's into you — she's leaving the club with you! Take her back to your place.",
    "Smooth work! She's following you out of the club — head to your car or crib.",
    "You charmed her right off the floor — lead her outside and take her home.",
];
const STREET_ACCEPT_TOASTS: &[&str] = &[
    "Smooth rizz! She's coming with you — take her back to your place (or find a quiet car/wall).",
    "She's all yours — lead her to your car and head back to your crib.",
    "Clean pickup! She's following you now — GPS set to your nearest safehouse.",
];
const CLUB_REJECT_TOASTS: &[&str] = &[
    "\"Not tonight, honey. Save the lines for someone else.\"",
    "She rolls her eyes and waves you off across the club floor.",
    "\"Nice try, big guy. I'm not leaving the club with you.\"",
    "Rejected! She laughs you off and turns back to the music.",
];
const STREET_REJECT_TOASTS: &[&str] = &[
    "\"Keep walking, pal. Not interested.\"",
    "She scoffs, shakes her head, and brushes right past you.",
    "\"Seriously? Try that line on someone else.\"",
    "Curved! She waves you off and keeps moving down the block.",
];
const BOLD_REJECT_TOASTS: &[&str] = &[
    "\"In your dreams, creep! Get lost!\"",
    "She flips you off and walks straight away.",
    "\"Way too forward. Back off!\"",
];

const BOLD_NOT_YET_TOASTS: &[&str] = &[
    "\"Wow. Try that again, slower.\"",
    "\"Straight to that? You'll have to do better.\"",
];
const NOT_YET_TOASTS: &[&str] = &[
    "\"Cute. But it's not going to be that easy.\"",
    "\"Hm. Not sold yet. What else you got?\"",
    "\"That line? Really? Okay, talk to me.\"",
];
const CHAT_RIGHT_TOASTS: &[&str] = &["She smiles. That landed.", "She laughs. Keep going.", "She steps a little closer."];
const CHAT_WRONG_TOASTS: &[&str] = &["She looks away. Wrong move.", "\"Uh... okay.\" That didn't land.", "She checks her phone. You're losing her."];

/// One thing she says in the chat after a rejection. Her words hint at which reply fits.
struct ChatLine {
    her: &'static CStr,
    right: &'static CStr,
    wrong: &'static CStr,
}

const CHAT_LINES: &[ChatLine] = &[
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

/// Interest she needs for a yes; at 0 it's a final no.
const CHAT_INTEREST_GOAL: u8 = 4;

pub(super) fn is_flirt_target(flirter: ActiveProtagonist, ped: usize) -> bool {
    match flirter {
        ActiveProtagonist::Jason => is_ped_female_human(ped) && !is_lucia_ped(ped) && !is_mandy_ped(ped),
        ActiveProtagonist::Lucia => is_ped_male_human(ped) && !is_jason_ped(ped),
    }
}

const FLIRT_MAX_DIST_M: f32 = 3.2;
const FLIRT_MAX_DZ_M: f32 = 1.8;
const FLIRT_MIN_FACING_DOT: f32 = 0.25;
const AMBIENT_APPROACH_ABORT_DIST_M: f32 = 25.0;
const AMBIENT_APPROACH_TIMEOUT_MS: u64 = 12_000;
const AMBIENT_ACCEPT_BONUS_PCT: u32 = 15;
const FLIRT_ABORT_DIST_M: f32 = 6.5;
const REJECT_COOLDOWN_MS: u64 = 180_000; // 3 minutes per rejected ped handle
const REACTION_ACCEPT_DURATION_MS: u64 = 1_800;
const REACTION_REJECT_DURATION_MS: u64 = 2_400;
const SCAN_INTERVAL_MS: u64 = 180;

// ============================================================================
// Settings & Difficulty Presets (Pause Menu)
// ============================================================================

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlirtDifficulty {
    /// ~40% average rejection in clubs, ~50% average rejection on streets.
    Normal = 0,
    /// ~20% average rejection in clubs, ~25% average rejection on streets.
    Easy = 1,
    /// ~60% average rejection in clubs, ~70% average rejection on streets.
    Hard = 2,
    /// 0% rejection everywhere (always accepts).
    AlwaysYes = 3,
}

impl FlirtDifficulty {
    pub fn from_idx(idx: usize) -> Self {
        match idx {
            1 => Self::Easy,
            2 => Self::Hard,
            3 => Self::AlwaysYes,
            _ => Self::Normal,
        }
    }

    pub const fn labels() -> &'static [&'static str] {
        &[
            "Normal (40% Club / 50% Street Reject)",
            "Easy (20% Club / 25% Street Reject)",
            "Hard (60% Club / 70% Street Reject)",
            "Always Yes (0% Rejection)",
        ]
    }
}

static FLIRT_ENABLED: AtomicBool = AtomicBool::new(true);
static FLIRT_DIFFICULTY: AtomicU8 = AtomicU8::new(FlirtDifficulty::Normal as u8);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static LAST_PUMP_MS: AtomicU64 = AtomicU64::new(0);

pub fn is_enabled() -> bool {
    FLIRT_ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    FLIRT_ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("flirt toggle disabled");
    }
}

pub fn difficulty_idx() -> usize {
    FLIRT_DIFFICULTY.load(Ordering::Relaxed) as usize
}

pub fn set_difficulty_idx(idx: usize) {
    FLIRT_DIFFICULTY.store(FlirtDifficulty::from_idx(idx) as u8, Ordering::Relaxed);
}

#[inline]
pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

/// Pure helper returning the club/bar venue name if `arch_key` is a verified club/bar MLO.
pub fn club_name_for_arch_key(arch_key: u64) -> Option<&'static str> {
    if arch_key == 0 {
        return None;
    }
    CLUB_INTERIORS
        .iter()
        .find_map(|&(k, name)| (k == arch_key).then_some(name))
}

/// Live club context check: returns `Some(venue_name)` inside any verified club/bar interior
/// (or inside Shore Club proximity), or `None` on Vice City streets.
pub fn detect_club_context(pos: Vec3) -> Option<&'static str> {
    let h = get_interior_at_coords(pos);
    if h > 0 {
        if let Some((arch_key, _, _)) = interior_proxy_info(h) {
            if let Some(name) = club_name_for_arch_key(arch_key) {
                return Some(name);
            }
        }
    }
    if pos.dist_2d(SHORE_CLUB_CENTER) <= SHORE_CLUB_RADIUS_M && (pos.z - SHORE_CLUB_CENTER.z).abs() <= 10.0 {
        return Some("Shore Club");
    }
    None
}

/// Pure helper returning acceptance probability in `0..=100` for `(difficulty, is_club, approach)`.
pub fn acceptance_chance_pct(diff: FlirtDifficulty, is_club: bool, approach: FlirtApproach) -> u32 {
    if approach == FlirtApproach::WalkAway {
        return 0;
    }
    match (diff, is_club, approach) {
        (FlirtDifficulty::AlwaysYes, _, _) => 100,
        (FlirtDifficulty::Normal, true, FlirtApproach::Smooth) => 68,
        (FlirtDifficulty::Normal, true, FlirtApproach::Bold) => 52,
        (FlirtDifficulty::Normal, false, FlirtApproach::Smooth) => 56,
        (FlirtDifficulty::Normal, false, FlirtApproach::Bold) => 42,
        (FlirtDifficulty::Easy, true, FlirtApproach::Smooth) => 86,
        (FlirtDifficulty::Easy, true, FlirtApproach::Bold) => 74,
        (FlirtDifficulty::Easy, false, FlirtApproach::Smooth) => 80,
        (FlirtDifficulty::Easy, false, FlirtApproach::Bold) => 66,
        (FlirtDifficulty::Hard, true, FlirtApproach::Smooth) => 46,
        (FlirtDifficulty::Hard, true, FlirtApproach::Bold) => 32,
        (FlirtDifficulty::Hard, false, FlirtApproach::Smooth) => 36,
        (FlirtDifficulty::Hard, false, FlirtApproach::Bold) => 22,
        (_, _, FlirtApproach::WalkAway) => 0,
    }
}

fn effective_acceptance_chance_pct(
    diff: FlirtDifficulty,
    is_club: bool,
    approach: FlirtApproach,
    initiated_by_her: bool,
) -> u32 {
    let base = acceptance_chance_pct(diff, is_club, approach);
    if is_club && initiated_by_her && approach != FlirtApproach::WalkAway {
        (base + AMBIENT_ACCEPT_BONUS_PCT).min(100)
    } else {
        base
    }
}

/// Pure deterministic mixer producing `0..100` from live session entropy (`now_ms`, `handle`, `salt`).
#[inline]
pub(super) fn roll_0_99(now_ms: u64, handle: u32, salt: u64) -> u32 {
    let mut x = now_ms
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((handle as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(salt.wrapping_mul(0x94D0_49BB_1331_11EB));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x % 100) as u32
}

/// Pure forward-cone target scorer: returns `Some(score)` (lower = better) iff `target_pos` is
/// within `FLIRT_MAX_DIST_M`, `FLIRT_MAX_DZ_M`, and Jason's forward facing cone.
pub fn score_flirt_candidate(player_pos: Vec3, player_yaw: f32, target_pos: Vec3) -> Option<f32> {
    let dz = (target_pos.z - player_pos.z).abs();
    if dz > FLIRT_MAX_DZ_M {
        return None;
    }
    let dx = target_pos.x - player_pos.x;
    let dy = target_pos.y - player_pos.y;
    let dist_sq = dx * dx + dy * dy;
    if dist_sq < 0.09 || dist_sq > FLIRT_MAX_DIST_M * FLIRT_MAX_DIST_M {
        return None;
    }
    let dist = dist_sq.sqrt();
    // the Xbox title / RAGE yaw convention: fwd = (-sin(yaw), cos(yaw))
    let (sy, cy) = player_yaw.sin_cos();
    let fx = -sy;
    let fy = cy;
    let dot = (dx * fx + dy * fy) / dist;
    if dot < FLIRT_MIN_FACING_DOT {
        return None;
    }
    // Prefer closest woman directly in front of Jason.
    Some(dist - dot * 0.65)
}

// ============================================================================
// Runtime State Machine
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct PendingAnim {
    ped: usize,
    dict: &'static str,
    clip: &'static str,
    dict_hash: u32,
    clip_hash: u32,
    requested: bool,
    dispatched: bool,
    attempts: u8,
}

impl PendingAnim {
    fn new(ped: usize, dict: &'static str, clip: &'static str) -> Self {
        Self {
            ped,
            dict,
            clip,
            dict_hash: joaat32(dict),
            clip_hash: joaat32(clip),
            requested: false,
            dispatched: false,
            attempts: 18,
        }
    }
}

/// Jason winning her over after she said no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chat {
    interest: u8,
    /// Bit per `CHAT_LINES` entry already used, so she never repeats herself.
    used: u32,
    line: usize,
    /// Which button holds the fitting reply this round.
    right_is_accept: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChatResult {
    Continue,
    Won,
    Lost,
}

impl Chat {
    fn new(diff: FlirtDifficulty, opener: FlirtApproach) -> Self {
        let interest = if opener == FlirtApproach::Bold || diff == FlirtDifficulty::Hard { 1 } else { 2 };
        Self { interest, used: 0, line: 0, right_is_accept: true }
    }

    /// Picks her next line. `false` when she has nothing left to say.
    fn next_round(&mut self, roll: u32) -> bool {
        let left: Vec<usize> = (0..CHAT_LINES.len()).filter(|&i| self.used & (1 << i) == 0).collect();
        if left.is_empty() {
            return false;
        }
        self.line = left[(roll / 2) as usize % left.len()];
        self.used |= 1 << self.line;
        self.right_is_accept = roll % 2 == 0;
        true
    }

    fn answer(&mut self, approach: FlirtApproach) -> (bool, ChatResult) {
        let right = (approach == FlirtApproach::Smooth) == self.right_is_accept;
        self.interest = if right { self.interest.saturating_add(1) } else { self.interest.saturating_sub(1) };
        let result = match self.interest {
            0 => ChatResult::Lost,
            CHAT_INTEREST_GOAL.. => ChatResult::Won,
            _ => ChatResult::Continue,
        };
        (right, result)
    }

    fn title(&self) -> &'static CStr {
        match self.interest {
            0 | 1 => c"INTEREST 1 / 4",
            2 => c"INTEREST 2 / 4",
            _ => c"INTEREST 3 / 4",
        }
    }

    fn open(&self) {
        let l = &CHAT_LINES[self.line];
        let (accept, option) = if self.right_is_accept { (l.right, l.wrong) } else { (l.wrong, l.right) };
        crate::native_ui::open_flirt_chat_modal(self.title(), l.her, accept, option);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlirtPhase {
    Idle,
    Approaching { started_ms: u64 },
    /// VISE 3-choice alert page is open while Jason & the woman face each other.
    Choosing {
        started_ms: u64,
    },
    /// Reaction animation + native speech playing; transitions to `bootycall` adoption or walk-away.
    Reacting {
        accepted: bool,
        started_ms: u64,
    },
}

pub(super) struct CooldownList {
    entries: Vec<(u32, u64)>, // (entity_handle, expires_at_ms)
}

impl CooldownList {
    pub(super) const fn new() -> Self {
        Self { entries: Vec::new() }
    }

    pub(super) fn is_cooled_down(&mut self, handle: u32, now_ms: u64) -> bool {
        self.entries.retain(|&(_, exp)| exp > now_ms);
        self.entries.iter().any(|&(h, _)| h == handle)
    }

    pub(super) fn record(&mut self, handle: u32, now_ms: u64) {
        self.entries.retain(|&(h, exp)| h != handle && exp > now_ms);
        if self.entries.len() >= 32 {
            self.entries.remove(0);
        }
        self.entries.push((handle, now_ms.saturating_add(REJECT_COOLDOWN_MS)));
    }
}

struct FlirtState {
    phase: FlirtPhase,
    candidate_ped: usize,
    candidate_handle: u32,
    candidate_club: Option<&'static str>,
    target_ped: usize,
    target_handle: u32,
    target_club: Option<&'static str>,
    prompt_visible: bool,
    pending_start_flirt: bool,
    pending_approach: Option<FlirtApproach>,
    pending_abort: bool,
    last_scan_ms: u64,
    roll_counter: u64,
    jason_anim: Option<PendingAnim>,
    target_anim: Option<PendingAnim>,
    chat: Option<Chat>,
    ambient: crate::ambient::Schedule,
    ambient_initiated: bool,
    ambient_last_cmd_ms: u64,
    last_face_ms: u64,
    cooldowns: CooldownList,
}

impl FlirtState {
    const fn new() -> Self {
        Self {
            phase: FlirtPhase::Idle,
            candidate_ped: 0,
            candidate_handle: 0,
            candidate_club: None,
            target_ped: 0,
            target_handle: 0,
            target_club: None,
            prompt_visible: false,
            pending_start_flirt: false,
            pending_approach: None,
            pending_abort: false,
            last_scan_ms: 0,
            roll_counter: 0,
            jason_anim: None,
            target_anim: None,
            chat: None,
            ambient: crate::ambient::Schedule::new(),
            ambient_initiated: false,
            ambient_last_cmd_ms: 0,
            last_face_ms: 0,
            cooldowns: CooldownList::new(),
        }
    }
}

pub fn is_in_progress() -> bool {
    STATE.try_lock().map_or(true, |st| st.phase != FlirtPhase::Idle || st.pending_start_flirt)
}

static STATE: Mutex<FlirtState> = Mutex::new(FlirtState::new());

pub fn request_abort(reason: &str) {
    if let Ok(mut st) = STATE.lock() {
        let busy = st.phase != FlirtPhase::Idle || st.prompt_visible || st.pending_start_flirt;
        if busy {
            st.pending_abort = true;
            st.pending_start_flirt = false;
            st.pending_approach = None;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::info!("intimacy/flirt: abort requested ({reason})");
        }
    }
}

/// Frame-tick entry (called from `lib.rs::tick_frame` on every camera frame).
/// Scans for nearby eligible women in clubs/streets, polls the native `CUiPrompt`, and consumes
/// the player's choice from the VISE choice alert page.
pub fn tick_frame(foreground: bool, game_paused: bool, scene_active: bool) {
    let now = crate::now_ms();
    if !crate::is_enabled() || !is_enabled() {
        if HAS_SCRIPT_WORK.load(Ordering::Acquire) {
            request_abort("mod or flirt disabled");
        }
        return;
    }

    let Ok(mut st) = STATE.try_lock() else { return };

    // Always consume any pending VISE flirt choice alert page first so it never lingers.
    if matches!(st.phase, FlirtPhase::Choosing { .. }) {
        if let Some(approach) = crate::native_ui::take_flirt_choice() {
            st.pending_approach = Some(approach);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            tracing::info!("intimacy/flirt: player chose approach {approach:?}");
        }
    }

    if !foreground || game_paused || scene_active {
        if st.prompt_visible {
            st.candidate_ped = 0;
            st.candidate_handle = 0;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        crate::prompt::reset_flirt_latch();
        return;
    }

    let Some(player) = local_player_ped().filter(|&p| is_ped_live(p)) else {
        if st.phase != FlirtPhase::Idle || st.prompt_visible {
            st.pending_abort = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    };

    // Jason-only free-roam on-foot feature when no companion is already active.
    let companion_busy = crate::bootycall::active_companion_ped().is_some();
    let eligible_now = is_jason_ped(player)
        && !is_on_mission()
        && !is_ped_dead_or_dying(player)
        && ped_current_vehicle(player).is_none()
        && !is_cellphone_active()
        && !companion_busy;

    if !eligible_now {
        if st.phase != FlirtPhase::Idle || st.prompt_visible {
            st.pending_abort = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        crate::prompt::reset_flirt_latch();
        return;
    }

    if st.phase != FlirtPhase::Idle {
        let limit = if matches!(st.phase, FlirtPhase::Approaching { .. }) {
            AMBIENT_APPROACH_ABORT_DIST_M
        } else {
            FLIRT_ABORT_DIST_M
        };
        if let (Some(ppos), Some(tpos)) = (entity_world_pos(player), entity_world_pos(st.target_ped)) {
            if ppos.dist(tpos) > limit || !is_ped_live(st.target_ped) || is_ped_dead_or_dying(st.target_ped) {
                st.pending_abort = true;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        } else {
            st.pending_abort = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }

    // Idle: poll native `CUiPrompt` trigger if prompt is visible.
    if st.prompt_visible && !crate::native_ui::is_modal_open() && crate::prompt::poll_flirt_triggered() {
        if st.candidate_ped != 0 && is_ped_live(st.candidate_ped) {
            st.target_ped = st.candidate_ped;
            st.target_handle = st.candidate_handle;
            st.target_club = st.candidate_club;
            st.pending_start_flirt = true;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            return;
        }
    }

    // Throttle live `CPedPool` scan to ~5.5 Hz.
    if now.saturating_sub(st.last_scan_ms) < SCAN_INTERVAL_MS {
        return;
    }
    st.last_scan_ms = now;

    if crate::native_ui::is_modal_open() {
        if st.prompt_visible {
            st.candidate_ped = 0;
            st.candidate_handle = 0;
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }

    let Some(ppos) = entity_world_pos(player) else { return };
    let pyaw = entity_yaw(player);
    let club = detect_club_context(ppos);

    let mut best: Option<(f32, usize, u32)> = None;
    for_each_live_ped(player, |ped, tpos, _| {
        if is_ped_dead_or_dying(ped) || ped_current_vehicle(ped).is_some() {
            return;
        }
        if !is_ped_female_human(ped) || is_lucia_ped(ped) || is_mandy_ped(ped) {
            return;
        }
        let Some(handle) = entity_handle(ped) else { return };
        if st.cooldowns.is_cooled_down(handle, now) || crate::bootycall::is_dismissing_ped(ped, handle) {
            return;
        }
        let Some(score) = score_flirt_candidate(ppos, pyaw, tpos) else { return };
        if best.map_or(true, |(bs, _, _)| score < bs) {
            best = Some((score, ped, handle));
        }
    });

    // Preserve proximity-based manual interaction priority on standalone VISF.
    if best.is_none() && !st.prompt_visible && !st.pending_start_flirt && !st.pending_abort
        && crate::ambient::enabled() && crate::game_is_foreground()
    {
        let FlirtState { ambient, cooldowns, .. } = &mut *st;
        if let Some(candidate) = ambient.poll(now, ActiveProtagonist::Jason, player, ppos, cooldowns) {
            st.candidate_ped = 0;
            st.candidate_handle = 0;
            st.candidate_club = None;
            st.target_ped = candidate.ped;
            st.target_handle = candidate.handle;
            st.target_club = candidate.club;
            st.ambient_initiated = true;
            st.ambient_last_cmd_ms = 0;
            st.phase = FlirtPhase::Approaching { started_ms: now };
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
            return;
        }
    }

    let (new_ped, new_handle) = best.map_or((0, 0), |(_, p, h)| (p, h));
    if new_ped != st.candidate_ped || new_handle != st.candidate_handle || club != st.candidate_club {
        st.candidate_ped = new_ped;
        st.candidate_handle = new_handle;
        st.candidate_club = club;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

unsafe fn pump_anim_req_locked(req_opt: &mut Option<PendingAnim>) {
    let Some(req) = req_opt.as_mut() else { return };
    if req.dispatched {
        return;
    }
    if !is_ped_live(req.ped) || req.attempts == 0 {
        *req_opt = None;
        return;
    }
    req.attempts -= 1;
    unsafe {
        if !does_anim_dict_exist_locked(req.dict_hash) {
            tracing::warn!("intimacy/flirt: anim dict '{}' ({:#x}) not found", req.dict, req.dict_hash);
            *req_opt = None;
            return;
        }
        if !req.requested {
            request_anim_dict_locked(req.dict_hash);
            req.requested = true;
        }
        if !has_anim_dict_loaded_locked(req.dict_hash) {
            return;
        }
        let clip_ptr = get_anim_clip_locked(req.dict_hash, req.clip_hash);
        if clip_ptr == 0 {
            tracing::warn!(
                "intimacy/flirt: anim clip '{}' ({:#x}) not found in '{}'",
                req.clip,
                req.clip_hash,
                req.dict
            );
            *req_opt = None;
            return;
        }
        // Full-clip (`-1`), non-looping (`flags1 = 0`), primary standing (`flags2 = 0`), smooth 0.25 s blend.
        let task_ptr = task_scripted_anim_locked(req.ped, req.dict_hash, req.clip_hash, -1, 0, 0, 0.25, 0.25);
        tracing::info!(
            "intimacy/flirt: dispatched native anim '{}:{}' on ped={:#x} (ok={})",
            req.dict,
            req.clip,
            req.ped,
            task_ptr.is_some()
        );
        req.dispatched = true;
    }
}

fn finish_cleanup_locked(st: &mut FlirtState, clear_protection: bool) {
    crate::prompt::set_flirt_prompt(None);
    st.prompt_visible = false;
    if clear_protection {
        crate::undress::set_protected_companion_ped(0);
    }
    if matches!(st.phase, FlirtPhase::Choosing { .. }) {
        crate::native_ui::cancel_offer_modal(false);
    }
    // A chat that ends without a yes, however it ended, is a no for now.
    if st.chat.take().is_some() {
        let handle = st.target_handle;
        st.cooldowns.record(handle, crate::now_ms());
    }
    st.phase = FlirtPhase::Idle;
    st.target_ped = 0;
    st.target_handle = 0;
    st.target_club = None;
    st.pending_start_flirt = false;
    st.pending_approach = None;
    st.pending_abort = false;
    st.jason_anim = None;
    st.target_anim = None;
    st.ambient_initiated = false;
    st.ambient_last_cmd_ms = 0;
    st.last_face_ms = 0;
}

/// Script-thread pump called from `undress::pump_under_natives_lock` under `RVA_NATIVES_LOCK`.
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let Ok(mut st) = STATE.try_lock() else { return };

    // Atomically pull any VISE choice answer directly on the script thread too so a choice
    // dispatched between `tick_frame` calls can never be lost as an "external modal dismiss".
    if matches!(st.phase, FlirtPhase::Choosing { .. }) && st.pending_approach.is_none() {
        if let Some(approach) = crate::native_ui::take_flirt_choice() {
            st.pending_approach = Some(approach);
            tracing::info!("intimacy/flirt: player chose approach {approach:?} (script-thread)");
        }
    }

    let immediate = st.pending_abort || st.pending_start_flirt || st.pending_approach.is_some();
    if !immediate && now_ms.saturating_sub(LAST_PUMP_MS.load(Ordering::Relaxed)) < 80 {
        return;
    }
    LAST_PUMP_MS.store(now_ms, Ordering::Relaxed);

    // 0. Abort / disable cleanup
    if st.pending_abort || !crate::is_enabled() || !is_enabled()
        || (st.ambient_initiated && (!crate::ambient::enabled() || crate::is_scene_active()))
    {
        let should_clear_prot = crate::bootycall::active_companion_ped().is_none();
        finish_cleanup_locked(&mut st, should_clear_prot);
        st.candidate_ped = 0;
        st.candidate_handle = 0;
        HAS_SCRIPT_WORK.store(false, Ordering::Release);
        return;
    }

    // A candidate is only a pointer and generation until this script-thread check.
    // Repeat on every pump, including dialog choices and companion handoff.
    if st.ambient_initiated {
        let handle = st.target_handle;
        if !unsafe { crate::ambient::eligible_locked(ActiveProtagonist::Jason, st.target_ped, handle) } {
            st.ambient.skip(handle, now_ms);
            tracing::info!("intimacy/ambient: skipped ineligible club approach handle={handle:#x}");
            finish_cleanup_locked(&mut st, crate::bootycall::active_companion_ped().is_none());
            HAS_SCRIPT_WORK.store(false, Ordering::Release);
            return;
        }
        if matches!(st.phase, FlirtPhase::Approaching { .. }) && st.ambient_last_cmd_ms == 0 {
            st.ambient.started(now_ms, ActiveProtagonist::Jason);
            crate::undress::set_protected_companion_ped(st.target_ped);
            tracing::info!("intimacy/ambient: started club approach handle={handle:#x}");
        }
    }

    // A despawned NPC's address may already have been reused while the modal was open.
    if st.phase != FlirtPhase::Idle && (!is_ped_live(st.target_ped)
        || entity_handle(st.target_ped) != Some(st.target_handle)
        || is_ped_dead_or_dying(st.target_ped) || ped_current_vehicle(st.target_ped).is_some())
    {
        finish_cleanup_locked(&mut st, true);
        HAS_SCRIPT_WORK.store(false, Ordering::Release);
        return;
    }

    // 1. Start Flirt -> turn face-to-face, protect target ped, open VISE 3-choice alert page
    if st.pending_start_flirt {
        st.pending_start_flirt = false;
        let player = match local_player_ped().filter(|&p| is_ped_live(p)) {
            Some(p) => p,
            None => {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            }
        };
        let target = st.target_ped;
        if !is_ped_live(target) || is_ped_dead_or_dying(target) || entity_handle(target) != Some(st.target_handle) {
            finish_cleanup_locked(&mut st, true);
            HAS_SCRIPT_WORK.store(false, Ordering::Release);
            return;
        }
        crate::prompt::set_flirt_prompt(None);
        st.prompt_visible = false;
        crate::undress::set_protected_companion_ped(target);
        unsafe {
            clear_ped_tasks_real_locked(target);
            let _ = task_turn_ped_to_face_entity_locked(player, target, 2500);
            let _ = task_turn_ped_to_face_entity_locked(target, player, 4000);
        }
        let is_club = st.target_club.is_some();
        crate::native_ui::open_flirt_choice_modal(is_club, st.target_club, false);
        st.phase = FlirtPhase::Choosing { started_ms: now_ms };
        tracing::info!(
            "intimacy/flirt: started interaction with ped={target:#x} (handle={:#x}, club={:?})",
            st.target_handle,
            st.target_club
        );
        return;
    }

    // 2. Process chosen approach from the VISE choice alert page
    if let Some(approach) = st.pending_approach.take() {
        let player = match local_player_ped().filter(|&p| is_ped_live(p)) {
            Some(p) => p,
            None => {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            }
        };
        let target = st.target_ped;
        if approach == FlirtApproach::WalkAway
            || !is_ped_live(target)
            || is_ped_dead_or_dying(target)
            || entity_handle(target) != Some(st.target_handle)
        {
            if is_ped_live(target) && entity_handle(target) == Some(st.target_handle) && !is_ped_dead_or_dying(target) {
                if st.ambient_initiated {
                    let handle = st.target_handle;
                    st.cooldowns.record(handle, now_ms);
                } else {
                    unsafe {
                        let _ = task_wander_standard_locked(target, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                    }
                }
            }
            finish_cleanup_locked(&mut st, true);
            HAS_SCRIPT_WORK.store(false, Ordering::Release);
            return;
        }

        let is_club = st.target_club.is_some();
        let diff = FlirtDifficulty::from_idx(difficulty_idx());
        // Only the opener rolls for acceptance. Chat replies use the interest meter.
        let chat_answer = st.chat.as_mut().map(|c| c.answer(approach));
        let chance = match chat_answer {
            Some((_, ChatResult::Won)) => 100,
            Some(_) => 0,
            None => effective_acceptance_chance_pct(diff, is_club, approach, st.ambient_initiated),
        };
        st.roll_counter = st.roll_counter.wrapping_add(1);
        let roll = roll_0_99(now_ms, st.target_handle, st.roll_counter);
        let accepted = roll < chance;
        let final_no = matches!(chat_answer, Some((_, ChatResult::Lost)));
        if accepted {
            st.chat = None;
        } else if st.chat.is_none() {
            st.chat = Some(Chat::new(diff, approach));
        }

        // Jason opener gesture + native greet speech
        let j_clips = match approach {
            FlirtApproach::Bold => JASON_BOLD_CLIPS,
            _ => JASON_SMOOTH_CLIPS,
        };
        let j_clip = j_clips[(roll as usize) % j_clips.len()];
        st.jason_anim = Some(PendingAnim::new(player, DICT_JASON_GESTURES, j_clip));
        crate::audio::request_ambient_speech(player, &[CTX_GREET_FRIENDLY]);

        if accepted {
            let (f_dict, f_clip) = FEMALE_ACCEPT_CLIPS[(roll as usize) % FEMALE_ACCEPT_CLIPS.len()];
            st.target_anim = Some(PendingAnim::new(target, f_dict, f_clip));
            crate::audio::request_ambient_speech(target, &[CTX_GREET_FRIENDLY]);
            let pool = if is_club { CLUB_ACCEPT_TOASTS } else { STREET_ACCEPT_TOASTS };
            let msg = pool[(roll as usize) % pool.len()];
            let title = st.target_club.unwrap_or("VICE CITY FLIRT");
            crate::undress::request_toast(&title.to_uppercase(), msg, 5.5);
            crate::haptics::trigger_accent_pulse(0.70);
            crate::trigger_pad_rumble_fallback(110, 120.0);
        } else if !final_no {
            let right = matches!(chat_answer, Some((true, _)));
            let clips = if right { FEMALE_ACCEPT_CLIPS } else { FEMALE_SOFT_REJECT_CLIPS };
            let (f_dict, f_clip) = clips[(roll as usize) % clips.len()];
            st.target_anim = Some(PendingAnim::new(target, f_dict, f_clip));
            if right {
                crate::audio::request_ambient_speech(target, &[CTX_GREET_FRIENDLY]);
            }
            let pool = match (chat_answer, approach) {
                (Some((true, _)), _) => CHAT_RIGHT_TOASTS,
                (Some(_), _) => CHAT_WRONG_TOASTS,
                (None, FlirtApproach::Bold) => BOLD_NOT_YET_TOASTS,
                (None, _) => NOT_YET_TOASTS,
            };
            crate::undress::request_toast("FLIRT", pool[(roll as usize) % pool.len()], 2.5);
        } else {
            // Which button she was lost on says nothing about how hard Jason came on.
            let approach = FlirtApproach::Smooth;
            let r_clips = match approach {
                FlirtApproach::Bold => FEMALE_HARD_REJECT_CLIPS,
                _ => FEMALE_SOFT_REJECT_CLIPS,
            };
            let (f_dict, f_clip) = r_clips[(roll as usize) % r_clips.len()];
            st.target_anim = Some(PendingAnim::new(target, f_dict, f_clip));
            match approach {
                FlirtApproach::Bold => {
                    crate::audio::request_ambient_speech(target, &[CTX_GENERIC_CURSE_HIGH, CTX_GET_LOST, CTX_GENERIC_SHOCKED]);
                }
                _ => {
                    crate::audio::request_ambient_speech(target, &[CTX_GET_LOST, CTX_GENERIC_CURSE_HIGH, CTX_GENERIC_SHOCKED]);
                }
            }
            let pool = if approach == FlirtApproach::Bold {
                BOLD_REJECT_TOASTS
            } else if is_club {
                CLUB_REJECT_TOASTS
            } else {
                STREET_REJECT_TOASTS
            };
            let msg = pool[(roll as usize) % pool.len()];
            let title = if is_club { "REJECTED AT THE CLUB" } else { "REJECTED" };
            crate::undress::request_toast(title, msg, 4.5);
        }

        tracing::info!(
            "intimacy/flirt: roll={roll} vs chance={chance}% ({diff:?}, is_club={is_club}, approach={approach:?}) -> accepted={accepted} (ped={target:#x}, chat={:?})",
            st.chat
        );
        st.phase = FlirtPhase::Reacting { accepted, started_ms: now_ms };
        return;
    }

    // 3. Advance active phase
    match st.phase {
        FlirtPhase::Idle => {
            if st.candidate_ped != 0 && is_ped_live(st.candidate_ped) {
                let lbl = match st.candidate_club {
                    Some(club) => format!("Flirt ({club})"),
                    None => "Flirt".to_string(),
                };
                crate::prompt::set_flirt_prompt(Some(&lbl));
                st.prompt_visible = true;
            } else if st.prompt_visible {
                crate::prompt::set_flirt_prompt(None);
                st.prompt_visible = false;
            }
            if !st.prompt_visible {
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
            }
        }
        FlirtPhase::Approaching { started_ms } => {
            let player = match local_player_ped().filter(|&p| is_ped_live(p)) {
                Some(p) => p,
                None => {
                    finish_cleanup_locked(&mut st, true);
                    HAS_SCRIPT_WORK.store(false, Ordering::Release);
                    return;
                }
            };
            let target = st.target_ped;
            let (Some(ppos), Some(tpos)) = (entity_world_pos(player), entity_world_pos(target)) else {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            };
            let dist = ppos.dist_2d(tpos);
            let elapsed = now_ms.saturating_sub(started_ms);
            if dist > AMBIENT_APPROACH_ABORT_DIST_M || elapsed >= AMBIENT_APPROACH_TIMEOUT_MS {
                tracing::info!(
                    "intimacy/flirt: ambient woman approach timed out/aborted (dist={dist:.1}m, elapsed={elapsed}ms)"
                );
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
                return;
            }
            if dist <= 3.6 && !crate::native_ui::is_modal_open() {
                // Don't interrupt the player's input to force a turn.
                unsafe {
                    let _ = task_turn_ped_to_face_entity_locked(target, player, crate::ambient::COMMAND_MS);
                }
                st.last_face_ms = now_ms;
                crate::native_ui::open_flirt_choice_modal(true, st.target_club, true);
                st.phase = FlirtPhase::Choosing { started_ms: now_ms };
                tracing::info!(
                    "intimacy/flirt: ambient woman reached Jason (ped={target:#x}, handle={:#x}, club={:?}) -> modal",
                    st.target_handle,
                    st.target_club
                );
                return;
            }
            if st.ambient_last_cmd_ms == 0 || now_ms.saturating_sub(st.ambient_last_cmd_ms) >= 1_200 {
                let Some((wpos, wyaw)) = crate::ambient::walk_target(ppos, tpos, crate::rva::probe_clear_floor) else {
                    tracing::warn!("intimacy/flirt: no clear approach floor near {ppos:?}, NPC at {tpos:?}");
                    finish_cleanup_locked(&mut st, true);
                    HAS_SCRIPT_WORK.store(false, Ordering::Release);
                    return;
                };
                let remaining = AMBIENT_APPROACH_TIMEOUT_MS.saturating_sub(elapsed) as i32;
                let ok = unsafe {
                    task_follow_nav_mesh_to_coord_locked(target, wpos, 1.25, remaining.min(crate::ambient::COMMAND_MS), 1.5, wyaw)
                };
                if !ok {
                    finish_cleanup_locked(&mut st, true);
                    HAS_SCRIPT_WORK.store(false, Ordering::Release);
                    return;
                }
                if st.ambient_last_cmd_ms == 0 {
                    crate::undress::request_toast("SHE'S INTERESTED", "A woman is walking over to you...", 3.0);
                }
                st.ambient_last_cmd_ms = now_ms;
            }
        }
        FlirtPhase::Choosing { started_ms } => {
            if st.ambient_initiated && now_ms.saturating_sub(st.last_face_ms) >= 1_200
                && let Some(player) = local_player_ped().filter(|&p| is_ped_live(p))
            {
                st.last_face_ms = now_ms;
                unsafe {
                    let _ = task_turn_ped_to_face_entity_locked(st.target_ped, player, crate::ambient::COMMAND_MS);
                }
            }
            // Allow 600 ms grace for the VISE choice alert page to open before checking external dismiss.
            if now_ms.saturating_sub(started_ms) >= 600
                && !crate::native_ui::is_modal_open()
                && st.pending_approach.is_none()
            {
                finish_cleanup_locked(&mut st, true);
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
            }
        }
        FlirtPhase::Reacting { accepted, started_ms } => {
            unsafe {
                pump_anim_req_locked(&mut st.jason_anim);
                pump_anim_req_locked(&mut st.target_anim);
            }
            let dur = if accepted {
                REACTION_ACCEPT_DURATION_MS
            } else if st.chat.is_some_and(|c| c.interest > 0) {
                1_200
            } else {
                REACTION_REJECT_DURATION_MS
            };
            if now_ms.saturating_sub(started_ms) >= dur {
                let target = st.target_ped;
                let handle = st.target_handle;
                let club = st.target_club;
                let alive = is_ped_live(target) && entity_handle(target) == Some(handle);
                // The last round's dialog may still be closing.
                if !accepted && st.chat.is_some() && crate::native_ui::is_modal_open() && now_ms.saturating_sub(started_ms) < dur + 2_000 {
                    return;
                }
                if !accepted && alive && !crate::native_ui::is_modal_open() {
                    st.roll_counter = st.roll_counter.wrapping_add(1);
                    let roll = roll_0_99(now_ms, handle, st.roll_counter);
                    if let Some(chat) = st.chat.as_mut().filter(|c| c.interest > 0) {
                        if chat.next_round(roll) {
                            // One facing task per round. Normal world events can interrupt it.
                            if let Some(player) = local_player_ped().filter(|&p| is_ped_live(p)) {
                                unsafe { let _ = task_turn_ped_to_face_entity_locked(target, player, 4000); }
                            }
                            chat.open();
                            st.jason_anim = None;
                            st.target_anim = None;
                            st.phase = FlirtPhase::Choosing { started_ms: now_ms };
                            return;
                        }
                    }
                }
                if accepted && alive {
                    let display_name = match club {
                        Some(_) => "Club Date",
                        None => "Vice City Date",
                    };
                    // Keep protection active across handoff to `bootycall::request_adopt_live_companion`!
                    finish_cleanup_locked(&mut st, false);
                    crate::bootycall::request_adopt_live_companion(target, display_name, club.is_some());
                    tracing::info!(
                        "intimacy/flirt: reaction complete -> handed ped={target:#x} to bootycall as '{display_name}'"
                    );
                } else {
                    if !st.ambient_initiated && is_ped_live(target) && entity_handle(target) == Some(handle) {
                        unsafe {
                            clear_ped_tasks_real_locked(target);
                            let _ = task_wander_standard_locked(target, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                        }
                    }
                    finish_cleanup_locked(&mut st, true);
                }
                HAS_SCRIPT_WORK.store(false, Ordering::Release);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn club_arch_keys_match_verified_interiors() {
        assert_eq!(club_name_for_arch_key(0xA759_5277_6FFE_DEE3), Some("Jack of Hearts"));
        assert_eq!(club_name_for_arch_key(0xCE36_ABD4_777C_722A), Some("Jack of Hearts"));
        assert_eq!(club_name_for_arch_key(0xCB58_FA30_4711_DF48), Some("Delights Cabaret"));
        assert_eq!(club_name_for_arch_key(0xB72C_8E35_42D5_07EE), Some("NINE1NINE"));
        assert_eq!(club_name_for_arch_key(0x9121_A41E_2241_A178), Some("The Vault"));
        assert_eq!(club_name_for_arch_key(0xD808_06E8_9B85_D648), Some("Doigt d'Or"));
        assert_eq!(club_name_for_arch_key(0x5A92_3C16_08FC_EFB5), Some("Vice Strip Club"));
        assert_eq!(club_name_for_arch_key(0), None);
        assert_eq!(club_name_for_arch_key(0x1234_5678), None);
    }

    #[test]
    fn cancelled_approach_forgets_target_and_pending_choice() {
        let mut st = FlirtState::new();
        st.phase = FlirtPhase::Approaching { started_ms: 100 };
        st.target_ped = 123;
        st.target_handle = 42;
        st.pending_approach = Some(FlirtApproach::Bold);
        st.ambient_initiated = true;
        st.ambient_last_cmd_ms = 120;
        finish_cleanup_locked(&mut st, true);
        assert_eq!(st.phase, FlirtPhase::Idle);
        assert_eq!((st.target_ped, st.target_handle, st.ambient_last_cmd_ms), (0,0,0));
        assert!(st.pending_approach.is_none() && !st.ambient_initiated);
    }

    #[test]
    fn ambient_initiated_bonus_increases_acceptance_capped_at_100() {
        for opener in [FlirtApproach::Smooth, FlirtApproach::Bold] {
            let base = acceptance_chance_pct(FlirtDifficulty::Normal, true, opener);
            assert_eq!(effective_acceptance_chance_pct(FlirtDifficulty::Normal, true, opener, false), base);
            assert_eq!(effective_acceptance_chance_pct(FlirtDifficulty::Normal, true, opener, true), base + 15);
            assert_eq!(
                effective_acceptance_chance_pct(FlirtDifficulty::Normal, false, opener, true),
                acceptance_chance_pct(FlirtDifficulty::Normal, false, opener)
            );
        }
        assert_eq!(
            effective_acceptance_chance_pct(FlirtDifficulty::AlwaysYes, true, FlirtApproach::Bold, true),
            100
        );
        assert_eq!(
            effective_acceptance_chance_pct(FlirtDifficulty::Normal, true, FlirtApproach::WalkAway, true),
            0
        );
    }

    #[test]
    fn acceptance_curve_favors_clubs_and_smooth_approach() {
        for diff in [FlirtDifficulty::Normal, FlirtDifficulty::Easy, FlirtDifficulty::Hard] {
            let cs = acceptance_chance_pct(diff, true, FlirtApproach::Smooth);
            let cb = acceptance_chance_pct(diff, true, FlirtApproach::Bold);
            let ss = acceptance_chance_pct(diff, false, FlirtApproach::Smooth);
            let sb = acceptance_chance_pct(diff, false, FlirtApproach::Bold);
            assert!(cs > cb, "club smooth ({cs}) > club bold ({cb})");
            assert!(ss > sb, "street smooth ({ss}) > street bold ({sb})");
            assert!(cs > ss, "club ({cs}) > street ({ss})");
            assert!(cb > sb, "club bold ({cb}) > street bold ({sb})");
        }
        assert_eq!(acceptance_chance_pct(FlirtDifficulty::AlwaysYes, false, FlirtApproach::Bold), 100);
        assert_eq!(acceptance_chance_pct(FlirtDifficulty::AlwaysYes, true, FlirtApproach::WalkAway), 0);
    }

    #[test]
    fn cooldown_blocks_immediate_retry_and_expires() {
        let mut cd = CooldownList::new();
        assert!(!cd.is_cooled_down(0x1111, 1000));
        cd.record(0x1111, 1000);
        assert!(cd.is_cooled_down(0x1111, 1000 + REJECT_COOLDOWN_MS - 1));
        assert!(!cd.is_cooled_down(0x1111, 1000 + REJECT_COOLDOWN_MS + 1));
    }

    #[test]
    fn chat_is_won_by_reading_her_right() {
        use FlirtApproach::{Bold, Smooth};
        let play = |diff, opener, right: &[bool]| {
            let mut c = Chat::new(diff, opener);
            let mut last = ChatResult::Continue;
            for (i, &r) in right.iter().enumerate() {
                assert_eq!(last, ChatResult::Continue);
                assert!(c.next_round(i as u32 * 7));
                let pick = if c.right_is_accept == r { Smooth } else { Bold };
                let (was_right, res) = c.answer(pick);
                assert_eq!(was_right, r);
                last = res;
            }
            last
        };
        let n = FlirtDifficulty::Normal;
        assert_eq!(play(n, Smooth, &[true, true]), ChatResult::Won);
        assert_eq!(play(n, Smooth, &[false, false]), ChatResult::Lost);
        assert_eq!(play(n, Smooth, &[false, true, true, true]), ChatResult::Won);
        assert_eq!(play(n, Bold, &[true, true, true]), ChatResult::Won);
        assert_eq!(play(n, Bold, &[false]), ChatResult::Lost);
        assert_eq!(play(FlirtDifficulty::Hard, Smooth, &[false]), ChatResult::Lost);
    }

    #[test]
    fn she_never_repeats_herself_and_buttons_vary() {
        let mut c = Chat::new(FlirtDifficulty::Normal, FlirtApproach::Smooth);
        let mut seen = std::collections::HashSet::new();
        let mut sides = std::collections::HashSet::new();
        for i in 0..CHAT_LINES.len() as u32 {
            assert!(c.next_round(i * 13 % 100));
            assert!(seen.insert(c.line));
            sides.insert(c.right_is_accept);
        }
        assert_eq!(sides.len(), 2);
        assert!(!c.next_round(5));
    }

    #[test]
    fn forward_cone_filters_behind_and_distant_peds() {
        // Yaw = 0 => forward is +Y (0, 1)
        let p = Vec3::new(0.0, 0.0, 5.0);
        assert!(score_flirt_candidate(p, 0.0, Vec3::new(0.0, 2.0, 5.0)).is_some());
        assert!(score_flirt_candidate(p, 0.0, Vec3::new(0.0, -2.0, 5.0)).is_none()); // behind
        assert!(score_flirt_candidate(p, 0.0, Vec3::new(0.0, 4.5, 5.0)).is_none()); // too far
        assert!(score_flirt_candidate(p, 0.0, Vec3::new(0.0, 2.0, 8.0)).is_none()); // wrong floor
    }
}

}
