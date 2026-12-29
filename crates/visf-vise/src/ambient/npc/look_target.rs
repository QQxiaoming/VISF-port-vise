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

#[cfg(test)]
mod tests {
    use crate::util::math::Vec3;

    /// The camera ray `cam + t * fwd` (t > 0) passes through the upright column at `c`:
    /// within `radius` of its axis, and within `half_h` of `c.z` there.
    fn ray_hits_column(cam: Vec3, fwd: Vec3, c: Vec3, radius: f32, half_h: f32) -> bool {
        let h = (fwd.x * fwd.x + fwd.y * fwd.y).sqrt();
        if h < 1e-3 {
            return false;
        }
        let (dx, dy) = (fwd.x / h, fwd.y / h);
        let (rx, ry) = (c.x - cam.x, c.y - cam.y);
        let along = rx * dx + ry * dy;
        if along <= 0.0 {
            return false;
        }
        if (rx * dy - ry * dx).abs() > radius {
            return false;
        }
        let z = cam.z + fwd.z / h * along;
        (z - c.z).abs() <= half_h
    }

    #[test]
    fn a_ray_at_the_column_hits_and_one_beside_or_behind_misses() {
        let cam = Vec3::new(0.0, 0.0, 1.6);
        let pole = Vec3::new(0.0, 3.0, 1.5);
        assert!(ray_hits_column(
            cam,
            Vec3::new(0.0, 1.0, 0.0),
            pole,
            0.45,
            2.0
        ));
        assert!(ray_hits_column(
            cam,
            Vec3::new(0.1, 1.0, 0.0),
            pole,
            0.45,
            2.0
        ));
        assert!(!ray_hits_column(
            cam,
            Vec3::new(0.34, 1.0, 0.0),
            pole,
            0.45,
            2.0
        ));
        assert!(!ray_hits_column(
            cam,
            Vec3::new(0.0, -1.0, 0.0),
            pole,
            0.45,
            2.0
        ));
        assert!(!ray_hits_column(
            cam,
            Vec3::new(0.0, 1.0, 1.5),
            pole,
            0.45,
            2.0
        ));
        assert!(!ray_hits_column(
            cam,
            Vec3::new(0.0, 0.0, -1.0),
            pole,
            0.45,
            2.0
        ));
    }
}
