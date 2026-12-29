//! Playback-speed preset stepping.

pub const MIN: f32 = 0.1;
pub const MAX: f32 = 5.0;
const EPSILON: f32 = 0.001;
const PRESETS: [f32; 12] = [0.1, 0.5, 0.8, 1.0, 1.2, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0];

/// The first preset above the clamped speed by more than epsilon, wrapping to the minimum.
pub fn next_preset(speed: f32) -> f32 {
    let value = if speed.is_nan() {
        f32::NAN
    } else {
        speed.clamp(MIN, MAX)
    };
    for preset in PRESETS {
        if preset > value + EPSILON {
            return preset;
        }
    }
    MIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_preset_moves_up_to_the_following_preset() {
        assert_eq!(0.5, next_preset(0.1));
        assert_eq!(1.2, next_preset(1.0));
        assert_eq!(2.0, next_preset(1.5));
    }

    #[test]
    fn values_between_presets_advance_to_the_next_one() {
        assert_eq!(1.2, next_preset(1.15));
        assert_eq!(3.5, next_preset(3.01));
    }

    #[test]
    fn maximum_and_invalid_values_wrap_to_the_minimum() {
        assert_eq!(0.1, next_preset(5.0));
        assert_eq!(0.1, next_preset(9.0));
        assert_eq!(0.5, next_preset(-3.0));
        assert_eq!(0.1, next_preset(f32::NAN));
    }
}
