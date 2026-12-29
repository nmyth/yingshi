//! Danmaku appearance, timing and density bounds, plus the TV overrides.

pub const MIN_TEXT_SCALE: f32 = 0.5;
pub const MAX_TEXT_SCALE: f32 = 3.0;
pub const MIN_TRANSPARENCY: f32 = 0.0;
pub const MAX_TRANSPARENCY: f32 = 0.9;
pub const MIN_STROKE_WIDTH_MULTIPLIER: f32 = 0.05;
pub const MAX_STROKE_WIDTH_MULTIPLIER: f32 = 0.3;
pub const MIN_PROJECTION_OFFSET: f32 = 0.02;
pub const MAX_PROJECTION_OFFSET: f32 = 0.15;
pub const MIN_TIME_OFFSET_MS: i64 = -300_000;
pub const MAX_TIME_OFFSET_MS: i64 = 300_000;
pub const MIN_DURATION_MS: i64 = 3_000;
pub const MAX_DURATION_MS: i64 = 15_000;
pub const MIN_FIXED_DURATION_MS: i64 = 2_000;
pub const MAX_FIXED_DURATION_MS: i64 = 10_000;
pub const MIN_MAX_ON_SCREEN: i32 = 10;
pub const MAX_MAX_ON_SCREEN: i32 = 500;
pub const MIN_SCROLL_AREA_RATIO: f32 = 0.1;
pub const MAX_SCROLL_AREA_RATIO: f32 = 1.0;
pub const MIN_SCROLL_GAP_RATIO: f32 = 0.0;
pub const MAX_SCROLL_GAP_RATIO: f32 = 5.0;
pub const MIN_LINE_SPACING: f32 = 1.0;
pub const MAX_LINE_SPACING: f32 = 2.0;
pub const MIN_MAX_SCROLL_LINES: i32 = 0;
pub const MAX_MAX_SCROLL_LINES: i32 = 20;
pub const MIN_MAX_FIXED_LINES: i32 = 0;
pub const MAX_MAX_FIXED_LINES: i32 = 10;

pub const TV_MIN_DURATION_MS: i64 = 12_000;
pub const TV_MIN_TEXT_SCALE: f32 = 1.3;
pub const TV_MAX_SCROLL_AREA_RATIO: f32 = 0.25;
pub const TV_MIN_TRANSPARENCY: f32 = 0.15;

fn java_max(left: f32, right: f32) -> f32 {
    if left.is_nan() || right.is_nan() {
        return f32::NAN;
    }
    if left == 0.0 && right == 0.0 {
        return if left.is_sign_positive() || right.is_sign_positive() {
            0.0
        } else {
            -0.0
        };
    }
    if left < right {
        right
    } else {
        left
    }
}

fn java_min(left: f32, right: f32) -> f32 {
    if left.is_nan() || right.is_nan() {
        return f32::NAN;
    }
    if left == 0.0 && right == 0.0 {
        return if left.is_sign_negative() || right.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if left < right {
        left
    } else {
        right
    }
}

fn clamp_f32(value: f32, min: f32, max: f32) -> f32 {
    java_min(java_max(value, min), max)
}

pub fn text_scale(value: f32) -> f32 {
    clamp_f32(value, MIN_TEXT_SCALE, MAX_TEXT_SCALE)
}

pub fn transparency(value: f32) -> f32 {
    clamp_f32(value, MIN_TRANSPARENCY, MAX_TRANSPARENCY)
}

pub fn shadow_transparency(value: f32) -> f32 {
    clamp_f32(value, MIN_TRANSPARENCY, MAX_TRANSPARENCY)
}

pub fn stroke_width_multiplier(value: f32) -> f32 {
    clamp_f32(
        value,
        MIN_STROKE_WIDTH_MULTIPLIER,
        MAX_STROKE_WIDTH_MULTIPLIER,
    )
}

pub fn projection_offset(value: f32) -> f32 {
    clamp_f32(value, MIN_PROJECTION_OFFSET, MAX_PROJECTION_OFFSET)
}

pub fn projection_transparency(value: f32) -> f32 {
    clamp_f32(value, MIN_TRANSPARENCY, MAX_TRANSPARENCY)
}

pub fn duration_ms(value: i64) -> i64 {
    value.clamp(MIN_DURATION_MS, MAX_DURATION_MS)
}

pub fn fixed_duration_ms(value: i64) -> i64 {
    value.clamp(MIN_FIXED_DURATION_MS, MAX_FIXED_DURATION_MS)
}

pub fn time_offset_ms(value: i64) -> i64 {
    value.clamp(MIN_TIME_OFFSET_MS, MAX_TIME_OFFSET_MS)
}

pub fn max_on_screen(value: i32) -> i32 {
    value.clamp(MIN_MAX_ON_SCREEN, MAX_MAX_ON_SCREEN)
}

pub fn scroll_area_ratio(value: f32) -> f32 {
    clamp_f32(value, MIN_SCROLL_AREA_RATIO, MAX_SCROLL_AREA_RATIO)
}

pub fn max_scroll_lines(value: i32) -> i32 {
    value.clamp(MIN_MAX_SCROLL_LINES, MAX_MAX_SCROLL_LINES)
}

pub fn max_top_lines(value: i32) -> i32 {
    value.clamp(MIN_MAX_FIXED_LINES, MAX_MAX_FIXED_LINES)
}

pub fn max_bottom_lines(value: i32) -> i32 {
    value.clamp(MIN_MAX_FIXED_LINES, MAX_MAX_FIXED_LINES)
}

pub fn line_spacing(value: f32) -> f32 {
    clamp_f32(value, MIN_LINE_SPACING, MAX_LINE_SPACING)
}

pub fn scroll_gap_ratio(value: f32) -> f32 {
    clamp_f32(value, MIN_SCROLL_GAP_RATIO, MAX_SCROLL_GAP_RATIO)
}

pub fn tv_scroll_area_ratio(value: f32) -> f32 {
    java_min(value, TV_MAX_SCROLL_AREA_RATIO)
}

pub fn tv_duration_ms(value: i64) -> i64 {
    value.max(TV_MIN_DURATION_MS)
}

pub fn tv_text_scale(value: f32) -> f32 {
    java_max(value, TV_MIN_TEXT_SCALE)
}

pub fn tv_transparency(value: f32) -> f32 {
    java_max(value, TV_MIN_TRANSPARENCY)
}

/// Zero means "as many as fit", which the TV view caps at its own line limit.
pub fn tv_line_cap(lines: i32, max: i32) -> i32 {
    if lines == 0 {
        max
    } else {
        lines.min(max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_values_match_the_settings_bounds() {
        assert_eq!(0.5, text_scale(0.1));
        assert_eq!(1.25, text_scale(1.25));
        assert_eq!(3.0, text_scale(4.0));
        assert!(text_scale(f32::NAN).is_nan());
        assert_eq!(0.0, transparency(-1.0));
        assert_eq!(0.5, transparency(0.5));
        assert_eq!(0.9, transparency(1.0));
        assert_eq!(0.0, shadow_transparency(-1.0));
        assert_eq!(0.9, shadow_transparency(1.0));
        assert_eq!(0.05, stroke_width_multiplier(0.01));
        assert_eq!(0.12, stroke_width_multiplier(0.12));
        assert_eq!(0.3, stroke_width_multiplier(1.0));
        assert_eq!(0.02, projection_offset(0.01));
        assert_eq!(0.08, projection_offset(0.08));
        assert_eq!(0.15, projection_offset(1.0));
        assert_eq!(0.0, projection_transparency(-1.0));
        assert_eq!(0.9, projection_transparency(1.0));
    }

    #[test]
    fn timing_and_density_values_match_the_settings_bounds() {
        assert_eq!(3_000, duration_ms(1_000));
        assert_eq!(8_000, duration_ms(8_000));
        assert_eq!(15_000, duration_ms(20_000));
        assert_eq!(2_000, fixed_duration_ms(1_000));
        assert_eq!(10_000, fixed_duration_ms(12_000));
        assert_eq!(-300_000, time_offset_ms(-400_000));
        assert_eq!(-1, time_offset_ms(-1));
        assert_eq!(300_000, time_offset_ms(400_000));
        assert_eq!(10, max_on_screen(1));
        assert_eq!(150, max_on_screen(150));
        assert_eq!(500, max_on_screen(900));
        assert_eq!(0.1, scroll_area_ratio(0.05));
        assert_eq!(0.5, scroll_area_ratio(0.5));
        assert_eq!(1.0, scroll_area_ratio(2.0));
        assert_eq!(0.0, scroll_gap_ratio(-1.0));
        assert_eq!(5.0, scroll_gap_ratio(9.0));
        assert_eq!(1.0, line_spacing(0.8));
        assert_eq!(2.0, line_spacing(2.5));
        assert_eq!(0, max_scroll_lines(-1));
        assert_eq!(20, max_scroll_lines(30));
        assert_eq!(0, max_top_lines(-1));
        assert_eq!(10, max_top_lines(20));
        assert_eq!(0, max_bottom_lines(-1));
        assert_eq!(10, max_bottom_lines(20));
    }

    #[test]
    fn tv_overrides_keep_the_leanback_minimums_and_line_caps() {
        assert_eq!(0.25, tv_scroll_area_ratio(0.9));
        assert_eq!(0.1, tv_scroll_area_ratio(0.1));
        assert!(tv_scroll_area_ratio(f32::NAN).is_nan());
        assert_eq!(12_000, tv_duration_ms(8_000));
        assert_eq!(15_000, tv_duration_ms(15_000));
        assert_eq!(1.3, tv_text_scale(1.0));
        assert_eq!(2.0, tv_text_scale(2.0));
        assert!(tv_text_scale(f32::NAN).is_nan());
        assert_eq!(0.15, tv_transparency(0.0));
        assert_eq!(0.5, tv_transparency(0.5));
        assert!(tv_transparency(f32::NAN).is_nan());
        assert_eq!(4, tv_line_cap(0, 4));
        assert_eq!(3, tv_line_cap(3, 4));
        assert_eq!(4, tv_line_cap(6, 4));
        assert_eq!(2, tv_line_cap(0, 2));
        assert_eq!(2, tv_line_cap(5, 2));
    }

    #[test]
    fn float_clamp_matches_java_signed_zero_handling() {
        assert!(clamp_f32(-0.0, 0.0, 0.9).is_sign_positive());
        assert!(clamp_f32(0.0, 0.0, 0.9).is_sign_positive());
    }
}
