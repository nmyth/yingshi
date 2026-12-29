//! Subtitle position normalization and secondary-track bounds.

pub const MIN_POSITION: f32 = -20.0;
pub const MAX_POSITION: f32 = 30.0;
pub const DEFAULT_MPV_POSITION: f64 = 100.0;
pub const MIN_MPV_POSITION: f64 = 0.0;
pub const MAX_MPV_POSITION: f64 = 150.0;
pub const SECONDARY_TRACK_OFF: i32 = -2;

/// Convert legacy fractional positions to percentages, then clamp to -20..=30.
pub fn position(value: f32) -> f32 {
    let value = if value != 0.0 && value.abs() < 0.5 {
        value * 100.0
    } else {
        value
    };
    value.clamp(MIN_POSITION, MAX_POSITION)
}

pub fn bounded_position(value: f32) -> f32 {
    value.clamp(MIN_POSITION, MAX_POSITION)
}

/// MPV's bottom-origin coordinate, which is unset unless the user changed the position.
pub fn mpv_position(position: f32, is_set: bool) -> f64 {
    if !is_set {
        return DEFAULT_MPV_POSITION;
    }
    (DEFAULT_MPV_POSITION - f64::from(position)).clamp(MIN_MPV_POSITION, MAX_MPV_POSITION)
}

/// Secondary tracks cannot go below "off" (-2).
pub fn secondary_track_id(track_id: i32) -> i32 {
    track_id.max(SECONDARY_TRACK_OFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_migrates_fractional_values_and_clamps() {
        assert_eq!(0.0, position(0.0));
        assert_eq!(25.0, position(0.25));
        assert_eq!(-20.0, position(-0.25));
        assert_eq!(0.5, position(0.5));
        assert_eq!(30.0, position(30.5));
        assert_eq!(-20.0, position(-30.0));
    }

    #[test]
    fn stored_position_is_bounded_without_legacy_scaling() {
        assert_eq!(-20.0, bounded_position(-99.0));
        assert_eq!(0.25, bounded_position(0.25));
        assert_eq!(30.0, bounded_position(99.0));
        assert!(bounded_position(f32::NAN).is_nan());
    }

    #[test]
    fn mpv_position_uses_default_until_set_and_reverses_the_axis() {
        assert_eq!(100.0, mpv_position(0.0, false));
        assert_eq!(100.0, mpv_position(0.0, true));
        assert_eq!(70.0, mpv_position(30.0, true));
        assert_eq!(120.0, mpv_position(-20.0, true));
        assert_eq!(0.0, mpv_position(200.0, true));
        assert_eq!(150.0, mpv_position(-100.0, true));
    }

    #[test]
    fn secondary_track_never_goes_below_off() {
        assert_eq!(-2, secondary_track_id(-2));
        assert_eq!(-2, secondary_track_id(-9));
        assert_eq!(0, secondary_track_id(0));
        assert_eq!(5, secondary_track_id(5));
    }
}
