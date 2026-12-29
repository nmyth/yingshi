//! Stable, anonymous identity for one source in one configuration: the canonical field string and
//! its SHA-256 digest. Site objects and configuration loading stay on Android.

use std::collections::BTreeMap;

use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Debug, Default, Deserialize)]
pub struct Identity {
    #[serde(default)]
    pub config: String,
    #[serde(default)]
    pub key: String,
    #[serde(rename = "type", default)]
    pub site_type: i32,
    #[serde(default)]
    pub api: String,
    #[serde(default)]
    pub ext: String,
    #[serde(default)]
    pub jar: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

/// The exact string that is hashed; the header map is rendered like a Java `TreeMap.toString()`
/// and sorted by UTF-16 code units, so it matches the Java fallback for any key.
pub fn render(input: &Identity) -> String {
    let mut headers: Vec<(&String, &String)> = input.headers.iter().collect();
    headers.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    let mut map = String::from("{");
    for (index, (key, value)) in headers.iter().enumerate() {
        if index > 0 {
            map.push_str(", ");
        }
        map.push_str(key);
        map.push('=');
        map.push_str(value);
    }
    map.push('}');
    format!(
        "{}\0{}\0{}\0{}\0{}\0{}\0{}",
        input.config, input.key, input.site_type, input.api, input.ext, input.jar, map
    )
}

/// Empty for a source without a key; otherwise `v2:` plus the lowercase digest.
pub fn identity(input: &Identity) -> String {
    if input.key.is_empty() {
        return String::new();
    }
    let digest = Sha256::digest(render(input).as_bytes());
    let mut out = String::with_capacity(67);
    out.push_str("v2:");
    for byte in digest {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(values: &[(&str, &str)]) -> BTreeMap<String, String> {
        values
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn a_source_without_a_key_has_no_identity() {
        assert_eq!(identity(&Identity::default()), "");
    }

    #[test]
    fn the_canonical_string_keeps_field_order_and_renders_headers() {
        let input = Identity {
            config: "cfg".into(),
            key: "k".into(),
            site_type: 3,
            api: "api".into(),
            ext: "ext".into(),
            jar: "jar".into(),
            headers: headers(&[("b", "2"), ("a", "1")]),
        };
        assert_eq!(render(&input), "cfg\0k\03\0api\0ext\0jar\0{a=1, b=2}");
        assert_eq!(
            identity(&input),
            "v2:49e6db96ea00d3e101a60a07ae71609a9e34d18378d64a7815697ab47d2d34e0"
        );
    }

    #[test]
    fn an_empty_header_map_is_braces() {
        let input = Identity {
            key: "k".into(),
            ..Identity::default()
        };
        assert!(render(&input).ends_with("\0{}"));
    }

    #[test]
    fn headers_are_sorted_by_utf16_code_units_like_java() {
        // U+FF00 sorts after U+1F600 in UTF-16 code units but before it by code point.
        let input = Identity {
            key: "k".into(),
            headers: headers(&[("\u{FF00}", "late"), ("\u{1F600}", "early")]),
            ..Identity::default()
        };
        assert!(render(&input).ends_with("\0{\u{1F600}=early, \u{FF00}=late}"));
    }

    #[test]
    fn the_digest_is_stable_and_well_formed() {
        let input = Identity {
            key: "k".into(),
            ..Identity::default()
        };
        let first = identity(&input);
        assert_eq!(first, identity(&input));
        assert_eq!(first.len(), 67);
        assert!(first.starts_with("v2:"));
        assert!(first[3..]
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }
}
