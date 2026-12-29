//! AiDj metadata cache policy: revision resets, the thirty-minute TTL, access-ordered LRU and the
//! 32-entry bound. The cached catalog objects stay in Java because they own the UI beans.

use serde::{Deserialize, Serialize};
use serde_json::json;

pub const MAX_ENTRIES: usize = 32;
pub const TTL_NANOS: i64 = 30 * 60 * 1_000_000_000;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    #[serde(default = "minus_one")]
    pub revision: i64,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub signature: String,
    pub cached_at: i64,
}

fn minus_one() -> i64 {
    -1
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            revision: -1,
            entries: Vec::new(),
        }
    }
}

fn parse(policy_json: &str) -> Result<Policy, String> {
    if policy_json.is_empty() {
        return Ok(Policy::default());
    }
    serde_json::from_str(policy_json).map_err(|error| error.to_string())
}

fn position(policy: &Policy, signature: &str) -> Option<usize> {
    policy
        .entries
        .iter()
        .position(|entry| entry.signature == signature)
}

/// Returns `(hit, reset, evicted)` for one lookup. `reset` asks the caller to drop every object.
pub fn get(
    policy: &mut Policy,
    scope: i64,
    signature: &str,
    now: i64,
) -> (bool, bool, Vec<String>) {
    if scope < policy.revision {
        return (false, false, Vec::new());
    }
    let reset = scope != policy.revision;
    if reset {
        policy.revision = scope;
        policy.entries.clear();
    }
    let Some(index) = position(policy, signature) else {
        return (false, reset, Vec::new());
    };
    if now.saturating_sub(policy.entries[index].cached_at) >= TTL_NANOS {
        let entry = policy.entries.remove(index);
        return (false, reset, vec![entry.signature]);
    }
    let entry = policy.entries.remove(index);
    policy.entries.push(entry);
    (true, reset, Vec::new())
}

/// Returns the signatures evicted by one successful insert. A refused insert leaves the policy
/// untouched, so a failed or empty refresh cannot renew or displace successful metadata.
pub fn put(
    policy: &mut Policy,
    scope: i64,
    signature: &str,
    retained: bool,
    now: i64,
) -> Option<Vec<String>> {
    if scope != policy.revision || !retained {
        return None;
    }
    if let Some(index) = position(policy, signature) {
        policy.entries.remove(index);
    }
    policy.entries.push(Entry {
        signature: signature.to_string(),
        cached_at: now,
    });
    let mut evicted = Vec::new();
    while policy.entries.len() > MAX_ENTRIES {
        evicted.push(policy.entries.remove(0).signature);
    }
    Some(evicted)
}

pub fn get_json(
    policy_json: &str,
    scope: i64,
    signature: &str,
    now: i64,
) -> Result<String, String> {
    let mut policy = parse(policy_json)?;
    let (hit, reset, evicted) = get(&mut policy, scope, signature, now);
    Ok(json!({
        "hit": hit,
        "reset": reset,
        "evicted": evicted,
        "policy": policy,
    })
    .to_string())
}

pub fn put_json(
    policy_json: &str,
    scope: i64,
    signature: &str,
    retained: bool,
    now: i64,
) -> Result<String, String> {
    let mut policy = parse(policy_json)?;
    let stored = scope == policy.revision && retained;
    let evicted = put(&mut policy, scope, signature, retained, now).unwrap_or_default();
    Ok(json!({
        "stored": stored,
        "evicted": evicted,
        "policy": policy,
    })
    .to_string())
}

pub fn reset_json() -> String {
    serde_json::to_string(&Policy::default()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded(scope: i64, signature: &str, now: i64) -> Policy {
        let mut policy = Policy::default();
        get(&mut policy, scope, signature, now);
        let _ = put(&mut policy, scope, signature, true, now);
        policy
    }

    #[test]
    fn metadata_expires_at_thirty_minutes_and_a_hit_does_not_renew_it() {
        let fetched = -100;
        let mut policy = seeded(1, "signature", fetched);
        let hits = |policy: &mut Policy, now: i64| get(policy, 1, "signature", now).0;
        assert!(hits(&mut policy, fetched + 29 * 60 * 1_000_000_000));
        assert!(hits(&mut policy, fetched + 30 * 60 * 1_000_000_000 - 1));
        assert!(!hits(&mut policy, fetched + 30 * 60 * 1_000_000_000));
    }

    #[test]
    fn failed_or_empty_refreshes_cannot_renew_or_displace_metadata() {
        let mut policy = seeded(1, "signature", 0);
        let fetched_at = policy.entries[0].cached_at;
        assert!(put(&mut policy, 1, "signature", false, 29 * 60 * 1_000_000_000).is_none());
        assert_eq!(fetched_at, policy.entries[0].cached_at);
        assert!(get(&mut policy, 1, "signature", 29 * 60 * 1_000_000_000).0);
        assert!(!get(&mut policy, 1, "signature", 30 * 60 * 1_000_000_000).0);
        assert!(policy.entries.is_empty());
    }

    #[test]
    fn late_old_metadata_cannot_evict_a_newer_configuration() {
        let mut policy = seeded(1, "signature", 0);
        let (hit, reset, _) = get(&mut policy, 2, "signature", 0);
        assert!(!hit);
        assert!(reset);
        assert!(put(&mut policy, 2, "signature", true, 0).is_some());
        assert!(!get(&mut policy, 1, "signature", 0).0);
        assert!(put(&mut policy, 1, "signature", true, 0).is_none());
        assert!(get(&mut policy, 2, "signature", 0).0);
    }

    #[test]
    fn the_cache_is_bounded_and_a_recent_hit_survives_the_eviction() {
        let mut policy = Policy::default();
        get(&mut policy, 1, "0", 0);
        for id in 0..32 {
            assert!(put(&mut policy, 1, &id.to_string(), true, 0).is_some());
        }
        assert!(get(&mut policy, 1, "0", 0).0);
        let evicted = put(&mut policy, 1, "32", true, 0).unwrap();
        assert_eq!(vec!["1"], evicted);
        assert!(get(&mut policy, 1, "0", 0).0);
        assert!(!get(&mut policy, 1, "1", 0).0);
        assert!(get(&mut policy, 1, "32", 0).0);
        assert_eq!(MAX_ENTRIES, policy.entries.len());
    }

    #[test]
    fn an_expired_lookup_reports_the_object_to_drop() {
        let mut policy = seeded(1, "signature", 0);
        let (hit, reset, evicted) = get(&mut policy, 1, "signature", TTL_NANOS);
        assert!(!hit);
        assert!(!reset);
        assert_eq!(vec!["signature"], evicted);
        assert!(policy.entries.is_empty());
    }

    #[test]
    fn reset_returns_the_empty_policy() {
        let policy: Policy = serde_json::from_str(&reset_json()).unwrap();
        assert_eq!(-1, policy.revision);
        assert!(policy.entries.is_empty());
    }
}
