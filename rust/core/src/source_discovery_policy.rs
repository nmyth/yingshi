//! Source-discovery session policy: the two-attempt retry budget, the 5–20 second source
//! deadline and the revision-scoped metadata cache. Java still owns the workers and the beans.

use serde::Serialize;

pub const MAX_RETRIES: i32 = 2;
pub const MIN_BUDGET_MS: i64 = 5_000;
pub const MAX_BUDGET_MS: i64 = 20_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheStep {
    pub revision: i64,
    pub reset: bool,
    pub hit: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheStore {
    pub revision: i64,
    pub stored: bool,
}

pub fn budget_millis(timeout: i64) -> i64 {
    timeout.clamp(MIN_BUDGET_MS, MAX_BUDGET_MS)
}

pub fn retry_available(attempts: i32) -> bool {
    attempts < MAX_RETRIES
}

pub fn retry_start(manual: bool, attempts: i32) -> i32 {
    if manual {
        0
    } else {
        attempts.saturating_add(1)
    }
}

pub fn cache_get(revision: i64, scope: i64, present: bool) -> CacheStep {
    if scope < revision {
        return CacheStep {
            revision,
            reset: false,
            hit: false,
        };
    }
    let reset = scope != revision;
    CacheStep {
        revision: scope,
        reset,
        hit: present && !reset,
    }
}

pub fn cache_put(revision: i64, scope: i64) -> CacheStore {
    CacheStore {
        revision,
        stored: revision == scope,
    }
}

pub fn cache_get_json(revision: i64, scope: i64, present: bool) -> Result<String, String> {
    serde_json::to_string(&cache_get(revision, scope, present)).map_err(|error| error.to_string())
}

pub fn cache_put_json(revision: i64, scope: i64) -> Result<String, String> {
    serde_json::to_string(&cache_put(revision, scope)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_deadline_is_clamped_to_five_and_twenty_seconds() {
        assert_eq!(MIN_BUDGET_MS, budget_millis(1));
        assert_eq!(MIN_BUDGET_MS, budget_millis(4_999));
        assert_eq!(5_000, budget_millis(5_000));
        assert_eq!(12_345, budget_millis(12_345));
        assert_eq!(MAX_BUDGET_MS, budget_millis(20_000));
        assert_eq!(MAX_BUDGET_MS, budget_millis(90_000));
    }

    #[test]
    fn the_retry_budget_allows_two_attempts_and_a_manual_retry_resets_it() {
        assert!(retry_available(0));
        assert!(retry_available(1));
        assert!(!retry_available(2));
        assert_eq!(1, retry_start(false, 0));
        assert_eq!(2, retry_start(false, 1));
        assert_eq!(3, retry_start(false, 2));
        assert_eq!(0, retry_start(true, 2));
    }

    #[test]
    fn an_old_scope_cannot_read_or_clear_the_current_catalog() {
        let step = cache_get(2, 1, true);
        assert_eq!(2, step.revision);
        assert!(!step.reset);
        assert!(!step.hit);
    }

    #[test]
    fn a_new_scope_clears_first_and_then_reads_the_current_catalog() {
        let reset = cache_get(-1, 1, true);
        assert_eq!(1, reset.revision);
        assert!(reset.reset);
        assert!(!reset.hit);
        let hit = cache_get(1, 1, true);
        assert!(hit.hit);
        assert!(!hit.reset);
        let miss = cache_get(1, 1, false);
        assert!(!miss.hit);
    }

    #[test]
    fn inserts_are_accepted_only_for_the_current_scope() {
        assert_eq!(
            CacheStore {
                revision: 2,
                stored: true
            },
            cache_put(2, 2)
        );
        assert_eq!(
            CacheStore {
                revision: 2,
                stored: false
            },
            cache_put(2, 1)
        );
    }
}
