//! Crash diagnostics decisions: the three-launch cap for automatic crash-log uploads and the
//! timing window that ties a native process exit to the last crash-trail write.

pub const MAX_ATTEMPTS: i32 = 3;
pub const SAME_DEATH_MS: i64 = 30_000;
pub const TRAIL_SLACK_MS: i64 = 1_000;

/// The next attempt number, or -1 when the cap is reached.
pub fn next_attempt(done: i32) -> i32 {
    if done >= MAX_ATTEMPTS {
        -1
    } else {
        done.saturating_add(1)
    }
}

pub fn ended(native_crash: bool, trail_at: i64, exit_at: i64) -> bool {
    native_crash
        && trail_at > 0
        && exit_at >= trail_at.wrapping_sub(TRAIL_SLACK_MS)
        && exit_at.wrapping_sub(trail_at) <= SAME_DEATH_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uploads_stop_after_three_attempts() {
        assert_eq!(1, next_attempt(0));
        assert_eq!(2, next_attempt(1));
        assert_eq!(3, next_attempt(2));
        assert_eq!(-1, next_attempt(3));
        assert_eq!(-1, next_attempt(9));
        assert_eq!(0, next_attempt(-1));
    }

    #[test]
    fn a_native_exit_must_match_the_trail_window() {
        assert!(ended(true, 1_000, 999));
        assert!(ended(true, 1_000, 0));
        assert!(ended(true, 1_000, 1_000));
        assert!(ended(true, 1_000, 31_000));
        assert!(!ended(true, 1_000, 31_001));
        assert!(!ended(true, 1_000, -1));
        assert!(!ended(false, 1_000, 1_000));
        assert!(!ended(true, 0, 1_000));
        assert!(!ended(true, -5, -5));
    }
}
