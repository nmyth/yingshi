//! Host-to-address rules for the app's DNS layer.
//!
//! `OkDns` first looks up an exact key, then walks the rules in insertion order and accepts the
//! first substring or regular-expression match. A miss resolves the original hostname.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DnsRule {
    #[serde(default)]
    pub pattern: String,
    #[serde(default)]
    pub target: String,
}

/// Mirrors `OkDns.get`: exact key first, then the first matching pattern, otherwise the hostname.
pub fn resolve_host(hostname: &str, rules: &[DnsRule]) -> String {
    if let Some(rule) = rules.iter().find(|rule| rule.pattern == hostname) {
        return rule.target.clone();
    }
    for rule in rules {
        if crate::proxy::contains_or_matches(hostname, &rule.pattern) {
            return rule.target.clone();
        }
    }
    hostname.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(pattern: &str, target: &str) -> DnsRule {
        DnsRule {
            pattern: pattern.to_string(),
            target: target.to_string(),
        }
    }

    #[test]
    fn exact_key_beats_an_earlier_wildcard() {
        let rules = [
            rule("example", "10.0.0.1"),
            rule("api.example.com", "10.0.0.2"),
        ];
        assert_eq!(resolve_host("api.example.com", &rules), "10.0.0.2");
    }

    #[test]
    fn first_matching_pattern_wins() {
        let rules = [rule("cdn", "10.0.0.1"), rule("example", "10.0.0.2")];
        assert_eq!(resolve_host("cdn.example.com", &rules), "10.0.0.1");
    }

    #[test]
    fn miss_keeps_the_hostname() {
        let rules = [rule("example.com", "10.0.0.1")];
        assert_eq!(resolve_host("other.org", &rules), "other.org");
    }

    #[test]
    fn regex_and_unicode_targets_survive() {
        let rules = [
            rule(r"^img\d+\.example\.com$", "10.0.0.1"),
            rule("测试", "10.0.0.2"),
        ];
        assert_eq!(resolve_host("img01.example.com", &rules), "10.0.0.1");
        assert_eq!(resolve_host("测试.example.com", &rules), "10.0.0.2");
    }

    #[test]
    fn reads_the_payload_built_by_ok_dns() {
        let json = r#"[{"pattern":"example.com","target":"10.0.0.1"},{"pattern":"api.example.com","target":"10.0.0.2"}]"#;
        let rules: Vec<DnsRule> = serde_json::from_str(json).unwrap();
        assert_eq!(resolve_host("api.example.com", &rules), "10.0.0.2");
        assert_eq!(resolve_host("img.example.com", &rules), "10.0.0.1");
        assert_eq!(resolve_host("other.org", &rules), "other.org");
    }
}
