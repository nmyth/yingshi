//! Card-style selection from source configuration flags.

pub const KIND_NONE: i32 = 0;
pub const KIND_RECT: i32 = 1;
pub const KIND_OVAL: i32 = 2;

/// Resolve a source style to `[kind, ratio]`; landscape takes precedence over circle.
pub fn resolve(land: i32, circle: i32, ratio: f32) -> [f32; 2] {
    if land == 1 {
        [KIND_RECT as f32, if ratio == 0.0 { 1.33 } else { ratio }]
    } else if circle == 1 {
        [KIND_OVAL as f32, if ratio == 0.0 { 1.0 } else { ratio }]
    } else {
        [KIND_NONE as f32, 0.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_and_round_flags_choose_their_defaults() {
        assert_eq!([KIND_RECT as f32, 1.33], resolve(1, 0, 0.0));
        assert_eq!([KIND_OVAL as f32, 1.0], resolve(0, 1, 0.0));
        assert_eq!([KIND_NONE as f32, 0.0], resolve(0, 0, 1.5));
    }

    #[test]
    fn landscape_wins_and_explicit_ratios_are_preserved() {
        assert_eq!([KIND_RECT as f32, 1.5], resolve(1, 1, 1.5));
        assert_eq!([KIND_OVAL as f32, 4.5], resolve(0, 1, 4.5));
        assert_eq!([KIND_RECT as f32, 1.33], resolve(1, 0, -0.0));
        assert_eq!([KIND_RECT as f32, -0.5], resolve(1, 0, -0.5));
    }

    #[test]
    fn non_matching_and_nan_ratios_keep_java_f32_semantics() {
        assert_eq!([KIND_NONE as f32, 0.0], resolve(2, -1, 0.0));
        assert!(resolve(1, 0, f32::NAN)[1].is_nan());
    }
}
