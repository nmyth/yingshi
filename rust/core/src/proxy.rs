//! Host rules used by the app's proxy selector.
//!
//! The Java implementation accepts either a plain substring (`text.contains(pattern)`) or a
//! Java regular expression (`text.matches(pattern)`). The common host rules are plain suffixes
//! such as `example.com` or expressions such as `.*example\\.com`. An invalid expression is a
//! miss, exactly as `Util.containOrMatch` catches `PatternSyntaxException`.

use regex::Regex;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ProxyRule {
    #[serde(default)]
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyEndpoint {
    #[serde(default)]
    pub scheme: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub user_info: Option<String>,
}

fn has_regex_meta(pattern: &str) -> bool {
    pattern
        .chars()
        .any(|character| ".^$|?*+()[]{}\\".contains(character))
}

/// Mirrors `Util.containOrMatch`: substring first, then a full Java-style regular expression.
pub fn contains_or_matches(text: &str, pattern: &str) -> bool {
    if text.contains(pattern) {
        return true;
    }
    if !has_regex_meta(pattern) {
        return false;
    }
    let anchored = format!(r"\A(?:{pattern})\z");
    match Regex::new(&anchored) {
        Ok(regex) => regex.is_match(text),
        Err(_) => false,
    }
}

/// Returns the first matching rule. The caller sorts exact rules before wildcard rules.
pub fn find_rule(host: &str, rules: &[ProxyRule]) -> Option<usize> {
    rules.iter().position(|rule| {
        rule.hosts
            .iter()
            .any(|pattern| contains_or_matches(host, pattern))
    })
}

/// Mirrors `Proxy.getUserInfo(host, scheme)`: scheme is a prefix, host ignores ASCII case.
pub fn find_user_info(
    proxy_host: &str,
    scheme: &str,
    endpoints: &[ProxyEndpoint],
) -> Option<String> {
    endpoints.iter().find_map(|endpoint| {
        if endpoint.scheme.starts_with(scheme) && endpoint.host.eq_ignore_ascii_case(proxy_host) {
            endpoint.user_info.clone()
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(hosts: &[&str]) -> ProxyRule {
        ProxyRule {
            hosts: hosts.iter().map(|host| (*host).to_string()).collect(),
        }
    }

    #[test]
    fn plain_host_is_a_substring_match() {
        assert!(contains_or_matches("api.example.com", "example.com"));
        assert!(contains_or_matches("example.com", "example.com"));
        assert!(!contains_or_matches("example.org", "example.com"));
    }

    #[test]
    fn regex_rules_are_full_matches() {
        assert!(contains_or_matches("cdn.example.com", r".*example\.com"));
        assert!(!contains_or_matches("example.com.evil", r".*example\.com"));
        assert!(contains_or_matches(
            "img01.example.com",
            r"img\d+\.example\.com"
        ));
    }

    #[test]
    fn invalid_pattern_is_a_miss() {
        assert!(!contains_or_matches("anything", "*broken"));
        assert!(contains_or_matches("anything", ""));
    }

    #[test]
    fn first_matching_rule_wins() {
        let rules = vec![rule(&["example.com"]), rule(&["example.com"])];
        assert_eq!(find_rule("api.example.com", &rules), Some(0));
        assert_eq!(find_rule("other.org", &rules), None);
    }

    #[test]
    fn empty_host_list_never_matches() {
        let rules = vec![rule(&[])];
        assert_eq!(find_rule("example.com", &rules), None);
    }

    #[test]
    fn empty_pattern_matches_everything_like_java_contains() {
        let rules = vec![rule(&[""])];
        assert_eq!(find_rule("example.com", &rules), Some(0));
    }

    #[test]
    fn reads_the_payload_built_by_ok_proxy_selector() {
        let json = r#"[{"hosts":["example.com"]},{"hosts":[".*cdn\\.test\\.com"]}]"#;
        let rules: Vec<ProxyRule> = serde_json::from_str(json).unwrap();
        assert_eq!(find_rule("api.example.com", &rules), Some(0));
        assert_eq!(find_rule("img.cdn.test.com", &rules), Some(1));
        assert_eq!(find_rule("other.org", &rules), None);
    }

    #[test]
    fn finds_user_info_by_scheme_prefix_and_host_case() {
        let endpoints = [
            ProxyEndpoint {
                scheme: "http".to_string(),
                host: "Proxy.Example.com".to_string(),
                user_info: Some("alice:secret".to_string()),
            },
            ProxyEndpoint {
                scheme: "socks5".to_string(),
                host: "proxy.example.com".to_string(),
                user_info: Some("bob:secret".to_string()),
            },
        ];
        assert_eq!(
            find_user_info("proxy.example.com", "http", &endpoints),
            Some("alice:secret".to_string())
        );
        assert_eq!(
            find_user_info("proxy.example.com", "socks", &endpoints),
            Some("bob:secret".to_string())
        );
        assert_eq!(
            find_user_info("other.example.com", "http", &endpoints),
            None
        );
    }

    #[test]
    fn skips_matching_endpoints_without_user_info() {
        let endpoints = [
            ProxyEndpoint {
                scheme: "http".to_string(),
                host: "proxy.example.com".to_string(),
                user_info: None,
            },
            ProxyEndpoint {
                scheme: "http".to_string(),
                host: "proxy.example.com".to_string(),
                user_info: Some("later:secret".to_string()),
            },
        ];
        assert_eq!(
            find_user_info("proxy.example.com", "http", &endpoints),
            Some("later:secret".to_string())
        );
    }
}
