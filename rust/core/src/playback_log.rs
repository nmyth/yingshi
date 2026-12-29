//! Rate and budget gate for the bounded playback load observations: at most 240 lines, 32 of
//! them reserved for errors, and one line per event interval unless the clock moved backwards.

pub const MAX_EVENTS: i32 = 240;
pub const RESERVED_ERROR_EVENTS: i32 = 32;

pub fn allow(
    active: bool,
    error: bool,
    logged: i32,
    ordinary_logged: i32,
    previous_ms: i64,
    now_ms: i64,
    interval_ms: i64,
) -> bool {
    if !active {
        return false;
    }
    let now = now_ms.max(0);
    if logged >= MAX_EVENTS
        || (!error && ordinary_logged >= MAX_EVENTS - RESERVED_ERROR_EVENTS)
        || (previous_ms >= 0 && (now < previous_ms || now - previous_ms < interval_ms))
    {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inactive_session_never_logs() {
        assert!(!allow(false, false, 0, 0, -1, 0, 1_000));
    }

    #[test]
    fn the_interval_blocks_until_it_has_passed() {
        assert!(allow(true, false, 0, 0, -1, 0, 1_000));
        assert!(!allow(true, false, 1, 1, 1_000, 1_999, 1_000));
        assert!(allow(true, false, 1, 1, 1_000, 2_000, 1_000));
    }

    #[test]
    fn a_backwards_clock_blocks_the_line() {
        assert!(!allow(true, false, 1, 1, 5_000, 4_999, 1_000));
    }

    #[test]
    fn the_ordinary_budget_keeps_room_for_errors() {
        assert!(!allow(true, false, 100, 208, -1, 10_000, 0));
        assert!(allow(true, true, 100, 208, -1, 10_000, 0));
        assert!(!allow(true, true, 240, 208, -1, 10_000, 0));
    }
}
