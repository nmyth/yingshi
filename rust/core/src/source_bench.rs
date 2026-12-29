//! Source rest/warmup decisions: the failed-round counter, the rest window, the warmup skip order,
//! the search-plugin memory gate and the recent-history cutoff. Timers, preferences and the site
//! objects stay on Android.

pub const FAILED_ROUNDS: i32 = 3;
pub const REST_MS: i64 = 30 * 60 * 1_000;
pub const RECENT_MS: i64 = 30 * 24 * 60 * 60 * 1_000;
pub const SEARCH_MEMORY_BYTES: i64 = 3 * 1024 * 1024 * 1024;

/// Remaining rest time, or 0 when the rest is over or the clock moved backwards past a whole rest.
pub fn remaining(until: i64, now: i64) -> i64 {
    let left = until.saturating_sub(now);
    if left > 0 && left <= REST_MS {
        left
    } else {
        0
    }
}

/// One more failed round, never past the rest threshold.
pub fn failed_round(rounds: i32) -> i32 {
    rounds.max(0).saturating_add(1).min(FAILED_ROUNDS)
}

/// End of the new rest window.
pub fn rest_until(now: i64) -> i64 {
    now.saturating_add(REST_MS)
}

pub const SKIP_NONE: i32 = 0;
pub const SKIP_NOT_HOME: i32 = 1;
pub const SKIP_NOT_READY: i32 = 2;
pub const SKIP_WARMED: i32 = 3;

/// Leaving Home outranks a config that is not ready, which outranks an already-warmed revision.
pub fn warmup_skip(on_home: bool, ready: bool, warmed: bool) -> i32 {
    if !on_home {
        SKIP_NOT_HOME
    } else if !ready {
        SKIP_NOT_READY
    } else if warmed {
        SKIP_WARMED
    } else {
        SKIP_NONE
    }
}

/// Starting every search plugin costs memory a 2 GB TV may not have.
pub fn search_allowed(low_ram: bool, total_mem: i64) -> bool {
    !low_ram && total_mem >= SEARCH_MEMORY_BYTES
}

/// Oldest history entry still counted as "recent".
pub fn recent_cutoff(now: i64) -> i64 {
    now.saturating_sub(RECENT_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rest_lasts_at_most_its_window() {
        assert_eq!(remaining(1_000, 1_000), 0);
        assert_eq!(remaining(2_000, 1_000), 1_000);
        assert_eq!(remaining(1_000 + REST_MS, 1_000), REST_MS);
        assert_eq!(remaining(1_000 + REST_MS + 1, 1_000), 0);
        assert_eq!(remaining(999, 1_000), 0);
        assert_eq!(remaining(i64::MAX, i64::MIN), 0);
    }

    #[test]
    fn failed_rounds_stop_at_the_threshold() {
        assert_eq!(failed_round(0), 1);
        assert_eq!(failed_round(1), 2);
        assert_eq!(failed_round(2), 3);
        assert_eq!(failed_round(3), 3);
        assert_eq!(failed_round(-5), 1);
        assert_eq!(failed_round(i32::MAX), FAILED_ROUNDS);
    }

    #[test]
    fn a_new_rest_window_does_not_overflow() {
        assert_eq!(rest_until(1_000), 1_000 + REST_MS);
        assert_eq!(rest_until(i64::MAX), i64::MAX);
    }

    #[test]
    fn leaving_home_outranks_an_unready_config_which_outranks_a_warm_revision() {
        assert_eq!(warmup_skip(false, false, false), SKIP_NOT_HOME);
        assert_eq!(warmup_skip(false, true, true), SKIP_NOT_HOME);
        assert_eq!(warmup_skip(true, false, false), SKIP_NOT_READY);
        assert_eq!(warmup_skip(true, true, true), SKIP_WARMED);
        assert_eq!(warmup_skip(true, true, false), SKIP_NONE);
    }

    #[test]
    fn search_plugins_need_three_gib_and_a_device_that_is_not_low_ram() {
        assert!(!search_allowed(true, SEARCH_MEMORY_BYTES * 2));
        assert!(!search_allowed(false, SEARCH_MEMORY_BYTES - 1));
        assert!(search_allowed(false, SEARCH_MEMORY_BYTES));
        assert!(search_allowed(false, SEARCH_MEMORY_BYTES * 2));
    }

    #[test]
    fn the_recent_cutoff_is_thirty_days_back() {
        assert_eq!(recent_cutoff(RECENT_MS + 5), 5);
        assert_eq!(recent_cutoff(RECENT_MS), 0);
        assert_eq!(recent_cutoff(0), -RECENT_MS);
        assert_eq!(recent_cutoff(i64::MIN), i64::MIN);
    }
}
