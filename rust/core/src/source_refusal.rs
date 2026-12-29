//! Recognition of HTTP errors returned by loopback source/proxy servers.

/// Loopback host spellings accepted by SourceRefusal.
pub fn is_local(host: &str) -> bool {
    host == "localhost" || host.starts_with("127.") || host == "::1" || host == "[::1]"
}

/// A local HTTP error response identifies the source as the failing party.
pub fn is_refusal(host: Option<&str>, status: i32) -> bool {
    host.is_some_and(is_local) && status >= 400
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_names_and_ipv6_spellings_are_local() {
        assert!(is_refusal(Some("127.0.0.1"), 500));
        assert!(is_refusal(Some("127.2.3.4"), 400));
        assert!(is_refusal(Some("localhost"), 404));
        assert!(is_refusal(Some("::1"), 502));
        assert!(is_refusal(Some("[::1]"), 503));
    }

    #[test]
    fn remote_hosts_missing_hosts_and_non_errors_are_not_refusals() {
        assert!(!is_refusal(Some("cdn.example.com"), 500));
        assert!(!is_refusal(Some("192.168.1.8"), 500));
        assert!(!is_refusal(Some("notlocalhost"), 500));
        assert!(!is_refusal(None, 500));
        assert!(!is_refusal(Some("127.0.0.1"), 302));
        assert!(!is_refusal(Some("127.0.0.1"), 399));
    }
}
