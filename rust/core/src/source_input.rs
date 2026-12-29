//! Remote configuration address and line-name rules: URL shape, name budget, aggregate metadata
//! naming and the file-name fallback. `java.net.URI`/IDN conversion stays on Android because it
//! produces the URL object the request layer uses.

use percent_encoding::percent_decode_str;
use url::Url;

pub const MAX_URL_LEN: usize = 4_096;
pub const MAX_NAME_LEN: usize = 60;

pub const URL_OK: i32 = 0;
pub const URL_EMPTY_OR_LONG: i32 = 1;
pub const URL_INVALID: i32 = 2;

/// 0 acceptable, 1 empty/too long, 2 malformed. The caller maps each to its own message.
pub fn url_status(input: &str) -> i32 {
    let value = input.trim();
    if value.is_empty() || value.encode_utf16().count() > MAX_URL_LEN {
        return URL_EMPTY_OR_LONG;
    }
    if value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return URL_INVALID;
    }
    let Ok(parsed) = Url::parse(value) else {
        return URL_INVALID;
    };
    let scheme = parsed.scheme();
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.fragment().is_some()
        || parsed.host_str().is_none()
        || matches!(parsed.port(), Some(0))
    {
        return URL_INVALID;
    }
    URL_OK
}

/// 1 when the line name is over 60 UTF-16 units or carries a control character.
pub fn name_status(name: &str) -> i32 {
    if name.encode_utf16().count() > MAX_NAME_LEN || name.chars().any(char::is_control) {
        1
    } else {
        0
    }
}

/// Only aggregate metadata names a line: trimmed, 1..=60 units, no control characters.
pub fn metadata_name_ok(name: &str) -> bool {
    let value = name.trim();
    !value.is_empty()
        && value.encode_utf16().count() <= MAX_NAME_LEN
        && !value.chars().any(char::is_control)
}

/// File stem of the address when it names the line, empty when the host should be used, and
/// `None` when the address itself cannot be parsed (the Java fallback then decides).
pub fn fallback(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    let segment = parsed.path_segments()?.next_back().unwrap_or("");
    let file = percent_decode_str(segment).decode_utf8().ok()?;
    let file = strip_extension(&file);
    let generic = ["", "index", "config", "tvbox", "api", "tv", "all", "vod"];
    let lower = file.to_lowercase();
    let usable = !generic.contains(&lower.as_str())
        && file.encode_utf16().count() <= MAX_NAME_LEN
        && !file.contains('.')
        && !is_hex_identifier(&file)
        && !file.chars().any(char::is_control);
    Some(if usable {
        file.to_string()
    } else {
        String::new()
    })
}

fn strip_extension(file: &str) -> &str {
    for extension in [".json", ".txt"] {
        if file.len() <= extension.len() {
            continue;
        }
        if let Some(tail) = file.get(file.len() - extension.len()..) {
            if tail.eq_ignore_ascii_case(extension) {
                return &file[..file.len() - extension.len()];
            }
        }
    }
    file
}

/// Java `[0-9a-fA-F-]{16,}`: a 16+ character hex/hyphen token is an id, not a name.
fn is_hex_identifier(value: &str) -> bool {
    value.encode_utf16().count() >= 16 && value.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_config_url_is_http_with_a_host_no_credentials_or_fragment() {
        assert_eq!(url_status("https://example.com/config"), URL_OK);
        assert_eq!(url_status("http://example.com:8080/a?b=1"), URL_OK);
        assert_eq!(url_status("http://例子.测试/config.json"), URL_OK);
        assert_eq!(url_status(""), URL_EMPTY_OR_LONG);
        assert_eq!(url_status("  "), URL_EMPTY_OR_LONG);
        assert_eq!(
            url_status(&format!("https://e.com/{}", "a".repeat(4_096))),
            URL_EMPTY_OR_LONG
        );
        assert_eq!(url_status("ftp://example.com/a"), URL_INVALID);
        assert_eq!(url_status("https://user:pass@example.com/a"), URL_INVALID);
        assert_eq!(url_status("https://example.com/a#frag"), URL_INVALID);
        assert_eq!(url_status("https://example.com:0/a"), URL_INVALID);
        assert_eq!(url_status("https://example.com/a b"), URL_INVALID);
        assert_eq!(url_status("https://example.com/a\u{7}"), URL_INVALID);
        assert_eq!(url_status("not a url"), URL_INVALID);
    }

    #[test]
    fn line_names_stop_at_sixty_units_and_carry_no_controls() {
        assert_eq!(name_status(""), 0);
        assert_eq!(name_status(&"a".repeat(60)), 0);
        assert_eq!(name_status(&"a".repeat(61)), 1);
        assert_eq!(name_status("bad\u{1}name"), 1);
    }

    #[test]
    fn metadata_names_are_trimmed_bounded_and_plain() {
        assert!(metadata_name_ok(" 影视线路 "));
        assert!(!metadata_name_ok("   "));
        assert!(!metadata_name_ok(&"a".repeat(61)));
        assert!(!metadata_name_ok("bad\u{7f}name"));
    }

    #[test]
    fn the_file_stem_names_the_line_unless_generic_or_an_id() {
        assert_eq!(
            fallback("https://example.com/custom.json").as_deref(),
            Some("custom")
        );
        assert_eq!(
            fallback("https://example.com/我的配置.txt").as_deref(),
            Some("我的配置")
        );
        assert_eq!(fallback("https://example.com/x.JSON").as_deref(), Some("x"));
        assert_eq!(
            fallback("https://example.com/config.json").as_deref(),
            Some("")
        );
        assert_eq!(fallback("https://example.com/tv").as_deref(), Some(""));
        assert_eq!(fallback("https://example.com/").as_deref(), Some(""));
        assert_eq!(
            fallback("https://example.com/a.b.json").as_deref(),
            Some("")
        );
        assert_eq!(
            fallback("https://example.com/0123456789abcdef.json").as_deref(),
            Some("")
        );
        assert_eq!(
            fallback("https://example.com/0a1b-2c3d-4e5f-6a7b.txt").as_deref(),
            Some("")
        );
        assert_eq!(fallback("not a url"), None);
    }
}
