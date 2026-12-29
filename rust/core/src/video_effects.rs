//! Video-effect preset and custom adjustment bounds.

pub const PRESET_OFF: i32 = 0;
pub const PRESET_NATURAL: i32 = 1;
pub const PRESET_VIVID: i32 = 2;
pub const PRESET_CLEAR: i32 = 3;
pub const PRESET_BRIGHT: i32 = 4;
pub const PRESET_CINEMA: i32 = 5;
pub const PRESET_SOFT: i32 = 6;
pub const PRESET_WARM: i32 = 7;
pub const PRESET_COOL: i32 = 8;
pub const PRESET_COMFORT: i32 = 9;
pub const PRESET_ANIME: i32 = 10;
pub const PRESET_SPORT: i32 = 11;
pub const PRESET_GAME: i32 = 12;
pub const PRESET_CUSTOM: i32 = 13;
pub const LUMA_R: f32 = 0.2126;
pub const LUMA_G: f32 = 0.7152;
pub const LUMA_B: f32 = 0.0722;
pub const MIN_SATURATION: f32 = 0.5;
pub const MAX_SATURATION: f32 = 2.0;
pub const MIN_CONTRAST: f32 = 0.5;
pub const MAX_CONTRAST: f32 = 1.8;
pub const MIN_BRIGHTNESS: f32 = -0.2;
pub const MAX_BRIGHTNESS: f32 = 0.2;
pub const MIN_SHARPNESS: f32 = 0.0;
pub const MAX_SHARPNESS: f32 = 0.8;
pub const MIN_SHADOW: f32 = 0.0;
pub const MAX_SHADOW: f32 = 0.6;
pub const MIN_GAMMA: f32 = 0.5;
pub const MAX_GAMMA: f32 = 2.0;
pub const MIN_HUE: f32 = -180.0;
pub const MAX_HUE: f32 = 180.0;
pub const MIN_TEMPERATURE: f32 = -100.0;
pub const MAX_TEMPERATURE: f32 = 100.0;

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

pub fn preset(value: i32) -> i32 {
    value.clamp(PRESET_OFF, PRESET_CUSTOM)
}

pub fn saturation(value: f32) -> f32 {
    clamp_f32(value, MIN_SATURATION, MAX_SATURATION)
}

pub fn contrast(value: f32) -> f32 {
    clamp_f32(value, MIN_CONTRAST, MAX_CONTRAST)
}

pub fn brightness(value: f32) -> f32 {
    clamp_f32(value, MIN_BRIGHTNESS, MAX_BRIGHTNESS)
}

pub fn sharpness(value: f32) -> f32 {
    clamp_f32(value, MIN_SHARPNESS, MAX_SHARPNESS)
}

pub fn shadow(value: f32) -> f32 {
    clamp_f32(value, MIN_SHADOW, MAX_SHADOW)
}

pub fn gamma(value: f32) -> f32 {
    clamp_f32(value, MIN_GAMMA, MAX_GAMMA)
}

pub fn hue(value: f32) -> f32 {
    clamp_f32(value, MIN_HUE, MAX_HUE)
}

pub fn temperature(value: f32) -> f32 {
    clamp_f32(value, MIN_TEMPERATURE, MAX_TEMPERATURE)
}

pub fn red_gain(temperature: f32) -> f32 {
    if temperature >= 0.0 {
        1.0 + temperature * 0.0015
    } else {
        1.0 + temperature * 0.0012
    }
}

pub fn blue_gain(temperature: f32) -> f32 {
    if temperature >= 0.0 {
        1.0 - temperature * 0.0012
    } else {
        1.0 - temperature * 0.0015
    }
}

pub fn color_matrix(
    saturation: f32,
    contrast: f32,
    brightness: f32,
    temperature: f32,
) -> [f32; 16] {
    let red_gain = red_gain(temperature);
    let blue_gain = blue_gain(temperature);
    let inverse_saturation = 1.0 - saturation;
    let offset = brightness + 0.5 * (1.0 - contrast);
    let rr = (LUMA_R * inverse_saturation + saturation) * contrast * red_gain;
    let rg = (LUMA_G * inverse_saturation) * contrast * red_gain;
    let rb = (LUMA_B * inverse_saturation) * contrast * red_gain;
    let gr = (LUMA_R * inverse_saturation) * contrast;
    let gg = (LUMA_G * inverse_saturation + saturation) * contrast;
    let gb = (LUMA_B * inverse_saturation) * contrast;
    let br = (LUMA_R * inverse_saturation) * contrast * blue_gain;
    let bg = (LUMA_G * inverse_saturation) * contrast * blue_gain;
    let bb = (LUMA_B * inverse_saturation + saturation) * contrast * blue_gain;
    [
        rr,
        gr,
        br,
        0.0,
        rg,
        gg,
        bg,
        0.0,
        rb,
        gb,
        bb,
        0.0,
        offset * red_gain,
        offset,
        offset * blue_gain,
        1.0,
    ]
}

pub fn color_no_op(saturation: f32, contrast: f32, brightness: f32, temperature: f32) -> bool {
    saturation == 1.0
        && contrast == 1.0
        && brightness == 0.0
        && red_gain(temperature) == 1.0
        && blue_gain(temperature) == 1.0
}

pub fn tone_no_op(gamma: f32, hue: f32) -> bool {
    gamma == 1.0 && hue == 0.0
}

pub fn detail_no_op(sharpness: f32, shadow: f32) -> bool {
    sharpness == 0.0 && shadow == 0.0
}

pub fn is_no_op(
    saturation: f32,
    contrast: f32,
    brightness: f32,
    temperature: f32,
    gamma: f32,
    hue: f32,
    sharpness: f32,
    shadow: f32,
) -> bool {
    color_no_op(saturation, contrast, brightness, temperature)
        && tone_no_op(gamma, hue)
        && detail_no_op(sharpness, shadow)
}

/// Fields: saturation, contrast, brightness, gamma, hue, temperature, sharpness, threshold, shadow lift.
pub fn profile(preset_value: i32) -> [f32; 9] {
    match preset(preset_value) {
        PRESET_NATURAL => [1.02, 1.02, 0.0, 1.0, 0.0, 0.0, 0.04, 0.035, 0.0],
        PRESET_VIVID => [1.26, 1.12, 0.01, 1.0, 0.0, 0.0, 0.14, 0.035, 0.0],
        PRESET_CLEAR => [1.04, 1.12, 0.0, 1.0, 0.0, 0.0, 0.36, 0.025, 0.02],
        PRESET_BRIGHT => [1.04, 1.05, 0.01, 1.01, 0.0, 0.0, 0.04, 0.03, 0.06],
        PRESET_CINEMA => [1.04, 1.14, -0.03, 0.97, 0.0, 26.0, 0.03, 0.03, 0.03],
        PRESET_SOFT => [0.95, 0.94, 0.005, 1.03, 0.0, 14.0, 0.0, 0.03, 0.05],
        PRESET_WARM => [1.05, 1.04, 0.0, 1.0, 0.0, 42.0, 0.03, 0.03, 0.02],
        PRESET_COOL => [1.04, 1.05, 0.0, 1.0, 0.0, -42.0, 0.03, 0.03, 0.02],
        PRESET_COMFORT => [0.92, 0.93, -0.01, 1.04, 0.0, 58.0, 0.0, 0.03, 0.06],
        PRESET_ANIME => [1.24, 1.10, 0.02, 1.0, 0.0, 0.0, 0.28, 0.025, 0.02],
        PRESET_SPORT => [1.12, 1.14, 0.02, 1.0, 0.0, 0.0, 0.24, 0.03, 0.04],
        PRESET_GAME => [1.08, 1.14, 0.02, 1.0, 0.0, 0.0, 0.30, 0.025, 0.04],
        _ => [1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.03, 0.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_is_bounded_to_the_known_effect_entries() {
        assert_eq!(0, preset(-1));
        assert_eq!(1, preset(1));
        assert_eq!(13, preset(99));
    }

    #[test]
    fn color_and_tone_values_match_the_effect_bounds() {
        assert_eq!(0.5, saturation(0.1));
        assert_eq!(1.25, saturation(1.25));
        assert_eq!(2.0, saturation(3.0));
        assert_eq!(0.5, contrast(0.1));
        assert_eq!(1.8, contrast(3.0));
        assert_eq!(-0.2, brightness(-1.0));
        assert_eq!(0.2, brightness(1.0));
        assert_eq!(0.5, gamma(0.1));
        assert_eq!(2.0, gamma(3.0));
        assert_eq!(-180.0, hue(-999.0));
        assert_eq!(180.0, hue(999.0));
        assert_eq!(-100.0, temperature(-999.0));
        assert_eq!(100.0, temperature(999.0));
    }

    #[test]
    fn detail_values_match_the_effect_bounds() {
        assert_eq!(0.0, sharpness(-1.0));
        assert_eq!(0.4, sharpness(0.4));
        assert_eq!(0.8, sharpness(2.0));
        assert_eq!(0.0, shadow(-1.0));
        assert_eq!(0.3, shadow(0.3));
        assert_eq!(0.6, shadow(2.0));
    }

    #[test]
    fn float_bounds_preserve_java_nan_and_signed_zero() {
        assert!(saturation(f32::NAN).is_nan());
        assert!(brightness(f32::NAN).is_nan());
        assert!(sharpness(-0.0).is_sign_positive());
    }

    #[test]
    fn preset_profiles_match_the_builtin_basic_and_style_tables() {
        assert_eq!(
            [1.02, 1.02, 0.0, 1.0, 0.0, 0.0, 0.04, 0.035, 0.0],
            profile(PRESET_NATURAL)
        );
        assert_eq!(
            [1.26, 1.12, 0.01, 1.0, 0.0, 0.0, 0.14, 0.035, 0.0],
            profile(PRESET_VIVID)
        );
        assert_eq!(
            [1.04, 1.14, -0.03, 0.97, 0.0, 26.0, 0.03, 0.03, 0.03],
            profile(PRESET_CINEMA)
        );
        assert_eq!(
            [0.95, 0.94, 0.005, 1.03, 0.0, 14.0, 0.0, 0.03, 0.05],
            profile(PRESET_SOFT)
        );
        assert_eq!(
            [1.12, 1.14, 0.02, 1.0, 0.0, 0.0, 0.24, 0.03, 0.04],
            profile(PRESET_SPORT)
        );
        assert_eq!(
            [1.08, 1.14, 0.02, 1.0, 0.0, 0.0, 0.30, 0.025, 0.04],
            profile(PRESET_GAME)
        );
    }

    #[test]
    fn off_custom_and_out_of_range_presets_return_the_zero_profile() {
        let off = [1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.03, 0.0];
        assert_eq!(off, profile(PRESET_OFF));
        assert_eq!(off, profile(PRESET_CUSTOM));
        assert_eq!(off, profile(-1));
        assert_eq!(off, profile(99));
    }

    #[test]
    fn temperature_gains_follow_the_warm_and_cool_slopes() {
        assert_eq!(1.0, red_gain(0.0));
        assert_eq!(1.0, blue_gain(0.0));
        assert!((red_gain(100.0) - 1.15).abs() < 1e-6);
        assert!((blue_gain(100.0) - 0.88).abs() < 1e-6);
        assert!((red_gain(-100.0) - 0.88).abs() < 1e-6);
        assert!((blue_gain(-100.0) - 1.15).abs() < 1e-6);
        assert!(red_gain(f32::NAN).is_nan());
        assert!(blue_gain(f32::NAN).is_nan());
    }

    #[test]
    fn no_op_classification_requires_every_effect_group_at_neutral() {
        assert!(color_no_op(1.0, 1.0, 0.0, 0.0));
        assert!(tone_no_op(1.0, 0.0));
        assert!(detail_no_op(0.0, 0.0));
        assert!(is_no_op(1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0));
        assert!(!color_no_op(1.2, 1.0, 0.0, 0.0));
        assert!(!tone_no_op(1.0, 1.0));
        assert!(!detail_no_op(0.1, 0.0));
        assert!(!is_no_op(1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.1));
    }

    #[test]
    fn neutral_color_matrix_is_the_identity() {
        assert_eq!(
            [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,],
            color_matrix(1.0, 1.0, 0.0, 0.0)
        );
    }

    #[test]
    fn grayscale_color_matrix_uses_the_luma_weights_in_column_order() {
        assert_eq!(
            [
                LUMA_R, LUMA_R, LUMA_R, 0.0, LUMA_G, LUMA_G, LUMA_G, 0.0, LUMA_B, LUMA_B, LUMA_B,
                0.0, 0.0, 0.0, 0.0, 1.0,
            ],
            color_matrix(0.0, 1.0, 0.0, 0.0)
        );
    }
}
