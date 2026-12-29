//! Seek increments for dedicated media fast-forward/rewind keys: a short press moves ten
//! seconds, a held or repeated press thirty.

pub const LONG_PRESS_TIMEOUT_MS: i64 = 500;
pub const INTERVAL_SEEK_MS: i64 = 10_000;
pub const INTERVAL_SEEK_LONG_MS: i64 = 30_000;

pub fn interval_ms(held_ms: i64, repeat_count: i32) -> i64 {
    let duration = held_ms.max(0);
    if repeat_count > 0 || duration >= LONG_PRESS_TIMEOUT_MS {
        INTERVAL_SEEK_LONG_MS
    } else {
        INTERVAL_SEEK_MS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_press_moves_ten_seconds() {
        assert_eq!(10_000, interval_ms(0, 0));
        assert_eq!(10_000, interval_ms(499, 0));
        assert_eq!(10_000, interval_ms(-1, 0));
    }

    #[test]
    fn a_held_or_repeated_press_moves_thirty_seconds() {
        assert_eq!(30_000, interval_ms(LONG_PRESS_TIMEOUT_MS, 0));
        assert_eq!(30_000, interval_ms(5_000, 0));
        assert_eq!(30_000, interval_ms(0, 1));
        assert_eq!(30_000, interval_ms(0, 7));
    }
}
