//! Right-stick camera look during scenes, including Game Camera.
//!
//! In the mod's own cameras the stick moves them as before. In Game Camera the game turns its own
//! camera, but during a scene `rva::lock_gameplay_controls_for_frame(FullScene)` disables every
//! gameplay input each frame — including `INPUT_LOOK_LR` / `INPUT_LOOK_UD`. `game_looks()` tells
//! that lock to give those two controls back whenever the right stick is driving the game's camera.
//!
//! Ported from froudump/VISF-VISE-Port (`mods/intimacy/src/stick_look.rs`), adapted to this
//! branch's module layout and gamepad/keybinds APIs.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::animation::camera::{self, CamMode};
use crate::input::gamepad::PadState;
use crate::input::keybinds::Bindings;

/// Who the stick speaks to in this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turns {
    /// The camera of the mod.
    Mod,
    /// The game's own camera (Game Camera with the right stick active).
    Game,
    /// None: a scene action modifier is held, so the stick means something else.
    Held,
    /// None: keyboard/mouse is in use and the stick is still.
    Away,
}

static GAME_LOOKS: AtomicBool = AtomicBool::new(false);
/// How many of the game's two look controls were given back last frame (255 = not tried yet).
static GIVEN: AtomicU8 = AtomicU8::new(255);

/// Whether the game's own look controls should stay on in this frame of the scene.
pub fn game_looks() -> bool {
    GAME_LOOKS.load(Ordering::Acquire)
}

/// Called by `rva::lock_gameplay_controls_for_frame` with the number of look controls restored.
pub fn note_given(n: usize) {
    GIVEN.store(n as u8, Ordering::Relaxed);
}

fn turns(pad: &PadState, binds: &Bindings, mode: CamMode, cam_on: bool, kbm: bool) -> Turns {
    if pad.any_held(binds.scene_used_pad_modifiers()) {
        Turns::Held
    } else if cam_on && mode != CamMode::Game {
        Turns::Mod
    } else if kbm && pad.right_stick() == (0.0, 0.0) {
        // The mouse does not turn the game's camera in a scene, and goes on not doing it.
        Turns::Away
    } else {
        Turns::Game
    }
}

/// One frame of the scene. Returns how much the stick and triggers move the mod's camera:
/// yaw, pitch, zoom. Zero when the game (or nothing) owns the stick.
pub fn step(pad: &PadState, binds: &Bindings, kbm: bool, dt: f32) -> (f32, f32, f32) {
    let (mode, cam_on) = (camera::mode(), camera::enabled());
    if !pad.connected() {
        GAME_LOOKS.store(false, Ordering::Release);
        return (0.0, 0.0, 0.0);
    }
    let t = turns(pad, binds, mode, cam_on, kbm);
    GAME_LOOKS.store(t == Turns::Game, Ordering::Release);
    if t != Turns::Mod {
        return (0.0, 0.0, 0.0);
    }
    let (rx, ry) = pad.right_stick();
    let (lt, rt) = pad.triggers();
    (rx * 2.0 * dt, ry * 1.4 * dt, (lt - rt) * 1.6 * dt)
}

/// The scene is over: leave no look control enabled for the next one.
pub fn scene_over() {
    GAME_LOOKS.store(false, Ordering::Release);
    GIVEN.store(255, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::gamepad::BTN_LB;
    use crate::input::keybinds::{self, Bindings};

    fn binds() -> Bindings {
        Bindings::for_preset(keybinds::Preset::Default)
    }

    #[test]
    fn game_camera_gives_look_back_only_to_the_stick() {
        let b = binds();
        let idle = PadState::from_masks(0, 0);
        let pushed = PadState::from_masks(0, BTN_LB);

        // Game Camera, no modifier held: the game owns looking via the right stick.
        assert_eq!(turns(&idle, &b, CamMode::Game, true, false), Turns::Game);
        // Keyboard/mouse active and stick still: leave the game's controls as they always are.
        assert_eq!(turns(&idle, &b, CamMode::Game, true, true), Turns::Away);
        // A scene modifier is held: the stick is not for looking.
        assert_eq!(turns(&pushed, &b, CamMode::Game, true, false), Turns::Held);
        // Scene cameras switched off: game camera again.
        assert_eq!(turns(&idle, &b, CamMode::Orbit, false, false), Turns::Game);

        // Mod cameras: the stick moves the mod camera, the game's look controls stay off.
        for mode in [
            CamMode::Orbit,
            CamMode::Actor0Pov,
            CamMode::Actor1Pov,
            CamMode::CinematicSide,
        ] {
            assert_eq!(turns(&idle, &b, mode, true, false), Turns::Mod);
            assert_eq!(turns(&idle, &b, mode, true, true), Turns::Mod);
            assert_eq!(turns(&pushed, &b, mode, true, false), Turns::Held);
        }
    }

    #[test]
    fn game_looks_flag_resets_on_scene_over() {
        GAME_LOOKS.store(true, Ordering::Release);
        note_given(2);
        scene_over();
        assert!(!game_looks());
        assert_eq!(GIVEN.load(Ordering::Relaxed), 255);
    }
}
