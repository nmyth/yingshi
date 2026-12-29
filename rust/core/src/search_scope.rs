//! Search-source deadline policy: one bounded budget shared by every HTTP stage.

const NANOS_PER_MILLI: i64 = 1_000_000;

/// Clamp a requested source-search budget to `1..=limit`, matching `max(1, min(limit, requested))`.
pub fn budget_millis(limit_ms: i64, requested_ms: i64) -> i64 {
    limit_ms.min(requested_ms).max(1)
}

/// Remaining whole milliseconds, zero when expired, and at least one while any positive time remains.
pub fn remaining_millis(deadline_ns: i64, now_ns: i64) -> i64 {
    let remaining = deadline_ns.wrapping_sub(now_ns);
    if remaining <= 0 {
        0
    } else {
        (remaining / NANOS_PER_MILLI).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_budget_is_clamped_to_the_limit_and_at_least_one() {
        assert_eq!(3_000, budget_millis(15_000, 3_000));
        assert_eq!(15_000, budget_millis(15_000, 20_000));
        assert_eq!(1, budget_millis(15_000, 0));
        assert_eq!(1, budget_millis(15_000, -5));
        assert_eq!(1, budget_millis(-5, -10));
    }

    #[test]
    fn expired_deadlines_report_zero() {
        assert_eq!(0, remaining_millis(1_000, 1_000));
        assert_eq!(0, remaining_millis(999, 1_000));
    }

    #[test]
    fn positive_sub_millisecond_time_rounds_up_to_one() {
        assert_eq!(1, remaining_millis(1, 0));
        assert_eq!(1, remaining_millis(1_999_999, 0));
        assert_eq!(2, remaining_millis(2_000_000, 0));
        assert_eq!(15_000, remaining_millis(15_000_000_000, 0));
    }
}
