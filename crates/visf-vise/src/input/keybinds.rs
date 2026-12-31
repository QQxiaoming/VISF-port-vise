//! Fixed keyboard & controller bindings for VISF's auxiliary in-scene controls.
//!
//! Player-facing prompts (Next/Previous Stage, End Scene, Cycle Camera, Scene Options)
//! follow the VISE standard via `INPUT_CONTEXT_A/X/B/LB/RB`; outfit and speed live in the
//! native four-button second-level Scene Options dialog opened by RB. This module only supplies fixed
//! internal defaults for positioning, continuous camera input, and native keycap icon
//! mapping. There is no user-editable keybind file, preset switch, or controller modifier swap.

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

    pub const fn idx(self) -> usize {
        self as usize
    }
}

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

    #[cfg(test)]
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
}

/// Up to 2 KB+M chords per action (`KeyChord::NONE` = unbound).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPair(pub KeyChord, pub KeyChord);

impl KeyPair {
    pub const NONE: Self = Self(KeyChord::NONE, KeyChord::NONE);

    pub const fn single(vk: i32) -> Self {
        Self(KeyChord::single(vk), KeyChord::NONE)
    }

    #[inline]
    pub const fn uses_wheel(self) -> bool {
        self.0.is_wheel() || self.1.is_wheel()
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
    MoveMod,
    ResetPos,
    ErectUp,
    ErectDown,
}

impl PadAction {
    pub const ALL: &'static [PadAction] = &[
        PadAction::MoveMod,
        PadAction::ResetPos,
        PadAction::ErectUp,
        PadAction::ErectDown,
    ];

    pub const fn idx(self) -> usize {
        self as usize
    }
}

/// Controller binding: optional `modifier` bit + primary `button` bit (0 = unbound).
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings {
    pub keys: [KeyPair; Action::ALL.len()],
    pub pad: [PadBind; PadAction::ALL.len()],
}

impl Bindings {
    /// Single fixed default layout: player-facing buttons use VISE native prompts, so no
    /// presets, ini overrides, or controller modifier swaps exist.
    pub fn default() -> Self {
        let mut keys = [KeyPair::NONE; Action::ALL.len()];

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

        let mut pad = [PadBind::NONE; PadAction::ALL.len()];
        pad[PadAction::MoveMod.idx()] = PadBind::single(gamepad::BTN_RB);
        pad[PadAction::ResetPos.idx()] = PadBind::combo(gamepad::BTN_RB, gamepad::BTN_LTHUMB);
        pad[PadAction::ErectUp.idx()] = PadBind::NONE;
        pad[PadAction::ErectDown.idx()] = PadBind::NONE;

        Self { keys, pad }
    }

    #[inline]
    pub fn get(&self, action: Action) -> KeyPair {
        self.keys[action.idx()]
    }

    #[inline]
    pub fn get_pad(&self, action: PadAction) -> PadBind {
        self.pad[action.idx()]
    }

    /// Mask of controller hold-to-move modifier (`RB`).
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
            PadAction::ResetPos,
            PadAction::ErectUp,
            PadAction::ErectDown,
        ] {
            m |= self.pad[a.idx()].modifier;
        }
        m
    }

    /// Active KB+M combo modifiers used by active-scene actions (plus optional move modifier).
    pub fn scene_used_kb_modifiers(&self) -> KbModSet {
        let mut s = KbModSet::EMPTY;
        let mv = self.keys[Action::MoveMod.idx()];
        s.push(mv.0.modifier);
        s.push(mv.0.key);
        s.push(mv.1.modifier);
        s.push(mv.1.key);
        for &a in &[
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
    icon_map: KbmIconMap,
    config_path: Option<PathBuf>,
    config_mtime: Option<SystemTime>,
    last_check: Instant,
    initialized: bool,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            icon_map: KbmIconMap::larp_default(),
            config_path: None,
            config_mtime: None,
            last_check: Instant::now(),
            initialized: false,
        })
    })
}

/// Initializes the native keycap icon map (from the runner's `controls.ini` / `bindings.ini`).
pub fn init() {
    let Ok(mut g) = state().lock() else { return };
    if g.initialized {
        return;
    }
    g.initialized = true;
    g.last_check = Instant::now();
    let (icon_map, path, mtime) = load_kbm_icon_map();
    g.icon_map = icon_map;
    g.config_path = path;
    g.config_mtime = mtime;
}

/// Returns the fixed auxiliary keybind layout.
pub fn current() -> Bindings {
    let _ = init();
    let Ok(mut g) = state().lock() else {
        return Bindings::default();
    };
    if g.last_check.elapsed().as_millis() >= 1500 {
        g.last_check = Instant::now();
        if let Some(ref path) = g.config_path.clone()
            && let Ok(mtime) = fs::metadata(path).and_then(|m| m.modified())
            && g.config_mtime != Some(mtime)
            && let Ok(text) = fs::read_to_string(path)
        {
            g.icon_map = parse_runner_key_config(path, &text);
            g.config_mtime = Some(mtime);
            tracing::info!(
                "intimacy: hot-reloaded native keycap icon map from {}",
                path.display()
            );
        }
    }
    Bindings::default()
}

/// Returns a snapshot of the active native keycap icon map (hot-reloading the runner config).
/// Choice dialogs use this so a keyboard key stands in for the exact `INPUT_CONTEXT_*` button
/// the game renders, keeping gamepad and keyboard choices in one-to-one correspondence.
pub fn icon_map() -> KbmIconMap {
    let _ = current();
    state()
        .lock()
        .map(|g| g.icon_map)
        .unwrap_or_else(|_| KbmIconMap::larp_default())
}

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
    fn fixed_bindings_have_no_f6_camera_key() {
        let b = Bindings::default();
        // F6 (0x75) is intentionally gone; in-scene camera cycling uses VISE's native LB prompt.
        for &pair in &b.keys {
            assert_ne!(pair.0.key, 0x75);
            assert_ne!(pair.1.key, 0x75);
        }
        // Player-facing Scene Options (outfit/speed) live exclusively in the native RB
        // second-level dialog; only RB remains a scene modifier for hold-to-move.
        assert_eq!(b.scene_used_pad_modifiers(), gamepad::BTN_RB);
        assert_eq!(b.keys[Action::MoveMod.idx()], KeyPair::NONE);
        assert_eq!(
            b.pad[PadAction::MoveMod.idx()],
            PadBind::single(gamepad::BTN_RB)
        );
        assert_eq!(
            b.pad[PadAction::ResetPos.idx()],
            PadBind::combo(gamepad::BTN_RB, gamepad::BTN_LTHUMB)
        );
        // Unported auxiliary controls stay fixed: I/J/K/L + O/U and Numpad positioning.
        assert_eq!(b.get(Action::CamYawLeft), KeyPair::single(b'J' as i32));
        assert_eq!(b.get(Action::CamZoomOut), KeyPair::single(b'U' as i32));
        assert_eq!(b.get(Action::NudgeTarget), KeyPair::single(0x60));
        assert_eq!(b.get(Action::NudgeReset), KeyPair::single(0x65));
    }
}
