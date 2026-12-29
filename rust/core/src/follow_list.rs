//! Follow-up decisions: how often a title is due, when a higher episode count is an update, the
//! notice sentence, and which saved titles may be checked. The entry map and its JSON file stay
//! on Android because they own the persisted state.

pub const CHECK_EVERY_MS: i64 = 6 * 60 * 60 * 1000;
pub const CHECK_SINGLE_EVERY_MS: i64 = 3 * 24 * 60 * 60 * 1000;
pub const MAX_ENTRIES: usize = 300;

/// A missing entry is always due. One episode is probably a film, so it is looked at less often.
/// A negative age means the clock moved back: check again instead of waiting.
pub fn is_due(has_entry: bool, count: i32, checked: i64, now: i64) -> bool {
    if !has_entry {
        return true;
    }
    let age = now.wrapping_sub(checked);
    age < 0
        || age
            >= if count == 1 {
                CHECK_SINGLE_EVERY_MS
            } else {
                CHECK_EVERY_MS
            }
}

/// `(updated, count)` after one check. The first successful count is only a baseline, and the
/// count never goes down, so a line vanishing for a day and coming back is not an update.
pub fn checked(previous: i32, count: i32) -> (bool, i32) {
    if count <= previous {
        return (false, previous);
    }
    (previous != 0, count)
}

/// Opening the title counts what is there now, but never lowers the stored count.
pub fn seen(previous: i32, count: i32) -> i32 {
    previous.max(count)
}

/// A delivery may clear a mark only while it still refers to the same count.
pub fn announced(entry_count: i32, delivered_count: i32) -> bool {
    entry_count == delivered_count
}

/// `《name》有更新了` for one title, `《name》等 N 部有更新` for several.
pub fn notice(first_name: &str, updates: usize) -> String {
    if updates <= 1 {
        format!("《{first_name}》有更新了")
    } else {
        format!("《{first_name}》等 {updates} 部有更新")
    }
}

/// Search-only and pushed titles are not source titles, and a removed source cannot be checked.
pub fn title_allowed(site_present: bool, vod_id: &str) -> bool {
    site_present && !vod_id.starts_with("msearch:") && !vod_id.starts_with("push://")
}

/// Recent history only, and a film whose remarks equal its name is not a series.
pub fn recent_history(create_time: i64, oldest: i64, name: &str, remarks: &str) -> bool {
    create_time >= oldest && name != remarks
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 100_000_000_000;

    #[test]
    fn the_first_look_only_sets_the_count() {
        assert_eq!(checked(0, 12), (false, 12));
        assert_eq!(checked(0, 13), (false, 13));
    }

    #[test]
    fn more_episodes_mark_the_title_and_lower_counts_do_not() {
        assert_eq!(checked(12, 13), (true, 13));
        assert_eq!(checked(12, 8), (false, 12));
        assert_eq!(checked(12, 12), (false, 12));
    }

    #[test]
    fn opening_the_title_never_lowers_the_count() {
        assert_eq!(seen(12, 14), 14);
        assert_eq!(seen(12, 8), 12);
    }

    #[test]
    fn due_windows_and_a_clock_moved_back() {
        assert!(is_due(false, 0, 0, NOW));
        assert!(!is_due(true, 12, NOW, NOW + CHECK_EVERY_MS - 1));
        assert!(is_due(true, 12, NOW, NOW + CHECK_EVERY_MS));
        assert!(is_due(true, 12, NOW, NOW - 1));
        assert!(!is_due(true, 1, NOW, NOW + CHECK_EVERY_MS));
        assert!(is_due(true, 1, NOW, NOW + CHECK_SINGLE_EVERY_MS));
    }

    #[test]
    fn a_delivery_only_clears_the_same_count() {
        assert!(announced(13, 13));
        assert!(!announced(14, 13));
        assert!(!announced(13, 14));
    }

    #[test]
    fn the_notice_names_one_or_counts_several() {
        assert_eq!(notice("重生之门", 1), "《重生之门》有更新了");
        assert_eq!(notice("重生之门", 3), "《重生之门》等 3 部有更新");
        assert_eq!(notice("", 0), "《》有更新了");
    }

    #[test]
    fn search_pushed_and_removed_titles_are_not_checked() {
        assert!(title_allowed(true, "vod-1"));
        assert!(!title_allowed(false, "vod-1"));
        assert!(!title_allowed(true, "msearch:abc"));
        assert!(!title_allowed(true, "push://abc"));
    }

    #[test]
    fn recent_series_history_is_kept_and_films_are_not() {
        assert!(recent_history(NOW, NOW - 1, "重生之门", "更新至12集"));
        assert!(!recent_history(NOW - 2, NOW - 1, "重生之门", "更新至12集"));
        assert!(!recent_history(NOW, NOW - 1, "战狼2", "战狼2"));
    }
}
