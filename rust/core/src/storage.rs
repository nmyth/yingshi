//! Free-space policy for the update cache.
//!
//! Android reads the directory's usable space; this module owns the threshold so every caller
//! uses the same rule.

pub const EXTRA_BYTES: u64 = 20_000_000;
pub const CACHE_PREFIX: &str = "ysc-update-";
pub const CACHE_SUFFIX: &str = ".apk";
pub const CACHE_TTL_MS: u64 = 86_400_000;

/// Space the cache needs before downloading: the package twice plus a fixed reserve.
pub fn required(package_bytes: u64) -> u64 {
    package_bytes.saturating_mul(2).saturating_add(EXTRA_BYTES)
}

pub fn enough(available: u64, package_bytes: u64) -> bool {
    available >= required(package_bytes)
}

/// True for the verified-package temp files the updater writes into the cache directory.
pub fn cache_file(name: &str) -> bool {
    name.starts_with(CACHE_PREFIX) && name.ends_with(CACHE_SUFFIX)
}

/// True when a cached package is older than a day and may be deleted.
pub fn cache_expired(now_ms: i64, modified_ms: i64) -> bool {
    now_ms.saturating_sub(modified_ms) > CACHE_TTL_MS as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_package_twice_plus_the_reserve() {
        assert_eq!(required(0), EXTRA_BYTES);
        assert_eq!(required(50_000_000), 120_000_000);
        assert_eq!(required(u64::MAX), u64::MAX);
    }

    #[test]
    fn needs_the_whole_threshold() {
        let need = required(50_000_000);
        assert!(enough(need, 50_000_000));
        assert!(!enough(need - 1, 50_000_000));
    }

    #[test]
    fn matches_only_verified_package_temp_files() {
        assert!(cache_file("ysc-update-127-123456.apk"));
        assert!(!cache_file("ysc-update-127.apk.part"));
        assert!(!cache_file("other.apk"));
        assert!(!cache_file("ysc-update-127.apk/"));
    }

    #[test]
    fn expires_only_after_a_whole_day() {
        let now = 2_000_000_000_000i64;
        assert!(!cache_expired(now, now - CACHE_TTL_MS as i64));
        assert!(cache_expired(now, now - CACHE_TTL_MS as i64 - 1));
        assert!(cache_expired(now, 0));
        assert!(!cache_expired(now, now + 1));
    }
}
