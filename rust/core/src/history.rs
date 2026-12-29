//! Pure history-record and detail-cache rules. Room, file I/O and scheduling stay on Android.

/// media3 `C.TIME_UNSET`.
pub const TIME_UNSET: i64 = i64::MIN + 1;
pub const MERGE_TOLERANCE_MS: i64 = 10 * 60 * 1_000;
pub const SAVE_INTERVAL_MS: i64 = 5_000;

/// Skip times apply on the line they were set on; older rows without a line keep applying.
pub fn is_skip_line(skip_flag: Option<&str>, vod_flag: Option<&str>) -> bool {
    match skip_flag {
        None => true,
        Some(flag) => flag.is_empty() || Some(flag) == vod_flag,
    }
}

/// A different source cuts its files differently, so skip times never cross sources.
pub fn carry_skip(
    skip_flag: Option<&str>,
    source_site: &str,
    target_site: &str,
    opening: i64,
    ending: i64,
) -> bool {
    if skip_flag.map_or(true, str::is_empty) || source_site != target_site {
        return false;
    }
    opening != TIME_UNSET || ending != TIME_UNSET
}

/// Same title from another source merges only when both durations are known and within ten minutes.
pub fn should_merge(
    current_key: &str,
    current_duration: i64,
    other_key: &str,
    other_duration: i64,
    force: bool,
) -> bool {
    if !force && current_key == other_key {
        return false;
    }
    if current_duration <= 0 || other_duration <= 0 {
        return false;
    }
    current_duration.abs_diff(other_duration) <= MERGE_TOLERANCE_MS as u64
}

pub fn can_save(position: i64, duration: i64) -> bool {
    position >= 0 && duration > 0
}

/// Progress saves are throttled; a READY or a finish still writes through `save`.
pub fn can_schedule_save(now: i64, save_time: i64) -> bool {
    now - save_time > SAVE_INTERVAL_MS
}

pub fn cache_record_valid(
    saved_version: i32,
    expected_version: i32,
    saved_at: i64,
    now: i64,
    ttl_ms: i64,
    config_matches: bool,
    key_matches: bool,
    id_matches: bool,
) -> bool {
    let age = now - saved_at;
    saved_version == expected_version
        && age >= 0
        && age < ttl_ms
        && config_matches
        && key_matches
        && id_matches
}

pub fn prune_excess(total: usize, max_titles: usize) -> usize {
    total.saturating_sub(max_titles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_times_apply_only_on_the_line_they_were_set_on() {
        assert!(is_skip_line(Some("百度"), Some("百度")));
        assert!(!is_skip_line(Some("百度"), Some("夸克")));
        assert!(is_skip_line(None, Some("百度")));
        assert!(is_skip_line(Some(""), Some("百度")));
        assert!(!is_skip_line(Some("百度"), None));
    }

    #[test]
    fn skip_times_never_cross_sources() {
        assert!(carry_skip(Some("百度"), "site", "site", 90_000, TIME_UNSET));
        assert!(!carry_skip(
            Some("百度"),
            "site",
            "other",
            90_000,
            TIME_UNSET
        ));
        assert!(!carry_skip(Some(""), "site", "site", 90_000, 0));
        assert!(!carry_skip(
            Some("百度"),
            "site",
            "site",
            TIME_UNSET,
            TIME_UNSET
        ));
    }

    #[test]
    fn matching_titles_merge_only_with_close_durations() {
        assert!(!should_merge("a", 60_000, "a", 60_000, false));
        assert!(should_merge("a", 60_000, "a", 60_000, true));
        assert!(!should_merge("a", 0, "b", 60_000, false));
        assert!(!should_merge("a", 60_000, "b", 0, false));
        assert!(should_merge(
            "a",
            60_000,
            "b",
            60_000 + MERGE_TOLERANCE_MS,
            false
        ));
        assert!(!should_merge(
            "a",
            60_000,
            "b",
            60_001 + MERGE_TOLERANCE_MS,
            false
        ));
    }

    #[test]
    fn only_progress_with_a_known_duration_can_be_saved() {
        assert!(can_save(0, 1));
        assert!(can_save(90_000, 3_600_000));
        assert!(!can_save(-1, 3_600_000));
        assert!(!can_save(90_000, 0));
    }

    #[test]
    fn progress_saves_wait_just_over_five_seconds() {
        assert!(!can_schedule_save(10_000, 5_000));
        assert!(!can_schedule_save(15_000, 10_000));
        assert!(can_schedule_save(15_001, 10_000));
    }

    #[test]
    fn detail_cache_rejects_stale_and_foreign_records() {
        let now = 1_000_000;
        let ttl = 3 * 24 * 60 * 60 * 1_000;
        assert!(cache_record_valid(
            1,
            1,
            now - 1,
            now,
            ttl,
            true,
            true,
            true
        ));
        assert!(!cache_record_valid(
            2,
            1,
            now - 1,
            now,
            ttl,
            true,
            true,
            true
        ));
        assert!(!cache_record_valid(
            1,
            1,
            now + 1,
            now,
            ttl,
            true,
            true,
            true
        ));
        assert!(!cache_record_valid(
            1,
            1,
            now - ttl,
            now,
            ttl,
            true,
            true,
            true
        ));
        assert!(!cache_record_valid(
            1,
            1,
            now - 1,
            now,
            ttl,
            false,
            true,
            true
        ));
    }

    #[test]
    fn pruning_removes_only_the_excess() {
        assert_eq!(0, prune_excess(40, 40));
        assert_eq!(0, prune_excess(39, 40));
        assert_eq!(5, prune_excess(45, 40));
    }
}
