//! Subtitle style bounds shared by stored preferences and render settings.

pub const STYLE_SOURCE_MIN: i32 = 0;
pub const STYLE_SOURCE_MAX: i32 = 2;
pub const MIN_EDGE_TYPE: i32 = 0;
pub const MAX_EDGE_TYPE: i32 = 2;
pub const MIN_SCALE: f32 = 0.5;
pub const MAX_SCALE: f32 = 2.0;
pub const MIN_OPACITY: f32 = 0.0;
pub const MAX_OPACITY: f32 = 1.0;
pub const MIN_EDGE_WIDTH: f32 = 0.0;
pub const MAX_EDGE_WIDTH: f32 = 6.0;
pub const MIN_SHADOW: f32 = 0.0;
pub const MAX_SHADOW: f32 = 8.0;
pub const MIN_SECONDARY_POSITION: f32 = 0.0;
pub const MAX_SECONDARY_POSITION: f32 = 150.0;

pub fn style_source(value: i32) -> i32 {
    value.clamp(STYLE_SOURCE_MIN, STYLE_SOURCE_MAX)
}

pub fn edge_type(value: i32) -> i32 {
    value.clamp(MIN_EDGE_TYPE, MAX_EDGE_TYPE)
}

pub fn scale(value: f32) -> f32 {
    value.clamp(MIN_SCALE, MAX_SCALE)
}

pub fn opacity(value: f32) -> f32 {
    value.clamp(MIN_OPACITY, MAX_OPACITY)
}

pub fn edge_width(value: f32) -> f32 {
    value.clamp(MIN_EDGE_WIDTH, MAX_EDGE_WIDTH)
}

pub fn shadow(value: f32) -> f32 {
    value.clamp(MIN_SHADOW, MAX_SHADOW)
}

pub fn secondary_position(value: f32) -> f32 {
    value.clamp(MIN_SECONDARY_POSITION, MAX_SECONDARY_POSITION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_source_is_clamped_to_the_three_app_sources() {
        assert_eq!(0, style_source(-1));
        assert_eq!(1, style_source(1));
        assert_eq!(2, style_source(9));
    }

    #[test]
    fn subtitle_edge_type_is_bounded_to_the_three_supported_modes() {
        assert_eq!(0, edge_type(-1));
        assert_eq!(1, edge_type(1));
        assert_eq!(2, edge_type(9));
    }

    #[test]
    fn scale_and_opacity_are_clamped() {
        assert_eq!(0.5, scale(0.1));
        assert_eq!(1.25, scale(1.25));
        assert_eq!(2.0, scale(3.0));
        assert!(scale(f32::NAN).is_nan());
        assert_eq!(0.0, opacity(-1.0));
        assert_eq!(0.5, opacity(0.5));
        assert_eq!(1.0, opacity(2.0));
    }

    #[test]
    fn edge_width_shadow_and_secondary_position_are_clamped() {
        assert_eq!(0.0, edge_width(-1.0));
        assert_eq!(3.0, edge_width(3.0));
        assert_eq!(6.0, edge_width(9.0));
        assert_eq!(0.0, shadow(-1.0));
        assert_eq!(4.0, shadow(4.0));
        assert_eq!(8.0, shadow(9.0));
        assert_eq!(0.0, secondary_position(-1.0));
        assert_eq!(10.0, secondary_position(10.0));
        assert_eq!(150.0, secondary_position(200.0));
    }
}
