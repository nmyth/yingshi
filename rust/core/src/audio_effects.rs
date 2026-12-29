//! Equalizer band range and step snapping.

/// Clamp a level to the band range and snap it to the nearest step.
///
/// `None` preserves Java's invalid-range exception path; non-positive steps clamp only.
pub fn snap_to_step(level: i32, min_level: i32, max_level: i32, step_size: i32) -> Option<i32> {
    if min_level > max_level {
        return None;
    }
    let clamped = level.clamp(min_level, max_level);
    if step_size <= 0 {
        return Some(clamped);
    }
    let ratio = (clamped - min_level) as f32 / step_size as f32;
    let steps = (ratio + 0.5).floor() as i32;
    let snapped = min_level.wrapping_add(steps.wrapping_mul(step_size));
    Some(snapped.clamp(min_level, max_level))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_midpoints_and_bounds_to_the_nearest_step() {
        assert_eq!(Some(-1100), snap_to_step(-1150, -1200, 1200, 100));
        assert_eq!(Some(-1200), snap_to_step(-1151, -1200, 1200, 100));
        assert_eq!(Some(-1100), snap_to_step(-1149, -1200, 1200, 100));
        assert_eq!(Some(-1000), snap_to_step(-999, -1200, 1200, 100));
        assert_eq!(Some(-900), snap_to_step(-950, -1200, 1200, 100));
        assert_eq!(Some(1200), snap_to_step(9999, -1200, 1200, 100));
        assert_eq!(Some(-1200), snap_to_step(-9999, -1200, 1200, 100));
    }

    #[test]
    fn non_positive_steps_only_clamp() {
        assert_eq!(Some(-1200), snap_to_step(-9999, -1200, 1200, 0));
        assert_eq!(Some(777), snap_to_step(777, -1200, 1200, 0));
        assert_eq!(Some(1200), snap_to_step(9999, -1200, 1200, -100));
    }

    #[test]
    fn a_step_larger_than_the_range_stays_at_minimum() {
        assert_eq!(Some(-1200), snap_to_step(-1000, -1200, 1200, i32::MAX));
    }

    #[test]
    fn invalid_bounds_have_no_snapped_result() {
        assert_eq!(None, snap_to_step(0, 100, -100, 10));
        assert_eq!(None, snap_to_step(0, 1, 0, 0));
    }

    #[test]
    fn zero_range_is_always_the_only_level() {
        assert_eq!(Some(500), snap_to_step(i32::MIN, 500, 500, 100));
        assert_eq!(Some(500), snap_to_step(i32::MAX, 500, 500, i32::MAX));
    }
}
