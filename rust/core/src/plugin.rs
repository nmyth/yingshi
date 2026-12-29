//! Plugin routing and JAR ABI facts. DexClassLoader, QuickJS and Chaquopy stay on Android.

use serde::Serialize;

pub const KIND_PY: i32 = 0;
pub const KIND_JS: i32 = 1;
pub const KIND_JAR: i32 = 2;
pub const KIND_NONE: i32 = 3;

pub const SOURCE_HTTP: i32 = 0;
pub const SOURCE_FILE: i32 = 1;
pub const SOURCE_OTHER: i32 = 2;

/// BaseLoader routes Python before JavaScript before a `csp_` JAR.
pub fn kind(api: &str) -> i32 {
    if api.contains(".py") {
        KIND_PY
    } else if api.contains(".js") {
        KIND_JS
    } else if api.starts_with("csp_") {
        KIND_JAR
    } else {
        KIND_NONE
    }
}

/// SiteApi's diagnostic label uses a different priority: a `csp_` API keeps its full name, then
/// JavaScript, then Python, else HTTP.
pub fn api_label(api: &str) -> String {
    if api.is_empty() {
        "none".to_string()
    } else if api.starts_with("csp_") {
        api.to_string()
    } else if api.contains(".js") {
        "js".to_string()
    } else if api.contains(".py") {
        "py".to_string()
    } else {
        "http".to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JarSpec {
    pub address: String,
    pub declared: String,
}

/// Mirrors `jar.split(";md5;")`: trailing empty parts are dropped, the address is part 0 and the
/// first declared checksum is part 1.
pub fn jar_spec(spec: &str) -> JarSpec {
    let mut parts: Vec<&str> = spec.split(";md5;").collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    let address = parts.first().copied().unwrap_or_default().to_string();
    let declared = parts
        .get(1)
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    JarSpec { address, declared }
}

/// Java's `(?i)[a-f0-9]{32}` full match.
pub fn checksum_valid(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The class name a `csp_` API names: text after the first `csp_`, cut at a second one.
pub fn spider_class(api: &str) -> Option<String> {
    let start = api.find("csp_")? + 4;
    let rest = &api[start..];
    let end = rest.find("csp_").unwrap_or(rest.len());
    let name = &rest[..end];
    (!name.is_empty()).then(|| name.to_string())
}

/// The short package name used by crash trails.
pub fn short_key(key: &str) -> &str {
    match key.char_indices().nth(8) {
        Some((end, _)) => &key[..end],
        None => key,
    }
}

pub fn jar_source(address: &str) -> i32 {
    if address.starts_with("http") {
        SOURCE_HTTP
    } else if address.starts_with("file") {
        SOURCE_FILE
    } else {
        SOURCE_OTHER
    }
}

/// A plugin's native library built for another CPU architecture.
pub fn abi_mismatch(detail: &str) -> bool {
    detail.contains("EM_AARCH64")
        || detail.contains("EM_ARM")
        || detail.contains("UnsatisfiedLinkError")
}

/// The first eight bytes carry `dex\n`, three version digits and a trailing NUL.
pub fn dex_header(header: &[u8]) -> bool {
    header.len() >= 8
        && header[0] == b'd'
        && header[1] == b'e'
        && header[2] == b'x'
        && header[3] == b'\n'
        && header[7] == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_wins_then_javascript_then_a_jar() {
        assert_eq!(KIND_PY, kind("https://a/x.py?x=.js"));
        assert_eq!(KIND_JS, kind("https://a/x.json"));
        assert_eq!(KIND_JAR, kind("csp_Foo"));
        assert_eq!(KIND_NONE, kind("https://a/api"));
    }

    #[test]
    fn diagnostic_labels_keep_site_api_order() {
        assert_eq!("none", api_label("").as_str());
        assert_eq!("csp_Foo.js", api_label("csp_Foo.js").as_str());
        assert_eq!("js", api_label("https://a/x.js").as_str());
        assert_eq!("py", api_label("https://a/x.py").as_str());
        assert_eq!("http", api_label("https://a/api").as_str());
    }

    #[test]
    fn jar_spec_splits_like_java() {
        assert_eq!(
            JarSpec {
                address: "https://a/p.jar".to_string(),
                declared: String::new()
            },
            jar_spec("https://a/p.jar")
        );
        assert_eq!(
            JarSpec {
                address: "https://a/p.jar".to_string(),
                declared: " abc ".trim().to_string()
            },
            jar_spec("https://a/p.jar;md5; abc ")
        );
        assert_eq!(
            JarSpec {
                address: "https://a/p.jar".to_string(),
                declared: String::new()
            },
            jar_spec("https://a/p.jar;md5;")
        );
        assert_eq!(
            JarSpec {
                address: "https://a/p.jar".to_string(),
                declared: "abc".to_string()
            },
            jar_spec("https://a/p.jar;md5;abc;md5;def")
        );
        assert_eq!(
            JarSpec {
                address: "https://a/p.jar".to_string(),
                declared: String::new()
            },
            jar_spec("https://a/p.jar;md5;;md5;")
        );
    }

    #[test]
    fn checksums_are_exactly_thirty_two_hex_digits() {
        assert!(checksum_valid("0123456789abcdef0123456789ABCDEF"));
        assert!(!checksum_valid("0123456789abcdef0123456789abcde"));
        assert!(!checksum_valid("0123456789abcdef0123456789abcdeg"));
        assert!(!checksum_valid(""));
    }

    #[test]
    fn spider_class_matches_java_split() {
        assert_eq!(Some("Foo".to_string()), spider_class("csp_Foo"));
        assert_eq!(Some("Foo".to_string()), spider_class("xxcsp_Foo"));
        assert_eq!(Some("A_".to_string()), spider_class("csp_A_csp_B"));
        assert_eq!(None, spider_class("csp_"));
        assert_eq!(None, spider_class("Foo"));
    }

    #[test]
    fn short_key_is_at_most_eight_characters() {
        assert_eq!("12345678", short_key("123456789abc"));
        assert_eq!("abc", short_key("abc"));
        assert_eq!("", short_key(""));
    }

    #[test]
    fn jar_sources_keep_prefix_order() {
        assert_eq!(SOURCE_HTTP, jar_source("https://a/p.jar"));
        assert_eq!(SOURCE_FILE, jar_source("file:///a/p.jar"));
        assert_eq!(SOURCE_OTHER, jar_source("assets://p.jar"));
    }

    #[test]
    fn abi_mismatch_names_are_recognized() {
        assert!(abi_mismatch("cause UnsatisfiedLinkError"));
        assert!(abi_mismatch("ELF EM_AARCH64"));
        assert!(abi_mismatch("ELF EM_ARM"));
        assert!(!abi_mismatch("ClassNotFoundException"));
    }

    #[test]
    fn dex_headers_require_magic_and_a_nul_terminated_version() {
        assert!(dex_header(b"dex\n035\0"));
        assert!(dex_header(b"dex\n041\0extra"));
        assert!(!dex_header(b"dex\n035\x01"));
        assert!(!dex_header(b"dey\n035\0"));
        assert!(!dex_header(b"dex\n035"));
        assert!(!dex_header(b""));
    }

    #[test]
    fn dex_header_check_ignores_version_digits_like_java() {
        assert!(dex_header(b"dex\nxyz\0"));
        assert!(dex_header(b"dex\n\0\0\0\0"));
    }
}
