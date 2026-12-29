//! Keeps the user-selected opening/ending skips inside a playable interval.

pub const MIN_PLAYABLE_GAP_MS: i64 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub opening_ms: i64,
    pub ending_ms: i64,
}

pub fn normalize(opening_ms: i64, ending_ms: i64, duration_ms: i64) -> Window {
    let mut opening = opening_ms.max(0);
    let mut ending = ending_ms.max(0);
    if duration_ms <= 0 {
        return Window {
            opening_ms: opening,
            ending_ms: ending,
        };
    }

    let gap = MIN_PLAYABLE_GAP_MS.min(duration_ms.max(1));
    let max_skip = (duration_ms - gap).max(0);
    opening = opening.min(max_skip);
    ending = ending.min(max_skip);
    if opening.wrapping_add(ending) >= duration_ms {
        // Keep the opening anchor when both values compete for the last playable interval.
        ending = ending.min((duration_ms - opening - gap).max(0));
    }
    Window {
        opening_ms: opening,
        ending_ms: ending,
    }
}

pub fn start_position(position_ms: i64, opening_ms: i64, ending_ms: i64, duration_ms: i64) -> i64 {
    let window = normalize(opening_ms, ending_ms, duration_ms);
    let position = position_ms.max(0);
    if duration_ms <= 0 {
        return position.max(window.opening_ms);
    }
    let gap = MIN_PLAYABLE_GAP_MS.min(duration_ms.max(1));
    let playable_end = window.opening_ms.max(duration_ms - window.ending_ms - gap);
    position.max(window.opening_ms).min(playable_end)
}

pub fn should_advance(position_ms: i64, duration_ms: i64, opening_ms: i64, ending_ms: i64) -> bool {
    if duration_ms <= 0 || position_ms < 0 {
        return false;
    }
    let window = normalize(opening_ms, ending_ms, duration_ms);
    window.ending_ms > 0 && position_ms >= duration_ms - window.ending_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_and_ending_always_leave_a_playable_second() {
        let window = normalize(173_000, 7_000, 180_000);
        assert_eq!(173_000, window.opening_ms);
        assert_eq!(6_000, window.ending_ms);
        assert!(!should_advance(
            173_000,
            180_000,
            window.opening_ms,
            window.ending_ms
        ));
        assert!(should_advance(
            174_000,
            180_000,
            window.opening_ms,
            window.ending_ms
        ));
    }

    #[test]
    fn invalid_persisted_values_are_clamped_before_resume() {
        assert_eq!(173_000, start_position(179_000, 173_000, 7_000, 180_000));
        let window = normalize(-10, 999_000, 180_000);
        assert_eq!(0, window.opening_ms);
        assert_eq!(179_000, window.ending_ms);
    }

    #[test]
    fn unknown_duration_only_sanitizes_negative_values() {
        let window = normalize(-1, -2, 0);
        assert_eq!(0, window.opening_ms);
        assert_eq!(0, window.ending_ms);
        assert_eq!(21_000, start_position(21_000, -1, -2, 0));
        assert!(!should_advance(21_000, 0, 0, 0));
    }

    #[test]
    fn one_millisecond_video_still_has_a_playable_gap() {
        let window = normalize(9_999, 9_999, 1);
        assert_eq!(0, window.opening_ms);
        assert_eq!(0, window.ending_ms);
        assert_eq!(0, start_position(9_999, 9_999, 9_999, 1));
    }
}
