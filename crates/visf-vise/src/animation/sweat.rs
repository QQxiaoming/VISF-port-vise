//! Time-ramped scripted sweat for intimate scenes.
//!
//! Uses the title's own `PED::SET_PED_SWEAT` native through VISE's `invoke_native` on the
//! script thread, matching Delights Show Night (`69986fbdd4ea007d.zscript.c::f_3e185`,
//! `f_de0c`) and OStimGTA's verified `vh::invoke<void>(SET_PED_SWEAT_VI, ped, sweat)` path.
//! Delights uses `40 / 70 / 100` for the visible dance sweat; values above `1.0` overdrive
//! RAGE9's water-drip sheet, so intimate scenes ramp from `0.0` to `100.0` quickly and hold.
//! Scene exit calls `PED::_CLEAR_PED_SWEAT` to restore the game's automatic sweating.

use crate::people::undress;

/// Peak sweat intensity, matching Delights Show Night's `100.0f` (`f_3e185`).
const MAX_SWEAT: f32 = 100.0;
/// Linear ramp from `0.0` to `MAX_SWEAT` over scene elapsed time (ms). Much faster than
/// the native dance ramp so the sheen is visible early in an intimate scene.
const RAMP_TO_MAX_MS: u64 = 12_000;
/// A negative value calls `PED::_CLEAR_PED_SWEAT` to restore automatic sweating.
const RESTORE_AUTO: f32 = -1.0;

fn level_for(elapsed_ms: u64) -> f32 {
    let t = (elapsed_ms as f32 / RAMP_TO_MAX_MS as f32).clamp(0.0, 1.0);
    t * MAX_SWEAT
}

/// Frame-thread ramp driver for every actor in the active scene (player or ambient NPC).
/// Re-asserts the scripted value every frame just like the native dance scripts so the title's
/// automatic sweating cannot overwrite it.
pub(crate) fn tick(now_ms: u64, started_ms: u64, peds: &[usize]) {
    let elapsed = now_ms.saturating_sub(started_ms.min(now_ms));
    let level = level_for(elapsed);
    for &ped in peds {
        if ped != 0 {
            undress::request_set_ped_sweat(ped, level);
        }
    }
}

/// Restores automatic sweating on scene exit.
pub(crate) fn clear(peds: &[usize]) {
    for &ped in peds {
        if ped != 0 {
            undress::request_set_ped_sweat(ped, RESTORE_AUTO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweat_ramp_reaches_delights_peak_quickly_and_holds() {
        assert_eq!(level_for(0), 0.0);
        assert!((level_for(RAMP_TO_MAX_MS / 2) - MAX_SWEAT / 2.0).abs() < 1e-4);
        assert_eq!(level_for(RAMP_TO_MAX_MS), MAX_SWEAT);
        assert_eq!(level_for(RAMP_TO_MAX_MS * 3), MAX_SWEAT);
    }
}
