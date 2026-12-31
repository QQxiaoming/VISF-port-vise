//! "Hold LT and look at it": the aim-held gesture used by the other-lead prompts. Adapted from
//! Kino141 `mods/intimacy/src/look_target.rs` to our `twerk_aim_held` (LT / game aim key) input.

use std::sync::atomic::{AtomicBool, Ordering};

static HELD: AtomicBool = AtomicBool::new(false);

/// The Look button (LT / game aim) is held this frame.
pub(crate) fn held() -> bool {
    HELD.load(Ordering::Acquire)
}

pub(crate) fn poll(active: bool) {
    HELD.store(active, Ordering::Release);
}
