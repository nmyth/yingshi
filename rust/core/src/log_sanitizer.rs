//! Diagnostic-log sanitizing: credential headers, signed URLs, secret keys and line breaks.
//!
//! DiagnosticLog owns the file; this module decides what may be written to it. The input is
//! bounded before any pattern runs, so a large crash dump cannot turn into a regex workload.

use std::sync::OnceLock;

use regex::Regex;

pub const MAX_CHARS: usize = 8192;

fn header_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"(?im)(authorization|cookie|set-cookie)\s*[:=][^\r\n]*")
            .expect("valid header pattern")
    })
}

fn url_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"(?i)https?://\S+").expect("valid url pattern"))
}

fn secret_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r#"(?i)(token|password|secret|pwd|access_key|refresh_token)["']?\s*[:=]\s*["']?[^\s,;}"']+"#,
        )
        .expect("valid secret pattern")
    })
}

/// A single bounded line for the diagnostic log: no credentials, no URLs, no line breaks.
pub fn clean(value: &str) -> String {
    let bounded: String = value.chars().take(MAX_CHARS).collect();
    let text = header_re().replace_all(&bounded, "$1=[redacted]");
    let text = url_re().replace_all(&text, "[url]");
    let text = secret_re().replace_all(&text, "$1=[redacted]");
    text.replace(['\r', '\n', '\t'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_headers_never_survive() {
        let out = clean(
            "Cookie: secret=abc; session=xyz\nAuthorization: Bearer access-secret\nSet-Cookie: sid=123",
        );
        assert_eq!(
            out,
            "Cookie=[redacted] Authorization=[redacted] Set-Cookie=[redacted]"
        );
    }

    #[test]
    fn urls_are_removed_including_signed_paths() {
        let out = clean("GET https://cdn.example/a/b?auth=abc&x=1 failed");
        assert_eq!(out, "GET [url] failed");
        assert_eq!(clean("HTTP://Example.COM/x"), "[url]");
    }

    #[test]
    fn secret_keys_are_removed() {
        let out = clean(
            "token=123 password: hunter2 pwd=abc access_key=AK refresh_token=RT secret=\"s\"",
        );
        assert!(!out.contains("123"));
        assert!(!out.contains("hunter2"));
        assert!(!out.contains("abc"));
        assert!(!out.contains("AK"));
        assert!(!out.contains("RT"));
        assert!(!out.contains("\"s\""));
        assert!(out.contains("token=[redacted]"));
        assert!(out.contains("refresh_token=[redacted]"));
    }

    #[test]
    fn line_breaks_become_spaces() {
        assert_eq!(clean("a\r\nb\tc"), "a  b c");
    }

    #[test]
    fn input_is_bounded_before_matching() {
        let out = clean(&"x".repeat(MAX_CHARS + 1000));
        assert_eq!(out.chars().count(), MAX_CHARS);
    }

    #[test]
    fn ordinary_text_and_unicode_survive() {
        assert_eq!(
            clean("播放失败：第 3 集，code=500"),
            "播放失败：第 3 集，code=500"
        );
        assert_eq!(clean(""), "");
    }
}
