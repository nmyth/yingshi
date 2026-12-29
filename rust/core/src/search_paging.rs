//! Aggregate-search paging decisions: when the next page may start, the empty-scan cap and the
//! retry budget/delay. The page cursor maps, callbacks and main-thread posting stay on Android.

pub const MAX_AUTO_RETRIES: i32 = 2;
pub const RETRY_DELAY_MS: i64 = 700;
pub const MAX_EMPTY_SCANS: i32 = 3;

/// No selection, a page in flight, an exhausted source, or a failed source the caller is not retrying.
pub fn page_blocked(
    key_empty: bool,
    loading: bool,
    exhausted: bool,
    failed: bool,
    retry: bool,
) -> bool {
    key_empty || loading || exhausted || (!retry && failed)
}

/// A run of pages that added nothing visible ends at the scan cap.
pub fn scan_blocked(scanning: bool, empty_scans: i32) -> bool {
    scanning && empty_scans >= MAX_EMPTY_SCANS
}

/// Without force, only a list scrolled near its end asks for the next page.
pub fn scroll_blocked(force: bool, near_end: bool) -> bool {
    !force && !near_end
}

/// Two automatic retries per page.
pub fn retry_allowed(attempt: i32) -> bool {
    attempt < MAX_AUTO_RETRIES
}

/// 700 ms for the first retry, 1400 for the second; saturating so a hostile count cannot wrap.
pub fn retry_delay(attempt: i32) -> i64 {
    RETRY_DELAY_MS.saturating_mul(i64::from(attempt.max(0)) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_starts_only_for_a_selected_healthy_idle_source() {
        assert!(!page_blocked(false, false, false, false, false));
        assert!(page_blocked(true, false, false, false, false));
        assert!(page_blocked(false, true, false, false, false));
        assert!(page_blocked(false, false, true, false, false));
        assert!(page_blocked(false, false, false, true, false));
        assert!(!page_blocked(false, false, false, true, true));
    }

    #[test]
    fn empty_scans_stop_at_the_cap_and_only_while_scanning() {
        assert!(!scan_blocked(false, 99));
        assert!(!scan_blocked(true, MAX_EMPTY_SCANS - 1));
        assert!(scan_blocked(true, MAX_EMPTY_SCANS));
        assert!(scan_blocked(true, MAX_EMPTY_SCANS + 1));
    }

    #[test]
    fn a_scroll_is_needed_unless_the_call_is_forced() {
        assert!(scroll_blocked(false, false));
        assert!(!scroll_blocked(false, true));
        assert!(!scroll_blocked(true, false));
        assert!(!scroll_blocked(true, true));
    }

    #[test]
    fn two_retries_with_growing_delays() {
        assert!(retry_allowed(0));
        assert!(retry_allowed(1));
        assert!(!retry_allowed(2));
        assert!(!retry_allowed(9));
        assert_eq!(retry_delay(0), RETRY_DELAY_MS);
        assert_eq!(retry_delay(1), RETRY_DELAY_MS * 2);
        assert_eq!(retry_delay(-4), RETRY_DELAY_MS);
        assert_eq!(retry_delay(i32::MAX), RETRY_DELAY_MS * 2_147_483_648);
    }
}
