//! Single-crate VISE plugin: the VISE host entry and support modules (`vise`), plus the Xbox
//! title Paired Animation Framework & Mandy Sink Mission (`COM_KBOS_NEIGHB`) Scene Mod.
//!
//! VISE loads the framework and keeps it enabled for the lifetime of the game process.
//! Zero edits to `apps/larp`; every target RVA prologue is verified offline and checked at startup
//! before placing any detour (`3/3 hooks placed`).
//!
//! Controls while active (foreground game window only):
//! - `F7`: Accept Mandy during the `COM_KBOS_NEIGHB` post-sink bedroom window (replaces vanilla rejection)
//! - `F8`: Replay / dev trigger with nearby Mandy (or nearest live ped) without replaying the sink minigame
//! - Standard on-screen prompts (native VISE prompt rows, keycaps drawn by the game for the current
//!   control layout): `INPUT_CONTEXT_X` Next Stage, `INPUT_CONTEXT_A` Previous Stage,
//!   `INPUT_CONTEXT_B` End Scene. `INPUT_CONTEXT_Y` is left free because the title's
//!   `enter_vehicle = F, E` native hold prompt shares that physical key and crowds out VISE's Y
//!   prompt in the game's prompt manager. VISF samples those standard buttons itself, so they work
//!   under the scene control lock and on LARP/VODKA M&K mappings.
//! - Legacy custom Next/Previous Stage and End Scene bindings (`]`/`[`, `PageUp`/`PageDown`,
//!   `Backspace`, etc.) are debug-only and off by default.
//! - `+` / `-`: Playback speed up / down (`0.4x`..`2.5x`)
//! - `F6`: Cycle scene camera (`Game` -> `Free Orbit` -> `Jason POV` -> `Mandy POV` -> `Cinematic Close-Up`)
//! - `I/J/K/L` + `O/U`: Orbit camera pitch/yaw/zoom
//! - `F9`: Cycle actor undress level (`Clothed` / `Top Off` / `Full Strip`)
//! - `Numpad 4/6/8/2/7/9`: Nudge active actor X/Y/Z alignment; `Numpad 0`: toggle actor 0/1; `Numpad 5`: reset offset
//! - `Numpad 1` / `Numpad 3`: Adjust Jason's erection angle down / up (`-35..+45 deg`)

mod ambient;
mod animation;
mod input;
mod interaction;
mod native_settings;
mod people;
mod runtime;
mod settings;
mod ui;
mod util;
mod vise;
mod world;

use animation::{audio, camera, face, finisher, pack, skeleton, slap, sounds, voice};
use input::{dualsense, gamepad, haptics, keybinds, mouse, stick_look};
use interaction::{companion, escort, flirt, strip_club, target};
use people::{outfit_scope, person_capture, strangers, undress};
use runtime::mission::mandy_sink;
use runtime::{hook_policy, model_outfit, rva};
use ui::phone::{fappages, pester};
use ui::{native_ui, phone, prompt, vise_bridge};
use world::{furniture, furniture_catalog};

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT, VK_SPACE};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::animation::pack::{AnimPack, StripLevel};
use crate::input::action_map::{SceneAction, SceneActionMap};
use crate::runtime::rva::{
    BASE, ENTRY_AI_TASK_UPDATE, ENTRY_ANIM_DIR_UPDATE_MOTION, ENTRY_ANIM_PLAY_CLIP,
    ENTRY_ANIM_SCENE_ENTITY_STAGE, ENTRY_ANIM_SCENE_EVENTS_STAGE, ENTRY_ANIM_SCENE_MGR_UPDATE,
    ENTRY_ANIM_SCENE_UPDATE_STAGE, ENTRY_AUD_SPEECH_PLAY, ENTRY_AUDIO_UNPAUSE,
    ENTRY_CAN_PED_BE_DELETED, ENTRY_CLIP_LOOKUP, ENTRY_COMPUTE_SPEECH_TIMER_ID,
    ENTRY_CONV_DIR_UPDATE, ENTRY_CR_EXPR_PROCESS_ALL, ENTRY_CR_SKELETON_POSE_UPDATE,
    ENTRY_DESTROY_PED, ENTRY_DESTROY_VEHICLE, ENTRY_ENTITY_SET_POSITION, ENTRY_EVERY_FRAME_STREAM,
    ENTRY_IS_JUMP_OR_CLIMB_BLOCKED, ENTRY_IS_PLAYING_ANIM_CORE,
    ENTRY_IS_POS_IN_RESTRICTED_CLIMB_ZONE, ENTRY_NATIVE_GET_GAME_TIMER_SECS,
    ENTRY_NATIVE_SIMPLE_TIMER, ENTRY_PED_SET_MATRIX, ENTRY_PROCESS_PED_BLOCKING_PUSH_OUT,
    ENTRY_PROPAGATE_FRAME, ENTRY_QUEUE_DESTROY_ENTITY, ENTRY_SCR_FIBER_DRAIN, ENTRY_SCR_UPDATE_ALL,
    ENTRY_SECMO_INIT_NODE_FLAGS, ENTRY_SECMO_SYNC_NODE_FLAGS, ENTRY_SMH_BUILD_SIM_DISPATCH,
    ENTRY_SMH_UPDATE_BBOX, ENTRY_STOP_LIVE_SPEECH, ENTRY_UI_DATAMODEL_PATH_CANONICALIZE,
    ENTRY_UI_ITEM_CREATOR_COLL_CHANGED, ENTRY_UI_ITEM_CREATOR_FULL_REFRESH,
    ENTRY_UI_OBJ_TEMPLATE_FULL_REFRESH, ENTRY_UI_SCRIPT_EVENT_PUSH, RIP_REL_EVERY_FRAME_STREAM,
    RVA_AI_TASK_UPDATE, RVA_ANIM_DIR_UPDATE_MOTION, RVA_ANIM_PLAY_CLIP,
    RVA_ANIM_SCENE_ENTITY_STAGE, RVA_ANIM_SCENE_EVENTS_STAGE, RVA_ANIM_SCENE_MGR_UPDATE,
    RVA_ANIM_SCENE_UPDATE_STAGE, RVA_AUD_SPEECH_PLAY, RVA_AUDIO_UNPAUSE, RVA_CAN_PED_BE_DELETED,
    RVA_CLIP_LOOKUP, RVA_COMPUTE_SPEECH_TIMER_ID, RVA_CONV_DIR_UPDATE, RVA_CR_EXPR_PROCESS_ALL,
    RVA_CR_SKELETON_POSE_UPDATE, RVA_DESTROY_PED, RVA_DESTROY_VEHICLE, RVA_ENTITY_SET_POSITION,
    RVA_EVERY_FRAME_STREAM, RVA_IS_JUMP_OR_CLIMB_BLOCKED, RVA_IS_PLAYING_ANIM_CORE,
    RVA_IS_POS_IN_RESTRICTED_CLIMB_ZONE, RVA_NATIVE_GET_FRAME_COUNT, RVA_NATIVE_GET_GAME_TIMER,
    RVA_NATIVE_GET_GAME_TIMER_SECS, RVA_NATIVE_GET_UNSCALED_TIMER, RVA_PED_SET_MATRIX,
    RVA_PROCESS_PED_BLOCKING_PUSH_OUT, RVA_PROPAGATE_FRAME, RVA_QUEUE_DESTROY_ENTITY,
    RVA_SCR_FIBER_DRAIN, RVA_SCR_UPDATE_ALL, RVA_SECMO_INIT_NODE_FLAGS, RVA_SECMO_SYNC_NODE_FLAGS,
    RVA_SMH_BUILD_SIM_DISPATCH, RVA_SMH_UPDATE_BBOX, RVA_STOP_LIVE_SPEECH,
    RVA_UI_DATAMODEL_PATH_CANONICALIZE, RVA_UI_ITEM_CREATOR_COLL_CHANGED,
    RVA_UI_ITEM_CREATOR_FULL_REFRESH, RVA_UI_OBJ_TEMPLATE_FULL_REFRESH, RVA_UI_SCRIPT_EVENT_PUSH,
    entity_world_pos, entity_yaw, find_mandy_near, find_nearest_ped, is_mandy_ped, is_ped_live,
    local_player_ped,
};
use crate::util::math::Vec3;

static START_INSTANT: OnceLock<Instant> = OnceLock::new();
static AUTO_UNDRESS: AtomicBool = AtomicBool::new(true);
static SCENE_TOASTS: AtomicBool = AtomicBool::new(true);
const HAPTICS_NAMES: &[&str] = &["Off", "Subtle", "Medium", "Strong"];
const HAPTICS_GAINS: &[f32] = &[0.0, 0.55, 0.90, 1.30];
const RUMBLE_NAMES: &[&str] = &["Off", "Low", "Medium", "High"];
const RUMBLE_SCALES: &[f32] = &[0.0, 0.32, 0.62, 1.00];
static DS_HAPTICS_CHOICE: AtomicUsize = AtomicUsize::new(2);
static PELVIS_IMPACT: Mutex<haptics::PelvisImpactTracker> =
    Mutex::new(haptics::PelvisImpactTracker::new());
static LAST_THRUST_RUMBLE_MS: AtomicU64 = AtomicU64::new(0);
static LOGGED_FIRST_THRUST_RUMBLE: AtomicBool = AtomicBool::new(false);
static RUMBLE_CHOICE: AtomicUsize = AtomicUsize::new(1); // 0=Off, 1=Low (default), 2=Medium, 3=High
static DS_TRIGGERS_ON: AtomicBool = AtomicBool::new(true);
/// Start timestamp of the current scene, used for partner-trio payout scaling.
static SCENE_START_MS: AtomicU64 = AtomicU64::new(0);

fn apply_haptics_setting() {
    let idx = DS_HAPTICS_CHOICE
        .load(Ordering::Acquire)
        .min(HAPTICS_GAINS.len() - 1);
    haptics::set_gain(HAPTICS_GAINS[idx]);
}

/// Computes standard controller rumble intensity (`0..=255`) for all controllers (wired DualSense,
/// Bluetooth DualSense, Xbox, DualShock 4) scaled by `RUMBLE_SCALES` (`Off / Low / Medium / High`).
#[inline]
fn compute_rumble_intensity(rumble_choice: usize, base_intensity: f32) -> i32 {
    if rumble_choice == 0 || !base_intensity.is_finite() {
        return 0;
    }
    let scale = RUMBLE_SCALES[rumble_choice.min(RUMBLE_SCALES.len() - 1)];
    if scale <= 0.001 {
        return 0;
    }
    (base_intensity * scale).round().clamp(0.0, 255.0) as i32
}

/// Fires native `PAD::SET_CONTROL_SHAKE` rumble on wired DualSense, Bluetooth DualSense, Xbox, and
/// other controllers scaled by the `intimacy.rumble_level` (`Off / Low / Medium / High`) setting.
pub(crate) fn trigger_pad_rumble_fallback(duration_ms: i32, base_intensity: f32) -> i32 {
    let intensity = compute_rumble_intensity(RUMBLE_CHOICE.load(Ordering::Acquire), base_intensity);
    if intensity > 0 {
        rva::set_pad_shake(0, duration_ms, intensity);
    }
    intensity
}

fn mute_dualsense_outputs() {
    haptics::set_state(false, true, 1.0, 0.0, false);
    dualsense::update_triggers(rva::base(), dualsense::IntimacyTriggerState::Off);
}
static PACKS: OnceLock<Mutex<Vec<AnimPack>>> = OnceLock::new();
static SELECTED_PACK: AtomicUsize = AtomicUsize::new(0);
static SELECTED_STAGE: AtomicUsize = AtomicUsize::new(0);
/// Which keybind block the Intimacy pause menu is showing.
/// `0` = Keyboard & Mouse, `1` = Controller. Session-only: not written to mods.ini or intimacy-keys.ini.
static DEVICE_VIEW: AtomicUsize = AtomicUsize::new(0);

fn device_view_get() -> usize {
    DEVICE_VIEW.load(Ordering::Relaxed).min(1)
}

fn device_view_set(index: usize) {
    DEVICE_VIEW.store(index.min(1), Ordering::Relaxed);
}
static LAST_TICK_MS: AtomicU64 = AtomicU64::new(0);
static LAST_REFRESH_MS: AtomicU64 = AtomicU64::new(0);
static DIAG_FOLLOWUP_AT_MS: AtomicU64 = AtomicU64::new(0);
static POST_EXIT_DIAG_AT_MS: AtomicU64 = AtomicU64::new(0);
static POST_EXIT_PEDS: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static LAST_PAD_BTN_MS: AtomicU64 = AtomicU64::new(0);
static LAST_KB_KEY_MS: AtomicU64 = AtomicU64::new(0);
/// Live last-used input device (`true` = Keyboard & Mouse, `false` = Controller) so the game's native
/// `CUiPrompt::m_controls` switches seamlessly between KB+M keycap icons and controller button icons.
static ACTIVE_INPUT_KBM: AtomicBool = AtomicBool::new(true);
static FOLLOWUP_LOCK_BLOCKED: AtomicBool = AtomicBool::new(false);
/// Keyboard Numpad nudge target: `0` = Actor 0 (Jason), `1` = Actor 1 (Mandy), `2` = Whole Scene (Both).
static NUDGE_MODE: AtomicU8 = AtomicU8::new(2);

fn scene_toast(title: &str, body: &str, duration_secs: f32) {
    if SCENE_TOASTS.load(Ordering::Relaxed) {
        undress::request_replacing_toast(title, body, duration_secs);
    }
}

/// Speed picked by hand during this scene (`f32` bits, `0` = none): kept across positions and packs.
static USER_SPEED: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

fn chosen_speed(stage_default: f32) -> f32 {
    match USER_SPEED.load(Ordering::Relaxed) {
        0 => stage_default,
        bits => f32::from_bits(bits),
    }
}

/// Manual whole-scene positioning only. Camera and gameplay collision stay enabled.
static FREE_SCENE_MOVEMENT: AtomicBool = AtomicBool::new(false);
static RESET_FREE_MOVE: AtomicBool = AtomicBool::new(false);

fn apply_scene_nudge(dxyz_world: Vec3, dyaw: f32, reset: bool, immediate_move: bool) -> bool {
    let Some((new_anchor, new_yaw, off, yaw_off)) = skeleton::nudge_scene(dxyz_world, dyaw, reset)
    else {
        return false;
    };
    camera::update_anchor(new_anchor, new_yaw);
    if let Ok(mut s) = SESSION.lock() {
        if s.active {
            s.anchor = new_anchor;
            s.anchor_yaw = new_yaw;
        }
    }
    for i in 0..3 {
        if let Some((ped, pos, wyaw)) = skeleton::actor_world_transform(i) {
            if immediate_move {
                undress::request_move_actor(ped, pos, wyaw);
            } else {
                undress::update_locked_target(ped, pos, wyaw);
            }
        }
    }
    if reset {
        tracing::info!(
            "intimacy: scene position reset to ({:.2}, {:.2}, {:.2}), yaw={:.2}",
            new_anchor.x,
            new_anchor.y,
            new_anchor.z,
            new_yaw
        );
    } else if immediate_move {
        tracing::info!(
            "intimacy: scene offset = ({:+.2}, {:+.2}, {:+.2}), yaw={:+.1}deg",
            off.x,
            off.y,
            off.z,
            yaw_off.to_degrees()
        );
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutfitChoice {
    Auto,
    /// Mandy wears her exact bikini (`0x662d_9bf7` + `0x191c_995c`); Jason strips completely (shirt + pants off).
    MandyBikini,
    /// Keep whatever the player is currently wearing (including a Modmee custom look), with no
    /// strip and no stage/bikini override. Only the male partner exposes his bottoms if needed.
    KeepClothes,
    /// Both actors strip completely nude.
    FullNude,
}

static SCENE_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Post-press delay after tapping the End Scene combination before stopping the animation.
const USER_EXIT_DELAY_MS: u64 = 500;
static PENDING_USER_EXIT_AT_MS: AtomicU64 = AtomicU64::new(0);
static SCENE_PROMPT_SUPPRESS_LOG_AT_MS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingExitStep {
    Idle,
    Armed { exit_at_ms: u64 },
    Waiting,
    Fire,
}

/// Advances the post-press delayed scene exit countdown:
/// - When idle (`pending_exit_at_ms == 0`) and `exit_pressed` is true, arms a `USER_EXIT_DELAY_MS`
///   countdown (`500 ms`).
/// - While armed, ignores duplicate exit presses and returns `Fire` once `now_ms >= pending_exit_at_ms`.
#[inline]
fn step_pending_user_exit(
    now_ms: u64,
    pending_exit_at_ms: u64,
    exit_pressed: bool,
) -> PendingExitStep {
    if pending_exit_at_ms != 0 {
        if now_ms >= pending_exit_at_ms {
            PendingExitStep::Fire
        } else {
            PendingExitStep::Waiting
        }
    } else if exit_pressed {
        PendingExitStep::Armed {
            exit_at_ms: now_ms.saturating_add(USER_EXIT_DELAY_MS).max(1),
        }
    } else {
        PendingExitStep::Idle
    }
}

pub(crate) fn is_enabled() -> bool {
    true
}

pub(crate) fn is_scene_active() -> bool {
    SCENE_ACTIVE.load(Ordering::Acquire)
}

fn scene_has_bootycall_partner(partner: Option<usize>, actor0: usize, actor1: usize) -> bool {
    partner.is_some_and(|ped| ped == actor0 || ped == actor1)
}

pub(crate) fn is_kbm_input_active() -> bool {
    ACTIVE_INPUT_KBM.load(Ordering::Relaxed)
}

pub(crate) fn followup_lock_blocked() -> bool {
    FOLLOWUP_LOCK_BLOCKED.load(Ordering::Acquire)
}

struct SceneSession {
    guests: Option<companion::SceneGuests>,
    active: bool,
    from_mandy_sink: bool,
    bikini_mode: bool,
    /// True for explicit "Keep Outfit" choices: never auto-downgrade the player's clothing on
    /// stage changes (stage-specific `StripLevel` must not strip a Modmee look).
    keep_clothes: bool,
    player_is_actor1: bool,
    anchor_filter: Option<&'static str>,
    car_exit: Option<((Vec3, f32), (Vec3, f32))>,
    locked_vehicle: Option<usize>,
    car_constraint: Option<furniture::CarSceneConstraint>,
    actor0: usize,
    actor1: usize,
    anchor: Vec3,
    anchor_yaw: f32,
    pack_idx: usize,
    stage_idx: usize,
    speed: f32,
    strip_level: StripLevel,
    /// True while an authored one-shot climax clip from `assets/climax/` is playing.
    climax_clip_active: bool,
    /// Non-zero while an ambient NPC scene (`ambient/npc/scene.rs`) is bound; the player keeps
    /// playing and never takes camera/control ownership.
    ambient_until_ms: u64,
    /// When set, a finished scene pays the player the `[npc_sex] lucia_pay_*` range.
    npc_asked_payout: Option<(u32, u32)>,
}

static SESSION: Mutex<SceneSession> = Mutex::new(SceneSession {
    guests: None,
    active: false,
    from_mandy_sink: false,
    bikini_mode: false,
    keep_clothes: false,
    player_is_actor1: false,
    anchor_filter: None,
    car_exit: None,
    locked_vehicle: None,
    car_constraint: None,
    actor0: 0,
    actor1: 0,
    anchor: Vec3::ZERO,
    anchor_yaw: 0.0,
    pack_idx: 0,
    stage_idx: 0,
    speed: 1.0,
    strip_level: StripLevel::None,
    climax_clip_active: false,
    ambient_until_ms: 0,
    npc_asked_payout: None,
});

/// Role-decoupled pairing for VISF scenes:
/// - **Jason + Female Partner:** `actor0 = Jason (mr1)`, `actor1 = Partner (fr1)`, `player_is_actor1 = false`.
/// - **Lucia + Male Partner:** `actor0 = Partner (mr1)`, `actor1 = Lucia (fr1)`, `player_is_actor1 = true`.
/// Keeping `actor0 = mr1` and `actor1 = fr1` preserves all 89 existing `.panim` clips, furniture/car/wall
/// anchors, Lucia's breast/butt physics + VICBBE body morphs + `lucia_01`/`lucia_02` VOFX moans, and
/// male erection posing on the male partner!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SceneRoles {
    actor0: usize,
    actor1: usize,
    player_is_actor1: bool,
}

#[inline]
pub(crate) fn resolve_scene_roles_for(
    player: usize,
    partner: usize,
    player_is_lucia: bool,
) -> SceneRoles {
    if player_is_lucia {
        SceneRoles {
            actor0: partner,
            actor1: player,
            player_is_actor1: true,
        }
    } else {
        SceneRoles {
            actor0: player,
            actor1: partner,
            player_is_actor1: false,
        }
    }
}

#[inline]
fn resolve_scene_roles(player: usize, partner: usize) -> SceneRoles {
    resolve_scene_roles_for(player, partner, rva::is_lucia_ped(player))
}

pub(crate) struct KeyLatch {
    prev: [bool; 256],
    cur: [bool; 256],
    wheel: i32,
}

impl KeyLatch {
    const fn new() -> Self {
        Self {
            prev: [false; 256],
            cur: [false; 256],
            wheel: 0,
        }
    }

    fn clear(&mut self) {
        self.prev = [false; 256];
        self.cur = [false; 256];
        self.wheel = 0;
    }

    /// Snapshots Win32 keyboard + mouse button state once per frame (mirroring `PadState::poll`),
    /// so multiple actions sharing a modifier or key read consistent, idempotent edges.
    fn poll_frame(&mut self, wheel_delta: i32) {
        self.prev = self.cur;
        self.wheel = wheel_delta;
        self.cur[0] = false;
        for vk in 1..=254usize {
            self.cur[vk] = unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 };
        }
        self.cur[255] = false;
    }

    #[inline]
    pub(crate) fn held(&self, vk: i32) -> bool {
        if vk <= 0 || vk > 254 {
            return false;
        }
        self.cur[vk as usize]
    }

    #[inline]
    pub(crate) fn prev_held(&self, vk: i32) -> bool {
        if vk <= 0 || vk > 254 {
            return false;
        }
        self.prev[vk as usize]
    }

    /// Modifier-aware KB+M chord rising-edge check (exact mirror of `PadState::bind_pressed_ex`):
    /// - 2-input combo (`modifier != 0`): fires on rising edge when BOTH are held (or on wheel tick while modifier is held).
    /// - Singular key/mouse/wheel (`modifier == 0`): fires ONLY when no colliding modifier in `exclude_mods` is held.
    #[inline]
    fn chord_pressed_ex(&self, chord: keybinds::KeyChord, exclude_mods: &[i32]) -> bool {
        if chord.is_none() {
            return false;
        }
        if chord.is_wheel() {
            let fired = (chord.key == keybinds::VK_WHEEL_UP && self.wheel > 0)
                || (chord.key == keybinds::VK_WHEEL_DOWN && self.wheel < 0);
            if !fired {
                return false;
            }
            if chord.modifier != 0 {
                return self.held(chord.modifier);
            }
            return !exclude_mods.iter().any(|&m| m != 0 && self.held(m));
        }
        if chord.modifier != 0 {
            let now_both = self.held(chord.modifier) && self.held(chord.key);
            let prev_both = self.prev_held(chord.modifier) && self.prev_held(chord.key);
            now_both && !prev_both
        } else {
            let excluded = exclude_mods
                .iter()
                .any(|&m| m != 0 && m != chord.key && self.held(m));
            !excluded && self.held(chord.key) && !self.prev_held(chord.key)
        }
    }

    #[inline]
    fn chord_held(&self, chord: keybinds::KeyChord) -> bool {
        if chord.is_none() || chord.is_wheel() {
            return false;
        }
        if chord.modifier != 0 {
            self.held(chord.modifier) && self.held(chord.key)
        } else {
            self.held(chord.key)
        }
    }

    #[inline]
    fn action_pressed_ex(
        &self,
        b: &keybinds::Bindings,
        a: keybinds::Action,
        exclude_mods: &[i32],
    ) -> bool {
        let kp = b.get(a);
        self.chord_pressed_ex(kp.0, exclude_mods) || self.chord_pressed_ex(kp.1, exclude_mods)
    }

    #[inline]
    fn action_held(&self, b: &keybinds::Bindings, a: keybinds::Action) -> bool {
        let kp = b.get(a);
        self.chord_held(kp.0) || self.chord_held(kp.1)
    }

    /// True if any physical keyboard key, mouse button (`LMB..Mouse5`), or scroll wheel is active.
    fn any_keyboard_key_held(&self) -> bool {
        if self.wheel != 0 {
            return true;
        }
        const RANGES: &[(i32, i32)] = &[
            (0x01, 0x02), // LMB, RMB
            (0x04, 0x06), // MMB, Mouse4, Mouse5
            (0x08, 0x09), // Backspace, Tab
            (0x0D, 0x0D), // Enter
            (0x10, 0x12), // Shift, Ctrl, Alt
            (0x1B, 0x1B), // Esc
            (0x20, 0x2E), // Space, PageUp/Down, End, Home, Arrows, Ins, Del
            (0x30, 0x39), // 0..9
            (0x41, 0x5A), // A..Z
            (0x60, 0x6F), // Numpad
            (0x70, 0x87), // F1..F24
            (0xBA, 0xC0), // OEM ; = , - . / `
            (0xDB, 0xDF), // OEM [ \ ] '
        ];
        for &(lo, hi) in RANGES {
            for vk in lo..=hi {
                if self.held(vk) {
                    return true;
                }
            }
        }
        false
    }

    #[cfg(test)]
    fn from_test_state(prev_vks: &[i32], cur_vks: &[i32], wheel: i32) -> Self {
        let mut s = Self::new();
        for &vk in prev_vks {
            if (1..=254).contains(&vk) {
                s.prev[vk as usize] = true;
            }
        }
        for &vk in cur_vks {
            if (1..=254).contains(&vk) {
                s.cur[vk as usize] = true;
            }
        }
        s.wheel = wheel;
        s
    }
}

/// True ONLY when a physical keyboard key is actively driving the native `CUiPrompt` (and NOT during
/// or right after a controller button press/release, preventing bare `Y`/`X` release-frame lag from
/// ever taking the keyboard prompt fallback).
#[inline]
fn is_kb_prompt_active(
    now_ms: u64,
    pad_now: bool,
    pad_prev: bool,
    last_pad_ms: u64,
    kb_now: bool,
    last_kb_ms: u64,
) -> bool {
    if pad_now || pad_prev {
        return false;
    }
    if last_pad_ms != 0 && now_ms.saturating_sub(last_pad_ms) < 200 {
        return false;
    }
    kb_now || (last_kb_ms != 0 && now_ms.saturating_sub(last_kb_ms) <= 150)
}

#[inline]
fn should_suppress_iopad(foreground: bool, kb_any: bool, now_ms: u64, last_kb_ms: u64) -> bool {
    foreground && (kb_any || (last_kb_ms != 0 && now_ms.saturating_sub(last_kb_ms) < 80))
}

fn followup_lock_input_blocked(current: bool, previous: bool) -> bool {
    current || previous
}

fn resolve_native_aim(
    native_held: bool,
    physical_held: bool,
    native_suppressed: bool,
    was_ready: bool,
) -> (bool, bool) {
    if native_suppressed {
        (physical_held, false)
    } else if !native_held {
        (false, true)
    } else if was_ready {
        (true, true)
    } else {
        (physical_held, false)
    }
}

fn sample_scene_action_map(
    binds: &keybinds::Bindings,
    keys: &KeyLatch,
    pad: &gamepad::PadState,
    kb_mods: &keybinds::KbModSet,
    pad_mods: u32,
) -> SceneActionMap {
    const ACTIONS: &[(SceneAction, keybinds::Action, Option<keybinds::PadAction>)] = &[
        (
            SceneAction::SpeedUp,
            keybinds::Action::SpeedUp,
            Some(keybinds::PadAction::SpeedUp),
        ),
        (
            SceneAction::SpeedDown,
            keybinds::Action::SpeedDown,
            Some(keybinds::PadAction::SpeedDown),
        ),
        (
            SceneAction::CycleCamera,
            keybinds::Action::CycleCamera,
            Some(keybinds::PadAction::CycleCamera),
        ),
        (
            SceneAction::CycleOutfit,
            keybinds::Action::CycleOutfit,
            Some(keybinds::PadAction::CycleOutfit),
        ),
        (
            SceneAction::ErectDown,
            keybinds::Action::ErectDown,
            Some(keybinds::PadAction::ErectDown),
        ),
        (
            SceneAction::ErectUp,
            keybinds::Action::ErectUp,
            Some(keybinds::PadAction::ErectUp),
        ),
        (
            SceneAction::NudgeTarget,
            keybinds::Action::NudgeTarget,
            None,
        ),
        (SceneAction::NudgeLeft, keybinds::Action::NudgeLeft, None),
        (SceneAction::NudgeRight, keybinds::Action::NudgeRight, None),
        (
            SceneAction::NudgeForward,
            keybinds::Action::NudgeForward,
            None,
        ),
        (SceneAction::NudgeBack, keybinds::Action::NudgeBack, None),
        (SceneAction::NudgeDown, keybinds::Action::NudgeDown, None),
        (SceneAction::NudgeUp, keybinds::Action::NudgeUp, None),
        (
            SceneAction::NudgeRotLeft,
            keybinds::Action::NudgeRotLeft,
            None,
        ),
        (
            SceneAction::NudgeRotRight,
            keybinds::Action::NudgeRotRight,
            None,
        ),
        (SceneAction::NudgeReset, keybinds::Action::NudgeReset, None),
        (
            SceneAction::ResetPos,
            keybinds::Action::MoveMod,
            Some(keybinds::PadAction::ResetPos),
        ),
    ];

    let mut map = SceneActionMap::none();
    for &(scene_action, kb_action, pad_action) in ACTIONS {
        let kb_pressed = if scene_action == SceneAction::ResetPos {
            false
        } else {
            keys.action_pressed_ex(binds, kb_action, kb_mods.as_slice())
        };
        let pad_pressed = pad_action.is_some_and(|action| {
            let bind = binds.get_pad(action);
            pad.bind_pressed_ex(bind.modifier, bind.button, pad_mods)
        });
        map.set(scene_action, kb_pressed || pad_pressed);
        if kb_pressed && binds.get(kb_action).uses_wheel() {
            map.mark_wheel_consumed();
        }
    }
    map
}

/// Keyboard orbit deltas for the native pole-dance script camera. Mirrors the scene free-orbit
/// camera's I/J/K/L + O/U bindings (and speeds) so the very same keys keep working on the pole,
/// including any custom remaps from `bindings.ini`.
fn pole_cam_orbit_keys(keys: &KeyLatch, binds: &keybinds::Bindings, dt: f32) -> (f32, f32, f32) {
    use keybinds::Action as A;
    let mut dyaw = 0.0f32;
    let mut dpitch = 0.0f32;
    let mut ddist = 0.0f32;
    if keys.action_held(binds, A::CamYawLeft) {
        dyaw -= 1.6 * dt;
    }
    if keys.action_held(binds, A::CamYawRight) {
        dyaw += 1.6 * dt;
    }
    if keys.action_held(binds, A::CamPitchUp) {
        dpitch += 1.2 * dt;
    }
    if keys.action_held(binds, A::CamPitchDown) {
        dpitch -= 1.2 * dt;
    }
    if keys.action_held(binds, A::CamZoomIn) {
        ddist -= 1.5 * dt;
    }
    if keys.action_held(binds, A::CamZoomOut) {
        ddist += 1.5 * dt;
    }
    (dyaw, dpitch, ddist)
}

static KEYS: Mutex<KeyLatch> = Mutex::new(KeyLatch::new());
static PAD: Mutex<gamepad::PadState> = Mutex::new(gamepad::PadState::new());

pub(crate) fn now_ms() -> u64 {
    START_INSTANT
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis() as u64
}

fn game_is_foreground() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == GetCurrentProcessId()
    }
}

fn packs() -> &'static Mutex<Vec<AnimPack>> {
    PACKS.get_or_init(|| Mutex::new(pack::load_all_packs()))
}

/// Runs `f` over the loaded packs (`None` if the pack list is poisoned). Used by ambient NPC scenes.
pub(crate) fn with_packs<R>(f: impl FnOnce(&[AnimPack]) -> R) -> Option<R> {
    packs().lock().ok().map(|guard| f(&guard))
}

/// Packs usable for a free-standing ambient NPC scene: general/bed packs, not first person and not
/// Lucia's own (`lucia_*`, posed for her body).
pub(crate) fn is_ambient_pack(p: &AnimPack) -> bool {
    pack_matches_anchor(p, None) && !p.first_person_pack && !p.id.starts_with("lucia_")
}

/// Binds the session half of an ambient NPC scene; called by `ambient/npc/scene.rs`.
pub(crate) fn set_ambient_session(
    actor0: usize,
    actor1: usize,
    anchor: Vec3,
    anchor_yaw: f32,
    pack_idx: usize,
    stage_idx: usize,
    speed: f32,
    started_ms: u64,
    until_ms: u64,
) {
    if let Ok(mut s) = SESSION.lock() {
        *s = SceneSession {
            guests: None,
            active: true,
            from_mandy_sink: false,
            bikini_mode: false,
            keep_clothes: false,
            player_is_actor1: false,
            anchor_filter: None,
            car_exit: None,
            locked_vehicle: None,
            car_constraint: None,
            actor0,
            actor1,
            anchor,
            anchor_yaw,
            pack_idx,
            stage_idx,
            speed,
            strip_level: StripLevel::Full,
            climax_clip_active: false,
            ambient_until_ms: until_ms,
            npc_asked_payout: None,
        };
    }
    SCENE_START_MS.store(started_ms, Ordering::Release);
}

pub(crate) fn clear_ambient_session() {
    if let Ok(mut s) = SESSION.lock() {
        s.active = false;
        s.ambient_until_ms = 0;
        s.npc_asked_payout = None;
    }
}

pub(crate) fn ambient_limp_allowed() -> bool {
    limp_allowed()
}

/// Ambient scene finisher trigger; VISE's finisher currently runs only from the player's scene,
/// so this returns `false` and lets the ambient scene end at its scheduled time.
pub(crate) fn ambient_begin_quiet(_now: u64, _actor0: usize, _actor1: usize, _speed: f32) -> bool {
    false
}

pub(crate) fn last_refresh_ms() -> u64 {
    LAST_REFRESH_MS.load(Ordering::Relaxed)
}

pub(crate) fn set_last_refresh_ms(now: u64) {
    LAST_REFRESH_MS.store(now, Ordering::Relaxed);
}

/// Returns true if `pack` belongs to the active anchor filter.
/// - `Some("bed" | "couch" | "chair" | "table")`: strictly matches `pack.anchor_type`.
/// - `None` (free-standing `Spend Time With <Name>` / `F5` / `F8`): matches general/bed packs (`"bed"` or empty)
///   so furniture-specific couch/chair/table poses never play on an empty floor.
#[inline]
fn pack_matches_anchor(pack: &AnimPack, anchor_filter: Option<&str>) -> bool {
    let location_matches = match anchor_filter {
        Some(want) => pack.anchor_type.eq_ignore_ascii_case(want),
        None => pack.anchor_type.is_empty() || pack.anchor_type.eq_ignore_ascii_case("bed"),
    };
    location_matches
        && !pack.stages.is_empty()
        && pack
            .stages
            .iter()
            .all(|stage| pack::check_cast(anchor_filter.unwrap_or("bed"), &stage.clip.actors))
}

// Derive the playlist from the confirmed roster, including on stage and pack
// changes. A missing/stale anchor must never turn a trio into a normal scene.
fn roster_matches(trio: Option<&str>, requested: Option<&str>) -> bool {
    match trio {
        Some(required @ ("trio_mff" | "trio_mmf" | "trio_fff")) => requested == Some(required),
        Some(_) => false,
        None => !requested.is_some_and(|a| a.starts_with("trio_")),
    }
}

fn select_matching_pack_index(
    packs: &[AnimPack],
    preferred: usize,
    anchor_filter: Option<&str>,
    prefer_lucia: bool,
) -> Option<usize> {
    if prefer_lucia {
        if let Some(idx) = packs
            .iter()
            .position(|p| pack_matches_anchor(p, anchor_filter) && p.id.starts_with("lucia_"))
        {
            return Some(idx);
        }
    }
    if packs
        .get(preferred)
        .is_some_and(|p| pack_matches_anchor(p, anchor_filter))
    {
        return Some(preferred);
    }
    packs
        .iter()
        .position(|p| pack_matches_anchor(p, anchor_filter))
}

/// Pure helper advancing `delta` (`+1` or `-1`) across ALL packs matching `anchor_filter`,
/// seamlessly stepping into the next/previous matching pack when crossing stage boundaries.
/// Returns `(new_pack_idx, new_stage_idx, pack_pos_1based, matching_pack_total)`.
fn step_stage_across_packs(
    packs: &[AnimPack],
    cur_pack: usize,
    cur_stage: usize,
    anchor_filter: Option<&str>,
    delta: isize,
) -> Option<(usize, usize, usize, usize)> {
    let matching: Vec<usize> = packs
        .iter()
        .enumerate()
        .filter_map(|(i, p)| pack_matches_anchor(p, anchor_filter).then_some(i))
        .collect();
    if matching.is_empty() {
        return None;
    }
    let mpos = matching.iter().position(|&i| i == cur_pack)?;
    let actual_pack = matching[mpos];
    let n = packs[actual_pack].stages.len();
    let raw = cur_stage as isize + delta;
    if raw >= 0 && (raw as usize) < n {
        return Some((actual_pack, raw as usize, mpos + 1, matching.len()));
    }
    if matching.len() == 1 {
        let wrapped = raw.rem_euclid(n as isize) as usize;
        return Some((actual_pack, wrapped, 1, 1));
    }
    if raw >= n as isize {
        let next_mpos = (mpos + 1) % matching.len();
        let next_pack = matching[next_mpos];
        Some((next_pack, 0, next_mpos + 1, matching.len()))
    } else {
        let prev_mpos = (mpos + matching.len() - 1) % matching.len();
        let prev_pack = matching[prev_mpos];
        let last_stage = packs[prev_pack].stages.len().saturating_sub(1);
        Some((prev_pack, last_stage, prev_mpos + 1, matching.len()))
    }
}

/// Starts a full player scene for Lucia after accepting a man's proposition (Kino141 `npc_sex`),
/// marking it so `stop_scene` queues the `[npc_sex] lucia_pay_*` credit on the companion cash pump.
pub(crate) fn start_asked_npc_scene(
    actor0: usize,
    actor1: usize,
    anchor: Vec3,
    anchor_yaw: f32,
    pay_min: u32,
    pay_max: u32,
) -> bool {
    let ok = start_scene(
        None,
        actor0,
        actor1,
        true,
        anchor,
        anchor_yaw,
        false,
        OutfitChoice::KeepClothes,
        None,
        None,
        None,
        None,
    );
    if ok {
        if let Ok(mut s) = SESSION.lock() {
            s.npc_asked_payout = Some((pay_min.min(pay_max), pay_max));
        }
    }
    ok
}

#[allow(clippy::too_many_arguments)]
fn start_scene(
    guests: Option<companion::SceneGuests>,
    actor0: usize,
    actor1: usize,
    player_is_actor1: bool,
    anchor: Vec3,
    anchor_yaw: f32,
    from_mandy_sink: bool,
    outfit_choice: OutfitChoice,
    anchor_filter: Option<&'static str>,
    car_exit: Option<((Vec3, f32), (Vec3, f32))>,
    lock_veh: Option<usize>,
    car_constraint: Option<furniture::CarSceneConstraint>,
) -> bool {
    let anchor_filter =
        if guests.is_none() && player_is_actor1 && companion::is_female_guest(actor0) {
            if !matches!(anchor_filter, None | Some("bed")) || lock_veh.is_some() {
                return false;
            }
            Some("pair_ff")
        } else {
            anchor_filter
        };
    if !roster_matches(guests.map(|g| g.anchor), anchor_filter) {
        tracing::warn!("intimacy: rejected mismatched starting roster {anchor_filter:?}");
        return false;
    };
    // A player scene always wins over an ambient NPC scene.
    crate::ambient::npc::scene::stop_if_active("player scene started");
    let replacing_active_scene = is_scene_active();
    prompt::hide_all();
    let _ = prompt::set_escort_prompts(None, None, None);
    let preferred_pack = SELECTED_PACK.load(Ordering::Relaxed);
    let (
        pack_idx,
        pack_name,
        first_person_pack,
        stage_id,
        stage_label,
        stage_total,
        fps,
        fc,
        looping,
        speed,
        strip,
        penis_bend_deg,
        oral_mouth_open,
        oral_role,
        contact_mode,
        depth_limit_m,
        baked_alignment,
        clips,
    ) = {
        let Ok(guard) = packs().lock() else {
            return false;
        };
        let Some(resolved_idx) =
            select_matching_pack_index(&guard, preferred_pack, anchor_filter, player_is_actor1)
        else {
            let hint = pack::expected_packs_dir_hint();
            if let Some(want) = anchor_filter {
                tracing::error!(
                    "intimacy: cannot start '{want}' furniture scene — 0 matching .panim packs loaded! Expected packs in '{}'",
                    hint.display()
                );
                native_ui::dismiss_kitchen_choice_modal();
                undress::request_toast(
                    "VISF - MISSING PACK",
                    &crate::vise::i18n::translate(
                        "No '{name}' furniture animation pack found in mods\\intimacy\\packs\\!",
                    )
                    .replace("{name}", want),
                    6.0,
                );
            } else {
                tracing::error!(
                    "intimacy: cannot start scene — 0 .panim animation packs loaded! Expected packs in '{}'",
                    hint.display()
                );
                native_ui::dismiss_kitchen_choice_modal();
                undress::request_toast(
                    "VISF - MISSING PACKS",
                    "Animation packs not found! Extract mods\\intimacy\\packs\\ into your LARP folder or reinstall the VISF plugin.",
                    8.0,
                );
            }
            return false;
        };
        let p = &guard[resolved_idx];
        let stage = &p.stages[0];
        (
            resolved_idx,
            p.name.clone(),
            p.first_person_pack,
            stage.id.clone(),
            stage.label.clone(),
            p.stages.len(),
            stage.clip.fps,
            stage.clip.frame_count,
            stage.clip.looping,
            stage.default_speed,
            stage.strip,
            stage.penis_bend_deg,
            stage.oral_mouth_open,
            stage.oral_role,
            stage.contact_mode,
            stage.depth_limit_m,
            stage.baked_alignment,
            stage.clip.actors.clone(),
        )
    };
    SELECTED_PACK.store(pack_idx, Ordering::Relaxed);
    SCENE_ACTIVE.store(true, Ordering::Release);

    // Capture pre-teleport positions & headings BEFORE binding the skeleton so Pipework returns
    // Mandy to her counter mark and free-standing scenes restore mutually separated exit positions.
    let jason_pre_pos = entity_world_pos(actor0).unwrap_or(anchor);
    let jason_pre_yaw = entity_yaw(actor0);
    let mandy_pre_pos = entity_world_pos(actor1).unwrap_or(anchor);
    let mandy_pre_yaw = entity_yaw(actor1);

    // Capture all three exit transforms before any pose or lock can move a guest.
    let third_exit = if let Some(g) = guests {
        if !g.live()
            || anchor_filter != Some(g.anchor)
            || clips.len() != 3
            || (actor0, actor1)
                != if player_is_actor1 {
                    (g.first.ped, g.player)
                } else {
                    (g.player, g.first.ped)
                }
        {
            return false;
        }
        let Some(pos) = entity_world_pos(g.second.ped) else {
            return false;
        };
        Some((pos, entity_yaw(g.second.ped)))
    } else {
        if clips.len() != 2 {
            return false;
        }
        None
    };
    let peds = [actor0, actor1, guests.map_or(0, |g| g.second.ped)];
    if !skeleton::set_stage(
        &stage_id,
        anchor,
        anchor_yaw,
        &peds[..clips.len()],
        fps,
        fc,
        looping,
        &clips,
        penis_bend_deg,
        oral_mouth_open,
        oral_role,
        contact_mode,
        depth_limit_m,
        baked_alignment,
        car_constraint,
        false,
    ) {
        tracing::warn!(
            "intimacy: failed to bind skeletons for actor0={actor0:#x}, actor1={actor1:#x}"
        );
        SCENE_ACTIVE.store(replacing_active_scene, Ordering::Release);
        return false;
    }

    // Only hide nearby handheld mission props (Mandy's cigar box) during the Pipework sink scene —
    // NEVER hide crib furniture props (beds, couches, chairs, tables, counters) during free-roam scenes!
    if from_mandy_sink {
        undress::request_hide_nearby_props(mandy_pre_pos, anchor);
    }

    // Lock both actors cleanly on the script thread: clear stale AI tasks (on free-roam scenes),
    // disable capsule collision, teleport both peds to their exact shared anchor transform, and freeze solid.
    // Record grounded, mutually separated exit spots (`car_exit`) so `stop_scene` steps both peds cleanly
    // clear of walls, furniture, and vehicles BEFORE re-enabling collision.
    let (_, pos0, yaw0) =
        skeleton::actor_world_transform(0).unwrap_or((actor0, anchor, anchor_yaw));
    let (_, pos1, yaw1) =
        skeleton::actor_world_transform(1).unwrap_or((actor1, anchor, anchor_yaw));
    let (restore_a0, restore_a1) = if guests.is_some() {
        // All guests already have individual standing locations before a trio.
        (
            Some((jason_pre_pos, jason_pre_yaw)),
            Some((mandy_pre_pos, mandy_pre_yaw)),
        )
    } else if let Some((e0, e1)) = car_exit {
        // `car_exit` is ordered `(player_exit, companion_exit)`; keep each actor paired with its own exit spot!
        if player_is_actor1 {
            (Some(e1), Some(e0))
        } else {
            (Some(e0), Some(e1))
        }
    } else if from_mandy_sink {
        (None, Some((mandy_pre_pos, mandy_pre_yaw)))
    } else {
        // Free-standing scene: step actors at least 0.90 m apart on exit so ped capsules never overlap.
        let sep_a1 = if jason_pre_pos.dist_2d(mandy_pre_pos) >= 0.85 {
            (mandy_pre_pos, mandy_pre_yaw)
        } else {
            let (sy, cy) = jason_pre_yaw.sin_cos();
            let right = Vec3::new(cy, sy, 0.0);
            (jason_pre_pos.add(right.scale(0.95)), jason_pre_yaw)
        };
        (Some((jason_pre_pos, jason_pre_yaw)), Some(sep_a1))
    };
    let third_lock = if let Some(pre) = third_exit {
        let Some((ped, pos, yaw)) = skeleton::actor_world_transform(2) else {
            skeleton::clear();
            return false;
        };
        Some((ped, pos, yaw, pre))
    } else {
        None
    };
    undress::request_lock_actors(
        actor0,
        pos0,
        yaw0,
        actor1,
        pos1,
        yaw1,
        restore_a0,
        restore_a1,
        third_lock,
        !from_mandy_sink,
    );
    if let Some(veh) = lock_veh {
        undress::request_lock_vehicle(veh);
    }

    let companion_name = companion::active_companion_name();
    if player_is_actor1 {
        let male_pov = crate::vise::i18n::translate_owned(&format!("{companion_name} POV"));
        camera::set_pov_labels(&male_pov, crate::vise::i18n::translate("Lucia POV"));
    } else {
        let fem_pov = if is_mandy_ped(actor1) {
            crate::vise::i18n::translate("Mandy POV").to_string()
        } else {
            crate::vise::i18n::translate_owned(&format!("{companion_name} POV"))
        };
        camera::set_pov_labels(crate::vise::i18n::translate("Jason POV"), &fem_pov);
    }
    camera::set_scene(true, anchor, anchor_yaw, actor0, actor1);
    camera::on_pack_stage_changed(first_person_pack, contact_mode, oral_role);
    native_ui::dismiss_kitchen_choice_modal();
    if from_mandy_sink {
        mandy_sink::set_mission_paused(true);
        mandy_sink::set_suppress_reject(true);
    } else if scene_has_bootycall_partner(companion::active_scene_partner_ped(), actor0, actor1) {
        companion::on_scene_started(guests);
    }

    // A free-roam solo three-state cycle may still be open when a scene starts; close it by kind
    // (never by the current player ped, which may already be the other protagonist) so the scene
    // captures a complete Modmee baseline instead of inheriting an orphaned strip scope.
    crate::people::outfit_scope::exit_all_of_kind(
        crate::people::outfit_scope::OutfitScopeKind::SoloCycle,
    );

    // Both Lucia and Jason are Modmee-managed protagonists. When they are the two actors of a
    // scene (live partner protagonist or a protagonist adopted as a companion), the clothing
    // ownership boundary must cover both actors, not only the local player: capture both entry
    // baselines before any strip, veto foreign dress-gate applies on both during the scene, and
    // restore both baselines on exit. Nested scopes (e.g. Lucia's ClubShift) keep their baseline.
    if crate::people::outfit_scope::is_protagonist_pair(actor0, actor1) {
        crate::people::outfit_scope::enter(
            actor0,
            crate::people::outfit_scope::OutfitScopeKind::ProtagonistScene,
        );
        crate::people::outfit_scope::enter(
            actor1,
            crate::people::outfit_scope::OutfitScopeKind::ProtagonistScene,
        );
    }

    let first_female = matches!(anchor_filter, Some("trio_fff" | "pair_ff"));
    let (bikini_mode, applied_strip) = match outfit_choice {
        OutfitChoice::MandyBikini => {
            if player_is_actor1 {
                // Lucia + Male Partner ("Have Sex (Keep Outfits)"): keep Lucia's outfit intact and strip
                // male partner's bottoms/underwear only so his shirt/jacket stays on while exposing genitals.
                undress::request_strip(
                    actor0,
                    if first_female {
                        StripLevel::Bikini
                    } else {
                        StripLevel::BottomsOnly
                    },
                    first_female,
                );
                undress::request_strip(actor1, StripLevel::Bikini, true);
            } else {
                undress::request_strip(actor0, StripLevel::Full, first_female);
                undress::request_strip(actor1, StripLevel::Bikini, true);
            }
            (true, StripLevel::Bikini)
        }
        OutfitChoice::KeepClothes => {
            // The "Keep Outfit" choice must never replace the player's clothing with the club
            // stage bikini (`0x662d_9bf7` / `0x191c_995c`) or strip a Modmee custom look: leave
            // the player's outfit untouched and only expose the male partner when needed.
            let male_partner = if player_is_actor1 { actor0 } else { actor1 };
            if !first_female {
                undress::request_strip(male_partner, StripLevel::BottomsOnly, false);
            }
            (false, StripLevel::None)
        }
        OutfitChoice::FullNude => {
            undress::request_strip(actor0, StripLevel::Full, first_female);
            undress::request_strip(actor1, StripLevel::Full, true);
            (false, StripLevel::Full)
        }
        OutfitChoice::Auto => {
            let lvl = if AUTO_UNDRESS.load(Ordering::Relaxed) {
                strip
            } else {
                StripLevel::None
            };
            if lvl != StripLevel::None {
                undress::request_strip(actor0, lvl, first_female);
                undress::request_strip(actor1, lvl, true);
            }
            (false, lvl)
        }
    };
    if let Some(g) = guests {
        if applied_strip != StripLevel::None {
            let level = if bikini_mode && g.second.male {
                StripLevel::BottomsOnly
            } else {
                applied_strip
            };
            undress::request_strip(g.second.ped, level, !g.second.male);
        }
    }
    undress::sync_pov_hide_upper(actor0, camera::should_hide_actor0_upper_for_pov());

    let speed = chosen_speed(speed);
    SELECTED_STAGE.store(0, Ordering::Relaxed);
    NUDGE_MODE.store(2, Ordering::Relaxed);
    PENDING_USER_EXIT_AT_MS.store(0, Ordering::Release);
    finisher::cancel();
    if let Ok(mut imp) = PELVIS_IMPACT.lock() {
        imp.reset();
    }
    LAST_THRUST_RUMBLE_MS.store(0, Ordering::Release);
    if let Ok(mut s) = SESSION.lock() {
        *s = SceneSession {
            active: true,
            guests,
            from_mandy_sink,
            bikini_mode,
            keep_clothes: matches!(outfit_choice, OutfitChoice::KeepClothes),
            player_is_actor1,
            anchor_filter,
            car_exit,
            locked_vehicle: lock_veh,
            car_constraint,
            actor0,
            actor1,
            anchor,
            anchor_yaw,
            pack_idx,
            stage_idx: 0,
            speed,
            strip_level: applied_strip,
            climax_clip_active: false,
            ambient_until_ms: 0,
            npc_asked_payout: None,
        };
    }

    let now = now_ms();
    SCENE_START_MS.store(now, Ordering::Release);
    let cast = voice::set_scene_cast(actor0, actor1);
    sounds::preload_barks(&cast.voices);
    haptics::ensure_started();
    haptics::trigger_scene_start();
    trigger_pad_rumble_fallback(130, 110.0);
    // The first voice bank is male-only. A zero handle disables that bank.
    audio::start_scene_audio(
        if first_female { 0 } else { actor0 },
        actor1,
        &stage_id,
        &stage_label,
        oral_mouth_open,
        oral_role,
        speed,
        now,
    );
    face::start_scene(
        &stage_id,
        &stage_label,
        oral_mouth_open,
        oral_role,
        speed,
        now,
    );
    DIAG_FOLLOWUP_AT_MS.store(now + 4500, Ordering::Relaxed);
    let outfit_tag = if bikini_mode {
        " [Bikini]"
    } else if applied_strip == StripLevel::Full {
        " [Nude]"
    } else {
        ""
    };
    let anchor_tag = match anchor_filter {
        Some("bed") => "[Bed] ",
        Some("couch") => "[Couch] ",
        Some("chair") => "[Chair] ",
        Some("table") => "[Table] ",
        Some("wall") => "[Wall] ",
        Some("car_front") => "[Front Seat] ",
        Some("car_rear") => "[Backseat] ",
        _ => "",
    };
    let (pack_pos, pack_total) = packs()
        .lock()
        .ok()
        .map(|guard| {
            let matching: Vec<usize> = guard
                .iter()
                .enumerate()
                .filter_map(|(i, p)| pack_matches_anchor(p, anchor_filter).then_some(i))
                .collect();
            let pos = matching
                .iter()
                .position(|&i| i == pack_idx)
                .map_or(1, |idx| idx + 1);
            (pos, matching.len().max(1))
        })
        .unwrap_or((1, 1));
    let pack_tag = if pack_total > 1 {
        crate::vise::i18n::translate("Pack {position}/{total} | ")
            .replace("{position}", &pack_pos.to_string())
            .replace("{total}", &pack_total.to_string())
    } else {
        String::new()
    };
    if guests.is_some() {
        scene_toast(
            "TRIO",
            &format!(
                "{} | {} [1/{stage_total}]",
                crate::vise::i18n::translate(&pack_name),
                crate::vise::i18n::translate(&stage_label)
            ),
            4.5,
        );
    } else {
        scene_toast(
            "INTIMACY",
            &format!(
                "{}{}{}{} [1/{stage_total}]",
                crate::vise::i18n::translate(anchor_tag),
                pack_tag,
                crate::vise::i18n::translate(&stage_label),
                crate::vise::i18n::translate(outfit_tag)
            ),
            6.0,
        );
    }
    tracing::info!(
        "intimacy: scene STARTED — pack='{pack_name}', stage='{stage_label}', outfit={outfit_choice:?}, anchor=({:.2}, {:.2}, {:.2}), yaw={:.2}, is_mandy={}, from_mandy_sink={from_mandy_sink}",
        anchor.x,
        anchor.y,
        anchor.z,
        anchor_yaw,
        is_mandy_ped(actor1),
    );
    skeleton::log_diagnostics("start");
    undress::log_worn_summary("start actor0", actor0);
    undress::log_worn_summary("start actor1", actor1);
    if let Some(g) = guests {
        tracing::info!(
            "intimacy[trio]: started {} with {} and {}, actors={peds:x?}, outfit={applied_strip:?}",
            g.anchor,
            g.first.name,
            g.second.name
        );
        undress::log_worn_summary("start actor2", g.second.ped);
    }
    true
}

// Switching packs in an active scene must preserve the original reset and exit
// locations. Re-running start_scene here would record the moved poses as home.
fn switch_stage(delta: isize) {
    let (
        guests,
        actor0,
        actor1,
        anchor,
        anchor_yaw,
        pack_idx,
        cur_stage,
        cur_strip,
        bikini_mode,
        keep_clothes,
        anchor_filter,
        car_constraint,
    ) = {
        let Ok(s) = SESSION.lock() else { return };
        if !s.active {
            return;
        }
        (
            s.guests,
            s.actor0,
            s.actor1,
            s.anchor,
            s.anchor_yaw,
            s.pack_idx,
            s.stage_idx,
            s.strip_level,
            s.bikini_mode,
            s.keep_clothes,
            s.anchor_filter,
            s.car_constraint,
        )
    };

    let (
        new_pack_idx,
        pack_pos,
        pack_total,
        pack_name,
        first_person_pack,
        new_idx,
        stage_total,
        stage_id,
        label,
        fps,
        fc,
        looping,
        speed,
        strip,
        penis_bend_deg,
        oral_mouth_open,
        oral_role,
        contact_mode,
        depth_limit_m,
        baked_alignment,
        clips,
    ) = {
        let Ok(guard) = packs().lock() else { return };
        if !roster_matches(guests.map(|g| g.anchor), anchor_filter) {
            tracing::warn!(
                "intimacy: rejecting stage change for mismatched cast {anchor_filter:?}"
            );
            return;
        };
        let Some((next_pack, next_stage, p_pos, p_total)) =
            step_stage_across_packs(&guard, pack_idx, cur_stage, anchor_filter, delta)
        else {
            return;
        };
        let p = &guard[next_pack];
        let st = &p.stages[next_stage];
        (
            next_pack,
            p_pos,
            p_total,
            p.name.clone(),
            p.first_person_pack,
            next_stage,
            p.stages.len(),
            st.id.clone(),
            st.label.clone(),
            st.clip.fps,
            st.clip.frame_count,
            st.clip.looping,
            st.default_speed,
            st.strip,
            st.penis_bend_deg,
            st.oral_mouth_open,
            st.oral_role,
            st.contact_mode,
            st.depth_limit_m,
            st.baked_alignment,
            st.clip.actors.clone(),
        )
    };

    if clips.len() != 2 + usize::from(guests.is_some()) {
        return;
    }
    let peds = [actor0, actor1, guests.map_or(0, |g| g.second.ped)];
    let first_female = matches!(anchor_filter, Some("trio_fff" | "pair_ff"));
    if skeleton::set_stage(
        &stage_id,
        anchor,
        anchor_yaw,
        &peds[..clips.len()],
        fps,
        fc,
        looping,
        &clips,
        penis_bend_deg,
        oral_mouth_open,
        oral_role,
        contact_mode,
        depth_limit_m,
        baked_alignment,
        car_constraint,
        true,
    ) {
        camera::recenter_pov();
        let speed = chosen_speed(speed);
        let crossed_pack = new_pack_idx != pack_idx;
        if crossed_pack {
            SELECTED_PACK.store(new_pack_idx, Ordering::Relaxed);
        }
        SELECTED_STAGE.store(new_idx, Ordering::Relaxed);
        for i in 0..3 {
            if let Some((ped, pos, yaw)) = skeleton::actor_world_transform(i) {
                undress::update_locked_target(ped, pos, yaw);
            }
        }
        // Never downgrade from Full Nude to Top when seamlessly flowing into another pack's Stage 0.
        // An explicit "Keep Outfit" choice also stays untouched across stage changes: a stage's own
        // StripLevel would otherwise strip a Modmee custom look on the first Next Stage press.
        let effective_strip = if keep_clothes {
            StripLevel::None
        } else if cur_strip == StripLevel::Full {
            StripLevel::Full
        } else {
            strip
        };
        if !bikini_mode
            && AUTO_UNDRESS.load(Ordering::Relaxed)
            && effective_strip != StripLevel::None
            && effective_strip != cur_strip
        {
            undress::request_strip(actor0, effective_strip, first_female);
            undress::request_strip(actor1, effective_strip, true);
            if let Some(g) = guests {
                undress::request_strip(g.second.ped, effective_strip, !g.second.male);
            }
        }
        camera::on_pack_stage_changed(first_person_pack, contact_mode, oral_role);
        undress::sync_pov_hide_upper(actor0, camera::should_hide_actor0_upper_for_pov());
        if let Ok(mut s) = SESSION.lock() {
            s.pack_idx = new_pack_idx;
            s.stage_idx = new_idx;
            s.speed = speed;
            if !bikini_mode
                && AUTO_UNDRESS.load(Ordering::Relaxed)
                && effective_strip != StripLevel::None
            {
                s.strip_level = effective_strip;
            }
        }
        let display_pack = crate::vise::i18n::translate(&pack_name);
        let display_label = crate::vise::i18n::translate(&label);
        let pack_indicator = crate::vise::i18n::translate("Pack {position}/{total}")
            .replace("{position}", &pack_pos.to_string())
            .replace("{total}", &pack_total.to_string());
        let toast_body = if guests.is_some() {
            format!(
                "{display_pack} | {display_label} [{}/{stage_total}]",
                new_idx + 1
            )
        } else if crossed_pack && pack_total > 1 {
            format!(
                "{display_pack} ({pack_indicator}) — {display_label} [{}/{stage_total}]",
                new_idx + 1
            )
        } else if pack_total > 1 {
            format!(
                "{display_label} [{}/{stage_total}] ({pack_indicator})",
                new_idx + 1
            )
        } else {
            format!("{display_label} [{}/{stage_total}]", new_idx + 1)
        };
        scene_toast(
            "INTIMACY",
            &toast_body,
            if crossed_pack { 4.5 } else { 3.5 },
        );
        let now = now_ms();
        haptics::trigger_stage_pulse();
        trigger_pad_rumble_fallback(75, 95.0);
        audio::update_stage(&stage_id, &label, oral_mouth_open, oral_role, speed, now);
        face::update_stage(&stage_id, &label, oral_mouth_open, oral_role, speed, now);
        if crossed_pack {
            tracing::info!(
                "intimacy: seamlessly advanced to pack #{new_pack_idx} '{pack_name}' ({pack_pos}/{pack_total}) stage #{new_idx} '{label}' (speed={speed:.2}x, mouth_open={oral_mouth_open:.2}, oral_role={oral_role:?})"
            );
        } else {
            tracing::info!(
                "intimacy: switched to stage #{new_idx} '{label}' (speed={speed:.2}x, mouth_open={oral_mouth_open:.2}, oral_role={oral_role:?})"
            );
        }
    }
}

/// Car seats and hoods cannot go limp: a ragdoll there would fall through the vehicle.
fn limp_allowed() -> bool {
    !matches!(
        SESSION.lock().map(|s| s.car_constraint).unwrap_or(None),
        Some(furniture::CarSceneConstraint::Cabin(_) | furniture::CarSceneConstraint::Hood(_))
    )
}

/// The running stage's authored one-shot climax clip (`<pack>__<stage>` in `assets/climax/`).
fn has_matched_climax_clip() -> bool {
    let Ok(s) = SESSION.lock() else {
        return false;
    };
    if !s.active || s.climax_clip_active || s.guests.is_some() || s.anchor_filter == Some("pair_ff")
    {
        return false;
    }
    let (pack_idx, stage_idx) = (s.pack_idx, s.stage_idx);
    let Ok(guard) = packs().lock() else {
        return false;
    };
    let Some(pack) = guard.get(pack_idx) else {
        return false;
    };
    let Some(st) = pack.stages.get(stage_idx) else {
        return false;
    };
    let key = format!("{}__{}", pack.id, st.id);
    finisher::uses_paired_finish(st)
        && finisher::with_climax_pack(|cpack| cpack.stages.iter().any(|c| c.id == key))
            .unwrap_or(false)
}

/// Blends the active couple into the authored one-shot climax clip at the finisher's climax beat.
fn activate_climax_body_clip(now: u64) -> bool {
    let (
        actor0,
        actor1,
        anchor,
        anchor_yaw,
        pack_idx,
        stage_idx,
        speed,
        anchor_filter,
        car_constraint,
    ) = {
        let Ok(s) = SESSION.lock() else {
            return false;
        };
        if !s.active
            || s.climax_clip_active
            || s.guests.is_some()
            || s.anchor_filter == Some("pair_ff")
        {
            return false;
        }
        (
            s.actor0,
            s.actor1,
            s.anchor,
            s.anchor_yaw,
            s.pack_idx,
            s.stage_idx,
            s.speed,
            s.anchor_filter,
            s.car_constraint,
        )
    };
    let (key, stage_id, stage_label, contact_mode, oral_role, open, bend, depth) = {
        let Ok(guard) = packs().lock() else {
            return false;
        };
        let Some(pack) = guard.get(pack_idx) else {
            return false;
        };
        let Some(st) = pack.stages.get(stage_idx) else {
            return false;
        };
        if !finisher::uses_paired_finish(st) {
            return false;
        }
        (
            format!("{}__{}", pack.id, st.id),
            st.id.clone(),
            st.label.clone(),
            st.contact_mode,
            st.oral_role,
            st.oral_mouth_open,
            st.penis_bend_deg,
            st.depth_limit_m,
        )
    };
    let Some(default_id) = finisher::select_climax_clip_id(
        anchor_filter,
        contact_mode,
        oral_role,
        &stage_id,
        &stage_label,
    ) else {
        return false;
    };
    let cst = finisher::with_climax_pack(|cpack| {
        if let Some(exact) = cpack.stages.iter().find(|st| st.id == key) {
            return Some(exact.clone());
        }
        tracing::warn!("intimacy[finisher]: no matched clip for {key}, using legacy {default_id}");
        cpack.stages.iter().find(|st| st.id == default_id).cloned()
    })
    .flatten();
    let Some(cst) = cst else {
        return false;
    };
    if cst.clip.actors.len() != 2 || cst.clip.frame_count < 2 || cst.clip.fps <= 0.0 {
        tracing::warn!(
            "intimacy[finisher]: rejected invalid climax clip {}",
            cst.id
        );
        return false;
    }
    let (live_anchor, live_yaw) = skeleton::current_scene_anchor().unwrap_or((anchor, anchor_yaw));
    if !skeleton::set_stage(
        &stage_id,
        live_anchor,
        live_yaw,
        &[actor0, actor1],
        cst.clip.fps,
        cst.clip.frame_count,
        false,
        &cst.clip.actors,
        bend,
        open,
        oral_role,
        contact_mode,
        depth,
        cst.baked_alignment,
        car_constraint,
        true,
    ) {
        return false;
    }
    if let Ok(mut s) = SESSION.lock()
        && s.active
    {
        s.climax_clip_active = true;
    }
    for i in 0..2 {
        if let Some((ped, pos, yaw)) = skeleton::actor_world_transform(i) {
            undress::update_locked_target(ped, pos, yaw);
        }
    }
    audio::update_stage(&cst.id, &cst.label, open, oral_role, speed, now);
    face::update_stage(&cst.id, &cst.label, open, oral_role, speed, now);
    tracing::info!(
        "intimacy[finisher]: started one-shot climax clip '{}' ({:.1}s)",
        cst.id,
        cst.clip.frame_count as f32 / cst.clip.fps
    );
    true
}

/// Smoothly blends the couple back into their looping stage once the climax clip finishes.
fn restore_stage_after_climax(now: u64) {
    let (actor0, actor1, anchor, anchor_yaw, pack_idx, stage_idx, speed, car_constraint) = {
        let Ok(mut s) = SESSION.lock() else {
            return;
        };
        if !s.active || !s.climax_clip_active {
            return;
        }
        s.climax_clip_active = false;
        (
            s.actor0,
            s.actor1,
            s.anchor,
            s.anchor_yaw,
            s.pack_idx,
            s.stage_idx,
            s.speed,
            s.car_constraint,
        )
    };
    let (
        stage_id,
        label,
        fps,
        fc,
        looping,
        bend,
        open,
        oral_role,
        contact_mode,
        depth,
        baked,
        clips,
    ) = {
        let Ok(guard) = packs().lock() else {
            return;
        };
        let Some(st) = guard.get(pack_idx).and_then(|p| p.stages.get(stage_idx)) else {
            return;
        };
        (
            st.id.clone(),
            st.label.clone(),
            st.clip.fps,
            st.clip.frame_count,
            st.clip.looping,
            st.penis_bend_deg,
            st.oral_mouth_open,
            st.oral_role,
            st.contact_mode,
            st.depth_limit_m,
            st.baked_alignment,
            st.clip.actors.clone(),
        )
    };
    let (live_anchor, live_yaw) = skeleton::current_scene_anchor().unwrap_or((anchor, anchor_yaw));
    if skeleton::set_stage(
        &stage_id,
        live_anchor,
        live_yaw,
        &[actor0, actor1],
        fps,
        fc,
        looping,
        &clips,
        bend,
        open,
        oral_role,
        contact_mode,
        depth,
        baked,
        car_constraint,
        true,
    ) {
        audio::update_stage(&stage_id, &label, open, oral_role, speed, now);
        face::update_stage(&stage_id, &label, open, oral_role, speed, now);
        tracing::info!("intimacy[finisher]: restored stage '{stage_id}' after climax clip");
    }
}

/// Runs the finisher's climax clip state machine every scene frame.
fn finisher_clip_step(now: u64) {
    if finisher::take_clip_request() {
        if !has_matched_climax_clip() {
            tracing::info!("intimacy[finisher]: no matched climax clip for this stage, loop only");
            return;
        }
        if activate_climax_body_clip(now) {
            finisher::clip_started();
        }
        return;
    }
    if finisher::clip_state() != finisher::ClipState::Playing {
        return;
    }
    if SESSION.lock().is_ok_and(|s| s.climax_clip_active) && skeleton::reached_last_frame() {
        restore_stage_after_climax(now);
    }
    if !SESSION.lock().is_ok_and(|s| s.climax_clip_active) {
        finisher::clip_done(now);
    }
}

/// Per-frame finisher driver: returns `None` when the finisher ended the scene, else the speed.
fn finisher_scene_frame(now: u64, actor0: usize, actor1: usize, speed: f32) -> Option<f32> {
    if finisher::is_running() && finisher::tick(now, false) {
        finisher::queue_after_scene_anims(now, actor0, actor1, limp_allowed());
        stop_scene("finisher done");
        return None;
    }
    finisher_clip_step(now);
    Some(match finisher::speed_override(now) {
        Some(fs) => {
            audio::update_speed(fs);
            face::update_speed(fs);
            fs
        }
        None => speed,
    })
}

fn stop_scene(reason: &str) {
    SCENE_ACTIVE.store(false, Ordering::Release);
    finisher::cancel();
    voice::clear_scene_cast();
    vise_bridge::set_scene_prompt_mode(vise_bridge::ScenePromptMode::Normal);
    vise_bridge::set_scene_prompts_desired(false);
    stick_look::scene_over();
    PENDING_USER_EXIT_AT_MS.store(0, Ordering::Release);
    if let Ok(mut imp) = PELVIS_IMPACT.lock() {
        imp.reset();
    }
    mute_dualsense_outputs();
    let (was_active, was_from_mandy_sink, a0, a1, stopped_guests, npc_payout) = {
        let Ok(mut s) = SESSION.lock() else {
            return;
        };
        let a = s.active;
        let ms = s.from_mandy_sink;
        let p0 = s.actor0;
        let p1 = s.actor1;
        let g = s.guests;
        let pay = s.npc_asked_payout;
        s.active = false;
        s.guests = None;
        s.from_mandy_sink = false;
        s.bikini_mode = false;
        s.keep_clothes = false;
        s.anchor_filter = None;
        s.car_exit = None;
        s.locked_vehicle = None;
        s.car_constraint = None;
        s.ambient_until_ms = 0;
        s.npc_asked_payout = None;
        (a, ms, p0, p1, g, pay)
    };
    if !was_active {
        return;
    }
    if reason == "finisher done" {
        let now = now_ms();
        if let Some(g) = stopped_guests {
            let scene_ms = now.saturating_sub(SCENE_START_MS.load(Ordering::Acquire));
            companion::maybe_queue_partner_trio_payout(g, scene_ms, now);
        }
        if let Some((min, max)) = npc_payout {
            companion::queue_npc_asked_payout(min, max, now);
        }
        let scene_ms = now.saturating_sub(SCENE_START_MS.load(Ordering::Acquire));
        let player_is_jason = rva::local_player_ped()
            .map(|p| !rva::is_lucia_ped(p))
            .unwrap_or(true);
        interaction::rewards::on_scene_completed(
            interaction::rewards::Completion {
                scene_ms,
                player_is_jason,
                paid_or_mission: was_from_mandy_sink || stopped_guests.is_some(),
                jason_and_lucia: (rva::is_jason_ped(a0) && rva::is_lucia_ped(a1))
                    || (rva::is_lucia_ped(a0) && rva::is_jason_ped(a1)),
                quick_start: false,
            },
            now,
        );
    }
    RESET_FREE_MOVE.store(false, Ordering::Release);
    USER_SPEED.store(0, Ordering::Relaxed);
    skeleton::clear();
    face::clear();
    audio::request_stop_scene_audio();
    camera::set_scene(false, Vec3::ZERO, 0.0, 0, 0);
    // Queue clothing restoration BEFORE unlocking so `request_unlock_all` sees pending restore
    // batches and holds `EntityCmd::Unlock` until clothes re-apply (~220 ms), preventing
    // `CEventShockingSeenNaked` flee triggers on companion peds right after scene exit.
    if let Some(player) = strip_club::scene_stop_preserve_player_outfit() {
        undress::request_restore_all_preserving_baseline(player);
    } else {
        undress::request_restore_all();
    }
    // Exit the symmetric protagonist-pair scope only after the global restore has deferred
    // scoped peds, so each protagonist's full entry baseline (and Modmee Look12 replay) is
    // restored once, atomically, instead of rebuilding from partial strip bookkeeping.
    crate::people::outfit_scope::exit(
        a0,
        crate::people::outfit_scope::OutfitScopeKind::ProtagonistScene,
    );
    crate::people::outfit_scope::exit(
        a1,
        crate::people::outfit_scope::OutfitScopeKind::ProtagonistScene,
    );
    crate::people::outfit_scope::exit_all_of_kind(
        crate::people::outfit_scope::OutfitScopeKind::SoloCycle,
    );
    undress::request_unlock_all();
    undress::request_restore_hidden_props();
    let now = now_ms();
    POST_EXIT_PEDS[0].store(a0, Ordering::Release);
    POST_EXIT_PEDS[1].store(a1, Ordering::Release);
    POST_EXIT_DIAG_AT_MS.store(now.saturating_add(1500), Ordering::Release);
    if was_from_mandy_sink {
        undress::arm_post_resume_warp_watch(a1, 3500);
        mandy_sink::mark_completed_mission_scene(now);
    }
    mandy_sink::set_suppress_reject(false);
    mandy_sink::set_mission_paused(false);
    companion::on_scene_stopped(reason == "user exit");
    escort::on_scene_stopped(reason == "user exit");
    strip_club::on_scene_stopped(reason == "user exit");
    scene_toast("INTIMACY", "Scene ended - outfits & controls restored", 3.0);
    tracing::info!("intimacy: scene STOPPED ({reason}); outfits & camera restored");
}

/// Launches VISF's native scene for Lucia's Street Escort loop once the male client has parked at a
/// secluded spot — supports inside-car (`CarFront`, `CarRear`), pickup `TruckBed`, exterior parked
/// car (`CarHood`, `CarTrunk`, `CarSide`), alley/building `Wall`, indoor furniture, OR open public
/// street (`target == None`, `WorldProbe`-adjusted at Lucia's standing position).
pub(crate) fn start_escort_scene(
    client_ped: usize,
    client_veh: usize,
    naked: bool,
    target: Option<furniture::FurnitureTarget>,
) -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_ped_live(client_ped) {
        return false;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    let outfit = if naked {
        OutfitChoice::FullNude
    } else {
        OutfitChoice::KeepClothes
    };
    let roles = resolve_scene_roles(player, client_ped);
    let (anchor, yaw, anchor_filter, exit_spots, lock_veh, car_constraint, kind_label) =
        if let Some(ft) = target {
            let veh = if ft.kind.is_car() && ft.entity != 0 && rva::is_vehicle_live(ft.entity) {
                Some(ft.entity)
            } else if ft.kind.is_car() && client_veh != 0 && rva::is_vehicle_live(client_veh) {
                Some(client_veh)
            } else {
                None
            };
            tracing::info!(
                "intimacy[escort]: launching {:?} scene (client={client_ped:#x}, veh={:?}, anchor=({:.2},{:.2},{:.2}), yaw={:.2}, floor_z={:.2}, surf_z={:.2}, naked={naked})",
                ft.kind,
                veh,
                ft.anchor_pos.x,
                ft.anchor_pos.y,
                ft.anchor_pos.z,
                ft.anchor_yaw,
                ft.floor_z,
                ft.surface_z,
            );
            (
                ft.anchor_pos,
                ft.anchor_yaw,
                Some(ft.kind.anchor_type()),
                ft.exit_spots,
                veh,
                ft.car_constraint,
                ft.kind.prompt_noun(),
            )
        } else {
            let y = entity_yaw(player);
            let adj = rva::adjust_anchor_for_boundaries(ppos, y);
            tracing::info!(
                "intimacy[escort]: launching public/street scene (client={client_ped:#x}, anchor=({:.2},{:.2},{:.2}), yaw={:.2}, naked={naked})",
                adj.x,
                adj.y,
                adj.z,
                y,
            );
            (adj, y, None, None, None, None, "Public")
        };
    let ok = start_scene(
        None,
        roles.actor0,
        roles.actor1,
        roles.player_is_actor1,
        anchor,
        yaw,
        false,
        outfit,
        anchor_filter,
        exit_spots,
        lock_veh,
        car_constraint,
    );
    if !ok {
        tracing::warn!("intimacy[escort]: start_scene returned false for kind={kind_label}");
    }
    ok
}

/// Runs once per frame from the `PropagateFrame` camera tick.
fn tick_frame() {
    let now = now_ms();
    let prev = LAST_TICK_MS.swap(now, Ordering::Relaxed);
    let dt = if prev == 0 {
        0.016
    } else {
        ((now.saturating_sub(prev)) as f32 / 1000.0).clamp(0.001, 0.1)
    };

    phone::tick();
    fappages::tick();
    pester::tick();

    // Validate live actors while scene is running.
    let (active, speed, actor0, actor1, guests, first_female, ambient_until, ambient_started) = {
        let Ok(s) = SESSION.lock() else { return };
        (
            s.active,
            s.speed,
            s.actor0,
            s.actor1,
            s.guests,
            matches!(s.anchor_filter, Some("trio_fff" | "pair_ff")),
            s.ambient_until_ms,
            SCENE_START_MS.load(Ordering::Acquire),
        )
    };
    if ambient_until != 0 {
        if !ambient::npc::scene::frame(now, dt, actor0, actor1, ambient_until, ambient_started) {
            return;
        }
    }
    if active {
        if !is_ped_live(actor0)
            || !is_ped_live(actor1)
            || guests.is_some_and(|g| !g.live())
            || (companion::in_companion_scene() && companion::is_dismiss_all_pending())
        {
            stop_scene("actor despawned");
            return;
        }
        if RESET_FREE_MOVE.swap(false, Ordering::AcqRel) {
            apply_scene_nudge(Vec3::ZERO, 0.0, true, true);
        }
        let Some(speed) = finisher_scene_frame(now, actor0, actor1, speed) else {
            return;
        };
        skeleton::advance_clock(dt, speed);
        camera::update_collision_probe();
        undress::sync_pov_hide_upper(actor0, camera::should_hide_actor0_upper_for_pov());
        if skeleton::take_cabin_auto_dirty() {
            for i in 0..3 {
                if let Some((ped, pos, yaw)) = skeleton::actor_world_transform(i) {
                    undress::update_locked_target(ped, pos, yaw);
                }
            }
        }
        if now.saturating_sub(LAST_REFRESH_MS.load(Ordering::Relaxed)) >= 1000 {
            LAST_REFRESH_MS.store(now, Ordering::Relaxed);
            skeleton::refresh_attached_bones();
        }
        let diag_at = DIAG_FOLLOWUP_AT_MS.load(Ordering::Relaxed);
        if diag_at != 0 && now >= diag_at && DIAG_FOLLOWUP_AT_MS.swap(0, Ordering::Relaxed) != 0 {
            skeleton::refresh_attached_bones();
            skeleton::log_diagnostics("t+4.5s");
            undress::log_worn_summary("t+4.5s actor0", actor0);
            undress::log_worn_summary("t+4.5s actor1", actor1);
            if let Some(g) = guests {
                undress::log_worn_summary("t+4.5s actor2", g.second.ped);
            }
            let (ev_skips, ent_skips, task_skips, anim_skips) = mandy_sink::pause_skip_counts();
            let pos_blocks = undress::pos_block_count();
            let (del_blocks, qd_blocks, dp_blocks, dv_blocks) = undress::despawn_block_counts();
            tracing::info!(
                "intimacy[diag] t+4.5s mission_lock: events_stage_skips={ev_skips} entity_stage_skips={ent_skips} ai_task_skips={task_skips} anim_dir_skips={anim_skips} pos_blocks={pos_blocks} despawn_blocks=(can_del={del_blocks}, queue_destroy={qd_blocks}, destroy_ped={dp_blocks}, destroy_veh={dv_blocks})"
            );
        }
    }

    let foreground = game_is_foreground();
    let game_paused = rva::is_game_paused();
    let binds = keybinds::current();
    if !foreground {
        FOLLOWUP_LOCK_BLOCKED.store(false, Ordering::Release);
    }
    let (wheel_delta, mouse_active) = if foreground {
        (mouse::take_bind_wheel(), mouse::take_mouse_activity())
    } else {
        mouse::set_capture(false);
        let _ = mouse::take_bind_wheel();
        let _ = mouse::take_mouse_activity();
        (0, false)
    };

    let Ok(mut keys) = KEYS.lock() else { return };
    let Ok(mut pad) = PAD.lock() else { return };
    if foreground {
        keys.poll_frame(wheel_delta);
    } else {
        keys.clear();
    }

    let kb_any = foreground && keys.any_keyboard_key_held();
    let stamp = now.max(1);
    if kb_any {
        LAST_KB_KEY_MS.store(stamp, Ordering::Relaxed);
    }
    let suppress_iopad = should_suppress_iopad(
        foreground,
        kb_any,
        stamp,
        LAST_KB_KEY_MS.load(Ordering::Relaxed),
    );
    pad.poll(suppress_iopad, foreground);

    let pad_any = pad.any_input_active();
    if kb_any || mouse_active {
        ACTIVE_INPUT_KBM.store(true, Ordering::Relaxed);
    } else if pad_any {
        ACTIVE_INPUT_KBM.store(false, Ordering::Relaxed);
    }

    // Choose prompt answers and scene prompt buttons here from VISF's own per-frame
    // keyboard/gamepad latch, keeping the native A/X/Y/B <-> controls.ini keycap correspondence
    // on both device types and bypassing the prompt manager's just-pressed chain (which
    // LARP/VODKA M&K hooks don't feed).
    vise_bridge::sample_choice_input(&keys, &pad);
    let pending_user_exit = PENDING_USER_EXIT_AT_MS.load(Ordering::Acquire);
    let modal_open = native_ui::is_modal_open();
    let scene_prompts_wanted =
        foreground && active && !game_paused && pending_user_exit == 0 && !modal_open;
    if active && !scene_prompts_wanted {
        let at = SCENE_PROMPT_SUPPRESS_LOG_AT_MS.load(Ordering::Relaxed);
        if now >= at {
            SCENE_PROMPT_SUPPRESS_LOG_AT_MS.store(now.saturating_add(2_000), Ordering::Relaxed);
            tracing::info!(
                "intimacy[VISE]: scene prompts suppressed tick foreground={foreground} paused={game_paused} pending_exit={pending_user_exit} modal_open={modal_open}"
            );
        }
    } else {
        SCENE_PROMPT_SUPPRESS_LOG_AT_MS.store(0, Ordering::Relaxed);
    }
    let scene_prompt_mode = if finisher::is_running() {
        vise_bridge::ScenePromptMode::Finisher
    } else {
        vise_bridge::ScenePromptMode::Normal
    };
    vise_bridge::set_scene_prompt_mode(scene_prompt_mode);
    vise_bridge::set_scene_prompts_desired(scene_prompts_wanted);
    vise_bridge::sample_scene_prompt_input(&keys, &pad);

    let kb_move_held =
        foreground && active && !game_paused && keys.action_held(&binds, keybinds::Action::MoveMod);
    // The pole dance uses a native `DEFAULT_SCRIPTED_CAMERA`, which the game's own
    // `INPUT_LOOK_LR/UD` (i.e. the right stick) cannot turn. Orbit input must therefore stay
    // available whenever that script camera is rendering; a lingering VISE choice/modal state
    // must not freeze the dance camera.
    let pole_cam_orbit = foreground && !active && !game_paused && escort::is_pole_cam_active();
    let want_mouse = (foreground
        && active
        && !game_paused
        && ((camera::enabled() && camera::mode() != camera::CamMode::Game) || kb_move_held))
        || (pole_cam_orbit && !native_ui::is_modal_open());
    mouse::set_capture(want_mouse);

    static POLE_CAM_DIAG_AT_MS: AtomicU64 = AtomicU64::new(0);
    if escort::is_pole_dancing().is_some()
        && now.saturating_sub(POLE_CAM_DIAG_AT_MS.load(Ordering::Relaxed)) >= 2_000
    {
        POLE_CAM_DIAG_AT_MS.store(now, Ordering::Relaxed);
        let (rx, ry) = pad.right_stick();
        let (kdyaw, kdpitch, kddist) = pole_cam_orbit_keys(&keys, &binds, dt);
        tracing::info!(
            "intimacy[pole-cam-diag]: orbit={} scene={} paused={} modal={} cam_active={} pad={} stick=({:.2},{:.2}) key_orbit=({:.2},{:.2},{:.2}) move_mod_held={} capture={}",
            pole_cam_orbit,
            active,
            game_paused,
            native_ui::is_modal_open(),
            escort::is_pole_cam_active(),
            pad.connected(),
            rx,
            ry,
            kdyaw,
            kdpitch,
            kddist,
            pad.held(binds.move_mod_mask()),
            want_mouse,
        );
    }

    static LAST_LOCK_INPUT_DIAG_MS: AtomicU64 = AtomicU64::new(0);
    static NATIVE_AIM_HELD: AtomicBool = AtomicBool::new(false);
    static NATIVE_AIM_READY: AtomicBool = AtomicBool::new(true);
    let rmb_held = keys.held(keybinds::VK_RBUTTON);
    let lt_held = pad.held(gamepad::BTN_LT);
    let physical_aim_held = rmb_held || lt_held;
    let native_aim_input_suppressed = rva::native_aim_input_suppressed();
    let native_aim_held = unsafe { rva::native_control_down("INPUT_AIM") };
    let (aim_held, native_aim_ready) = resolve_native_aim(
        native_aim_held,
        physical_aim_held,
        native_aim_input_suppressed,
        NATIVE_AIM_READY.load(Ordering::Acquire),
    );
    NATIVE_AIM_READY.store(native_aim_ready, Ordering::Release);
    let aim_prev = NATIVE_AIM_HELD.swap(aim_held, Ordering::AcqRel);
    let followup_blocked = !active && followup_lock_input_blocked(aim_held, aim_prev);
    FOLLOWUP_LOCK_BLOCKED.store(followup_blocked, Ordering::Release);
    let twerk_aim_held = !active && !game_paused && aim_held;
    ambient::npc::look_target::poll(twerk_aim_held && foreground);
    if aim_held
        && ((aim_held && !aim_prev)
            || now.saturating_sub(LAST_LOCK_INPUT_DIAG_MS.load(Ordering::Relaxed)) >= 1_000)
    {
        LAST_LOCK_INPUT_DIAG_MS.store(now, Ordering::Relaxed);
        let player = local_player_ped().filter(|&ped| is_ped_live(ped));
        let character = match player {
            Some(ped) if rva::is_jason_ped(ped) => "Jason",
            Some(ped) if rva::is_lucia_ped(ped) => "Lucia",
            Some(_) => "other",
            None => "unavailable",
        };
        let (setup, capture, takeover, packets, started) = mouse::diagnostic_snapshot();
        let crib = companion::crib_prompts_visible();
        let visible_slots = prompt::diagnostic_visible_slots();
        let entry_arbitration = prompt::diagnostic_entry_arbitration();
        let send_home_flags = companion::diagnostic_send_home_state();
        let send_home_managed = vise_bridge::diagnostic_send_home_prompt();
        tracing::info!(
            "intimacy[lock-diag]: character={character} native_raw={native_aim_held} native_suppressed={native_aim_input_suppressed} native_aim={aim_held} rmb={rmb_held} lt={lt_held} scene={active} paused={game_paused} crib_prompts={crib} native_prompt={} visf_prompt_slots={visible_slots:?} entry_arbitration={entry_arbitration:?} send_home_flags={send_home_flags:?} send_home_managed={send_home_managed:?} kbm={} raw_setup={setup} raw_started={started} raw_capture={capture} raw_takeover={takeover} raw_button_packets={}",
            prompt::native_context_prompt_occupied(),
            is_kbm_input_active(),
            packets[4],
        );
    }

    let scene_mods = binds.scene_used_pad_modifiers();
    let freeroam_kb_mods = binds.freeroam_used_kb_modifiers();
    let scene_kb_mods = binds.scene_used_kb_modifiers();
    let crib_vis = !active && !game_paused && companion::crib_prompts_visible();
    let pad_now = pad.any_button_held();
    let pad_prev = pad.prev_any_button_held();
    if pad_now || pad_prev {
        LAST_PAD_BTN_MS.store(stamp, Ordering::Relaxed);
    }
    let kb_active = is_kb_prompt_active(
        stamp,
        pad_now,
        pad_prev,
        LAST_PAD_BTN_MS.load(Ordering::Relaxed),
        kb_any,
        LAST_KB_KEY_MS.load(Ordering::Relaxed),
    );
    // The target lock raises followup_blocked, but the "Send <Name> Home" entry lives behind that
    // same lock; keep polling while it is held so the dismiss prompt can actually be triggered.
    let (prompt_primary, prompt_secondary) = if crib_vis && (!followup_blocked || twerk_aim_held) {
        prompt::poll_triggered(kb_active)
    } else {
        prompt::reset_trigger_latches();
        (false, false)
    };
    let (furn_primary, furn_secondary) = if !followup_blocked
        && !active
        && !game_paused
        && companion::furniture_prompt_visible()
        && furniture::has_active_target()
    {
        prompt::poll_furniture_triggered()
    } else {
        prompt::reset_furniture_latch();
        (false, false)
    };
    companion::tick_frame(
        prompt_primary,
        prompt_secondary,
        furn_primary,
        furn_secondary,
        twerk_aim_held,
    );

    person_capture::tick_frame(
        foreground
            && twerk_aim_held
            && !native_ui::is_modal_open()
            && local_player_ped().is_some_and(rva::is_lucia_ped),
        now,
    );
    strip_club::tick_frame(true, game_paused, active, twerk_aim_held);
    outfit_scope::reap_stale_scopes(active);
    escort::tick_frame(true, game_paused, active, twerk_aim_held);
    flirt::tick_frame(true, game_paused, active, twerk_aim_held);
    ambient::npc::tick_frame(now);
    sounds::tick(now);
    if active {
        let smack_pressed = crate::animation::kino::butt_smack::y_pressed(&pad, &binds);
        animation::kino::tick(skeleton::kino_scene().as_ref(), smack_pressed, now);
    }

    if !active {
        // Pole script-camera orbit (mouse/wheel, keys, right stick) runs ahead of the modal bailout.
        if pole_cam_orbit {
            adjust_pole_cam_orbit_from_input(&keys, &binds, &pad, dt);
        }
        poll_post_exit_diagnostics(now);

        // 0) Fire any scheduled post-sink cigar-box modal (`ig7_crash1_10 + 6.0 s`).
        mandy_sink::poll_pending_modal();

        // 1) Process selections made on the VISE choice pages.
        if handle_guest_choice_modal() {
            return;
        }
        if handle_kitchen_choice_modal(now) {
            return;
        }

        // While the native in-game choice dialog is open, let the native modal own all input.
        if native_ui::is_modal_open() {
            return;
        }
        if game_paused {
            return;
        }
        handle_inactive_dance_move(&binds, &pad, dt);
        if handle_inactive_quick_actions(&binds, &keys, freeroam_kb_mods.as_slice()) {
            return;
        }
        mute_dualsense_outputs();
        return;
    }

    // Active scene controls (standard on-screen prompts + optional debug keybinds + movement).
    // Yield completely while the game's Pause Menu / Mod Settings is open so menu navigation never triggers scene binds.
    if game_paused {
        mute_dualsense_outputs();
        return;
    }
    let mut scene_actions =
        sample_scene_action_map(&binds, &keys, &pad, &scene_kb_mods, scene_mods);
    vise_bridge::apply_scene_prompt_triggers(&mut scene_actions);
    let wheel_consumed = scene_actions.wheel_consumed();
    if handle_active_scene_commands(now, &scene_actions, actor0, actor1, guests, first_female) {
        return;
    }
    let (mdx, mdy, mwheel) =
        drain_active_mouse_deltas(now, want_mouse, pole_cam_orbit, kb_move_held);
    apply_scene_camera_look(
        &keys,
        &binds,
        &pad,
        dt,
        mdx,
        mdy,
        mwheel,
        wheel_consumed,
        want_mouse,
        kb_move_held,
        pole_cam_orbit,
    );
    apply_kb_scene_move(&keys, dt, mdx, kb_move_held);
    handle_scene_nudge_controls(
        &keys,
        &binds,
        &pad,
        &scene_actions,
        dt,
        scene_mods,
        &scene_kb_mods,
    );
    update_scene_haptics(&pad, &binds, dt, now);
}
fn kb_action_pressed_ex(
    keys: &KeyLatch,
    binds: &keybinds::Bindings,
    action: keybinds::Action,
    exclude_mods: &[i32],
) -> bool {
    keys.action_pressed_ex(binds, action, exclude_mods)
}

fn adjust_pole_cam_orbit_from_input(
    keys: &KeyLatch,
    binds: &keybinds::Bindings,
    pad: &gamepad::PadState,
    dt: f32,
) {
    let (mdx, mdy, mwheel) = mouse::take_deltas();
    let (kdyaw, kdpitch, kddist) = pole_cam_orbit_keys(&keys, &binds, dt);
    let mut dyaw = kdyaw;
    let mut dpitch = kdpitch;
    let mut ddist = kddist;
    if mdx != 0 {
        dyaw += (mdx as f32) * 0.0042;
    }
    if mdy != 0 {
        dpitch += (mdy as f32) * 0.0034;
    }
    if mwheel != 0 {
        ddist -= (mwheel as f32 / 120.0) * 0.14;
    }
    // Only the hold-to-move modifier (RB) reserves the sticks for positioning;
    // other scene modifiers (LB etc.) must not disable camera look.
    if pad.connected() && !pad.held(binds.move_mod_mask()) {
        let (rx, ry) = pad.right_stick();
        let (lt, rt) = pad.triggers();
        dyaw += rx * 2.1 * dt;
        dpitch += ry * 1.45 * dt;
        ddist += (lt - rt) * 1.2 * dt;
    }
    if dyaw != 0.0 || dpitch != 0.0 || ddist != 0.0 {
        escort::adjust_pole_cam_orbit(dyaw, dpitch, ddist);
    }
}

fn poll_post_exit_diagnostics(now: u64) {
    let post_diag = POST_EXIT_DIAG_AT_MS.load(Ordering::Acquire);
    if post_diag != 0 && now >= post_diag && POST_EXIT_DIAG_AT_MS.swap(0, Ordering::AcqRel) != 0 {
        let p0 = POST_EXIT_PEDS[0].swap(0, Ordering::AcqRel);
        let p1 = POST_EXIT_PEDS[1].swap(0, Ordering::AcqRel);
        if p0 != 0 && is_ped_live(p0) {
            undress::log_worn_summary("post-exit actor0", p0);
        }
        if p1 != 0 && is_ped_live(p1) {
            undress::log_worn_summary("post-exit actor1", p1);
            if let Some(pos) = entity_world_pos(p1) {
                tracing::info!(
                    "intimacy[diag] post-exit actor1 pos=({:.2}, {:.2}, {:.2})",
                    pos.x,
                    pos.y,
                    pos.z
                );
            }
        }
    }
}

fn handle_guest_choice_modal() -> bool {
    if let Some(choice) = native_ui::take_guest_choice() {
        use companion::{GuestAction, GuestStart};
        let selection = companion::take_guest_selection();
        let target = furniture::take_pending_scene();
        let Some(selected) = selection else {
            if choice != native_ui::KitchenChoice::Decline {
                undress::request_toast("INTIMACY", "Bring both guests closer and try again.", 3.0);
            }
            return true;
        };
        let g = selected.guests;
        let bed = match selected.start {
            GuestStart::Bed => {
                let Some(bed) = target.filter(|t| t.kind == furniture_catalog::FurnitureKind::Bed)
                else {
                    return true;
                };
                Some(bed)
            }
            GuestStart::SpendTime | GuestStart::Quick { .. } => None,
        };
        let action = selected.start.action(choice);
        tracing::info!(
            "intimacy[guests]: {:?} -> {action:?}, pair={}, additional={}, set={}",
            selected.start,
            g.first.name,
            g.second.name,
            g.anchor
        );
        let (trio, keep_outfit) = match action {
            GuestAction::Cancel => return true,
            GuestAction::PairMenu => {
                if let Some(bed) = bed {
                    furniture::arm_pending_scene(bed);
                } else if let Some((_, name, rate, _, paid)) = companion::active_paying_client() {
                    native_ui::open_incall_standing_modal(name, rate, paid, 250);
                    return true;
                }
                native_ui::open_companion_choice(
                    g.first.name,
                    is_mandy_ped(g.first.ped),
                    g.first.male,
                    Some(selected),
                );
                return true;
            }
            GuestAction::Start { trio, keep_outfit } => (trio, keep_outfit),
        };
        let (anchor, yaw) = if let Some(bed) = bed {
            (bed.anchor_pos, bed.anchor_yaw)
        } else {
            let Some(pos) = entity_world_pos(g.player) else {
                return true;
            };
            let yaw = entity_yaw(g.player);
            if trio {
                match furniture::trio_ground_anchor(pos, yaw) {
                    Ok(placement) => placement,
                    Err(reason) => {
                        undress::request_toast("TRIO", reason.message(), 3.5);
                        return true;
                    }
                }
            } else {
                (rva::adjust_anchor_for_boundaries(pos, yaw), yaw)
            }
        };
        let roles = resolve_scene_roles(g.player, g.first.ped);
        let outfit = if keep_outfit {
            OutfitChoice::KeepClothes
        } else {
            OutfitChoice::Auto
        };
        if !start_scene(
            trio.then_some(g),
            roles.actor0,
            roles.actor1,
            roles.player_is_actor1,
            anchor,
            yaw,
            false,
            outfit,
            trio.then_some(g.anchor),
            None,
            None,
            None,
        ) {
            undress::request_toast("INTIMACY", "Could not start with the selected guests.", 3.0);
            tracing::warn!(
                "intimacy: could not bind the selected guests at {:?}",
                selected.start
            );
        }
        return true;
    }
    false
}

fn handle_kitchen_choice_modal(now: u64) -> bool {
    if let Some((choice, from_mission, selected_pair)) = native_ui::take_choice() {
        match choice {
            native_ui::KitchenChoice::Decline => {
                furniture::clear_pending_scene();
                if from_mission {
                    mandy_sink::mark_declined(now);
                }
                tracing::info!(
                    "intimacy: player declined VISE choice alert page (from_mission={from_mission})"
                );
            }
            native_ui::KitchenChoice::Bikini | native_ui::KitchenChoice::Nude => {
                let pending_furniture = if !from_mission {
                    furniture::take_pending_scene()
                } else {
                    furniture::clear_pending_scene();
                    None
                };
                if let Some(player) = local_player_ped() {
                    if let Some(ppos) = entity_world_pos(player) {
                        let bootycall_partner = if !from_mission {
                            companion::active_scene_partner_ped()
                                .and_then(|ped| entity_world_pos(ped).map(|pos| (ped, pos)))
                        } else {
                            None
                        };
                        let partner = if let Some(selected) = selected_pair {
                            let needs_bed = selected.start == companion::GuestStart::Bed;
                            if needs_bed != pending_furniture.is_some()
                                || !selected.guests.pair_ready()
                            {
                                return true;
                            }
                            bootycall_partner.filter(|(ped, _)| *ped == selected.guests.first.ped)
                        } else if pending_furniture.is_some() {
                            bootycall_partner
                        } else {
                            bootycall_partner
                                .or_else(|| find_mandy_near(player, ppos, 16.0))
                                .or_else(|| find_nearest_ped(player, ppos, 10.0))
                        };
                        if let Some((ped, _mpos)) = partner {
                            let (anchor, yaw, anchor_filter, exit_spots, lock_veh, car_constraint) =
                                if let Some(ft) = pending_furniture {
                                    let veh =
                                        (ft.kind.is_car() && ft.entity != 0).then_some(ft.entity);
                                    tracing::info!(
                                        "intimacy: launching {:?} context scene (anchor_type='{}', key={:#018x}, anchor=({:.2},{:.2},{:.2}), yaw={:.2}, exit_spots={}, lock_veh={:?})",
                                        ft.kind,
                                        ft.kind.anchor_type(),
                                        ft.key64,
                                        ft.anchor_pos.x,
                                        ft.anchor_pos.y,
                                        ft.anchor_pos.z,
                                        ft.anchor_yaw,
                                        ft.exit_spots.is_some(),
                                        veh,
                                    );
                                    (
                                        ft.anchor_pos,
                                        ft.anchor_yaw,
                                        Some(ft.kind.anchor_type()),
                                        ft.exit_spots,
                                        veh,
                                        ft.car_constraint,
                                    )
                                } else {
                                    let y = entity_yaw(player);
                                    (
                                        rva::adjust_anchor_for_boundaries(ppos, y),
                                        y,
                                        None,
                                        None,
                                        None,
                                        None,
                                    )
                                };
                            let outfit = if choice == native_ui::KitchenChoice::Bikini {
                                OutfitChoice::MandyBikini
                            } else {
                                OutfitChoice::FullNude
                            };
                            let roles = resolve_scene_roles(player, ped);
                            if !start_scene(
                                None,
                                roles.actor0,
                                roles.actor1,
                                roles.player_is_actor1,
                                anchor,
                                yaw,
                                from_mission,
                                outfit,
                                anchor_filter,
                                exit_spots,
                                lock_veh,
                                car_constraint,
                            ) && from_mission
                            {
                                undress::request_unlock_all();
                                mandy_sink::set_mission_paused(false);
                            }
                        } else if from_mission {
                            undress::request_unlock_all();
                            mandy_sink::set_mission_paused(false);
                        }
                    } else if from_mission {
                        undress::request_unlock_all();
                        mandy_sink::set_mission_paused(false);
                    }
                } else if from_mission {
                    undress::request_unlock_all();
                    mandy_sink::set_mission_paused(false);
                }
            }
        }
        return true;
    }
    false
}

fn handle_inactive_dance_move(binds: &keybinds::Bindings, pad: &gamepad::PadState, dt: f32) {
    if escort::is_pole_dancing().is_some() || strip_club::is_lap_dancing() {
        let mv_mod = binds.move_mod_mask();
        let reset = binds.get_pad(keybinds::PadAction::ResetPos);
        if pad.bind_pressed_ex(reset.modifier, reset.button, 0) {
            if escort::nudge_active_pole_dance(Vec3::ZERO, 0.0, true) {
                undress::request_toast("POSITION", "Pole dance position reset", 2.0);
            } else if strip_club::nudge_active_lap_dance(Vec3::ZERO, 0.0, true) {
                undress::request_toast("POSITION", "Lap dance position reset", 2.0);
            }
        } else if pad.connected() && mv_mod != 0 && pad.held(mv_mod) {
            let (lx, ly) = pad.left_stick();
            let (rx, ry) = pad.right_stick();
            let dpad_z = (if pad.held(gamepad::BTN_DPAD_UP) {
                1.0f32
            } else {
                0.0
            }) - (if pad.held(gamepad::BTN_DPAD_DOWN) {
                1.0f32
            } else {
                0.0
            });
            let dpad_yaw = (if pad.held(gamepad::BTN_DPAD_LEFT) {
                1.0f32
            } else {
                0.0
            }) - (if pad.held(gamepad::BTN_DPAD_RIGHT) {
                1.0f32
            } else {
                0.0
            });
            let dz_in = if ry.abs() > 0.0 { ry } else { dpad_z };
            let yaw_in = if rx.abs() > 0.0 { -rx } else { dpad_yaw };
            if lx != 0.0 || ly != 0.0 || dz_in != 0.0 || yaw_in != 0.0 {
                let (cam_right, cam_fwd) = camera::horizontal_basis();
                let move_speed = 0.85 * dt;
                let z_speed = 0.65 * dt;
                let yaw_speed = 1.50 * dt;
                let dxyz = cam_right
                    .scale(lx * move_speed)
                    .add(cam_fwd.scale(ly * move_speed))
                    .add(Vec3::new(0.0, 0.0, dz_in * z_speed));
                let dyaw = yaw_in * yaw_speed;
                if !escort::nudge_active_pole_dance(dxyz, dyaw, false) {
                    let _ = strip_club::nudge_active_lap_dance(dxyz, dyaw, false);
                }
            }
        }
    }
}

fn handle_inactive_quick_actions(
    binds: &keybinds::Bindings,
    keys: &KeyLatch,
    freeroam_kb_mods: &[i32],
) -> bool {
    // Open Choice Dialog (debug-only KB+M key, unbound by default; gamepads have no debug binds)
    let quick_uses_shift = binds.get(keybinds::Action::QuickStart).0.modifier == keybinds::VK_SHIFT
        || binds.get(keybinds::Action::QuickStart).1.modifier == keybinds::VK_SHIFT;
    let shift_held = !quick_uses_shift && keys.held(VK_SHIFT as i32);
    if kb_action_pressed_ex(keys, binds, keybinds::Action::OpenModal, freeroam_kb_mods) {
        if let Some(player) = local_player_ped() {
            if let Some(ppos) = entity_world_pos(player) {
                let partner = companion::active_scene_partner_ped()
                    .and_then(|ped| entity_world_pos(ped).map(|pos| (ped, pos)))
                    .or_else(|| find_mandy_near(player, ppos, 16.0))
                    .or_else(|| find_nearest_ped(player, ppos, 10.0));
                if let Some((ped, _)) = partner {
                    let is_lucia = rva::is_lucia_ped(player);
                    let in_house =
                        !is_lucia && is_mandy_ped(ped) && mandy_sink::is_in_mandy_house(ppos);
                    if in_house {
                        undress::request_freeze_for_modal(player, ped);
                        mandy_sink::set_mission_paused(true);
                        native_ui::open_kitchen_choice_modal(true);
                    } else if is_lucia {
                        let name = if rva::is_jason_ped(ped) {
                            "Jason"
                        } else {
                            companion::active_companion_name()
                        };
                        native_ui::open_companion_crib_choice_modal(
                            name,
                            false,
                            !companion::is_female_guest(ped),
                        );
                    } else if rva::is_lucia_ped(ped) {
                        native_ui::open_companion_crib_choice_modal("Lucia", false, false);
                    } else {
                        let name = companion::active_companion_name();
                        native_ui::open_companion_crib_choice_modal(
                            name,
                            is_mandy_ped(ped),
                            rva::is_ped_male_human(ped),
                        );
                    }
                } else {
                    undress::request_toast("INTIMACY", "No partner NPC nearby", 3.0);
                }
            }
        }
    }
    // Quick Start (debug-only KB+M key, unbound by default): instant start / replay near Mandy or partner
    let quick_start =
        kb_action_pressed_ex(keys, binds, keybinds::Action::QuickStart, freeroam_kb_mods);
    if quick_start {
        if companion::open_guest_selection(companion::GuestStart::Quick {
            keep_outfit: shift_held,
        }) {
            mute_dualsense_outputs();
            return true;
        }
        if let Some(player) = local_player_ped() {
            if let Some(ppos) = entity_world_pos(player) {
                let partner = companion::active_scene_partner_ped()
                    .and_then(|ped| entity_world_pos(ped).map(|pos| (ped, pos)))
                    .or_else(|| find_mandy_near(player, ppos, 14.0))
                    .or_else(|| find_nearest_ped(player, ppos, 8.0));
                if let Some((ped, _pos)) = partner {
                    // Anchor directly where player is standing, refined via native WorldProbe against
                    // floor surface height and nearby walls/furniture.
                    let yaw = entity_yaw(player);
                    let anchor = rva::adjust_anchor_for_boundaries(ppos, yaw);
                    let roles = resolve_scene_roles(player, ped);
                    let in_house = !roles.player_is_actor1 && mandy_sink::is_in_mandy_house(ppos);
                    let choice = if shift_held {
                        OutfitChoice::MandyBikini
                    } else {
                        OutfitChoice::Auto
                    };
                    start_scene(
                        None,
                        roles.actor0,
                        roles.actor1,
                        roles.player_is_actor1,
                        anchor,
                        yaw,
                        in_house,
                        choice,
                        None,
                        None,
                        None,
                        None,
                    );
                } else {
                    undress::request_toast("INTIMACY", "No partner NPC nearby (within 8m)", 3.0);
                    tracing::info!(
                        "intimacy: quick-start pressed but no nearby partner ped found within 8 m"
                    );
                }
            }
        }
    }
    false
}

fn handle_active_scene_commands(
    now: u64,
    scene_actions: &SceneActionMap,
    actor0: usize,
    actor1: usize,
    guests: Option<companion::SceneGuests>,
    first_female: bool,
) -> bool {
    let exit_pressed = scene_actions.pressed(SceneAction::EndScene);
    if exit_pressed {
        if finisher::is_running() {
            finisher::tick(now, true);
            finisher::queue_after_scene_anims(now, actor0, actor1, limp_allowed());
            stop_scene("finisher skipped");
            return true;
        }
        if finisher::enabled() {
            let speed = SESSION.lock().map(|s| s.speed).unwrap_or(1.0);
            if finisher::begin(now, actor0, actor1, speed) {
                scene_toast(
                    "INTIMACY",
                    &crate::vise::i18n::translate("Cumming... (Press Skip Animation)"),
                    3.0,
                );
                tracing::info!("intimacy[finisher]: begun from End Scene");
                return true;
            }
        }
    }
    match step_pending_user_exit(
        now,
        PENDING_USER_EXIT_AT_MS.load(Ordering::Acquire),
        exit_pressed,
    ) {
        PendingExitStep::Fire => {
            PENDING_USER_EXIT_AT_MS.store(0, Ordering::Release);
            stop_scene("user exit");
            return true;
        }
        PendingExitStep::Armed { exit_at_ms } => {
            PENDING_USER_EXIT_AT_MS.store(exit_at_ms, Ordering::Release);
            scene_toast("INTIMACY", "Ending scene...", 0.6);
            tracing::info!(
                "intimacy: user exit requested -> ending scene in {USER_EXIT_DELAY_MS}ms"
            );
        }
        PendingExitStep::Waiting | PendingExitStep::Idle => {}
    }
    if scene_actions.pressed(SceneAction::NextStage) {
        switch_stage(1);
    } else if scene_actions.pressed(SceneAction::PrevStage) {
        switch_stage(-1);
    }
    if scene_actions.pressed(SceneAction::SpeedUp) {
        if let Ok(mut s) = SESSION.lock() {
            s.speed = (s.speed + 0.2).clamp(0.4, 2.5);
            USER_SPEED.store(s.speed.to_bits(), Ordering::Relaxed);
            audio::update_speed(s.speed);
            face::update_speed(s.speed);
            scene_toast(
                "INTIMACY",
                &crate::vise::i18n::translate("Speed: {speed}x")
                    .replace("{speed}", &format!("{:.1}", s.speed)),
                2.0,
            );
            tracing::info!("intimacy: speed -> {:.2}x", s.speed);
        }
    } else if scene_actions.pressed(SceneAction::SpeedDown) {
        if let Ok(mut s) = SESSION.lock() {
            s.speed = (s.speed - 0.2).clamp(0.4, 2.5);
            USER_SPEED.store(s.speed.to_bits(), Ordering::Relaxed);
            audio::update_speed(s.speed);
            face::update_speed(s.speed);
            scene_toast(
                "INTIMACY",
                &crate::vise::i18n::translate("Speed: {speed}x")
                    .replace("{speed}", &format!("{:.1}", s.speed)),
                2.0,
            );
            tracing::info!("intimacy: speed -> {:.2}x", s.speed);
        }
    }
    if scene_actions.pressed(SceneAction::CycleCamera) {
        let m = camera::cycle_mode();
        let lbl = m.label();
        scene_toast("CAMERA", &lbl, 2.5);
        tracing::info!("intimacy: camera -> {lbl}");
    }
    if scene_actions.pressed(SceneAction::CycleOutfit) {
        let (next, bikini_mode, player_is_actor1) = {
            let Ok(mut s) = SESSION.lock() else {
                return true;
            };
            let (nl, bm) = match s.strip_level {
                StripLevel::None => (StripLevel::Bikini, true),
                StripLevel::Bikini => (StripLevel::Top, false),
                StripLevel::Top => (StripLevel::Full, false),
                _ => (StripLevel::None, false),
            };
            s.strip_level = nl;
            s.bikini_mode = bm;
            s.keep_clothes = false;
            (nl, bm, s.player_is_actor1)
        };
        let toast_label = if bikini_mode {
            if player_is_actor1 {
                undress::request_strip(
                    actor0,
                    if first_female {
                        StripLevel::Bikini
                    } else {
                        StripLevel::BottomsOnly
                    },
                    first_female,
                );
                undress::request_strip(actor1, StripLevel::Bikini, true);
                "Keep Outfits"
            } else {
                undress::request_strip(actor0, StripLevel::Full, first_female);
                undress::request_strip(actor1, StripLevel::Bikini, true);
                if is_mandy_ped(actor1) {
                    "Mandy's Bikini"
                } else {
                    "Partner's Outfit"
                }
            }
        } else if next == StripLevel::None {
            undress::request_restore_all();
            "Original Outfits"
        } else if next == StripLevel::Top {
            undress::request_strip(actor0, StripLevel::Top, first_female);
            undress::request_strip(actor1, StripLevel::Top, true);
            "Top Off"
        } else {
            undress::request_strip(actor0, StripLevel::Full, first_female);
            undress::request_strip(actor1, StripLevel::Full, true);
            "Completely Nude"
        };
        if let Some(g) = guests {
            if next != StripLevel::None {
                let level = if bikini_mode && g.second.male {
                    StripLevel::BottomsOnly
                } else {
                    next
                };
                undress::request_strip(g.second.ped, level, !g.second.male);
            }
        }
        scene_toast("OUTFIT", toast_label, 2.5);
        tracing::info!(
            "intimacy: outfit mode -> {toast_label} (level={next:?}, bikini_mode={bikini_mode})"
        );
    }
    false
}

fn drain_active_mouse_deltas(
    now: u64,
    want_mouse: bool,
    pole_cam_orbit: bool,
    kb_move_held: bool,
) -> (i32, i32, i32) {
    let (mdx, mdy, mwheel) = if want_mouse && !pole_cam_orbit {
        mouse::take_deltas()
    } else {
        (0, 0, 0)
    };
    static LAST_MOUSE_CAPTURE_DIAG_MS: AtomicU64 = AtomicU64::new(0);
    static MOUSE_CAPTURE_DIAG_DX: AtomicI64 = AtomicI64::new(0);
    static MOUSE_CAPTURE_DIAG_DY: AtomicI64 = AtomicI64::new(0);
    static MOUSE_CAPTURE_DIAG_WHEEL: AtomicI64 = AtomicI64::new(0);
    static MOUSE_CAPTURE_DIAG_ACTIVE_FRAMES: AtomicU64 = AtomicU64::new(0);
    static MOUSE_CAPTURE_DIAG_ACTIVE: AtomicBool = AtomicBool::new(false);
    let orbit_mouse_capture = want_mouse
        && !pole_cam_orbit
        && !kb_move_held
        && camera::enabled()
        && camera::mode() == camera::CamMode::Orbit;
    if orbit_mouse_capture {
        if !MOUSE_CAPTURE_DIAG_ACTIVE.swap(true, Ordering::Relaxed) {
            LAST_MOUSE_CAPTURE_DIAG_MS.store(now, Ordering::Relaxed);
        }
        MOUSE_CAPTURE_DIAG_DX.fetch_add(i64::from(mdx), Ordering::Relaxed);
        MOUSE_CAPTURE_DIAG_DY.fetch_add(i64::from(mdy), Ordering::Relaxed);
        MOUSE_CAPTURE_DIAG_WHEEL.fetch_add(i64::from(mwheel), Ordering::Relaxed);
        if mdx != 0 || mdy != 0 || mwheel != 0 {
            MOUSE_CAPTURE_DIAG_ACTIVE_FRAMES.fetch_add(1, Ordering::Relaxed);
        }
    }
    if orbit_mouse_capture
        && now.saturating_sub(LAST_MOUSE_CAPTURE_DIAG_MS.load(Ordering::Relaxed)) >= 2_000
    {
        LAST_MOUSE_CAPTURE_DIAG_MS.store(now, Ordering::Relaxed);
        let diag_dx = MOUSE_CAPTURE_DIAG_DX.swap(0, Ordering::Relaxed);
        let diag_dy = MOUSE_CAPTURE_DIAG_DY.swap(0, Ordering::Relaxed);
        let diag_wheel = MOUSE_CAPTURE_DIAG_WHEEL.swap(0, Ordering::Relaxed);
        let active_frames = MOUSE_CAPTURE_DIAG_ACTIVE_FRAMES.swap(0, Ordering::Relaxed);
        let (mouse_setup, capture_active, takeover_active, mouse_counts, listener_started) =
            mouse::diagnostic_snapshot();
        tracing::info!(
            "intimacy[camera-diag]: orbit 2s dx={diag_dx} dy={diag_dy} wheel={diag_wheel} active_frames={active_frames} setup={mouse_setup} capture={capture_active} takeover={takeover_active} packets={} orbit_packets={} relative={} absolute={} buttons={} wheel_packets={} started={listener_started}",
            mouse_counts[0],
            mouse_counts[1],
            mouse_counts[2],
            mouse_counts[3],
            mouse_counts[4],
            mouse_counts[5],
        );
    } else if !orbit_mouse_capture && MOUSE_CAPTURE_DIAG_ACTIVE.swap(false, Ordering::Relaxed) {
        MOUSE_CAPTURE_DIAG_DX.store(0, Ordering::Relaxed);
        MOUSE_CAPTURE_DIAG_DY.store(0, Ordering::Relaxed);
        MOUSE_CAPTURE_DIAG_WHEEL.store(0, Ordering::Relaxed);
        MOUSE_CAPTURE_DIAG_ACTIVE_FRAMES.store(0, Ordering::Relaxed);
    }
    (mdx, mdy, mwheel)
}

#[allow(clippy::too_many_arguments)]
fn apply_scene_camera_look(
    keys: &KeyLatch,
    binds: &keybinds::Bindings,
    pad: &gamepad::PadState,
    dt: f32,
    mdx: i32,
    mdy: i32,
    mwheel: i32,
    wheel_consumed: bool,
    want_mouse: bool,
    kb_move_held: bool,
    pole_cam_orbit: bool,
) {
    let mut dyaw = 0.0f32;
    let mut dpitch = 0.0f32;
    let mut ddist = 0.0f32;
    let mut mouse_yaw = 0.0f32;
    let mut mouse_pitch = 0.0f32;
    let cam_mode = camera::mode();
    if want_mouse && !kb_move_held && camera::enabled() && cam_mode != camera::CamMode::Game {
        if mdx != 0 {
            mouse_yaw = (mdx as f32) * 0.0045;
        }
        if mdy != 0 {
            mouse_pitch = (mdy as f32) * 0.0038;
        }
        if mwheel != 0 && !wheel_consumed {
            // Scroll up (+120) zooms in (-dist), scroll down (-120) zooms out (+dist).
            ddist -= (mwheel as f32 / 120.0) * 0.18;
        }
    }
    // On the pole these keys belong to the script camera (see `pole_cam_orbit_keys`); applying
    // them here as well would silently drift ORBIT_YAW for the next scene.
    if !kb_move_held && !pole_cam_orbit {
        if keys.action_held(&binds, keybinds::Action::CamYawLeft) {
            dyaw -= 1.6 * dt;
        }
        if keys.action_held(&binds, keybinds::Action::CamYawRight) {
            dyaw += 1.6 * dt;
        }
        if keys.action_held(&binds, keybinds::Action::CamPitchUp) {
            dpitch += 1.2 * dt;
        }
        if keys.action_held(&binds, keybinds::Action::CamPitchDown) {
            dpitch -= 1.2 * dt;
        }
        if keys.action_held(&binds, keybinds::Action::CamZoomIn) {
            ddist -= 1.5 * dt;
        }
        if keys.action_held(&binds, keybinds::Action::CamZoomOut) {
            ddist += 1.5 * dt;
        }
    }
    // In Game Camera the right stick turns the game's own camera; `stick_look` gives its two
    // look controls back to the game via `rva::lock_gameplay_controls_for_frame`.
    let (stick_yaw, stick_pitch, stick_zoom) =
        stick_look::step(&pad, &binds, is_kbm_input_active(), dt);
    dyaw += stick_yaw;
    dpitch += stick_pitch;
    ddist += stick_zoom;
    if camera::enabled() {
        camera::adjust_view(cam_mode, dyaw, dpitch, ddist, mouse_yaw, mouse_pitch);
    }
}

fn apply_kb_scene_move(keys: &KeyLatch, dt: f32, mdx: i32, kb_move_held: bool) {
    if kb_move_held {
        let kx = (if keys.held(b'D' as i32) { 1.0f32 } else { 0.0 })
            - (if keys.held(b'A' as i32) { 1.0f32 } else { 0.0 });
        let ky = (if keys.held(b'W' as i32) { 1.0f32 } else { 0.0 })
            - (if keys.held(b'S' as i32) { 1.0f32 } else { 0.0 });
        let kz = (if keys.held(b'E' as i32) || keys.held(VK_SPACE as i32) {
            1.0f32
        } else {
            0.0
        }) - (if keys.held(b'Q' as i32) || keys.held(b'C' as i32) {
            1.0f32
        } else {
            0.0
        });
        let kyaw = -(mdx as f32) * 0.0055;
        if kx != 0.0 || ky != 0.0 || kz != 0.0 || kyaw != 0.0 {
            let (cam_right, cam_fwd) = camera::horizontal_basis();
            let move_speed = 1.10 * dt;
            let z_speed = 0.85 * dt;
            let dxyz = cam_right
                .scale(kx * move_speed)
                .add(cam_fwd.scale(ky * move_speed))
                .add(Vec3::new(0.0, 0.0, kz * z_speed));
            apply_scene_nudge(dxyz, kyaw, false, false);
        }
    }
}

fn cycle_nudge_target() {
    let prev = NUDGE_MODE.load(Ordering::Relaxed);
    let next = match prev {
        2 => 1,
        1 => 0,
        _ => 2,
    };
    NUDGE_MODE.store(next, Ordering::Relaxed);
    let p_is_a1 = SESSION.lock().map(|s| s.player_is_actor1).unwrap_or(false);
    let lbl = match (next, p_is_a1) {
        (2, _) => "Whole Scene (Both)",
        (1, true) => "Player (Lucia)",
        (0, true) => "Partner",
        (1, false) => "Partner",
        _ => "Player (Jason)",
    };
    scene_toast(
        "POSITION",
        &crate::vise::i18n::translate("Nudge target: {target}")
            .replace("{target}", crate::vise::i18n::translate(lbl)),
        2.0,
    );
    tracing::info!("intimacy: alignment nudge target -> {lbl} ({next})");
}

#[allow(clippy::too_many_arguments)]
fn handle_scene_nudge_controls(
    keys: &KeyLatch,
    binds: &keybinds::Bindings,
    pad: &gamepad::PadState,
    scene_actions: &SceneActionMap,
    dt: f32,
    scene_mods: u32,
    scene_kb_mods: &keybinds::KbModSet,
) {
    let mv_mod = binds.move_mod_mask();
    if pad.connected()
        && mv_mod != 0
        && pad.bind_pressed_ex(mv_mod, gamepad::BTN_RTHUMB, scene_mods & !mv_mod)
    {
        cycle_nudge_target();
    }
    if scene_actions.pressed(SceneAction::ResetPos) {
        let cur_mode = NUDGE_MODE.load(Ordering::Relaxed);
        if cur_mode == 2 {
            if apply_scene_nudge(Vec3::ZERO, 0.0, true, true) {
                scene_toast("POSITION", "Scene position reset", 2.0);
            }
        } else {
            let target = cur_mode as usize;
            let _ = skeleton::nudge_actor(target, Vec3::ZERO, 0.0, true);
            if let Some((ped, pos, wyaw)) = skeleton::actor_world_transform(target) {
                undress::request_move_actor(ped, pos, wyaw);
            }
            scene_toast("POSITION", "Actor position reset", 2.0);
        }
    } else if pad.connected() && mv_mod != 0 && pad.held(mv_mod) {
        let (lx, ly) = pad.left_stick();
        let (rx, ry) = pad.right_stick();
        let dpad_z = (if pad.held(gamepad::BTN_DPAD_UP) {
            1.0f32
        } else {
            0.0
        }) - (if pad.held(gamepad::BTN_DPAD_DOWN) {
            1.0f32
        } else {
            0.0
        });
        let dpad_yaw = (if pad.held(gamepad::BTN_DPAD_LEFT) {
            1.0f32
        } else {
            0.0
        }) - (if pad.held(gamepad::BTN_DPAD_RIGHT) {
            1.0f32
        } else {
            0.0
        });
        let dz_in = if ry.abs() > 0.0 { ry } else { dpad_z };
        let yaw_in = if rx.abs() > 0.0 { -rx } else { dpad_yaw };
        if lx != 0.0 || ly != 0.0 || dz_in != 0.0 || yaw_in != 0.0 {
            let (cam_right, cam_fwd) = camera::horizontal_basis();
            let cur_mode = NUDGE_MODE.load(Ordering::Relaxed);
            if cur_mode == 2 {
                let move_speed = 1.10 * dt;
                let z_speed = 0.85 * dt;
                let yaw_speed = 1.65 * dt;
                let dxyz = cam_right
                    .scale(lx * move_speed)
                    .add(cam_fwd.scale(ly * move_speed))
                    .add(Vec3::new(0.0, 0.0, dz_in * z_speed));
                let dyaw = yaw_in * yaw_speed;
                apply_scene_nudge(dxyz, dyaw, false, false);
            } else {
                let target = cur_mode as usize;
                let move_speed = 0.38 * dt;
                let z_speed = 0.30 * dt;
                let yaw_speed = 1.20 * dt;
                let dxyz_w = cam_right
                    .scale(lx * move_speed)
                    .add(cam_fwd.scale(ly * move_speed))
                    .add(Vec3::new(0.0, 0.0, dz_in * z_speed));
                let (_, anchor_yaw) = skeleton::current_scene_anchor().unwrap_or((Vec3::ZERO, 0.0));
                let local_dxyz = dxyz_w.rotate_z(-anchor_yaw);
                let dyaw = yaw_in * yaw_speed;
                let _ = skeleton::nudge_actor(target, local_dxyz, dyaw, false);
                if let Some((ped, pos, wyaw)) = skeleton::actor_world_transform(target) {
                    undress::request_move_actor(ped, pos, wyaw);
                }
            }
        }
    }

    // Live erection angle adjustment (KB default Numpad 1/3 + optional KB+M combo or controller binds)
    if scene_actions.pressed(SceneAction::ErectDown) {
        let deg = skeleton::adjust_penis_bend(-5.0);
        tracing::info!("intimacy: penis bend -> {deg:+.0} deg");
    } else if scene_actions.pressed(SceneAction::ErectUp) {
        let deg = skeleton::adjust_penis_bend(5.0);
        tracing::info!("intimacy: penis bend -> {deg:+.0} deg");
    }

    // Live scene & actor alignment nudge (default Numpad, or Arrow/TKL preset, or custom intimacy-keys.ini)
    if scene_actions.pressed(SceneAction::NudgeTarget) {
        cycle_nudge_target();
    }
    let shift_scene =
        keys.held(VK_SHIFT as i32) && !scene_kb_mods.as_slice().contains(&keybinds::VK_SHIFT);
    let mode = if shift_scene {
        2
    } else {
        NUDGE_MODE.load(Ordering::Relaxed)
    };
    let step = if mode == 2 { 0.05f32 } else { 0.02f32 };
    let mut n = Vec3::ZERO;
    if scene_actions.pressed(SceneAction::NudgeLeft) {
        n.x -= step;
    }
    if scene_actions.pressed(SceneAction::NudgeRight) {
        n.x += step;
    }
    if scene_actions.pressed(SceneAction::NudgeForward) {
        n.y += step;
    }
    if scene_actions.pressed(SceneAction::NudgeBack) {
        n.y -= step;
    }
    if scene_actions.pressed(SceneAction::NudgeDown) {
        n.z -= step;
    }
    if scene_actions.pressed(SceneAction::NudgeUp) {
        n.z += step;
    }
    let mut rot_step = 0.0f32;
    if scene_actions.pressed(SceneAction::NudgeRotLeft) {
        rot_step += 15.0f32.to_radians();
    }
    if scene_actions.pressed(SceneAction::NudgeRotRight) {
        rot_step -= 15.0f32.to_radians();
    }
    let reset = scene_actions.pressed(SceneAction::NudgeReset);
    if reset || n != Vec3::ZERO || rot_step != 0.0 {
        if mode == 2 {
            let (cam_right, cam_fwd) = camera::horizontal_basis();
            let dxyz = cam_right
                .scale(n.x)
                .add(cam_fwd.scale(n.y))
                .add(Vec3::new(0.0, 0.0, n.z));
            if apply_scene_nudge(dxyz, rot_step, reset, true) && reset {
                scene_toast("POSITION", "Scene position reset", 2.0);
            }
        } else {
            let target = mode as usize;
            let (off, yaw) = skeleton::nudge_actor(target, n, rot_step, reset);
            if let Some((ped, pos, wyaw)) = skeleton::actor_world_transform(target) {
                undress::request_move_actor(ped, pos, wyaw);
            }
            tracing::info!(
                "intimacy: actor {target} alignment offset = ({:.3}, {:.3}, {:.3}), yaw={:.2}",
                off.x,
                off.y,
                off.z,
                yaw
            );
        }
    }
}

fn update_scene_haptics(pad: &gamepad::PadState, binds: &keybinds::Bindings, dt: f32, now: u64) {
    let (cur_speed, cur_pack_idx, cur_stage_idx) = SESSION
        .lock()
        .map(|s| (s.speed, s.pack_idx, s.stage_idx))
        .unwrap_or((1.0, 0, 0));
    let stage_total = packs()
        .lock()
        .ok()
        .and_then(|g| g.get(cur_pack_idx).map(|p| p.stages.len().max(1)))
        .unwrap_or(1);
    let intensity = ((cur_stage_idx + 1) as f32 / stage_total as f32).clamp(0.25, 1.0);
    let blending = skeleton::is_blending();
    let orbit_zoom_active = camera::enabled()
        && camera::mode() == camera::CamMode::Orbit
        && pad.connected()
        && !binds.any_action_mod_held(&pad)
        && {
            let (lt, rt) = pad.triggers();
            lt > 0.05 || rt > 0.05
        };
    if !blending {
        let pelvis_dist = skeleton::actor_pelvis_distance();
        let mut fired_impact = false;
        if let Some(dist) = pelvis_dist {
            if let Ok(mut imp) = PELVIS_IMPACT.lock() {
                if let Some(strength) = imp.step(dist, dt, now) {
                    fired_impact = true;
                    LAST_THRUST_RUMBLE_MS.store(now, Ordering::Release);
                    haptics::trigger_impact_pulse(strength);
                    let rumble = trigger_pad_rumble_fallback(125, 110.0 + 135.0 * strength);
                    if !LOGGED_FIRST_THRUST_RUMBLE.swap(true, Ordering::AcqRel) {
                        tracing::info!(
                            "intimacy[rumble]: first thrust rumble fired (source=pelvis, dist={dist:.3}m, strength={strength:.2}, rumble={rumble})"
                        );
                    }
                }
            }
        }
        // Rhythmic fallback for poses where pelvises move together or stay close (e.g. oral/grinding):
        // ensures a steady speed-synced beat pulse if no discrete pelvis bottom-out fired recently.
        if !fired_impact {
            let cadence_ms = ((820.0 / cur_speed.clamp(0.4, 2.5)) as u64).clamp(280, 1400);
            let last_ms = LAST_THRUST_RUMBLE_MS.load(Ordering::Acquire);
            if last_ms == 0 || now.saturating_sub(last_ms) >= cadence_ms {
                LAST_THRUST_RUMBLE_MS.store(now, Ordering::Release);
                let beat_strength = (0.45 + 0.40 * intensity).clamp(0.45, 0.90);
                haptics::trigger_impact_pulse(beat_strength);
                let rumble = trigger_pad_rumble_fallback(105, 95.0 + 115.0 * intensity);
                if !LOGGED_FIRST_THRUST_RUMBLE.swap(true, Ordering::AcqRel) {
                    tracing::info!(
                        "intimacy[rumble]: first thrust rumble fired (source=rhythm, dist={pelvis_dist:?}, intensity={intensity:.2}, rumble={rumble})"
                    );
                }
            }
        }
    }
    haptics::set_state(true, false, cur_speed, intensity, blending);
    let trig_state = dualsense::classify_trigger_state(
        true,
        false,
        DS_TRIGGERS_ON.load(Ordering::Acquire),
        orbit_zoom_active,
        blending,
        cur_speed,
        intensity,
    );
    dualsense::update_triggers(rva::base(), trig_state);
}

extern "C" fn hook_propagate_frame_with_tick(frame: usize) {
    tick_frame();
    camera::hook_propagate_frame(frame);
}

mod lifecycle;
pub use lifecycle::*;

#[cfg(test)]
#[test]
fn speed_override_tracks_positions_until_scene_end() {
    assert_eq!(chosen_speed(0.8), 0.8);
    USER_SPEED.store(1.6_f32.to_bits(), Ordering::Relaxed);
    assert_eq!(chosen_speed(0.8), 1.6);
    assert_eq!(chosen_speed(1.1), 1.6);
    USER_SPEED.store(0, Ordering::Relaxed);
    assert_eq!(chosen_speed(1.1), 1.1);
}

#[cfg(test)]
mod device_view_tests {
    use super::{DEVICE_VIEW, device_view_get, device_view_set};
    use std::sync::atomic::Ordering;

    #[test]
    fn device_view_clamps_to_keyboard_or_controller() {
        DEVICE_VIEW.store(0, Ordering::Relaxed);
        assert_eq!(device_view_get(), 0);
        device_view_set(1);
        assert_eq!(device_view_get(), 1);
        device_view_set(4);
        assert_eq!(device_view_get(), 1);
        device_view_set(0);
        assert_eq!(device_view_get(), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        followup_lock_input_blocked, is_kb_prompt_active, resolve_native_aim,
        scene_has_bootycall_partner, should_suppress_iopad,
    };

    #[test]
    fn unfocused_window_keeps_iopad_live_while_keyboard_suppresses_it_in_foreground() {
        assert!(!should_suppress_iopad(false, false, 1_000, 995));
        assert!(!should_suppress_iopad(false, true, 1_000, 1_000));
        assert!(should_suppress_iopad(true, true, 1_000, 1_000));
        assert!(should_suppress_iopad(true, false, 1_050, 1_000));
        assert!(!should_suppress_iopad(true, false, 1_080, 1_000));
    }

    #[test]
    fn live_partner_scene_claims_bootycall_entry_lifecycle() {
        assert!(scene_has_bootycall_partner(Some(0x1234), 0xABCD, 0x1234));
        assert!(scene_has_bootycall_partner(Some(0xABCD), 0xABCD, 0x1234));
        assert!(!scene_has_bootycall_partner(Some(0x9999), 0xABCD, 0x1234));
        assert!(!scene_has_bootycall_partner(None, 0xABCD, 0x1234));
    }

    #[test]
    fn followup_controls_wait_until_lock_release_frame_passes() {
        assert!(followup_lock_input_blocked(true, false));
        assert!(followup_lock_input_blocked(false, true));
        assert!(!followup_lock_input_blocked(false, false));
    }

    #[test]
    fn native_aim_recovers_only_after_stale_value_clears() {
        assert_eq!(resolve_native_aim(true, false, true, true), (false, false));
        assert_eq!(
            resolve_native_aim(true, false, false, false),
            (false, false)
        );
        assert_eq!(
            resolve_native_aim(false, false, false, false),
            (false, true)
        );
        assert_eq!(resolve_native_aim(true, false, false, true), (true, true));
        assert_eq!(resolve_native_aim(true, true, false, false), (true, false));
    }

    #[test]
    fn kb_prompt_active_never_fires_on_controller_release_frame() {
        // Controller pressed Y at t=1000, released at t=1016 (no KB key held).
        assert!(!is_kb_prompt_active(1000, true, false, 1000, false, 0));
        assert!(!is_kb_prompt_active(1016, false, true, 1016, false, 0));
        assert!(!is_kb_prompt_active(1050, false, false, 1016, false, 0));
        assert!(!is_kb_prompt_active(2000, false, false, 1016, false, 0));
        // Even if a KB key had been pressed earlier, pad release cooldown (<200ms) keeps kb_active=false.
        assert!(!is_kb_prompt_active(1100, false, false, 1016, true, 1100));
        // Pure keyboard player pressing F (with optional 1-frame release lag) activates cleanly.
        assert!(is_kb_prompt_active(5000, false, false, 0, true, 5000));
        assert!(is_kb_prompt_active(5016, false, false, 0, false, 5000));
        assert!(!is_kb_prompt_active(5200, false, false, 0, false, 5000));
        // Switching from controller to keyboard after >=200ms works immediately.
        assert!(is_kb_prompt_active(1300, false, false, 1016, true, 1300));
    }

    #[test]
    fn kbm_chords_combos_mouse_and_wheel_coexist_without_double_trigger() {
        use super::KeyLatch;
        use crate::input::keybinds::{KeyChord, VK_CONTROL, VK_MENU, VK_WHEEL_UP, VK_XBUTTON1};

        let alt_e = KeyChord::combo(VK_MENU, b'E' as i32);
        let bare_e = KeyChord::single(b'E' as i32);
        let mouse4 = KeyChord::single(VK_XBUTTON1);
        let ctrl_wheel = KeyChord::combo(VK_CONTROL, VK_WHEEL_UP);
        let bare_wheel = KeyChord::single(VK_WHEEL_UP);
        let mods = [VK_MENU, VK_CONTROL];

        // Bare E fires when no modifier held, does NOT fire Alt+E.
        let k_e = KeyLatch::from_test_state(&[], &[b'E' as i32], 0);
        assert!(k_e.chord_pressed_ex(bare_e, &mods));
        assert!(!k_e.chord_pressed_ex(alt_e, &mods));

        // Alt+E fires Alt+E and suppresses bare E!
        let k_alt_e = KeyLatch::from_test_state(&[VK_MENU], &[VK_MENU, b'E' as i32], 0);
        assert!(k_alt_e.chord_pressed_ex(alt_e, &mods));
        assert!(!k_alt_e.chord_pressed_ex(bare_e, &mods));
        // Holding Alt+E next frame does not re-fire.
        let k_held = KeyLatch::from_test_state(&[VK_MENU, b'E' as i32], &[VK_MENU, b'E' as i32], 0);
        assert!(!k_held.chord_pressed_ex(alt_e, &mods));

        // Mouse4 single click fires cleanly.
        let k_m4 = KeyLatch::from_test_state(&[], &[VK_XBUTTON1], 0);
        assert!(k_m4.chord_pressed_ex(mouse4, &mods));

        // Ctrl+WheelUp fires Ctrl+WheelUp and suppresses bare WheelUp; bare WheelUp fires without Ctrl.
        let k_cw = KeyLatch::from_test_state(&[VK_CONTROL], &[VK_CONTROL], 120);
        assert!(k_cw.chord_pressed_ex(ctrl_wheel, &mods));
        assert!(!k_cw.chord_pressed_ex(bare_wheel, &mods));
        let k_w = KeyLatch::from_test_state(&[], &[], 120);
        assert!(k_w.chord_pressed_ex(bare_wheel, &mods));
        assert!(!k_w.chord_pressed_ex(ctrl_wheel, &mods));
    }

    #[test]
    fn user_exit_waits_for_post_press_delay_before_stopping() {
        use super::{PendingExitStep, USER_EXIT_DELAY_MS, step_pending_user_exit};

        assert_eq!(
            step_pending_user_exit(1000, 0, false),
            PendingExitStep::Idle
        );
        let armed = step_pending_user_exit(1000, 0, true);
        assert_eq!(
            armed,
            PendingExitStep::Armed {
                exit_at_ms: 1000 + USER_EXIT_DELAY_MS,
            }
        );
        let exit_at = 1000 + USER_EXIT_DELAY_MS;
        // Mid-countdown frames wait and ignore duplicate presses without extending the timer.
        assert_eq!(
            step_pending_user_exit(1000 + USER_EXIT_DELAY_MS / 3, exit_at, false),
            PendingExitStep::Waiting
        );
        assert_eq!(
            step_pending_user_exit(1000 + (USER_EXIT_DELAY_MS * 2) / 3, exit_at, true),
            PendingExitStep::Waiting
        );
        assert_eq!(
            step_pending_user_exit(exit_at - 1, exit_at, false),
            PendingExitStep::Waiting
        );
        // Once the delay elapses, exit fires cleanly.
        assert_eq!(
            step_pending_user_exit(exit_at, exit_at, false),
            PendingExitStep::Fire
        );
        assert_eq!(
            step_pending_user_exit(exit_at + 40, exit_at, false),
            PendingExitStep::Fire
        );
    }

    #[test]
    fn standard_rumble_scales_for_all_controllers_and_respects_toggle() {
        use super::compute_rumble_intensity;

        // Off (0) stays silent.
        assert_eq!(compute_rumble_intensity(0, 240.0), 0);
        // Low (1) < Medium (2) < High (3) with clear spacing and safe 0..=255 clamp.
        let low = compute_rumble_intensity(1, 220.0);
        let med = compute_rumble_intensity(2, 220.0);
        let high = compute_rumble_intensity(3, 220.0);
        assert!(low > 0 && low < 90, "expected gentle low rumble, got {low}");
        assert!(
            med > low + 40 && med < 170,
            "expected balanced medium rumble, got {med}"
        );
        assert_eq!(high, 220);
        assert_eq!(compute_rumble_intensity(3, 300.0), 255);
    }

    #[test]
    fn pole_cam_orbit_keys_route_ijkl_and_zoom_to_the_script_camera() {
        use super::{KeyLatch, pole_cam_orbit_keys};
        use crate::input::keybinds::{Bindings, Preset};

        let binds = Bindings::for_preset(Preset::Default);
        let dt = 1.0 / 60.0;
        let sample =
            |vks: &[i32]| pole_cam_orbit_keys(&KeyLatch::from_test_state(&[], vks, 0), &binds, dt);
        let idle = sample(&[]);
        assert_eq!(idle, (0.0, 0.0, 0.0));

        // J / L = yaw left / right, I / K = pitch up / down, O / U = zoom in / out.
        let j = sample(&[b'J' as i32]);
        let l = sample(&[b'L' as i32]);
        assert!(j.0 < 0.0 && l.0 > 0.0 && (j.0 + l.0).abs() < 1e-6);
        assert!((j.0.abs() - 1.6 * dt).abs() < 1e-6);
        let i = sample(&[b'I' as i32]);
        let k = sample(&[b'K' as i32]);
        assert!(i.1 > 0.0 && k.1 < 0.0 && (i.1 + k.1).abs() < 1e-6);
        assert!((i.1 - 1.2 * dt).abs() < 1e-6);
        let o = sample(&[b'O' as i32]);
        let u = sample(&[b'U' as i32]);
        assert!(o.2 < 0.0 && u.2 > 0.0 && (o.2 + u.2).abs() < 1e-6);
        assert!((o.2.abs() - 1.5 * dt).abs() < 1e-6);
        // Unrelated keys must not steer the camera.
        assert_eq!(
            sample(&[b'W' as i32, b'A' as i32, b'S' as i32, b'D' as i32]),
            (0.0, 0.0, 0.0)
        );
    }
}
