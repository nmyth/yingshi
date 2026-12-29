//! Message rules for the bounded search retry. Exception identity and the cause chain stay in
//! Java because they own the live exceptions; these helpers only judge a message string.

/// A search that was explicitly stopped must never consume a retry slot.
pub fn explicit_stop(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.contains("deadline") || lower.contains("cancel") || message.contains("取消")
}

/// FluentFuture's own deadline message; terminal even when the scheduler was busy.
pub fn deadline(message: &str) -> bool {
    message.to_lowercase().starts_with("timed out")
}

/// A genuine transport timeout message, kept retryable.
pub fn timeout(message: &str) -> bool {
    message.to_lowercase().contains("timeout")
}

/// Certificate, hostname and trust failures are deterministic and finish immediately.
pub fn tls_terminal(message: &str) -> bool {
    let lower = message.to_lowercase();
    [
        "certificate",
        "hostname",
        "peer not authenticated",
        "trust anchor",
        "pkix",
        "unable to find valid certification path",
        "certificate_unknown",
        "bad_certificate",
        "pin",
    ]
    .iter()
    .any(|token| lower.contains(token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_stop_covers_deadline_cancel_and_chinese_cancel() {
        assert!(explicit_stop("source deadline exceeded"));
        assert!(explicit_stop("Search cancelled"));
        assert!(explicit_stop("CANCEL requested"));
        assert!(explicit_stop("用户取消"));
        assert!(!explicit_stop("read timeout"));
        assert!(!explicit_stop(""));
    }

    #[test]
    fn only_the_runner_deadline_prefix_is_terminal() {
        assert!(deadline("Timed out waiting for the source"));
        assert!(deadline("timed out (timeout delayed by 15ms)"));
        assert!(!deadline("timeout"));
        assert!(!deadline("read timed out"));
        assert!(!deadline(""));
    }

    #[test]
    fn transport_timeout_messages_remain_retryable() {
        assert!(timeout("timeout"));
        assert!(timeout("SocketTimeoutException: timeout"));
        assert!(!timeout("Read timed out"));
        assert!(!timeout("connection reset"));
        assert!(!timeout(""));
    }

    #[test]
    fn certificate_and_hostname_messages_are_terminal() {
        assert!(tls_terminal("java.security.cert.CertificateException"));
        assert!(tls_terminal("Hostname verification failed"));
        assert!(tls_terminal("Peer not authenticated"));
        assert!(tls_terminal(
            "Trust anchor for certification path not found"
        ));
        assert!(tls_terminal("PKIX path building failed"));
        assert!(tls_terminal(
            "unable to find valid certification path to requested target"
        ));
        assert!(tls_terminal("certificate_unknown"));
        assert!(tls_terminal("bad_certificate"));
        assert!(tls_terminal("Certificate pinning failure"));
        assert!(!tls_terminal("connection reset by peer"));
        assert!(!tls_terminal("handshake aborted"));
        assert!(!tls_terminal(""));
    }
}
