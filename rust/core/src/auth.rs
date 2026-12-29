//! HTTP Digest challenge rules: parameter parsing, qop selection, response source and header
//! assembly. The behavior mirrors the original Java implementation, including ASCII-only `\w`,
//! Java's `String.trim` boundary, last duplicate parameter wins and an empty-but-present
//! `opaque`. Android still owns Base64, MD5, UUID generation and OkHttp requests.

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DigestChallenge {
    pub realm: String,
    pub nonce: String,
    pub opaque: Option<String>,
    pub qop: String,
}

fn trim_java(value: &str) -> &str {
    value.trim_matches(|character| character <= ' ')
}

fn pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r#"(?P<key>[A-Za-z0-9_]+)=(?:"(?P<quoted>[^"]*)"|(?P<bare>[^, \t\n\x0B\x0C\r"]+))"#,
        )
        .expect("valid digest challenge pattern")
    })
}

pub fn parse_challenge(input: &str) -> DigestChallenge {
    let mut params = HashMap::new();
    for capture in pattern().captures_iter(trim_java(input)) {
        let Some(key) = capture.name("key") else {
            continue;
        };
        let value = capture
            .name("quoted")
            .or_else(|| capture.name("bare"))
            .map(|value| trim_java(value.as_str()).to_string());
        if let Some(value) = value {
            params.insert(key.as_str().to_string(), value);
        }
    }
    DigestChallenge {
        realm: params.remove("realm").unwrap_or_default(),
        nonce: params.remove("nonce").unwrap_or_default(),
        opaque: params.remove("opaque"),
        qop: select_qop(params.get("qop").map(String::as_str)).to_string(),
    }
}

pub fn select_qop(qop: Option<&str>) -> &'static str {
    let Some(qop) = qop else {
        return "";
    };
    if qop.is_empty() {
        return "";
    }
    for option in qop.split(',') {
        if trim_java(option).eq_ignore_ascii_case("auth") {
            return "auth";
        }
    }
    ""
}

pub fn response_input(
    ha1: &str,
    ha2: &str,
    nonce: &str,
    nc: &str,
    cnonce: &str,
    qop: &str,
) -> String {
    if qop.is_empty() {
        format!("{ha1}:{nonce}:{ha2}")
    } else {
        format!("{ha1}:{nonce}:{nc}:{cnonce}:{qop}:{ha2}")
    }
}

pub fn build_header(
    username: &str,
    realm: &str,
    nonce: &str,
    uri: &str,
    nc: &str,
    cnonce: &str,
    qop: &str,
    response: &str,
    opaque: Option<&str>,
) -> String {
    let mut fields = Vec::with_capacity(8);
    fields.push(format!("username=\"{username}\""));
    fields.push(format!("realm=\"{realm}\""));
    fields.push(format!("nonce=\"{nonce}\""));
    fields.push(format!("uri=\"{uri}\""));
    if !qop.is_empty() {
        fields.push(format!("cnonce=\"{cnonce}\""));
        fields.push(format!("nc={nc}"));
        fields.push(format!("qop={qop}"));
    }
    fields.push(format!("response=\"{response}\""));
    if let Some(opaque) = opaque {
        fields.push(format!("opaque=\"{opaque}\""));
    }
    format!("Digest {}", fields.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_parsing_matches_java_word_and_quote_rules() {
        let challenge = parse_challenge(
            "  realm=\"a,b\", nonce=abc123, qop=\"auth-int, \tAUTH\u{0001}\", opaque=\"\"  ",
        );
        assert_eq!(challenge.realm, "a,b");
        assert_eq!(challenge.nonce, "abc123");
        assert_eq!(challenge.qop, "auth");
        assert_eq!(challenge.opaque.as_deref(), Some(""));

        let non_ascii_key = parse_challenge("réalm=\"ignored\", nonce=\"n\"");
        assert_eq!(non_ascii_key.realm, "");
        assert_eq!(non_ascii_key.nonce, "n");
    }

    #[test]
    fn challenge_parsing_keeps_last_duplicate_and_opaque_presence() {
        let duplicate = parse_challenge("realm=\"first\", realm=second, nonce=x");
        assert_eq!(duplicate.realm, "second");
        assert_eq!(duplicate.opaque, None);

        let empty = parse_challenge("realm=\"r\", opaque=\"\", nonce=\"n\"");
        assert_eq!(empty.opaque.as_deref(), Some(""));

        let bare = parse_challenge("realm=r, nonce=n, opaque= ");
        assert_eq!(bare.nonce, "n");
        assert_eq!(bare.opaque, None);
    }

    #[test]
    fn challenge_parsing_uses_java_trim_boundaries() {
        let challenge = parse_challenge(
            "realm=\"\u{0001}\u{00A0}core\u{00A0}\u{0020}\", nonce=\u{0001}abc\u{0001}",
        );
        assert_eq!(challenge.realm, "\u{00A0}core\u{00A0}");
        assert_eq!(challenge.nonce, "abc");
    }

    #[test]
    fn qop_selection_matches_java_split_and_case_rules() {
        assert_eq!(select_qop(None), "");
        assert_eq!(select_qop(Some("")), "");
        assert_eq!(select_qop(Some("auth")), "auth");
        assert_eq!(select_qop(Some("AUTH")), "auth");
        assert_eq!(select_qop(Some("auth-int, auth")), "auth");
        assert_eq!(select_qop(Some("auth,")), "auth");
        assert_eq!(select_qop(Some("\u{0001}AuTh\u{0020}")), "auth");
        assert_eq!(select_qop(Some("auth-int")), "");
        assert_eq!(select_qop(Some("author")), "");
        assert_eq!(select_qop(Some("\u{00A0}auth")), "");
    }

    #[test]
    fn response_input_includes_qop_only_when_selected() {
        assert_eq!(
            response_input("ha1", "ha2", "nonce", "00000001", "cnonce", ""),
            "ha1:nonce:ha2"
        );
        assert_eq!(
            response_input("ha1", "ha2", "nonce", "00000001", "cnonce", "auth"),
            "ha1:nonce:00000001:cnonce:auth:ha2"
        );
    }

    #[test]
    fn authorization_header_keeps_java_field_order_and_opaque() {
        let header = build_header(
            "user",
            "realm",
            "nonce",
            "/path?q=1",
            "00000001",
            "cnonce",
            "auth",
            "response",
            Some("opaque"),
        );
        assert_eq!(
            header,
            "Digest username=\"user\", realm=\"realm\", nonce=\"nonce\", uri=\"/path?q=1\", cnonce=\"cnonce\", nc=00000001, qop=auth, response=\"response\", opaque=\"opaque\""
        );

        let without_qop = build_header(
            "user", "realm", "nonce", "/", "00000001", "cnonce", "", "response", None,
        );
        assert_eq!(
            without_qop,
            "Digest username=\"user\", realm=\"realm\", nonce=\"nonce\", uri=\"/\", response=\"response\""
        );

        let empty_opaque = build_header(
            "user",
            "realm",
            "nonce",
            "/",
            "00000001",
            "cnonce",
            "auth",
            "response",
            Some(""),
        );
        assert!(empty_opaque.ends_with(", opaque=\"\""));
    }
}
