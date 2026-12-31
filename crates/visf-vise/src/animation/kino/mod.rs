//! Kino141 fork scene additions (ported from `mods/intimacy/src/kino`):
//! - `butt_smack.rs`: the VISE native `INPUT_CONTEXT_Y` "Butt Smack" prompt during a scene where
//!   one actor is behind the other swings the nearer
//!   hand onto the other's butt, with a slap sound and glute jiggle.
//! - `suck.rs`: on oral stages where actor 1 gives, `suck*.wav` plays on each inward stroke.
//! - `wav.rs`: WAV decoding and a one-voice `PlaySoundW` player.
//! - `guard.rs`: panic guard so fork entry points never unwind into game code.

pub(crate) mod butt_smack;
pub(crate) mod guard;
pub(crate) mod suck;
pub(crate) mod wav;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static SMACK_ON: AtomicBool = AtomicBool::new(false);
static SMACK_STRENGTH: AtomicU32 = AtomicU32::new(1); // 0=Light, 1=Medium, 2=Hard
static SMACK_VOLUME: AtomicU32 = AtomicU32::new(25); // percent
static SUCK_ON: AtomicBool = AtomicBool::new(false);
static SUCK_VOLUME: AtomicU32 = AtomicU32::new(5); // percent (1..=100)

const STRENGTHS: &[&str] = &["Light", "Medium", "Hard"];

pub(crate) fn smack_enabled() -> bool {
    SMACK_ON.load(Ordering::Acquire)
}
pub(crate) fn set_smack_enabled(on: bool) {
    SMACK_ON.store(on, Ordering::Release);
}

pub(crate) fn smack_strength_idx() -> usize {
    SMACK_STRENGTH.load(Ordering::Acquire) as usize
}
pub(crate) fn set_smack_strength_idx(i: usize) {
    SMACK_STRENGTH.store(i.min(STRENGTHS.len() - 1) as u32, Ordering::Release);
}
pub(crate) fn strength_labels() -> Vec<String> {
    STRENGTHS.iter().map(|s| (*s).to_owned()).collect()
}

/// Volume in percent (0 = off).
pub(crate) fn smack_volume() -> f32 {
    SMACK_VOLUME.load(Ordering::Acquire) as f32 * 0.01
}
pub(crate) fn smack_volume_milli() -> i32 {
    SMACK_VOLUME.load(Ordering::Acquire) as i32
}
pub(crate) fn set_smack_volume_milli(v: i32) {
    SMACK_VOLUME.store(v.clamp(0, 300) as u32, Ordering::Release);
}

pub(crate) fn suck_enabled() -> bool {
    SUCK_ON.load(Ordering::Acquire)
}
pub(crate) fn set_suck_enabled(on: bool) {
    SUCK_ON.store(on, Ordering::Release);
}

pub(crate) fn suck_volume() -> f32 {
    SUCK_VOLUME.load(Ordering::Acquire) as f32 * 0.01
}
pub(crate) fn suck_volume_pct() -> i32 {
    SUCK_VOLUME.load(Ordering::Acquire) as i32
}
pub(crate) fn set_suck_volume_pct(v: i32) {
    SUCK_VOLUME.store(v.clamp(1, 100) as u32, Ordering::Release);
}

pub(crate) fn smack_strength() -> f32 {
    match smack_strength_idx() {
        0 => 0.65,
        2 => 1.25,
        _ => 1.0,
    }
}

/// Called each frame of an active scene from `lib.rs::tick_frame`.
pub(crate) fn tick(
    scene: Option<&crate::animation::skeleton::KinoScene>,
    smack_pressed: bool,
    now_ms: u64,
) {
    guard::guard("kino tick", (), || {
        butt_smack::tick(
            scene.filter(|_| SMACK_ON.load(Ordering::Acquire)),
            smack_pressed,
            now_ms,
        );
        suck::tick(scene.filter(|_| SUCK_ON.load(Ordering::Acquire)), now_ms);
    });
}
