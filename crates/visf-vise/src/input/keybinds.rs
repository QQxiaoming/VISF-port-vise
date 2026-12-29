//! Customizable keyboard & controller bindings for VISF (`mods/intimacy`).
//!
//! Persists to the configured host data directory or `<launcher_root>\intimacy-keys.ini` (parent of `bin\` on LARP, or beside `vodka.exe`
//! on flat VODKA layouts; override with `VISE_KEYS_INI`). Supports:
//! - 4 built-in keyboard presets (`Default`, `TKL / 60% (No Numpad)`, `VODKA-Safe (No F7/F10)`,
//!   and `VODKA + TKL`), plus per-action live rebinding from Pause Menu > Mod Settings > Intimacy
//!
//! - Automatic hot-reload whenever `intimacy-keys.ini` changes on disk (every ~1.5s).
//! - Controller modifier swap (`LB Actions / RB Move` vs `RB Actions / LB Move`).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};

use crate::input::gamepad;

/// Win32 mouse & modifier virtual-key codes + synthetic wheel codes for KB+M bindings.
pub const VK_LBUTTON: i32 = 0x01;
pub const VK_RBUTTON: i32 = 0x02;
pub const VK_MBUTTON: i32 = 0x04;
pub const VK_XBUTTON1: i32 = 0x05;
pub const VK_XBUTTON2: i32 = 0x06;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_MENU: i32 = 0x12; // Alt
/// Synthetic virtual-key codes for raw mouse scroll-wheel detents (outside Win32's 0..=0xFE range).
pub const VK_WHEEL_UP: i32 = 0x101;
pub const VK_WHEEL_DOWN: i32 = 0x102;

#[inline]
pub const fn is_wheel_vk(vk: i32) -> bool {
    vk == VK_WHEEL_UP || vk == VK_WHEEL_DOWN
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    OpenModal,
    QuickStart,
    SpeedUp,
    SpeedDown,
    CycleCamera,
    CycleOutfit,
    MoveMod,
    CamYawLeft,
    CamYawRight,
    CamPitchUp,
    CamPitchDown,
    CamZoomIn,
    CamZoomOut,
    ErectDown,
    ErectUp,
    NudgeTarget,
    NudgeLeft,
    NudgeRight,
    NudgeForward,
    NudgeBack,
    NudgeDown,
    NudgeUp,
    NudgeRotLeft,
    NudgeRotRight,
    NudgeReset,
}

impl Action {
    pub const ALL: &'static [Action] = &[
        Action::OpenModal,
        Action::QuickStart,
        Action::SpeedUp,
        Action::SpeedDown,
        Action::CycleCamera,
        Action::CycleOutfit,
        Action::MoveMod,
        Action::CamYawLeft,
        Action::CamYawRight,
        Action::CamPitchUp,
        Action::CamPitchDown,
        Action::CamZoomIn,
        Action::CamZoomOut,
        Action::ErectDown,
        Action::ErectUp,
        Action::NudgeTarget,
        Action::NudgeLeft,
        Action::NudgeRight,
        Action::NudgeForward,
        Action::NudgeBack,
        Action::NudgeDown,
        Action::NudgeUp,
        Action::NudgeRotLeft,
        Action::NudgeRotRight,
        Action::NudgeReset,
    ];

    pub const fn ini_key(self) -> &'static str {
        match self {
            Self::OpenModal => "open_modal",
            Self::QuickStart => "quick_start",
            Self::SpeedUp => "speed_up",
            Self::SpeedDown => "speed_down",
            Self::CycleCamera => "cycle_camera",
            Self::CycleOutfit => "cycle_outfit",
            Self::MoveMod => "kb_move_mod",
            Self::CamYawLeft => "cam_yaw_left",
            Self::CamYawRight => "cam_yaw_right",
            Self::CamPitchUp => "cam_pitch_up",
            Self::CamPitchDown => "cam_pitch_down",
            Self::CamZoomIn => "cam_zoom_in",
            Self::CamZoomOut => "cam_zoom_out",
            Self::ErectDown => "erect_down",
            Self::ErectUp => "erect_up",
            Self::NudgeTarget => "nudge_target",
            Self::NudgeLeft => "nudge_left",
            Self::NudgeRight => "nudge_right",
            Self::NudgeForward => "nudge_forward",
            Self::NudgeBack => "nudge_back",
            Self::NudgeDown => "nudge_down",
            Self::NudgeUp => "nudge_up",
            Self::NudgeRotLeft => "nudge_rot_left",
            Self::NudgeRotRight => "nudge_rot_right",
            Self::NudgeReset => "nudge_reset",
        }
    }

    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn from_ini_key(k: &str) -> Option<Self> {
        let low = k.trim().to_ascii_lowercase();
        Self::ALL.iter().copied().find(|a| a.ini_key() == low)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Default = 0,
    Tkl = 1,
    VodkaSafe = 2,
    VodkaTkl = 3,
    Custom = 4,
}

impl Preset {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Tkl => "tkl",
            Self::VodkaSafe => "vodka_safe",
            Self::VodkaTkl => "vodka_tkl",
            Self::Custom => "custom",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Full KB)",
            Self::Tkl => "TKL / 60% (No Numpad)",
            Self::VodkaSafe => "VODKA-Safe (No F7/F10)",
            Self::VodkaTkl => "VODKA + TKL",
            Self::Custom => "Custom (intimacy-keys.ini)",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" => Some(Self::Default),
            "tkl" | "60" | "no_numpad" => Some(Self::Tkl),
            "vodka" | "vodka_safe" | "vodka-safe" => Some(Self::VodkaSafe),
            "vodka_tkl" | "vodka-tkl" => Some(Self::VodkaTkl),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn from_choice_idx(i: usize) -> Self {
        match i {
            0 => Self::Default,
            1 => Self::Tkl,
            2 => Self::VodkaSafe,
            3 => Self::VodkaTkl,
            _ => Self::Custom,
        }
    }
}

/// Single KB+M input or 2-input combo (`modifier` + `key`; `0` = none).
/// Supports keyboard keys, mouse buttons (`LMB`, `RMB`, `MMB`, `Mouse4`, `Mouse5`),
/// scroll wheel (`WheelUp`, `WheelDown`), and combos (`Alt+E`, `Ctrl+G`, `Shift+Mouse4`, `RMB+E`, `Ctrl+WheelUp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyChord {
    pub modifier: i32,
    pub key: i32,
}

impl KeyChord {
    pub const NONE: Self = Self {
        modifier: 0,
        key: 0,
    };

    pub const fn single(vk: i32) -> Self {
        Self {
            modifier: 0,
            key: vk,
        }
    }

    pub const fn combo(modifier: i32, key: i32) -> Self {
        if key == 0 {
            Self::NONE
        } else if modifier == 0 || modifier == key || is_wheel_vk(modifier) {
            Self { modifier: 0, key }
        } else {
            Self { modifier, key }
        }
    }

    #[inline]
    pub const fn is_none(self) -> bool {
        self.key == 0
    }

    #[inline]
    pub const fn is_wheel(self) -> bool {
        is_wheel_vk(self.key)
    }

    pub fn format_ini(self) -> String {
        match (self.modifier, self.key) {
            (_, 0) => "None".to_owned(),
            (0, k) => vk_to_name(k),
            (m, k) => format!("{}+{}", vk_to_name(m), vk_to_name(k)),
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        let t = raw.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("none") || t == "0" {
            return Some(Self::NONE);
        }
        // Standalone "+" means the Plus (=) key, not a combo separator.
        if t != "+"
            && let Some((m_s, k_s)) = t.split_once('+')
            && !m_s.trim().is_empty()
            && !k_s.trim().is_empty()
        {
            let m = name_to_vk(m_s)?;
            let k = name_to_vk(k_s)?;
            if k == 0 {
                return Some(Self::NONE);
            }
            return Some(Self::combo(m, k));
        }
        let k = name_to_vk(t)?;
        Some(if k == 0 { Self::NONE } else { Self::single(k) })
    }
}

/// Up to 2 KB+M chords per action (`KeyChord::NONE` = unbound), preserving dual-key presets
/// (e.g. `RightBracket, PageUp`) while supporting combos & mouse buttons (`Alt+E`, `Mouse4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPair(pub KeyChord, pub KeyChord);

impl KeyPair {
    pub const NONE: Self = Self(KeyChord::NONE, KeyChord::NONE);

    pub const fn single(vk: i32) -> Self {
        Self(KeyChord::single(vk), KeyChord::NONE)
    }

    pub const fn combo(modifier: i32, vk: i32) -> Self {
        Self(KeyChord::combo(modifier, vk), KeyChord::NONE)
    }

    pub const fn dual(a: i32, b: i32) -> Self {
        Self(KeyChord::single(a), KeyChord::single(b))
    }

    #[inline]
    pub const fn uses_wheel(self) -> bool {
        self.0.is_wheel() || self.1.is_wheel()
    }

    pub fn format_ini(self) -> String {
        match (self.0.is_none(), self.1.is_none()) {
            (true, true) => "None".to_owned(),
            (false, true) => self.0.format_ini(),
            (true, false) => self.1.format_ini(),
            (false, false) => format!("{}, {}", self.0.format_ini(), self.1.format_ini()),
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") || trimmed == "0" {
            return Some(Self::NONE);
        }
        // Note: a standalone "," is the Comma key (`0xBC`), not a separator.
        if trimmed == "," {
            return Some(Self::single(0xBC));
        }
        let mut parts = trimmed.split(',').map(str::trim).filter(|s| !s.is_empty());
        let first = KeyChord::parse_ini(parts.next()?)?;
        let second = match parts.next() {
            Some(s) => KeyChord::parse_ini(s).unwrap_or(KeyChord::NONE),
            None => KeyChord::NONE,
        };
        if first.is_none() && !second.is_none() {
            Some(Self(second, KeyChord::NONE))
        } else if first == second {
            Some(Self(first, KeyChord::NONE))
        } else {
            Some(Self(first, second))
        }
    }
}

/// Zero-allocation stack set of active KB+M combo modifier VKs for `exclude_mods` collision guard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KbModSet {
    vks: [i32; 16],
    len: usize,
}

impl KbModSet {
    pub const EMPTY: Self = Self {
        vks: [0; 16],
        len: 0,
    };

    #[inline]
    pub fn push(&mut self, vk: i32) {
        if vk <= 0 || is_wheel_vk(vk) || self.len >= self.vks.len() {
            return;
        }
        if !self.vks[..self.len].contains(&vk) {
            self.vks[self.len] = vk;
            self.len += 1;
        }
    }

    #[inline]
    pub fn push_pair_mods(&mut self, kp: KeyPair) {
        self.push(kp.0.modifier);
        self.push(kp.1.modifier);
    }

    #[inline]
    pub fn as_slice(&self) -> &[i32] {
        &self.vks[..self.len]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadAction {
    SpeedUp,
    SpeedDown,
    CycleCamera,
    CycleOutfit,
    MoveMod,
    ResetPos,
    ErectUp,
    ErectDown,
}

impl PadAction {
    pub const ALL: &'static [PadAction] = &[
        PadAction::SpeedUp,
        PadAction::SpeedDown,
        PadAction::CycleCamera,
        PadAction::CycleOutfit,
        PadAction::MoveMod,
        PadAction::ResetPos,
        PadAction::ErectUp,
        PadAction::ErectDown,
    ];

    pub const fn ini_key(self) -> &'static str {
        match self {
            Self::SpeedUp => "pad_speed_up",
            Self::SpeedDown => "pad_speed_down",
            Self::CycleCamera => "pad_cycle_camera",
            Self::CycleOutfit => "pad_cycle_outfit",
            Self::MoveMod => "pad_move_mod",
            Self::ResetPos => "pad_reset_pos",
            Self::ErectUp => "pad_erect_up",
            Self::ErectDown => "pad_erect_down",
        }
    }

    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn from_ini_key(k: &str) -> Option<Self> {
        let low = k.trim().to_ascii_lowercase();
        Self::ALL.iter().copied().find(|a| a.ini_key() == low)
    }
}

/// Controller binding: optional `modifier` bit + primary `button` bit (0 = unbound).
/// Supports single buttons (`Y`, `R3`, `RB`) and 2-button combos (`LB+DpadUp`, `LB+B`, `RB+L3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadBind {
    pub modifier: u32,
    pub button: u32,
}

impl PadBind {
    pub const NONE: Self = Self {
        modifier: 0,
        button: 0,
    };

    pub const fn single(button: u32) -> Self {
        Self {
            modifier: 0,
            button,
        }
    }

    pub const fn combo(modifier: u32, button: u32) -> Self {
        Self { modifier, button }
    }

    pub fn format_ini(self) -> String {
        match (self.modifier, self.button) {
            (_, 0) => "None".to_owned(),
            (0, b) => pad_btn_to_name(b).to_owned(),
            (m, b) => format!("{}+{}", pad_btn_to_name(m), pad_btn_to_name(b)),
        }
    }

    /// Dual PlayStation + Xbox label for Pause Menu / Mod Settings UI display.
    pub fn format_display(self) -> String {
        match (self.modifier, self.button) {
            (_, 0) => "None".to_owned(),
            (0, b) => pad_btn_to_display_name(b).to_owned(),
            (m, b) => format!(
                "{}+{}",
                pad_btn_to_display_name(m),
                pad_btn_to_display_name(b)
            ),
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        let t = raw.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("none") || t == "0" {
            return Some(Self::NONE);
        }
        if let Some((m_s, b_s)) = t.split_once('+') {
            let m = name_to_pad_btn(m_s)?;
            let b = name_to_pad_btn(b_s)?;
            if b == 0 {
                return Some(Self::NONE);
            }
            if m == 0 || m == b {
                return Some(Self::single(b));
            }
            Some(Self::combo(m, b))
        } else {
            let b = name_to_pad_btn(t)?;
            Some(Self::single(b))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings {
    pub preset: Preset,
    pub controller_swap_modifiers: bool,
    pub keys: [KeyPair; Action::ALL.len()],
    pub pad: [PadBind; PadAction::ALL.len()],
}

impl Bindings {
    pub fn for_preset(preset: Preset) -> Self {
        let mut keys = [KeyPair::NONE; Action::ALL.len()];
        // Core actions (Default)
        // Choice Dialog / Quick Start are legacy custom hotkeys kept for debugging only and are
        // off by default; players use the native on-screen VISE prompts. Gamepads have no debug
        // binds at all.
        keys[Action::OpenModal.idx()] = KeyPair::NONE;
        keys[Action::QuickStart.idx()] = KeyPair::NONE;
        keys[Action::SpeedUp.idx()] = KeyPair::dual(0xBB, 0x6B); // Plus (=), NumpadAdd
        keys[Action::SpeedDown.idx()] = KeyPair::dual(0xBD, 0x6D); // Minus (-), NumpadSub
        keys[Action::CycleCamera.idx()] = KeyPair::single(0x75); // F6
        keys[Action::CycleOutfit.idx()] = KeyPair::single(0x78); // F9

        // Orbit camera (I/J/K/L + O/U)
        keys[Action::CamYawLeft.idx()] = KeyPair::single(b'J' as i32);
        keys[Action::CamYawRight.idx()] = KeyPair::single(b'L' as i32);
        keys[Action::CamPitchUp.idx()] = KeyPair::single(b'I' as i32);
        keys[Action::CamPitchDown.idx()] = KeyPair::single(b'K' as i32);
        keys[Action::CamZoomIn.idx()] = KeyPair::single(b'O' as i32);
        keys[Action::CamZoomOut.idx()] = KeyPair::single(b'U' as i32);

        // Positioning & erection (Full KB Numpad)
        keys[Action::ErectDown.idx()] = KeyPair::single(0x61); // Numpad1
        keys[Action::ErectUp.idx()] = KeyPair::single(0x63); // Numpad3
        keys[Action::NudgeTarget.idx()] = KeyPair::single(0x60); // Numpad0
        keys[Action::NudgeLeft.idx()] = KeyPair::single(0x64); // Numpad4
        keys[Action::NudgeRight.idx()] = KeyPair::single(0x66); // Numpad6
        keys[Action::NudgeForward.idx()] = KeyPair::single(0x68); // Numpad8
        keys[Action::NudgeBack.idx()] = KeyPair::single(0x62); // Numpad2
        keys[Action::NudgeDown.idx()] = KeyPair::single(0x67); // Numpad7
        keys[Action::NudgeUp.idx()] = KeyPair::single(0x69); // Numpad9
        keys[Action::NudgeRotLeft.idx()] = KeyPair::single(0x6F); // NumpadDiv
        keys[Action::NudgeRotRight.idx()] = KeyPair::single(0x6A); // NumpadMul
        keys[Action::NudgeReset.idx()] = KeyPair::single(0x65); // Numpad5

        // Apply TKL / 60% overrides (zero Numpad keys required)
        if matches!(preset, Preset::Tkl | Preset::VodkaTkl) {
            keys[Action::SpeedUp.idx()] = KeyPair::single(0xBB); // Plus (=)
            keys[Action::SpeedDown.idx()] = KeyPair::single(0xBD); // Minus (-)
            keys[Action::ErectDown.idx()] = KeyPair::single(0xBA); // Semicolon (;)
            keys[Action::ErectUp.idx()] = KeyPair::single(0xDE); // Quote (')
            keys[Action::NudgeTarget.idx()] = KeyPair::single(0xDC); // Backslash (\)
            keys[Action::NudgeLeft.idx()] = KeyPair::single(0x25); // Left
            keys[Action::NudgeRight.idx()] = KeyPair::single(0x27); // Right
            keys[Action::NudgeForward.idx()] = KeyPair::single(0x26); // Up
            keys[Action::NudgeBack.idx()] = KeyPair::single(0x28); // Down
            keys[Action::NudgeDown.idx()] = KeyPair::single(0x23); // End
            keys[Action::NudgeUp.idx()] = KeyPair::single(0x24); // Home
            keys[Action::NudgeRotLeft.idx()] = KeyPair::single(0xBC); // Comma (,)
            keys[Action::NudgeRotRight.idx()] = KeyPair::single(0xBE); // Period (.)
            keys[Action::NudgeReset.idx()] = KeyPair::single(0xBF); // Slash (/)
        }

        let effective = if preset == Preset::Custom {
            Preset::Default
        } else {
            preset
        };
        Self {
            preset: effective,
            controller_swap_modifiers: false,
            keys,
            pad: Self::pad_defaults(false),
        }
    }

    pub fn pad_defaults(swapped: bool) -> [PadBind; PadAction::ALL.len()] {
        let act = if swapped {
            gamepad::BTN_RB
        } else {
            gamepad::BTN_LB
        };
        let mv = if swapped {
            gamepad::BTN_LB
        } else {
            gamepad::BTN_RB
        };
        let mut pad = [PadBind::NONE; PadAction::ALL.len()];
        // Gamepads only bind player-facing scene actions; debug keys (Choice Dialog, Quick Start,
        // stage/exit) are KB+M only, and the standard on-screen prompts cover stage/exit.
        pad[PadAction::SpeedUp.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_UP);
        pad[PadAction::SpeedDown.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_DOWN);
        pad[PadAction::CycleCamera.idx()] = PadBind::combo(act, mv);
        pad[PadAction::CycleOutfit.idx()] = PadBind::combo(act, gamepad::BTN_Y);
        pad[PadAction::MoveMod.idx()] = PadBind::single(mv);
        pad[PadAction::ResetPos.idx()] = PadBind::combo(mv, gamepad::BTN_LTHUMB);
        pad[PadAction::ErectUp.idx()] = PadBind::NONE;
        pad[PadAction::ErectDown.idx()] = PadBind::NONE;
        pad
    }

    pub fn detect_pad_preset(&self) -> &'static str {
        if self.pad == Self::pad_defaults(false) {
            "standard"
        } else if self.pad == Self::pad_defaults(true) {
            "swapped"
        } else {
            "custom"
        }
    }

    pub fn detect_preset(&self) -> Preset {
        for p in [Preset::Default, Preset::Tkl] {
            if Self::for_preset(p).keys == self.keys {
                return p;
            }
        }
        Preset::Custom
    }

    /// Migrates bindings written by older VISF versions to the current safe defaults:
    /// - Choice Dialog / Quick Start are debug-only now, so their old default keys
    ///   (`F11`/`F5`/`F7` and `F8`) are cleared to None.
    fn migrate_legacy_conflicting_defaults(&mut self) -> bool {
        let mut changed = false;
        const LEGACY_KB: &[(Action, KeyPair)] = &[
            (Action::OpenModal, KeyPair::single(0x7A)),  // F11
            (Action::OpenModal, KeyPair::single(0x74)),  // F5 (older default)
            (Action::OpenModal, KeyPair::single(0x76)),  // F7 (older default)
            (Action::QuickStart, KeyPair::single(0x77)), // F8
        ];
        for &(action, legacy) in LEGACY_KB {
            if self.keys[action.idx()] == legacy {
                self.keys[action.idx()] = KeyPair::NONE;
                changed = true;
            }
        }
        if changed {
            self.preset = Preset::Default;
        }
        changed
    }

    #[inline]
    pub fn get(&self, action: Action) -> KeyPair {
        self.keys[action.idx()]
    }

    #[inline]
    pub fn get_pad(&self, action: PadAction) -> PadBind {
        self.pad[action.idx()]
    }

    /// Mask of controller hold-to-move modifier (`RB` by default, or whatever `pad_move_mod` is bound to).
    #[inline]
    pub fn move_mod_mask(&self) -> u32 {
        let b = self.pad[PadAction::MoveMod.idx()];
        b.modifier | b.button
    }

    /// Mask of controller modifiers used by active-scene actions (plus hold-to-move modifier).
    #[inline]
    pub fn scene_used_pad_modifiers(&self) -> u32 {
        let mut m = self.move_mod_mask();
        for &a in &[
            PadAction::SpeedUp,
            PadAction::SpeedDown,
            PadAction::CycleCamera,
            PadAction::CycleOutfit,
            PadAction::ResetPos,
            PadAction::ErectUp,
            PadAction::ErectDown,
        ] {
            m |= self.pad[a.idx()].modifier;
        }
        m
    }

    /// Active KB+M combo modifiers used by out-of-scene debug hotkeys (`OpenModal` / `QuickStart`).
    pub fn freeroam_used_kb_modifiers(&self) -> KbModSet {
        let mut s = KbModSet::EMPTY;
        s.push_pair_mods(self.keys[Action::OpenModal.idx()]);
        s.push_pair_mods(self.keys[Action::QuickStart.idx()]);
        s
    }

    /// Active KB+M combo modifiers used by active-scene actions (plus optional `kb_move_mod`).
    pub fn scene_used_kb_modifiers(&self) -> KbModSet {
        let mut s = KbModSet::EMPTY;
        let mv = self.keys[Action::MoveMod.idx()];
        s.push(mv.0.modifier);
        s.push(mv.0.key);
        s.push(mv.1.modifier);
        s.push(mv.1.key);
        for &a in &[
            Action::SpeedUp,
            Action::SpeedDown,
            Action::CycleCamera,
            Action::CycleOutfit,
            Action::ErectUp,
            Action::ErectDown,
            Action::NudgeTarget,
            Action::NudgeLeft,
            Action::NudgeRight,
            Action::NudgeForward,
            Action::NudgeBack,
            Action::NudgeDown,
            Action::NudgeUp,
            Action::NudgeRotLeft,
            Action::NudgeRotRight,
            Action::NudgeReset,
        ] {
            s.push_pair_mods(self.keys[a.idx()]);
        }
        s
    }

    /// Mask of any active-scene action modifier held (used to avoid colliding orbit camera with scene combos).
    #[inline]
    pub fn any_action_mod_held(&self, pad: &gamepad::PadState) -> bool {
        pad.any_held(self.scene_used_pad_modifiers())
    }

    pub fn to_ini(&self) -> String {
        let mut s = String::from(
            "; VISF (VI Sex Framework) Keybinds (Keyboard + Mouse + Controller) — edit here, or in Pause Menu > Mod Settings > Intimacy.\r\n\
             ; Changes hot-reload automatically in-game (~1.5s).\r\n\
             ; Keyboard & Mouse names: F1..F12, Backspace, Tab, Enter, Space, Insert, Delete, Home, End, PageUp, PageDown,\r\n\
             ; Left, Right, Up, Down, A..Z, 0..9, Numpad0..Numpad9, NumpadDiv, NumpadMul, NumpadAdd, NumpadSub,\r\n\
             ; LeftBracket, RightBracket, Plus, Minus, Semicolon, Quote, Comma, Period, Slash, Backslash, Tilde,\r\n\
             ; Shift, Ctrl, Alt, LMB, RMB, MMB, Mouse4, Mouse5, WheelUp, WheelDown, None.\r\n\
             ; KB+M combos use '+' (e.g. cycle_camera = Alt+C, quick_start = Ctrl+F8). Comma separates 2 alternates.\r\n\
             ; Controller names: A, B, X, Y, LB, RB, LT, RT, L3, R3, DpadUp, DpadDown, DpadLeft, DpadRight, Start, Back, None.\r\n\
             ; Combos use '+' (e.g. pad_cycle_camera = LB+RB). PlayStation names (L1/R1/L2/R2/Cross/Circle/Square/Triangle) also parse.\r\n\r\n",
        );
        s.push_str(&format!("preset = {}\r\n", self.detect_preset().id()));
        s.push_str(&format!(
            "controller_swap_modifiers = {}\r\n\r\n",
            u8::from(self.controller_swap_modifiers)
        ));
        for &a in Action::ALL {
            s.push_str(&format!(
                "{} = {}\r\n",
                a.ini_key(),
                self.keys[a.idx()].format_ini()
            ));
        }
        s.push_str("\r\n; Controller bindings\r\n");
        for &pa in PadAction::ALL {
            s.push_str(&format!(
                "{} = {}\r\n",
                pa.ini_key(),
                self.pad[pa.idx()].format_ini()
            ));
        }
        s
    }

    pub fn parse_ini(text: &str) -> Self {
        let mut preset_hint = Preset::Default;
        let mut swap_mod = false;
        let mut overrides: Vec<(Action, KeyPair)> = Vec::new();
        let mut pad_overrides: Vec<(PadAction, PadBind)> = Vec::new();

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            if k.eq_ignore_ascii_case("preset") {
                if let Some(p) = Preset::from_id(v) {
                    preset_hint = p;
                }
            } else if k.eq_ignore_ascii_case("controller_swap_modifiers") {
                swap_mod =
                    v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
            } else if let Some(pa) = PadAction::from_ini_key(k)
                && let Some(pb) = PadBind::parse_ini(v)
            {
                pad_overrides.push((pa, pb));
            } else if let Some(act) = Action::from_ini_key(k)
                && let Some(kp) = KeyPair::parse_ini(v)
            {
                overrides.push((act, kp));
            }
        }

        let mut b = Self::for_preset(preset_hint);
        b.controller_swap_modifiers = swap_mod;
        b.pad = Self::pad_defaults(swap_mod);
        for (act, kp) in overrides {
            b.keys[act.idx()] = kp;
        }
        for (pa, pb) in pad_overrides {
            b.pad[pa.idx()] = pb;
        }
        b.migrate_legacy_conflicting_defaults();
        b.preset = b.detect_preset();
        if b.detect_pad_preset() == "swapped" {
            b.controller_swap_modifiers = true;
        } else if b.detect_pad_preset() == "standard" {
            b.controller_swap_modifiers = false;
        }
        b
    }
}

/// Live reverse map of the 16 native in-game UI icon-movie slots (`PadControl`) to their
/// rendered PC keycap virtual-key codes (parsed from VODKA's `bindings.ini` or LARP's defaults).
///
/// VODKA / LARP redraws each of the 16 Xbox gamepad icon sprites using the FIRST key bound to
/// that button in `bindings.ini` / `controls.ini`. Choice dialogs and scene prompts reuse this
/// table so keyboard players press the exact keycap the game draws for `INPUT_CONTEXT_A/X/Y/B`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KbmIconMap {
    /// `(gamepad::BTN_*, vk)` for each of the 16 icon-movie slots in lookup priority order.
    /// `vk` is the FIRST labelable key bound to that button: the keycap the game draws.
    slots: [(u32, i32); 16],
    /// Every key bound to that pad control, first-key first (LARP `controls.ini` /
    /// VODKA `bindings.ini` allow comma-separated multi-key binds). Choice input accepts
    /// any of them, so a key intercepted by another mod does not lose the whole slot.
    bound: [[i32; 8]; 16],
}

impl KbmIconMap {
    const fn with_bound_slots(slots: [(u32, i32); 16]) -> Self {
        let mut bound = [[0i32; 8]; 16];
        let mut i = 0;
        while i < 16 {
            bound[i][0] = slots[i].1;
            i += 1;
        }
        Self { slots, bound }
    }

    /// VODKA's exact default `bindings.ini` first-key mapping.
    pub const fn vodka_default() -> Self {
        Self::with_bound_slots([
            (gamepad::BTN_Y, b'F' as i32),
            (gamepad::BTN_X, 0x20),     // Space
            (gamepad::BTN_A, VK_SHIFT), // Shift
            (gamepad::BTN_B, b'R' as i32),
            (gamepad::BTN_LB, 0x09), // Tab
            (gamepad::BTN_RB, b'Q' as i32),
            (gamepad::BTN_LT, VK_RBUTTON),     // RMB (Mouse2)
            (gamepad::BTN_RT, VK_LBUTTON),     // LMB (Mouse1)
            (gamepad::BTN_LTHUMB, VK_CONTROL), // Ctrl
            (gamepad::BTN_RTHUMB, b'C' as i32),
            (gamepad::BTN_DPAD_RIGHT, b'E' as i32),
            (gamepad::BTN_DPAD_UP, 0x26),   // Up
            (gamepad::BTN_DPAD_DOWN, 0x28), // Down
            (gamepad::BTN_DPAD_LEFT, 0x25), // Left
            (gamepad::BTN_BACK, b'V' as i32),
            (gamepad::BTN_START, 0x1B), // Esc
        ])
    }

    /// LARP's default stand-in gamepad mapping (`larp_core::pad::fallback_key`).
    pub const fn larp_default() -> Self {
        Self::with_bound_slots([
            (gamepad::BTN_Y, b'Y' as i32),
            (gamepad::BTN_X, b'X' as i32),
            (gamepad::BTN_A, 0x0D), // Enter
            (gamepad::BTN_B, 0x08), // Backspace
            (gamepad::BTN_LB, b'Q' as i32),
            (gamepad::BTN_RB, b'E' as i32),
            (gamepad::BTN_LT, b'Z' as i32),
            (gamepad::BTN_RT, b'C' as i32),
            (gamepad::BTN_LTHUMB, b'F' as i32),
            (gamepad::BTN_RTHUMB, b'H' as i32),
            (gamepad::BTN_DPAD_RIGHT, 0x27), // Right
            (gamepad::BTN_DPAD_UP, 0x26),    // Up
            (gamepad::BTN_DPAD_DOWN, 0x28),  // Down
            (gamepad::BTN_DPAD_LEFT, 0x25),  // Left
            (gamepad::BTN_BACK, 0x09),       // Tab
            (gamepad::BTN_START, 0x1B),      // Esc
        ])
    }

    /// True if `vk` has a renderable keycap label in VODKA/LARP's `prompts.rs::key_label`.
    fn is_labelable_keycap_vk(vk: i32) -> bool {
        matches!(
            vk,
            VK_LBUTTON
                | VK_RBUTTON
                | VK_MBUTTON
                | VK_XBUTTON1
                | VK_XBUTTON2
                | 0x08 // Backspace
                | 0x09 // Tab
                | 0x0D // Enter
                | VK_SHIFT
                | VK_CONTROL
                | VK_MENU
                | 0x1B // Esc
                | 0x20 // Space
                | 0x25..=0x28 // Arrow keys
                | 0x30..=0x39 // 0..9
                | 0x41..=0x5A // A..Z
        )
    }

    #[inline]
    fn normalize_mod_vk(vk: i32) -> i32 {
        match vk {
            0xA0 | 0xA1 => VK_SHIFT,
            0xA2 | 0xA3 => VK_CONTROL,
            0xA4 | 0xA5 => VK_MENU,
            other => other,
        }
    }

    fn set_slot(&mut self, pad_btn: u32, vk: i32) {
        for slot in &mut self.slots {
            if slot.0 == pad_btn {
                slot.1 = vk;
                return;
            }
        }
    }

    fn set_bound(&mut self, pad_btn: u32, vks: &[i32]) {
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.0 == pad_btn {
                self.bound[i] = [0i32; 8];
                for (dst, &vk) in self.bound[i].iter_mut().zip(vks.iter()) {
                    *dst = vk;
                }
                return;
            }
        }
    }

    /// Parses VODKA's `bindings.ini` (matching `larp_game::prompts::labels_for`, which picks the
    /// FIRST labelable key per gamepad button).
    pub fn parse_bindings_ini(text: &str) -> Self {
        let mut map = Self::vodka_default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let pad_btn = match k.trim().to_ascii_lowercase().as_str() {
                "a" => gamepad::BTN_A,
                "b" => gamepad::BTN_B,
                "x" => gamepad::BTN_X,
                "y" => gamepad::BTN_Y,
                "lb" | "leftshoulder" => gamepad::BTN_LB,
                "rb" | "rightshoulder" => gamepad::BTN_RB,
                "lt" | "lefttrigger" => gamepad::BTN_LT,
                "rt" | "righttrigger" => gamepad::BTN_RT,
                "ls" | "leftstick" => gamepad::BTN_LTHUMB,
                "rs" | "rightstick" => gamepad::BTN_RTHUMB,
                "menu" | "start" => gamepad::BTN_START,
                "view" | "back" => gamepad::BTN_BACK,
                "dpadup" | "up" => gamepad::BTN_DPAD_UP,
                "dpaddown" | "down" => gamepad::BTN_DPAD_DOWN,
                "dpadleft" | "left" => gamepad::BTN_DPAD_LEFT,
                "dpadright" | "right" => gamepad::BTN_DPAD_RIGHT,
                _ => continue,
            };
            let vks: Vec<i32> = v
                .split(',')
                .filter_map(|tok| name_to_vk(tok.trim()).map(Self::normalize_mod_vk))
                .filter(|&vk| Self::is_labelable_keycap_vk(vk))
                .collect();
            map.set_slot(pad_btn, vks.first().copied().unwrap_or(0));
            map.set_bound(pad_btn, &vks);
        }
        map
    }

    /// The classic-profile defaults LARP applies before overlaying a custom `controls.ini`
    /// (`larp-hle::modules::gameinput::mouse::load_config` / `controls.example.ini`). Only the
    /// entries that name a pad button matter for keycaps.
    const CLASSIC_CONTROLS_INI: &str = "\
sprint = SPACE
confirm = ENTER
jump = B
reload = CTRL
cancel = BACKSPACE
enter_vehicle = F, E
interact = none
weapon_wheel = TAB
cover = Q, MOUSE3
crouch = SHIFT
look_behind = C
focus = CAPSLOCK
view = V, M
menu = ESC
pause = P
map = none
aim_key = Z
shoot_key = X
dpad_up = UP, T
dpad_down = DOWN
dpad_left = LEFT
dpad_right = RIGHT
melee = none
";

    /// `(ini action names in priority order, fallback vk, gamepad::BTN_*)` in exactly the order
    /// `larp-hle::modules::gameinput::mouse::build_bindings` pushes them. LARP's keycap prompts
    /// (`larp_game::prompts::labels_for` via `mouse::bound_keys`) read that same order, so a
    /// control's FIRST labelable key is the keycap drawn on screen.
    const CONTROLS_BIND_ROWS: &[(&[&str], i32, u32)] = &[
        (&["menu", "start"], 0x1B, gamepad::BTN_START),
        (&["pause"], b'P' as i32, gamepad::BTN_START),
        (&["view", "back", "select"], b'V' as i32, gamepad::BTN_BACK),
        (&["map"], b'M' as i32, gamepad::BTN_START),
        (&["a", "sprint"], VK_SHIFT, gamepad::BTN_A),
        (&["confirm"], 0x0D, gamepad::BTN_A),
        (&["x", "jump"], 0x20, gamepad::BTN_X),
        (&["b", "reload"], b'R' as i32, gamepad::BTN_B),
        (&["cancel"], 0x08, gamepad::BTN_B),
        (&["y", "enter_vehicle"], b'F' as i32, gamepad::BTN_Y),
        (&["interact"], b'E' as i32, gamepad::BTN_DPAD_RIGHT),
        (&["lb", "weapon_wheel"], 0x09, gamepad::BTN_LB),
        (&["rb", "cover"], b'Q' as i32, gamepad::BTN_RB),
        (&["ls", "crouch"], VK_CONTROL, gamepad::BTN_LTHUMB),
        (&["rs", "look_behind"], b'C' as i32, gamepad::BTN_RTHUMB),
        (&["dpadup", "dpad_up"], 0x26, gamepad::BTN_DPAD_UP),
        (&["dpaddown", "dpad_down"], 0x28, gamepad::BTN_DPAD_DOWN),
        (&["dpadleft", "dpad_left"], 0x25, gamepad::BTN_DPAD_LEFT),
        (&["dpadright", "dpad_right"], 0x27, gamepad::BTN_DPAD_RIGHT),
        (&["melee"], 0, gamepad::BTN_X),
    ];

    /// Parses LARP's `controls.ini`. LARP loads the classic defaults first and overlays the
    /// file's entries, so we do the same. Returns the exact keycap the game draws for each pad
    /// control plus every key bound to it (for choice input fallback).
    pub fn parse_controls_ini(text: &str) -> Self {
        let mut entries: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        for source in [Self::CLASSIC_CONTROLS_INI, text] {
            for raw in source.lines() {
                let line = raw.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    entries.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
                }
            }
        }
        let key_for = |names: &[&str], default: i32| -> Vec<i32> {
            for &name in names {
                let Some(raw) = entries.get(name) else {
                    continue;
                };
                let trimmed = raw.trim();
                if trimmed.eq_ignore_ascii_case("none") || trimmed.eq_ignore_ascii_case("unbound") {
                    return Vec::new();
                }
                let mut parsed: Vec<i32> = Vec::new();
                for vk in trimmed
                    .split(',')
                    .filter_map(|tok| name_to_vk(tok.trim()).map(Self::normalize_mod_vk))
                {
                    if vk != 0 && !parsed.contains(&vk) {
                        parsed.push(vk);
                    }
                }
                if !parsed.is_empty() {
                    return parsed;
                }
            }
            if default == 0 {
                Vec::new()
            } else {
                vec![default]
            }
        };
        let mut per_btn: Vec<(u32, Vec<i32>)> = Vec::new();
        for &(names, default, btn) in Self::CONTROLS_BIND_ROWS {
            let vks = key_for(names, default);
            let row = per_btn.iter_mut().find(|(b, _)| *b == btn);
            if let Some((_, keys)) = row {
                for vk in vks {
                    if !keys.contains(&vk) {
                        keys.push(vk);
                    }
                }
            } else {
                per_btn.push((btn, vks));
            }
        }
        let mut map = Self::with_bound_slots([
            (gamepad::BTN_START, 0x1B),
            (gamepad::BTN_BACK, 0x09),
            (gamepad::BTN_A, 0x0D),
            (gamepad::BTN_B, 0x08),
            (gamepad::BTN_X, b'X' as i32),
            (gamepad::BTN_Y, b'Y' as i32),
            (gamepad::BTN_LB, b'Q' as i32),
            (gamepad::BTN_RB, b'E' as i32),
            (gamepad::BTN_LT, b'Z' as i32),
            (gamepad::BTN_RT, b'C' as i32),
            (gamepad::BTN_LTHUMB, b'F' as i32),
            (gamepad::BTN_RTHUMB, b'H' as i32),
            (gamepad::BTN_DPAD_RIGHT, 0x27),
            (gamepad::BTN_DPAD_UP, 0x26),
            (gamepad::BTN_DPAD_DOWN, 0x28),
            (gamepad::BTN_DPAD_LEFT, 0x25),
        ]);
        for (btn, keys) in per_btn {
            let first = keys
                .iter()
                .copied()
                .find(|&vk| Self::is_labelable_keycap_vk(vk))
                .unwrap_or(0);
            map.set_slot(btn, first);
            map.set_bound(btn, &keys);
        }
        // Triggers keep the stand-in pad's keyboard keys: LARP's `bound_keys` puts the
        // mouse buttons first there, and a mouse click must never confirm a choice.
        map
    }

    /// Returns the PC keycap virtual key bound to a native `gamepad::BTN_*` slot in the
    /// active `bindings.ini` / runner fallback map, or `0` if none.
    /// Used by choice dialogs and scene prompts so the keyboard key mirrors the exact button
    /// the game renders for that slot — matching native `INPUT_CONTEXT_A/X/Y/B` on both device types.
    pub fn pad_btn_to_vk(&self, btn: u32) -> i32 {
        if btn == 0 {
            return 0;
        }
        for &(slot_btn, vk) in &self.slots {
            if slot_btn == btn {
                return vk;
            }
        }
        0
    }

    /// All virtual keys bound to `btn` in binding priority order (first is the drawn keycap).
    /// Choice dialogs accept any of them: LARP's keycap prompts may show one key while another
    /// mod (Kerosene / ViceHook / vise-menu) eats that key's window message.
    pub fn pad_btn_vks(&self, btn: u32) -> &[i32] {
        if btn == 0 {
            return &[];
        }
        for (i, &(slot_btn, _)) in self.slots.iter().enumerate() {
            if slot_btn == btn {
                let row = &self.bound[i];
                let len = row.iter().position(|&vk| vk == 0).unwrap_or(row.len());
                return &row[..len];
            }
        }
        &[]
    }
}

/// Extracts a JSON string value for `"key": "value"` from `launcher-config.json` without a JSON crate.
pub(crate) fn extract_json_str_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut rest = json;
    while let Some(pos) = rest.find(&needle) {
        rest = &rest[pos + needle.len()..];
        let after_ws = rest.trim_start();
        let Some(after_colon) = after_ws.strip_prefix(':') else {
            continue;
        };
        let after_colon = after_colon.trim_start();
        let Some(after_q) = after_colon.strip_prefix('"') else {
            continue;
        };
        let mut out = String::new();
        let mut chars = after_q.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(esc) = chars.next() {
                        match esc {
                            '\\' => out.push('\\'),
                            '"' => out.push('"'),
                            '/' => out.push('/'),
                            other => out.push(other),
                        }
                    }
                }
                '"' => return (!out.trim().is_empty()).then_some(out),
                other => out.push(other),
            }
        }
    }
    None
}

/// Locates the runner's own keyboard->gamepad config. LARP v1.3.x reads `controls.ini`
/// from the Larp root (`...\Larp\controls.ini`, while the ASI sits in `...\Larp\bin`) and
/// feeds it to `larp_game::prompts::use_bound_keys`, which is what draws the keycap icons.
/// VODKA/Darner instead use `bindings.ini` next to the executable.
fn find_runner_key_config() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(ref dir) = exe_dir {
        let cfg_path = dir.join("launcher-config.json");
        if let Ok(raw) = fs::read_to_string(&cfg_path) {
            if let Some(b) = extract_json_str_field(&raw, "bindings") {
                candidates.push(PathBuf::from(b));
            }
            if let Some(gd) = extract_json_str_field(&raw, "gameDir") {
                candidates.push(PathBuf::from(&gd).join("controls.ini"));
                candidates.push(PathBuf::from(gd).join("bindings.ini"));
            }
        }
        // LARP's own `controls.ini` is one level above `bin`.
        if dir
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("bin"))
            && let Some(parent) = dir.parent()
        {
            candidates.push(parent.join("controls.ini"));
        }
        candidates.push(dir.join("controls.ini"));
        candidates.push(dir.join("bindings.ini"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("controls.ini"));
        candidates.push(cwd.join("bindings.ini"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn is_controls_ini(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("controls.ini"))
}

fn parse_runner_key_config(path: &Path, text: &str) -> KbmIconMap {
    if is_controls_ini(path) {
        KbmIconMap::parse_controls_ini(text)
    } else {
        KbmIconMap::parse_bindings_ini(text)
    }
}

fn running_in_vodka() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case("vodka.exe"))
        })
        .unwrap_or(false)
}

fn load_kbm_icon_map() -> (KbmIconMap, Option<PathBuf>, Option<SystemTime>) {
    if let Some(path) = find_runner_key_config()
        && let Ok(text) = fs::read_to_string(&path)
    {
        let mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        let map = parse_runner_key_config(&path, &text);
        tracing::info!(
            "intimacy: loaded native keycap icon map from {} (A={:#x}, X={:#x}, Y={:#x}, B={:#x})",
            path.display(),
            map.pad_btn_to_vk(gamepad::BTN_A),
            map.pad_btn_to_vk(gamepad::BTN_X),
            map.pad_btn_to_vk(gamepad::BTN_Y),
            map.pad_btn_to_vk(gamepad::BTN_B),
        );
        return (map, Some(path), mtime);
    }
    let fallback = if running_in_vodka() {
        KbmIconMap::vodka_default()
    } else {
        // LARP without a custom controls.ini still applies the classic profile
        // defaults, not the bare `fallback_key` stand-in pad.
        KbmIconMap::parse_controls_ini("")
    };
    (fallback, None, None)
}

struct State {
    bindings: Bindings,
    icon_map: KbmIconMap,
    bindings_ini_path: Option<PathBuf>,
    bindings_ini_mtime: Option<SystemTime>,
    last_check: Instant,
    last_mtime: Option<SystemTime>,
    initialized: bool,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            bindings: Bindings::for_preset(Preset::Default),
            icon_map: KbmIconMap::vodka_default(),
            bindings_ini_path: None,
            bindings_ini_mtime: None,
            last_check: Instant::now(),
            last_mtime: None,
            initialized: false,
        })
    })
}

pub fn ini_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("VISE_KEYS_INI").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p));
    }
    if let Some(dir) = crate::vise::data_dir() {
        return Some(dir.join("intimacy-keys.ini"));
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let root = if dir
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("bin"))
    {
        dir.parent().unwrap_or(dir)
    } else {
        dir
    };
    Some(root.join("intimacy-keys.ini"))
}

fn write_ini_atomic(path: &Path, text: &str) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp_path = PathBuf::from(tmp);
    fs::write(&tmp_path, text)?;
    if fs::rename(&tmp_path, path).is_err() {
        fs::write(path, text)?;
        let _ = fs::remove_file(&tmp_path);
    }
    Ok(())
}

/// Loads `intimacy-keys.ini` on startup (creating it with defaults if missing).
pub fn init() {
    let Ok(mut g) = state().lock() else { return };
    if g.initialized {
        return;
    }
    g.initialized = true;
    g.last_check = Instant::now();
    let (icon_map, b_path, b_mtime) = load_kbm_icon_map();
    g.icon_map = icon_map;
    g.bindings_ini_path = b_path;
    g.bindings_ini_mtime = b_mtime;
    let Some(path) = ini_path() else { return };
    if let Ok(text) = fs::read_to_string(&path) {
        g.bindings = Bindings::parse_ini(&text);
        g.last_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        tracing::info!(
            "intimacy: loaded keybinds from {} (preset={}, swap_mod={})",
            path.display(),
            g.bindings.preset.id(),
            g.bindings.controller_swap_modifiers
        );
    } else {
        // Default cleanly: auto-pick VODKA-Safe when running inside `vodka.exe` so F7/F10 don't collide!
        let initial_preset = if running_in_vodka() {
            Preset::VodkaSafe
        } else {
            Preset::Default
        };
        g.bindings = Bindings::for_preset(initial_preset);
        let text = g.bindings.to_ini();
        if write_ini_atomic(&path, &text).is_ok() {
            g.last_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
            tracing::info!(
                "intimacy: wrote default keybinds ({}) to {}",
                initial_preset.id(),
                path.display()
            );
        }
    }
}

/// Returns a snapshot of the active keybinds, hot-reloading `intimacy-keys.ini` & `bindings.ini` if modified on disk.
pub fn current() -> Bindings {
    let Ok(mut g) = state().lock() else {
        return Bindings::for_preset(Preset::Default);
    };
    if !g.initialized {
        drop(g);
        init();
        return state()
            .lock()
            .map(|s| s.bindings.clone())
            .unwrap_or_else(|_| Bindings::for_preset(Preset::Default));
    }
    if g.last_check.elapsed().as_millis() >= 1500 {
        g.last_check = Instant::now();
        if let Some(ref bpath) = g.bindings_ini_path.clone()
            && let Ok(mtime) = fs::metadata(bpath).and_then(|m| m.modified())
            && g.bindings_ini_mtime != Some(mtime)
            && let Ok(text) = fs::read_to_string(bpath)
        {
            g.icon_map = parse_runner_key_config(bpath, &text);
            g.bindings_ini_mtime = Some(mtime);
            tracing::info!(
                "intimacy: hot-reloaded native keycap icon map from {}",
                bpath.display()
            );
        }
        if let Some(path) = ini_path()
            && let Ok(mtime) = fs::metadata(&path).and_then(|m| m.modified())
            && g.last_mtime != Some(mtime)
            && let Ok(text) = fs::read_to_string(&path)
        {
            g.bindings = Bindings::parse_ini(&text);
            g.last_mtime = Some(mtime);
            tracing::info!(
                "intimacy: hot-reloaded keybinds from {} (preset={}, swap_mod={})",
                path.display(),
                g.bindings.preset.id(),
                g.bindings.controller_swap_modifiers
            );
        }
    }
    g.bindings.clone()
}

/// Returns a snapshot of the active native keycap icon map (hot-reloading `bindings.ini` via `current()`).
/// Choice dialogs use this so a keyboard key stands in for the exact `INPUT_CONTEXT_*` button
/// the game renders, keeping gamepad and keyboard choices in one-to-one correspondence.
pub fn icon_map() -> KbmIconMap {
    let _ = current();
    state()
        .lock()
        .map(|g| g.icon_map)
        .unwrap_or_else(|_| KbmIconMap::larp_default())
}

fn save_locked(g: &mut State) {
    g.bindings.preset = g.bindings.detect_preset();
    if let Some(path) = ini_path() {
        let text = g.bindings.to_ini();
        if write_ini_atomic(&path, &text).is_ok() {
            g.last_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        }
    }
}

pub fn apply_preset(preset: Preset) {
    if preset == Preset::Custom {
        return;
    }
    let Ok(mut g) = state().lock() else { return };
    let swap = g.bindings.controller_swap_modifiers;
    let pad = g.bindings.pad;
    g.bindings = Bindings::for_preset(preset);
    g.bindings.controller_swap_modifiers = swap;
    g.bindings.pad = pad;
    save_locked(&mut g);
    tracing::info!("intimacy: keybind preset -> {}", preset.label());
}

pub fn set_action_keys(action: Action, pair: KeyPair) {
    let Ok(mut g) = state().lock() else { return };
    g.bindings.keys[action.idx()] = pair;
    save_locked(&mut g);
    tracing::info!(
        "intimacy: keybind {} -> {}",
        action.ini_key(),
        pair.format_ini()
    );
}

pub fn set_pad_bind(action: PadAction, bind: PadBind) {
    let Ok(mut g) = state().lock() else { return };
    g.bindings.pad[action.idx()] = bind;
    let pp = g.bindings.detect_pad_preset();
    if pp == "swapped" {
        g.bindings.controller_swap_modifiers = true;
    } else if pp == "standard" {
        g.bindings.controller_swap_modifiers = false;
    }
    save_locked(&mut g);
    tracing::info!(
        "intimacy: controller bind {} -> {}",
        action.ini_key(),
        bind.format_ini()
    );
}

pub fn set_controller_swap(swap: bool) {
    let Ok(mut g) = state().lock() else { return };
    g.bindings.controller_swap_modifiers = swap;
    g.bindings.pad = Bindings::pad_defaults(swap);
    save_locked(&mut g);
    tracing::info!(
        "intimacy: controller preset -> {}",
        if swap { "swapped" } else { "standard" }
    );
}

/// Curated candidate KB+M bindings for native Pause Menu > Mod Settings > Intimacy choice rows
/// (single keys, `Alt+`/`Ctrl+`/`Shift+` combos, and mouse buttons/wheel — matching Controller parity).
pub fn choice_options_for(action: Action) -> &'static [KeyPair] {
    // Debug-only: legacy defaults (F8, F5, F11) are migrated to None and intentionally not
    // offered here, so a pick from this list can never be reverted by the legacy migration.
    const QUICK_START: &[KeyPair] = &[
        KeyPair::combo(VK_MENU, 0x77),        // Alt+F8
        KeyPair::combo(VK_CONTROL, 0x77),     // Ctrl+F8
        KeyPair::combo(VK_MENU, b'Q' as i32), // Alt+Q
        KeyPair::single(VK_XBUTTON1),         // Mouse4
        KeyPair::single(VK_XBUTTON2),         // Mouse5
        KeyPair::single(0x2D),                // Insert
        KeyPair::single(0x7B),                // F12
        KeyPair::NONE,
    ];
    // Debug-only: legacy defaults (F11, F7, F5) are migrated to None and intentionally not
    // offered here, so a pick from this list can never be reverted by the legacy migration.
    const OPEN_MODAL: &[KeyPair] = &[
        KeyPair::single(0x7B),                   // F12
        KeyPair::combo(VK_MENU, b'M' as i32),    // Alt+M
        KeyPair::combo(VK_CONTROL, b'M' as i32), // Ctrl+M
        KeyPair::single(0x2D),                   // Insert
        KeyPair::NONE,
    ];
    const SPEED_UP: &[KeyPair] = &[
        KeyPair::dual(0xBB, 0x6B),               // Plus, NumpadAdd
        KeyPair::single(0xBB),                   // Plus (=)
        KeyPair::single(0x6B),                   // NumpadAdd
        KeyPair::combo(VK_MENU, 0x26),           // Alt+Up
        KeyPair::single(0x26),                   // Up
        KeyPair::combo(VK_CONTROL, VK_WHEEL_UP), // Ctrl+WheelUp
        KeyPair::single(0x21),                   // PageUp
        KeyPair::NONE,
    ];
    const SPEED_DOWN: &[KeyPair] = &[
        KeyPair::dual(0xBD, 0x6D),                 // Minus, NumpadSub
        KeyPair::single(0xBD),                     // Minus (-)
        KeyPair::single(0x6D),                     // NumpadSub
        KeyPair::combo(VK_MENU, 0x28),             // Alt+Down
        KeyPair::single(0x28),                     // Down
        KeyPair::combo(VK_CONTROL, VK_WHEEL_DOWN), // Ctrl+WheelDown
        KeyPair::single(0x22),                     // PageDown
        KeyPair::NONE,
    ];
    const CYCLE_CAMERA: &[KeyPair] = &[
        KeyPair::single(0x75), // F6
        KeyPair::single(0x74), // F5
        KeyPair::single(b'C' as i32),
        KeyPair::single(b'V' as i32),
        KeyPair::combo(VK_MENU, b'C' as i32), // Alt+C
        KeyPair::single(VK_MBUTTON),          // MMB
        KeyPair::single(VK_XBUTTON1),         // Mouse4
        KeyPair::single(0x09),                // Tab
        KeyPair::NONE,
    ];
    const CYCLE_OUTFIT: &[KeyPair] = &[
        KeyPair::single(0x78), // F9
        KeyPair::single(0x74), // F5
        KeyPair::single(b'U' as i32),
        KeyPair::combo(VK_MENU, b'U' as i32),    // Alt+U
        KeyPair::combo(VK_CONTROL, b'U' as i32), // Ctrl+U
        KeyPair::single(VK_XBUTTON2),            // Mouse5
        KeyPair::single(0x7A),                   // F11
        KeyPair::NONE,
    ];
    const MOVE_MOD: &[KeyPair] = &[
        KeyPair::NONE,
        KeyPair::single(VK_MENU),     // Alt
        KeyPair::single(VK_CONTROL),  // Ctrl
        KeyPair::single(VK_SHIFT),    // Shift
        KeyPair::single(VK_RBUTTON),  // RMB
        KeyPair::single(VK_MBUTTON),  // MMB
        KeyPair::single(VK_XBUTTON1), // Mouse4
        KeyPair::single(VK_XBUTTON2), // Mouse5
    ];
    const NUDGE_RESET: &[KeyPair] = &[
        KeyPair::single(0x65),                   // Numpad5
        KeyPair::single(0xBF),                   // Slash
        KeyPair::combo(VK_MENU, b'R' as i32),    // Alt+R
        KeyPair::combo(VK_CONTROL, b'R' as i32), // Ctrl+R
        KeyPair::single(0x24),                   // Home
        KeyPair::single(VK_MBUTTON),             // MMB
        KeyPair::NONE,
    ];
    const ERECT_UP: &[KeyPair] = &[
        KeyPair::single(0x63),            // Numpad3
        KeyPair::single(0xDE),            // Quote
        KeyPair::combo(VK_MENU, 0x21),    // Alt+PageUp
        KeyPair::combo(VK_CONTROL, 0xBB), // Ctrl+Plus
        KeyPair::NONE,
    ];
    const ERECT_DOWN: &[KeyPair] = &[
        KeyPair::single(0x61),            // Numpad1
        KeyPair::single(0xBA),            // Semicolon
        KeyPair::combo(VK_MENU, 0x22),    // Alt+PageDown
        KeyPair::combo(VK_CONTROL, 0xBD), // Ctrl+Minus
        KeyPair::NONE,
    ];
    const NONE_ONLY: &[KeyPair] = &[KeyPair::NONE];

    match action {
        Action::QuickStart => QUICK_START,
        Action::OpenModal => OPEN_MODAL,
        Action::SpeedUp => SPEED_UP,
        Action::SpeedDown => SPEED_DOWN,
        Action::CycleCamera => CYCLE_CAMERA,
        Action::CycleOutfit => CYCLE_OUTFIT,
        Action::MoveMod => MOVE_MOD,
        Action::NudgeReset => NUDGE_RESET,
        Action::ErectUp => ERECT_UP,
        Action::ErectDown => ERECT_DOWN,
        _ => NONE_ONLY,
    }
}

pub fn choice_values(action: Action) -> Vec<String> {
    let opts = choice_options_for(action);
    let cur = current().get(action);
    let mut vals: Vec<String> = opts.iter().map(|&kp| kp.format_ini()).collect();
    if !opts.contains(&cur) {
        vals.push(format!("Custom ({})", cur.format_ini()));
    }
    vals
}

pub fn choice_get(action: Action) -> usize {
    let opts = choice_options_for(action);
    let cur = current().get(action);
    opts.iter().position(|&kp| kp == cur).unwrap_or(opts.len())
}

pub fn choice_set(action: Action, idx: usize) {
    let opts = choice_options_for(action);
    if let Some(&kp) = opts.get(idx) {
        set_action_keys(action, kp);
    }
}

/// Curated candidate controller bindings for Pause Menu > Mod Settings > Intimacy choice rows.
pub fn pad_choice_options_for(action: PadAction) -> &'static [PadBind] {
    use gamepad::*;
    const CYCLE_CAMERA: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_RB),
        PadBind::combo(BTN_RB, BTN_LB),
        PadBind::combo(BTN_LB, BTN_RTHUMB),
        PadBind::combo(BTN_RB, BTN_RTHUMB),
        PadBind::single(BTN_RTHUMB),
        PadBind::NONE,
    ];
    const CYCLE_OUTFIT: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_Y),
        PadBind::combo(BTN_RB, BTN_Y),
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::NONE,
    ];
    const MOVE_MOD: &[PadBind] = &[
        PadBind::single(BTN_RB),
        PadBind::single(BTN_LB),
        PadBind::single(BTN_LT),
        PadBind::single(BTN_RT),
        PadBind::NONE,
    ];
    const SPEED_UP: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_UP),
        PadBind::combo(BTN_RB, BTN_DPAD_UP),
        PadBind::single(BTN_DPAD_UP),
        PadBind::combo(BTN_LB, BTN_RT),
        PadBind::combo(BTN_RB, BTN_RT),
        PadBind::NONE,
    ];
    const SPEED_DOWN: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_DOWN),
        PadBind::combo(BTN_RB, BTN_DPAD_DOWN),
        PadBind::single(BTN_DPAD_DOWN),
        PadBind::combo(BTN_LB, BTN_LT),
        PadBind::combo(BTN_RB, BTN_LT),
        PadBind::NONE,
    ];
    const NONE_ONLY: &[PadBind] = &[PadBind::NONE];

    match action {
        PadAction::SpeedUp => SPEED_UP,
        PadAction::SpeedDown => SPEED_DOWN,
        PadAction::CycleCamera => CYCLE_CAMERA,
        PadAction::CycleOutfit => CYCLE_OUTFIT,
        PadAction::MoveMod => MOVE_MOD,
        _ => NONE_ONLY,
    }
}

pub fn pad_choice_values(action: PadAction) -> Vec<String> {
    let opts = pad_choice_options_for(action);
    let cur = current().get_pad(action);
    let mut vals: Vec<String> = opts.iter().map(|&pb| pb.format_display()).collect();
    if !opts.contains(&cur) {
        vals.push(format!("Custom ({})", cur.format_display()));
    }
    vals
}

pub fn pad_choice_get(action: PadAction) -> usize {
    let opts = pad_choice_options_for(action);
    let cur = current().get_pad(action);
    opts.iter().position(|&pb| pb == cur).unwrap_or(opts.len())
}

pub fn pad_choice_set(action: PadAction, idx: usize) {
    let opts = pad_choice_options_for(action);
    if let Some(&pb) = opts.get(idx) {
        set_pad_bind(action, pb);
    }
}

// ---------------------------------------------------------------------------------------------
// XInput Controller Button <-> Human Name Conversion

const NAMED_PAD_BTNS: &[(&str, u32)] = &[
    ("None", 0),
    ("A", gamepad::BTN_A),
    ("B", gamepad::BTN_B),
    ("X", gamepad::BTN_X),
    ("Y", gamepad::BTN_Y),
    ("LB", gamepad::BTN_LB),
    ("RB", gamepad::BTN_RB),
    ("LT", gamepad::BTN_LT),
    ("RT", gamepad::BTN_RT),
    ("L3", gamepad::BTN_LTHUMB),
    ("R3", gamepad::BTN_RTHUMB),
    ("DpadUp", gamepad::BTN_DPAD_UP),
    ("DpadDown", gamepad::BTN_DPAD_DOWN),
    ("DpadLeft", gamepad::BTN_DPAD_LEFT),
    ("DpadRight", gamepad::BTN_DPAD_RIGHT),
    ("Start", gamepad::BTN_START),
    ("Back", gamepad::BTN_BACK),
];

pub fn pad_btn_to_name(mask: u32) -> &'static str {
    for &(name, code) in NAMED_PAD_BTNS {
        if code == mask {
            return name;
        }
    }
    "None"
}

pub fn pad_btn_to_display_name(mask: u32) -> &'static str {
    match mask {
        0 => "None",
        gamepad::BTN_A => "Cross/A",
        gamepad::BTN_B => "Circle/B",
        gamepad::BTN_X => "Square/X",
        gamepad::BTN_Y => "Triangle/Y",
        gamepad::BTN_LB => "L1/LB",
        gamepad::BTN_RB => "R1/RB",
        gamepad::BTN_LT => "L2/LT",
        gamepad::BTN_RT => "R2/RT",
        gamepad::BTN_START => "Options/Start",
        gamepad::BTN_BACK => "Create/Back",
        _ => pad_btn_to_name(mask),
    }
}

pub fn name_to_pad_btn(name: &str) -> Option<u32> {
    let t = name.trim();
    if t.is_empty() {
        return None;
    }
    for &(n, code) in NAMED_PAD_BTNS {
        if n.eq_ignore_ascii_case(t) {
            return Some(code);
        }
    }
    match t.to_ascii_lowercase().as_str() {
        "cross" => Some(gamepad::BTN_A),
        "circle" => Some(gamepad::BTN_B),
        "square" => Some(gamepad::BTN_X),
        "triangle" => Some(gamepad::BTN_Y),
        "l1" | "leftbumper" | "leftshoulder" => Some(gamepad::BTN_LB),
        "r1" | "rightbumper" | "rightshoulder" => Some(gamepad::BTN_RB),
        "l2" | "lefttrigger" => Some(gamepad::BTN_LT),
        "r2" | "righttrigger" => Some(gamepad::BTN_RT),
        "ls" | "lthumb" | "leftstick" => Some(gamepad::BTN_LTHUMB),
        "rs" | "rthumb" | "rightstick" => Some(gamepad::BTN_RTHUMB),
        "up" | "dpad_up" => Some(gamepad::BTN_DPAD_UP),
        "down" | "dpad_down" => Some(gamepad::BTN_DPAD_DOWN),
        "left" | "dpad_left" => Some(gamepad::BTN_DPAD_LEFT),
        "right" | "dpad_right" => Some(gamepad::BTN_DPAD_RIGHT),
        "options" | "menu" => Some(gamepad::BTN_START),
        "view" | "select" | "share" | "touchpad" => Some(gamepad::BTN_BACK),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// Win32 Virtual-Key <-> Human Name Conversion

const NAMED_VKS: &[(&str, i32)] = &[
    ("None", 0),
    ("LMB", VK_LBUTTON),
    ("RMB", VK_RBUTTON),
    ("MMB", VK_MBUTTON),
    ("Mouse4", VK_XBUTTON1),
    ("Mouse5", VK_XBUTTON2),
    ("WheelUp", VK_WHEEL_UP),
    ("WheelDown", VK_WHEEL_DOWN),
    ("Backspace", 0x08),
    ("Tab", 0x09),
    ("Enter", 0x0D),
    ("Shift", VK_SHIFT),
    ("Ctrl", VK_CONTROL),
    ("Alt", VK_MENU),
    ("Space", 0x20),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("Insert", 0x2D),
    ("Delete", 0x2E),
    ("Numpad0", 0x60),
    ("Numpad1", 0x61),
    ("Numpad2", 0x62),
    ("Numpad3", 0x63),
    ("Numpad4", 0x64),
    ("Numpad5", 0x65),
    ("Numpad6", 0x66),
    ("Numpad7", 0x67),
    ("Numpad8", 0x68),
    ("Numpad9", 0x69),
    ("NumpadMul", 0x6A),
    ("NumpadAdd", 0x6B),
    ("NumpadSub", 0x6D),
    ("NumpadDec", 0x6E),
    ("NumpadDiv", 0x6F),
    ("F1", 0x70),
    ("F2", 0x71),
    ("F3", 0x72),
    ("F4", 0x73),
    ("F5", 0x74),
    ("F6", 0x75),
    ("F7", 0x76),
    ("F8", 0x77),
    ("F9", 0x78),
    ("F10", 0x79),
    ("F11", 0x7A),
    ("F12", 0x7B),
    ("Semicolon", 0xBA),
    ("Plus", 0xBB),
    ("Comma", 0xBC),
    ("Minus", 0xBD),
    ("Period", 0xBE),
    ("Slash", 0xBF),
    ("Tilde", 0xC0),
    ("LeftBracket", 0xDB),
    ("Backslash", 0xDC),
    ("RightBracket", 0xDD),
    ("Quote", 0xDE),
];

pub fn vk_to_name(vk: i32) -> String {
    for &(name, code) in NAMED_VKS {
        if code == vk {
            return name.to_owned();
        }
    }
    if (b'A' as i32..=b'Z' as i32).contains(&vk) || (b'0' as i32..=b'9' as i32).contains(&vk) {
        return ((vk as u8) as char).to_string();
    }
    format!("0x{vk:02X}")
}

pub fn name_to_vk(name: &str) -> Option<i32> {
    let t = name.trim();
    if t.is_empty() {
        return None;
    }
    for &(n, code) in NAMED_VKS {
        if n.eq_ignore_ascii_case(t) {
            return Some(code);
        }
    }
    // Common friendly aliases
    let low = t.to_ascii_lowercase();
    match low.as_str() {
        "mouse1" | "leftclick" | "lclick" | "mouseleft" => return Some(VK_LBUTTON),
        "mouse2" | "rightclick" | "rclick" | "mouseright" => return Some(VK_RBUTTON),
        "mouse3" | "middleclick" | "mclick" | "mousemiddle" => return Some(VK_MBUTTON),
        "xbutton1" | "mouseback" | "mb4" | "m4" => return Some(VK_XBUTTON1),
        "xbutton2" | "mouseforward" | "mb5" | "m5" => return Some(VK_XBUTTON2),
        "scrollup" | "mwheelup" | "mousewheelup" => return Some(VK_WHEEL_UP),
        "scrolldown" | "mwheeldown" | "mousewheeldown" => return Some(VK_WHEEL_DOWN),
        "control" | "lctrl" | "rctrl" | "ctrl" => return Some(VK_CONTROL),
        "menu" | "lalt" | "ralt" | "alt" => return Some(VK_MENU),
        "lshift" | "rshift" | "shift" => return Some(VK_SHIFT),
        "esc" | "escape" => return Some(0x1B),
        "bksp" | "back" => return Some(0x08),
        "pgup" => return Some(0x21),
        "pgdn" | "pgdown" => return Some(0x22),
        "ins" => return Some(0x2D),
        "del" => return Some(0x2E),
        "arrowleft" => return Some(0x25),
        "arrowup" => return Some(0x26),
        "arrowright" => return Some(0x27),
        "arrowdown" => return Some(0x28),
        "[" | "bracketleft" => return Some(0xDB),
        "]" | "bracketright" => return Some(0xDD),
        "=" | "+" | "equal" => return Some(0xBB),
        "-" | "dash" => return Some(0xBD),
        ";" => return Some(0xBA),
        "'" => return Some(0xDE),
        "," => return Some(0xBC),
        "." => return Some(0xBE),
        "/" => return Some(0xBF),
        "\\" => return Some(0xDC),
        "`" | "~" | "backquote" => return Some(0xC0),
        "numpad*" | "multiply" => return Some(0x6A),
        "numpad/" | "divide" => return Some(0x6F),
        "numpad+" | "add" => return Some(0x6B),
        "numpad-" | "subtract" => return Some(0x6D),
        _ => {}
    }
    if t.len() == 1 {
        let ch = t.as_bytes()[0].to_ascii_uppercase();
        if ch.is_ascii_uppercase() || ch.is_ascii_digit() {
            return Some(ch as i32);
        }
    }
    if let Some(hex) = low.strip_prefix("0x")
        && let Ok(v) = i32::from_str_radix(hex, 16)
        && (0..=0xFE).contains(&v)
    {
        return Some(v);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_round_trip_through_ini_and_detect_custom() {
        for p in [Preset::Default, Preset::Tkl] {
            let b = Bindings::for_preset(p);
            assert_eq!(b.detect_preset(), p);
            let ini = b.to_ini();
            let parsed = Bindings::parse_ini(&ini);
            assert_eq!(parsed, b, "preset {p:?} failed roundtrip");
        }
        assert_eq!(
            Bindings::for_preset(Preset::VodkaSafe).keys,
            Bindings::for_preset(Preset::Default).keys
        );
        assert_eq!(
            Bindings::for_preset(Preset::VodkaTkl).keys,
            Bindings::for_preset(Preset::Tkl).keys
        );

        let mut old_default = Bindings::for_preset(Preset::Default);
        old_default.keys[Action::OpenModal.idx()] = KeyPair::single(0x74); // F5
        let migrated = Bindings::parse_ini(&old_default.to_ini());
        assert_eq!(migrated, Bindings::for_preset(Preset::Default));

        let mut older_legacy = Bindings::for_preset(Preset::Default);
        older_legacy.keys[Action::OpenModal.idx()] = KeyPair::single(0x76); // F7
        let migrated = Bindings::parse_ini(&older_legacy.to_ini());
        assert_eq!(migrated, Bindings::for_preset(Preset::Default));

        // TKL preset has zero Numpad keys.
        let tkl = Bindings::for_preset(Preset::Tkl);
        for &a in Action::ALL {
            let kp = tkl.get(a);
            assert!(
                !(0x60..=0x6F).contains(&kp.0.key),
                "TKL {a:?} used numpad {}",
                kp.0.key
            );
            assert!(
                !(0x60..=0x6F).contains(&kp.1.key),
                "TKL {a:?} used numpad {}",
                kp.1.key
            );
        }

        // VODKA-Safe preset never binds F7 (0x76) or F10 (0x79).
        let vs = Bindings::for_preset(Preset::VodkaSafe);
        for &a in Action::ALL {
            let kp = vs.get(a);
            assert!(
                kp.0.key != 0x76 && kp.1.key != 0x76,
                "VODKA-Safe bound F7 on {a:?}"
            );
            assert!(
                kp.0.key != 0x79 && kp.1.key != 0x79,
                "VODKA-Safe bound F10 on {a:?}"
            );
        }

        assert_eq!(
            Bindings::for_preset(Preset::Default).get(Action::CamZoomOut),
            KeyPair::single(b'U' as i32)
        );

        // Custom override switches detected preset to Custom (including KB+M combos & mouse buttons).
        let mut custom = Bindings::for_preset(Preset::Default);
        custom.keys[Action::SpeedUp.idx()] = KeyPair::single(0x7A); // F11
        custom.keys[Action::CycleCamera.idx()] = KeyPair::combo(VK_MENU, b'C' as i32); // Alt+C
        custom.keys[Action::MoveMod.idx()] = KeyPair::single(VK_RBUTTON); // RMB
        custom.pad[PadAction::CycleCamera.idx()] =
            PadBind::combo(gamepad::BTN_RB, gamepad::BTN_BACK);
        let parsed = Bindings::parse_ini(&custom.to_ini());
        assert_eq!(parsed.preset, Preset::Custom);
        assert_eq!(parsed.detect_pad_preset(), "custom");
        assert_eq!(parsed.get(Action::SpeedUp), KeyPair::single(0x7A));
        assert_eq!(
            parsed.get(Action::CycleCamera),
            KeyPair::combo(VK_MENU, b'C' as i32)
        );
        assert_eq!(parsed.get(Action::MoveMod), KeyPair::single(VK_RBUTTON));
        assert_eq!(
            parsed.get_pad(PadAction::CycleCamera),
            PadBind::combo(gamepad::BTN_RB, gamepad::BTN_BACK)
        );
        // PlayStation aliases parse cleanly too.
        assert_eq!(
            PadBind::parse_ini("L1+Triangle"),
            Some(PadBind::combo(gamepad::BTN_LB, gamepad::BTN_Y))
        );
        assert_eq!(
            PadBind::parse_ini("R2+Circle"),
            Some(PadBind::combo(gamepad::BTN_RT, gamepad::BTN_B))
        );
    }

    #[test]
    fn open_modal_and_quick_start_are_debug_only_and_migrate_legacy_defaults() {
        for p in [
            Preset::Default,
            Preset::Tkl,
            Preset::VodkaSafe,
            Preset::VodkaTkl,
        ] {
            let b = Bindings::for_preset(p);
            assert_eq!(b.get(Action::OpenModal), KeyPair::NONE, "preset {p:?}");
            assert_eq!(b.get(Action::QuickStart), KeyPair::NONE, "preset {p:?}");
        }
        // Legacy defaults (F11/F5/F7 for Choice Dialog, F8 for Quick Start) migrate to None.
        for old_modal in [0x7A, 0x74, 0x76] {
            let mut legacy = Bindings::for_preset(Preset::Default);
            legacy.keys[Action::OpenModal.idx()] = KeyPair::single(old_modal);
            legacy.keys[Action::QuickStart.idx()] = KeyPair::single(0x77); // F8
            let parsed = Bindings::parse_ini(&legacy.to_ini());
            assert_eq!(parsed, Bindings::for_preset(Preset::Default));
            assert_eq!(parsed.preset, Preset::Default);
        }
        // Explicit developer binds still work and stay opt-in.
        let mut custom = Bindings::for_preset(Preset::Default);
        custom.keys[Action::OpenModal.idx()] = KeyPair::single(0x7B); // F12
        custom.keys[Action::QuickStart.idx()] = KeyPair::combo(VK_MENU, b'Q' as i32);
        let parsed = Bindings::parse_ini(&custom.to_ini());
        assert_eq!(parsed.preset, Preset::Custom);
        assert_eq!(parsed.get(Action::OpenModal), KeyPair::single(0x7B));
        assert_eq!(
            parsed.get(Action::QuickStart),
            KeyPair::combo(VK_MENU, b'Q' as i32)
        );
        for action in [Action::OpenModal, Action::QuickStart] {
            let choices = choice_options_for(action);
            assert!(choices.contains(&KeyPair::NONE));
            // Legacy defaults are migrated away, so they must not be offered as choices.
            for legacy in [0x74, 0x76, 0x77, 0x7A] {
                assert!(!choices.contains(&KeyPair::single(legacy)));
            }
        }
    }

    #[test]
    fn key_name_aliases_and_hex_parse_cleanly() {
        assert_eq!(name_to_vk("F8"), Some(0x77));
        assert_eq!(name_to_vk("backspace"), Some(0x08));
        assert_eq!(name_to_vk("ArrowUp"), Some(0x26));
        assert_eq!(name_to_vk("PgUp"), Some(0x21));
        assert_eq!(name_to_vk("]"), Some(0xDD));
        assert_eq!(name_to_vk("None"), Some(0));
        assert_eq!(name_to_vk("0x7B"), Some(0x7B));
        assert_eq!(name_to_vk("Mouse4"), Some(VK_XBUTTON1));
        assert_eq!(name_to_vk("Mouse5"), Some(VK_XBUTTON2));
        assert_eq!(name_to_vk("MMB"), Some(VK_MBUTTON));
        assert_eq!(name_to_vk("RMB"), Some(VK_RBUTTON));
        assert_eq!(name_to_vk("WheelUp"), Some(VK_WHEEL_UP));
        assert_eq!(name_to_vk("WheelDown"), Some(VK_WHEEL_DOWN));
        assert_eq!(
            KeyPair::parse_ini("Backspace, F10"),
            Some(KeyPair::dual(0x08, 0x79))
        );
        assert_eq!(
            KeyPair::parse_ini("Alt+E"),
            Some(KeyPair::combo(VK_MENU, b'E' as i32))
        );
        assert_eq!(
            KeyPair::parse_ini("Ctrl+Mouse4"),
            Some(KeyPair::combo(VK_CONTROL, VK_XBUTTON1))
        );
        assert_eq!(
            KeyPair::parse_ini("Shift+WheelUp"),
            Some(KeyPair::combo(VK_SHIFT, VK_WHEEL_UP))
        );
        assert_eq!(
            KeyPair::parse_ini("Alt++"),
            Some(KeyPair::combo(VK_MENU, 0xBB))
        );
        assert_eq!(KeyPair::parse_ini("+"), Some(KeyPair::single(0xBB)));
        assert_eq!(KeyPair::parse_ini("None"), Some(KeyPair::NONE));
    }

    #[test]
    fn kbm_icon_map_parses_vodka_bindings_into_native_keycaps() {
        let sample = r#"
            # VODKA bindings.ini
            RT = Mouse1
            LT = Mouse2
            A = Shift, Enter
            B = R, Backspace
            X = Space, X
            Y = F
            LB = Tab
            RB = Q, Mouse5
            LS = Ctrl
            RS = C, Mouse3
            Menu = Esc
            View = V
            DpadUp = Up
            DpadDown = Down
            DpadLeft = Left
            DpadRight = E, Right
        "#;
        let map = KbmIconMap::parse_bindings_ini(sample);
        // First labelable key per button is the keycap VODKA draws on screen.
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_A), VK_SHIFT);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_B), b'R' as i32);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_X), 0x20);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_Y), b'F' as i32);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_DPAD_RIGHT), b'E' as i32);
        // Every alias bound to the button stays available as an input fallback.
        assert_eq!(map.pad_btn_vks(gamepad::BTN_A), &[VK_SHIFT, 0x0D]);
        assert_eq!(map.pad_btn_vks(gamepad::BTN_B), &[b'R' as i32, 0x08]);
        assert_eq!(map.pad_btn_vks(gamepad::BTN_X), &[0x20, b'X' as i32]);
        assert_eq!(
            map.pad_btn_vks(gamepad::BTN_RB),
            &[b'Q' as i32, VK_XBUTTON2]
        );
        assert_eq!(
            map.pad_btn_vks(gamepad::BTN_DPAD_RIGHT),
            &[b'E' as i32, 0x27]
        );
        assert_eq!(map.pad_btn_to_vk(0), 0);
        assert!(map.pad_btn_vks(0).is_empty());
    }

    #[test]
    fn larp_controls_ini_keycaps_match_the_game_and_keep_every_alias() {
        // LARP v1.3.1 loads `controls.ini` (classic default + custom entries) and feeds
        // `mouse::bound_keys` to the keycap icon movie. The first labelable key per
        // pad control is the keycap drawn; every key bound to it is still a valid input.
        let sample = r#"
            profile = classic
            sprint = SPACE
            confirm = ENTER
            jump = B
            reload = CTRL
            cancel = BACKSPACE
            enter_vehicle = F, E
            weapon_wheel = TAB
            cover = Q, MOUSE3
            crouch = SHIFT
            look_behind = C
            view = V, M
            menu = ESC
            aim_key = Z
            shoot_key = X
        "#;
        let map = KbmIconMap::parse_controls_ini(sample);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_A), 0x20); // Space
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_X), b'B' as i32);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_Y), b'F' as i32);
        assert_eq!(map.pad_btn_to_vk(gamepad::BTN_B), VK_CONTROL);
        // A and Y have multiple bindings: all are accepted for choice input.
        assert_eq!(map.pad_btn_vks(gamepad::BTN_A), &[0x20, 0x0D]);
        assert_eq!(map.pad_btn_vks(gamepad::BTN_Y), &[b'F' as i32, b'E' as i32]);
        assert_eq!(map.pad_btn_vks(gamepad::BTN_X), &[b'B' as i32]);
        assert!(map.pad_btn_vks(0).is_empty());
        // The bare fallback (no controls.ini) still uses the classic profile.
        let classic = KbmIconMap::parse_controls_ini("");
        assert_eq!(classic.pad_btn_to_vk(gamepad::BTN_Y), b'F' as i32);
        assert_eq!(classic.pad_btn_to_vk(gamepad::BTN_X), b'B' as i32);
    }

    #[test]
    fn pad_bind_display_names_show_dualsense_and_xbox_while_ini_stays_canonical() {
        let combo = PadBind::combo(gamepad::BTN_LB, gamepad::BTN_B);
        assert_eq!(combo.format_display(), "L1/LB+Circle/B");
        assert_eq!(combo.format_ini(), "LB+B");
        assert_eq!(
            PadBind::combo(gamepad::BTN_LT, gamepad::BTN_RT).format_display(),
            "L2/LT+R2/RT"
        );
        assert_eq!(PadBind::single(gamepad::BTN_LTHUMB).format_display(), "L3");
        assert_eq!(PadBind::NONE.format_display(), "None");
    }

    #[test]
    fn removed_scene_stage_and_exit_binds_are_ignored_and_not_written() {
        // Next/Previous Stage and End Scene are native on-screen prompts only; old custom rows
        // (including legacy defaults Backspace, ]/PageUp, [/PageDown) are ignored on load.
        let parsed = Bindings::parse_ini(
            "preset = default\r\nend_scene = Backspace\r\nnext_stage = RightBracket, PageUp\r\n\
             prev_stage = LeftBracket, PageDown\r\n\
             pad_end_scene = LB+B\r\npad_next_stage = LB+DpadRight\r\n\
             pad_prev_stage = LB+DpadLeft\r\n",
        );
        assert_eq!(parsed, Bindings::for_preset(Preset::Default));
        assert_eq!(parsed.preset, Preset::Default);
        assert_eq!(parsed.detect_pad_preset(), "standard");
        let ini = parsed.to_ini();
        for legacy in [
            "end_scene",
            "next_stage",
            "prev_stage",
            "pad_end_scene",
            "pad_next_stage",
            "pad_prev_stage",
        ] {
            assert!(
                !ini.lines()
                    .any(|line| line.starts_with(&format!("{legacy} ="))),
                "{legacy} must not be written back"
            );
        }
    }

    #[test]
    fn removed_pad_debug_binds_are_ignored_and_not_written() {
        // Gamepads no longer support debug binds; old rows are ignored and dropped on save.
        let parsed = Bindings::parse_ini(
            "preset = default\r\npad_open_modal = LB+A\r\npad_quick_start = LB+DpadUp\r\n\
             pad_end_scene = LB+B\r\npad_next_stage = LB+DpadRight\r\n\
             pad_prev_stage = LB+DpadLeft\r\n",
        );
        assert_eq!(parsed, Bindings::for_preset(Preset::Default));
        assert_eq!(parsed.detect_pad_preset(), "standard");
        let ini = parsed.to_ini();
        for legacy in [
            "pad_open_modal",
            "pad_quick_start",
            "pad_end_scene",
            "pad_next_stage",
            "pad_prev_stage",
        ] {
            assert!(
                !ini.lines()
                    .any(|line| line.starts_with(&format!("{legacy} ="))),
                "{legacy} must not be written back"
            );
        }
    }

    #[test]
    fn removed_whole_pack_binds_are_ignored_and_not_written() {
        let parsed = Bindings::parse_ini(
            "preset = default\r\nnext_pack = \\\r\nprev_pack = Delete\r\n             pad_next_pack = LB+X\r\npad_prev_pack = LB+A\r\n",
        );
        assert_eq!(parsed, Bindings::for_preset(Preset::Default));
        assert_eq!(parsed.detect_pad_preset(), "standard");
        let ini = parsed.to_ini();
        for legacy in ["next_pack", "prev_pack", "pad_next_pack", "pad_prev_pack"] {
            assert!(
                !ini.lines()
                    .any(|line| line.starts_with(&format!("{legacy} ="))),
                "{legacy} must not be written back"
            );
        }
    }

    #[test]
    fn legacy_crib_prompt_binds_are_ignored_and_not_written() {
        // Old intimacy-keys.ini files may still contain the removed custom bind rows.
        let parsed = Bindings::parse_ini(
            "preset = default\r\nspend_time = Alt+E\r\nsend_home = Mouse5\r\n\
             pad_spend_time = LB+Y\r\npad_send_home = B\r\n",
        );
        assert_eq!(parsed.preset, Preset::Default);
        assert_eq!(parsed.detect_pad_preset(), "standard");
        let ini = parsed.to_ini();
        for legacy in ["spend_time", "send_home", "pad_spend_time", "pad_send_home"] {
            assert!(
                !ini.lines()
                    .any(|line| line.starts_with(&format!("{legacy} ="))),
                "{legacy} must not be written back"
            );
        }
    }
}
