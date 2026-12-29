//! Cache-retention policy: which update packages and plugin/EPG files are old enough to delete.
//!
//! Android owns the directory walk and the deletion; this module owns the names, thresholds and
//! age decisions.

use std::sync::OnceLock;

use regex::Regex;

pub const PLUGIN_UNUSED_MS: i64 = 30 * 24 * 60 * 60 * 1000;
pub const STAGING_MS: i64 = 24 * 60 * 60 * 1000;
pub const MISSING_CLASS_KEEP_MS: i64 = PLUGIN_UNUSED_MS;
pub const LETHAL_CLASS_KEEP_MS: i64 = 3 * 24 * 60 * 60 * 1000;
pub const VERIFIED_PLUGIN_KEEP_MS: i64 = 24 * 60 * 60 * 1000;
pub const MISSING_CLASS_MAX: usize = 1024;
pub const LETHAL_CLASS_MAX: usize = 64;

fn update_apk_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"\Aysc-update-([0-9]+)-.*\.apk\z").expect("valid update apk pattern")
    })
}

/// The version code in `ysc-update-<versionCode>-<random>.apk`, or `None` when the name is not one.
pub fn update_apk_version(name: &str) -> Option<i32> {
    update_apk_re()
        .captures(name)?
        .get(1)?
        .as_str()
        .parse()
        .ok()
}

/// A package this build already installed may be deleted; one for a newer build must stay.
pub fn installed_update(version: i32, running: i32) -> bool {
    version <= running
}

/// The group key: the file name before its first dot (`abc.jar.verified` → `abc`).
pub fn plugin_stem(name: &str) -> String {
    match name.find('.') {
        Some(dot) if dot > 0 => name[..dot].to_string(),
        _ => name.to_string(),
    }
}

/// True when a plugin group's newest file is older than its keep window.
pub fn plugin_expired(newest_ms: i64, now_ms: i64, staging: bool) -> bool {
    let keep = if staging {
        STAGING_MS
    } else {
        PLUGIN_UNUSED_MS
    };
    newest_ms > 0 && now_ms.saturating_sub(newest_ms) > keep
}

/// True when a file was last modified before the cutoff (EPG guides).
pub fn older_than(modified_ms: i64, cutoff_ms: i64) -> bool {
    modified_ms < cutoff_ms
}

/// True only for a timestamp within the keep window and not ahead of the clock.
pub fn plugin_record_fresh(stored_at: i64, now: i64, keep_ms: i64) -> bool {
    let age = now.wrapping_sub(stored_at);
    age >= 0 && age < keep_ms
}

/// Number of oldest entries to evict after an insertion.
pub fn plugin_evictions(total: usize, max: usize) -> usize {
    total.saturating_sub(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 24 * 60 * 60 * 1000;
    const NOW: i64 = 1_800_000_000_000;

    #[test]
    fn reads_the_version_from_update_package_names() {
        assert_eq!(update_apk_version("ysc-update-127-123456.apk"), Some(127));
        assert_eq!(update_apk_version("ysc-update-0-a.apk"), Some(0));
        assert_eq!(update_apk_version("ysc-update--a.apk"), None);
        assert_eq!(update_apk_version("ysc-update-99999999999-a.apk"), None);
        assert_eq!(update_apk_version("ysc-update-127-a.apk.bak"), None);
        assert_eq!(update_apk_version("other.apk"), None);
    }

    #[test]
    fn keeps_packages_for_a_newer_build() {
        assert!(installed_update(126, 127));
        assert!(installed_update(127, 127));
        assert!(!installed_update(128, 127));
    }

    #[test]
    fn groups_files_by_the_name_before_the_first_dot() {
        assert_eq!(plugin_stem("abc.jar"), "abc");
        assert_eq!(plugin_stem("abc.jar.verified"), "abc");
        assert_eq!(plugin_stem("a.b.c"), "a");
        assert_eq!(plugin_stem("noext"), "noext");
        assert_eq!(plugin_stem(".hidden"), ".hidden");
    }

    #[test]
    fn plugins_expire_after_their_keep_window() {
        assert!(!plugin_expired(NOW, NOW, false));
        assert!(!plugin_expired(NOW - 30 * DAY, NOW, false));
        assert!(plugin_expired(NOW - 30 * DAY - 1, NOW, false));
        assert!(plugin_expired(NOW - 30 * DAY, NOW, true));
        assert!(plugin_expired(NOW - DAY - 1, NOW, true));
        assert!(!plugin_expired(0, NOW, false));
    }

    #[test]
    fn guides_before_the_cutoff_are_old() {
        assert!(older_than(NOW - 3 * DAY, NOW - 2 * DAY));
        assert!(!older_than(NOW - DAY / 2, NOW - 2 * DAY));
        assert!(!older_than(NOW - 2 * DAY, NOW - 2 * DAY));
    }

    #[test]
    fn plugin_records_expire_at_the_window_and_reject_a_future_timestamp() {
        let keep = 30 * DAY;
        assert!(plugin_record_fresh(NOW, NOW, keep));
        assert!(plugin_record_fresh(NOW - keep + 1, NOW, keep));
        assert!(!plugin_record_fresh(NOW - keep, NOW, keep));
        assert!(!plugin_record_fresh(NOW + 1, NOW, keep));
        assert!(!plugin_record_fresh(NOW, NOW, 0));
        assert!(!plugin_record_fresh(NOW, NOW, -1));
    }

    #[test]
    fn plugin_freshness_matches_java_long_overflow_semantics() {
        assert!(plugin_record_fresh(i64::MAX - 4, i64::MIN, 10));
        assert!(!plugin_record_fresh(i64::MIN + 5, 10, 30 * DAY));
    }

    #[test]
    fn plugin_caches_evict_only_entries_over_their_limits() {
        assert_eq!(1024, MISSING_CLASS_MAX);
        assert_eq!(64, LETHAL_CLASS_MAX);
        assert_eq!(0, plugin_evictions(1024, MISSING_CLASS_MAX));
        assert_eq!(1, plugin_evictions(1025, MISSING_CLASS_MAX));
        assert_eq!(40, plugin_evictions(104, LETHAL_CLASS_MAX));
        assert_eq!(0, plugin_evictions(10, LETHAL_CLASS_MAX));
    }

    #[test]
    fn verified_plugins_are_reused_for_exactly_one_day() {
        assert_eq!(DAY, VERIFIED_PLUGIN_KEEP_MS);
        assert!(plugin_record_fresh(
            NOW - VERIFIED_PLUGIN_KEEP_MS + 1,
            NOW,
            VERIFIED_PLUGIN_KEEP_MS
        ));
        assert!(!plugin_record_fresh(
            NOW - VERIFIED_PLUGIN_KEEP_MS,
            NOW,
            VERIFIED_PLUGIN_KEEP_MS
        ));
    }
}
