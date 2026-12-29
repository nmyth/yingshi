//! Host rules for response headers.
//!
//! `ResponseInterceptor` applies every header rule whose host pattern matches, in list order.
//! The Java side still owns the actual OkHttp request mutation; Rust only selects the rules.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HeaderRule {
    #[serde(default)]
    pub host: String,
}

/// Returns all matching rule indices in their original order.
pub fn find_rules(host: &str, rules: &[HeaderRule]) -> Vec<usize> {
    rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| crate::proxy::contains_or_matches(host, &rule.host))
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(host: &str) -> HeaderRule {
        HeaderRule {
            host: host.to_string(),
        }
    }

    #[test]
    fn keeps_all_matches_in_order() {
        let rules = [rule("example.com"), rule("cdn"), rule("example.com")];
        assert_eq!(find_rules("cdn.example.com", &rules), vec![0, 1, 2]);
    }

    #[test]
    fn no_match_returns_empty() {
        let rules = [rule("example.com")];
        assert!(find_rules("other.org", &rules).is_empty());
    }

    #[test]
    fn empty_pattern_matches_everything_like_java_contains() {
        let rules = [rule(""), rule("example.com")];
        assert_eq!(find_rules("other.org", &rules), vec![0]);
    }

    #[test]
    fn reads_the_payload_built_by_response_interceptor() {
        let json = r#"[{"host":"example.com"},{"host":".*api\\.example\\.com"}]"#;
        let rules: Vec<HeaderRule> = serde_json::from_str(json).unwrap();
        assert_eq!(find_rules("api.example.com", &rules), vec![0, 1]);
    }
}
