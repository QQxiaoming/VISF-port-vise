//! Tuning values for the Kino141 NPC-environment features (witness, cheer, npc_sex),
//! read from `mods.ini` style VISE switches. Ported from `mods/intimacy/src/extra_switches.rs`.

use std::sync::atomic::{AtomicBool, Ordering};

/// A game animation (`dict` + `clip` hashes) played after a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GameAnim {
    pub dict: u32,
    pub clip: u32,
    pub reverse: bool,
}

impl GameAnim {
    pub const NONE: Self = Self {
        dict: 0,
        clip: 0,
        reverse: false,
    };
    pub fn is_complete(self) -> bool {
        self.dict != 0 && self.clip != 0
    }
}

/// Static protagonist names used in notifications.
#[derive(Clone, Copy, Debug)]
pub struct Names {
    pub lucia: &'static str,
    pub jason: &'static str,
}

pub fn names() -> Names {
    Names {
        lucia: "Lucia",
        jason: "Jason",
    }
}

/// Feature master switches (default off / opt-in like the rest of the VISE port).
macro_rules! sw {
    ($name:ident, $init:expr) => {
        pub(crate) static $name: AtomicBool = AtomicBool::new($init);
    };
}
sw!(WITNESS_ON, false);
sw!(CROWD_ON, true);
sw!(NPC_SEX_ON, false);
sw!(STAGE_ON, true);

pub(crate) fn witness_enabled() -> bool {
    WITNESS_ON.load(Ordering::Acquire)
}
pub(crate) fn set_witness_enabled(on: bool) {
    WITNESS_ON.store(on, Ordering::Release);
}
pub(crate) fn crowd_enabled() -> bool {
    CROWD_ON.load(Ordering::Acquire)
}
pub(crate) fn set_crowd_enabled(on: bool) {
    CROWD_ON.store(on, Ordering::Release);
}
pub(crate) fn npc_sex_enabled() -> bool {
    NPC_SEX_ON.load(Ordering::Acquire)
}
pub(crate) fn set_npc_sex_enabled(on: bool) {
    NPC_SEX_ON.store(on, Ordering::Release);
}
pub(crate) fn stage_enabled() -> bool {
    STAGE_ON.load(Ordering::Acquire)
}
pub(crate) fn set_stage_enabled(on: bool) {
    STAGE_ON.store(on, Ordering::Release);
}

macro_rules! num {
    ($name:ident, $ty:ty, $init:expr) => {
        pub(crate) static $name: std::sync::atomic::AtomicU32 =
            std::sync::atomic::AtomicU32::new($init as u32);
    };
}
num!(WIT_RADIUS_MILLI, u32, 18_000);
num!(WIT_LOOK_MS, u32, 4_000);
num!(WIT_WALK_CHANCE_MILLI, u32, 400);
num!(WIT_WALK_M, u32, 30);
num!(WIT_COOLDOWN_SECS, u32, 120);
num!(WIT_MAX, u32, 3);

num!(CROWD_RADIUS_MILLI, u32, 40_000);
num!(CROWD_WATCH_MILLI, u32, 3_200);
num!(CROWD_MAX, u32, 8);
num!(CROWD_PER_SECOND, u32, 6);
num!(CROWD_SPEED_MILLI, u32, 2_800);

num!(NS_RADIUS_MILLI, u32, 30_000);
num!(NS_APPROACH_MILLI, u32, 15_000);
num!(NS_CHECK_SECS, u32, 1);
num!(NS_APPROACH_CHANCE_MILLI, u32, 1_000);
num!(NS_ACCEPT_CHANCE_MILLI, u32, 700);
num!(NS_MIN_SECS, u32, 5);
num!(NS_MAX_SECS, u32, 10);
num!(NS_COOLDOWN_SECS, u32, 300);
num!(NS_F_COOLDOWN_SECS, u32, 60);
num!(NS_WALK_AWAY_M, u32, 30);
num!(NS_RUN_AWAY_M, u32, 45);
num!(NS_START_SPEED_MILLI, u32, 600);
num!(NS_HIGH_SPEED_MILLI, u32, 1_800);
num!(NS_RAMP_SECS_MILLI, u32, 3_000);
num!(NS_APPROACH_TIMEOUT_SECS, u32, 25);
num!(NS_APPROACH_SPEED_MILLI, u32, 2_000);
num!(NS_PROMPT_SECS, u32, 12);
num!(NS_PAY_MIN, u32, 50);
num!(NS_PAY_MAX, u32, 150);
num!(HURT_DELAY_MS, u32, 600);

// Lucia stage show (A) tuning, from Kino141 `extra_switches.rs` `[lucia_stage]`.
num!(STAGE_PROMPT_CM, u32, 200);
num!(STAGE_PAUSE_MS, u32, 5_000);
num!(STAGE_MEN, u32, 4);
num!(STAGE_TIP_EVERY_MS, u32, 5_500);
num!(STAGE_TIP_USD, u32, 75);
num!(STAGE_HYPE_BONUS_PCT, u32, 50);
num!(STAGE_HYPE_RANGE_M, u32, 4);

/// Snapshot of the Lucia stage-show tuning values.
#[derive(Clone, Copy, Debug)]
pub struct StageTuning {
    pub enabled: bool,
    pub prompt_m: f32,
    pub pause_ms: u64,
    pub men: u32,
    pub tip_every_ms: u64,
    pub tip_usd: u32,
    pub hype_bonus: f32,
    pub hype_range_m: f32,
}

pub fn stage() -> StageTuning {
    StageTuning {
        enabled: stage_enabled(),
        prompt_m: STAGE_PROMPT_CM.load(Ordering::Acquire) as f32 * 0.01,
        pause_ms: STAGE_PAUSE_MS.load(Ordering::Acquire) as u64,
        men: STAGE_MEN.load(Ordering::Acquire),
        tip_every_ms: STAGE_TIP_EVERY_MS.load(Ordering::Acquire) as u64,
        tip_usd: STAGE_TIP_USD.load(Ordering::Acquire),
        hype_bonus: STAGE_HYPE_BONUS_PCT.load(Ordering::Acquire) as f32 * 0.01,
        hype_range_m: STAGE_HYPE_RANGE_M.load(Ordering::Acquire) as f32,
    }
}

pub(crate) fn stage_prompt_cm() -> i32 {
    STAGE_PROMPT_CM.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_prompt_cm(v: i32) {
    STAGE_PROMPT_CM.store(v.clamp(100, 320) as u32, Ordering::Release);
}
pub(crate) fn stage_pause_ms() -> i32 {
    STAGE_PAUSE_MS.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_pause_ms(v: i32) {
    STAGE_PAUSE_MS.store(v.max(0) as u32, Ordering::Release);
}
pub(crate) fn stage_men() -> i32 {
    STAGE_MEN.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_men(v: i32) {
    STAGE_MEN.store(v.clamp(0, 4) as u32, Ordering::Release);
}
pub(crate) fn stage_tip_every_ms() -> i32 {
    STAGE_TIP_EVERY_MS.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_tip_every_ms(v: i32) {
    STAGE_TIP_EVERY_MS.store(v.clamp(2_000, 60_000) as u32, Ordering::Release);
}
pub(crate) fn stage_tip_usd() -> i32 {
    STAGE_TIP_USD.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_tip_usd(v: i32) {
    STAGE_TIP_USD.store(v.clamp(50, 1_000) as u32, Ordering::Release);
}
pub(crate) fn stage_hype_bonus_pct() -> i32 {
    STAGE_HYPE_BONUS_PCT.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_hype_bonus_pct(v: i32) {
    STAGE_HYPE_BONUS_PCT.store(v.clamp(0, 300) as u32, Ordering::Release);
}
pub(crate) fn stage_hype_range_m() -> i32 {
    STAGE_HYPE_RANGE_M.load(Ordering::Acquire) as i32
}
pub(crate) fn set_stage_hype_range_m(v: i32) {
    STAGE_HYPE_RANGE_M.store(v.clamp(1, 15) as u32, Ordering::Release);
}

pub(crate) fn npc_sex_lucia_pay_min() -> i32 {
    NS_PAY_MIN.load(Ordering::Acquire) as i32
}
pub(crate) fn set_npc_sex_lucia_pay_min(v: i32) {
    NS_PAY_MIN.store(v.max(0) as u32, Ordering::Release);
}
pub(crate) fn npc_sex_lucia_pay_max() -> i32 {
    NS_PAY_MAX.load(Ordering::Acquire) as i32
}
pub(crate) fn set_npc_sex_lucia_pay_max(v: i32) {
    NS_PAY_MAX.store(v.max(0) as u32, Ordering::Release);
}

/// Snapshot of the tuning values each NPC feature needs.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    // witness
    pub witness_radius_m: f32,
    pub witness_look_ms: u64,
    pub witness_walk_away_chance: f32,
    pub witness_walk_away_m: f32,
    pub witness_cooldown_secs: u64,
    pub witness_max_at_once: u32,
    // crowd
    pub crowd_radius_m: f32,
    pub crowd_watch_m: f32,
    pub crowd_max: u32,
    pub crowd_per_second: u32,
    pub crowd_speed: f32,
    pub crowd_player_scenes: bool,
    pub crowd_npc_scenes: bool,
    // npc_sex
    pub npc_sex_radius_m: f32,
    pub npc_sex_approach_m: f32,
    pub npc_sex_check_secs: u64,
    pub npc_sex_approach_chance: f32,
    pub npc_sex_accept_chance: f32,
    pub npc_sex_min_secs: u64,
    pub npc_sex_max_secs: u64,
    pub npc_sex_cooldown_secs: u64,
    pub npc_sex_female_cooldown_secs: u64,
    pub npc_sex_walk_away_m: f32,
    pub npc_sex_run_away_m: f32,
    pub npc_sex_start_speed: f32,
    pub npc_sex_high_speed: f32,
    pub npc_sex_ramp_secs: f32,
    pub npc_sex_approach_timeout_secs: u64,
    pub npc_sex_approach_speed: f32,
    pub npc_sex_police_join: bool,
    pub npc_sex_ask_player: bool,
    pub npc_sex_knockdown_player: bool,
    pub npc_sex_prompt_secs: u64,
    pub npc_sex_lucia_pay_min: u32,
    pub npc_sex_lucia_pay_max: u32,
    pub npc_sex_doggy: bool,
    pub npc_sex_missionary: bool,
    pub npc_sex_blowjob: bool,
    pub npc_sex_deepthroat: bool,
    pub npc_sex_prone_bone: bool,
    pub hurt_female: GameAnim,
    pub hurt_male: GameAnim,
    pub hurt_delay_ms: u64,
}

pub fn get() -> Tuning {
    Tuning {
        witness_radius_m: WIT_RADIUS_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        witness_look_ms: WIT_LOOK_MS.load(Ordering::Acquire) as u64,
        witness_walk_away_chance: WIT_WALK_CHANCE_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        witness_walk_away_m: WIT_WALK_M.load(Ordering::Acquire) as f32,
        witness_cooldown_secs: WIT_COOLDOWN_SECS.load(Ordering::Acquire) as u64,
        witness_max_at_once: WIT_MAX.load(Ordering::Acquire),
        crowd_radius_m: CROWD_RADIUS_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        crowd_watch_m: CROWD_WATCH_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        crowd_max: CROWD_MAX.load(Ordering::Acquire),
        crowd_per_second: CROWD_PER_SECOND.load(Ordering::Acquire),
        crowd_speed: CROWD_SPEED_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        crowd_player_scenes: true,
        crowd_npc_scenes: true,
        npc_sex_radius_m: NS_RADIUS_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_approach_m: NS_APPROACH_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_check_secs: NS_CHECK_SECS.load(Ordering::Acquire) as u64,
        npc_sex_approach_chance: NS_APPROACH_CHANCE_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_accept_chance: NS_ACCEPT_CHANCE_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_min_secs: NS_MIN_SECS.load(Ordering::Acquire) as u64,
        npc_sex_max_secs: NS_MAX_SECS.load(Ordering::Acquire) as u64,
        npc_sex_cooldown_secs: NS_COOLDOWN_SECS.load(Ordering::Acquire) as u64,
        npc_sex_female_cooldown_secs: NS_F_COOLDOWN_SECS.load(Ordering::Acquire) as u64,
        npc_sex_walk_away_m: NS_WALK_AWAY_M.load(Ordering::Acquire) as f32,
        npc_sex_run_away_m: NS_RUN_AWAY_M.load(Ordering::Acquire) as f32,
        npc_sex_start_speed: NS_START_SPEED_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_high_speed: NS_HIGH_SPEED_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_ramp_secs: NS_RAMP_SECS_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_approach_timeout_secs: NS_APPROACH_TIMEOUT_SECS.load(Ordering::Acquire) as u64,
        npc_sex_approach_speed: NS_APPROACH_SPEED_MILLI.load(Ordering::Acquire) as f32 * 0.001,
        npc_sex_police_join: true,
        npc_sex_ask_player: true,
        npc_sex_knockdown_player: false,
        npc_sex_prompt_secs: NS_PROMPT_SECS.load(Ordering::Acquire) as u64,
        npc_sex_lucia_pay_min: NS_PAY_MIN.load(Ordering::Acquire),
        npc_sex_lucia_pay_max: NS_PAY_MAX.load(Ordering::Acquire),
        npc_sex_doggy: true,
        npc_sex_missionary: true,
        npc_sex_blowjob: true,
        npc_sex_deepthroat: true,
        npc_sex_prone_bone: true,
        hurt_female: GameAnim::NONE,
        hurt_male: GameAnim::NONE,
        hurt_delay_ms: HURT_DELAY_MS.load(Ordering::Acquire) as u64,
    }
}
