//! Maintenance traffic policy: update/log endpoints and the text-response gate.
//!
//! OkHttp owns the connection and the response body; this module decides whether an endpoint is
//! acceptable and whether a response may be read as text.

use url::Url;

/// Empty when the endpoint is acceptable; otherwise the message to show.
pub fn validate(url: &str, debug: bool) -> String {
    let Ok(parsed) = Url::parse(url) else {
        return "服务地址无效".to_string();
    };
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return "服务地址无效".to_string();
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return "服务地址无效".to_string();
    }
    let local_test = debug
        && matches!(
            parsed.host_str(),
            Some("10.0.2.2" | "127.0.0.1" | "localhost")
        );
    if parsed.scheme() != "https" && !local_test {
        return "服务必须使用 HTTPS".to_string();
    }
    String::new()
}

/// Empty when the response may be read; otherwise the message to show.
pub fn text_error(status: i32, has_body: bool) -> String {
    if (200..=299).contains(&status) && has_body {
        String::new()
    } else {
        format!("HTTP {status}")
    }
}

/// One chunk may be appended while the total stays at or under the cap. Saturating so a hostile
/// size can never wrap past the limit.
pub fn read_over_budget(read: usize, chunk: usize, cap: usize) -> bool {
    read.saturating_add(chunk) > cap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_and_loopback_only_while_debugging() {
        assert_eq!(validate("https://example.com/log", false), "");
        assert_eq!(validate("http://127.0.0.1:8080/log", true), "");
        assert_eq!(validate("http://localhost/log", true), "");
        assert_eq!(validate("http://10.0.2.2:8080/log", true), "");
        assert_eq!(
            validate("http://example.com/log", true),
            "服务必须使用 HTTPS"
        );
        assert_eq!(
            validate("http://127.0.0.1/log", false),
            "服务必须使用 HTTPS"
        );
    }

    #[test]
    fn rejects_invalid_schemes_and_credentials() {
        for url in [
            "",
            "not a url",
            "ftp://example.com/log",
            "https://user:pass@example.com/log",
            "http://user@127.0.0.1/log",
        ] {
            assert_eq!(validate(url, true), "服务地址无效", "{url}");
        }
    }

    #[test]
    fn reads_only_successful_bodies() {
        assert_eq!(text_error(200, true), "");
        assert_eq!(text_error(204, true), "");
        assert_eq!(text_error(299, true), "");
        assert_eq!(text_error(200, false), "HTTP 200");
        assert_eq!(text_error(304, false), "HTTP 304");
        assert_eq!(text_error(404, true), "HTTP 404");
        assert_eq!(text_error(500, true), "HTTP 500");
    }

    #[test]
    fn a_chunk_is_refused_only_when_it_crosses_the_cap() {
        assert!(!read_over_budget(0, 1_000, 1_000));
        assert!(!read_over_budget(999, 1, 1_000));
        assert!(read_over_budget(1_000, 1, 1_000));
        assert!(read_over_budget(0, 4_097, 4_096));
        assert!(read_over_budget(usize::MAX, 1, 1_000));
    }
}
