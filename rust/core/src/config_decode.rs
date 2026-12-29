//! Source-configuration string rules: `Decoder.fix` rewrites quoted relative
//! `./x.js?y` / `../x.js?y` references, then folds the remaining `./` and `../` text. It
//! also extracts the payload after `Decoder.extract`'s eight-character `**` marker and pads
//! `Decoder.padEnd`'s AES key/iv block with zeros. The URL resolution, regex and replacement
//! order mirror the original Java implementation exactly. Base64/AES decoding, JSON detection
//! and HTTP requests stay on Android.

use std::sync::OnceLock;

use regex::Regex;

/// Matches Java's `\d`-free `JS_URI` pattern, with Java's default `.` line-terminator set.
fn pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r#""(\.|\.\.)/([^\n\r\u{0085}\u{2028}\u{2029}]?|[^\n\r\u{0085}\u{2028}\u{2029}]+?)\.js\?([^\n\r\u{0085}\u{2028}\u{2029}]?|[^\n\r\u{0085}\u{2028}\u{2029}]+?)""#,
        )
        .expect("valid JS URI pattern")
    })
}

/// Matches Java's `[A-Za-z0-9]{8}\*\*` base64-payload marker.
fn base64_marker() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"[A-Za-z0-9]{8}\*\*").expect("valid base64 marker"))
}

pub fn repair_script_paths(url: &str, data: &str) -> String {
    if !data.contains('"')
        && !data.contains("./")
        && !data.contains("../")
        && !data.contains("__JS1__")
        && !data.contains("__JS2__")
    {
        return data.to_string();
    }
    let here = crate::url::resolve(url, "./");
    let parent = crate::url::resolve(url, "../");
    let references: Vec<String> = pattern()
        .find_iter(data)
        .map(|matched| matched.as_str().to_string())
        .collect();

    let mut repaired = data.to_string();
    for reference in references {
        let mut replacement = reference.replace("\"./", &format!("\"{here}"));
        replacement = replacement.replace("\"../", &format!("\"{parent}"));
        replacement = replacement
            .replace("./", "__JS1__")
            .replace("../", "__JS2__");
        repaired = repaired.replace(&reference, &replacement);
    }
    if repaired.contains("../") {
        repaired = repaired.replace("../", &parent);
    }
    if repaired.contains("./") {
        repaired = repaired.replace("./", &here);
    }
    if repaired.contains("__JS1__") {
        repaired = repaired.replace("__JS1__", "./");
    }
    if repaired.contains("__JS2__") {
        repaired = repaired.replace("__JS2__", "../");
    }
    repaired
}

/// Text after the first `[A-Za-z0-9]{8}\*\*` marker, or the empty string when there is none.
pub fn extract_base64_payload(data: &str) -> String {
    let Some(matched) = base64_marker().find(data) else {
        return String::new();
    };
    let marker = matched.as_str();
    let index = data.find(marker).unwrap_or(0);
    data[index + 10..].to_string()
}

/// AES key/iv block padded with zeros to Java's `String.length()` of 16.
pub fn pad_block(key: &str) -> String {
    let java_length = key.chars().count()
        + key
            .chars()
            .filter(|character| *character > '\u{FFFF}')
            .count();
    if java_length >= 16 {
        key.to_string()
    } else {
        format!("{key}{}", "0".repeat(16 - java_length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://example.com/config/foo.json";

    #[test]
    fn quoted_relative_js_references_are_made_absolute() {
        assert_eq!(
            repair_script_paths(BASE, "\"./a.js?x\""),
            "\"https://example.com/config/a.js?x\""
        );
        assert_eq!(
            repair_script_paths(BASE, "\"../b.js?y\""),
            "\"https://example.com/b.js?y\""
        );
        assert_eq!(
            repair_script_paths(BASE, "\"./a.js?x\", \"../b.js?y\""),
            "\"https://example.com/config/a.js?x\", \"https://example.com/b.js?y\""
        );
    }

    #[test]
    fn remaining_relative_paths_are_rewritten_after_the_scripts() {
        assert_eq!(
            repair_script_paths(BASE, "./stay"),
            "https://example.com/config/stay"
        );
        assert_eq!(
            repair_script_paths(BASE, "../stay"),
            "https://example.com/stay"
        );
    }

    #[test]
    fn restored_placeholders_stay_relative() {
        assert_eq!(repair_script_paths(BASE, "__JS1__"), "./");
        assert_eq!(repair_script_paths(BASE, "__JS2__"), "../");
        assert_eq!(
            repair_script_paths(BASE, "keep __JS1__ and __JS2__"),
            "keep ./ and ../"
        );
    }

    #[test]
    fn text_without_anything_to_repair_is_untouched() {
        assert_eq!(repair_script_paths(BASE, "no changes"), "no changes");
        assert_eq!(
            repair_script_paths(BASE, "\"https://example.com/a.js?x\""),
            "\"https://example.com/a.js?x\""
        );
    }

    #[test]
    fn line_terminators_do_not_change_java_dot_matching() {
        // Java's default `.` does not consume these separators, so they break the JS-URI match.
        assert_eq!(
            repair_script_paths(BASE, "\"./a.js?x\u{0085}\""),
            "\"https://example.com/config/a.js?x\u{0085}\""
        );
    }

    #[test]
    fn base64_payload_is_cut_after_the_first_marker() {
        assert_eq!(extract_base64_payload("abcd1234**payload"), "payload");
        assert_eq!(
            extract_base64_payload("abcd1234**nested abcdefgh**tail"),
            "nested abcdefgh**tail"
        );
        assert_eq!(extract_base64_payload("no marker here"), "");
    }

    #[test]
    fn block_padding_uses_java_string_length() {
        assert_eq!(pad_block("abc"), "abc0000000000000");
        assert_eq!(pad_block("abcdefghij"), "abcdefghij000000");
        assert_eq!(pad_block("abcdefghijklmnop"), "abcdefghijklmnop");
        assert_eq!(pad_block("abcdefghijklmnopq"), "abcdefghijklmnopq");
        // Java counts a non-BMP character as two UTF-16 code units.
        assert_eq!(pad_block("\u{1F600}"), "\u{1F600}00000000000000");
    }
}
