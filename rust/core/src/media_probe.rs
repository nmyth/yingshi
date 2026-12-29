//! Throughput evidence and non-media response classification for the bounded diagnostics probe.

/// The displayed throughput in megabits per second; non-positive elapsed time yields zero.
pub fn mbps(bytes: i64, elapsed_ms: i64) -> f64 {
    if elapsed_ms <= 0 {
        0.0
    } else {
        bytes as f64 * 8.0 / elapsed_ms as f64 / 1_000.0
    }
}

/// Rejects HTML/JSON bodies by prefix or content type so they are never reported as media speed.
pub fn is_rejected(prefix: &str, content_type: &str) -> bool {
    prefix.starts_with('<')
        || prefix.starts_with('{')
        || content_type.contains("text/html")
        || content_type.contains("json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mbps_uses_eight_bits_per_byte_and_zero_for_non_positive_time() {
        assert_eq!(8.0, mbps(1_000_000, 1_000));
        assert_eq!(0.0, mbps(1_000_000, 0));
        assert_eq!(0.0, mbps(1_000_000, -1));
    }

    #[test]
    fn html_and_json_are_rejected_by_prefix_or_content_type() {
        assert!(is_rejected("<html", "video/mp4"));
        assert!(is_rejected("{\"format\":\"dash\"}", ""));
        assert!(is_rejected("sample", "text/html; charset=utf-8"));
        assert!(is_rejected("sample", "application/json"));
    }

    #[test]
    fn binary_media_samples_are_accepted() {
        assert!(!is_rejected("", "video/mp4"));
        assert!(!is_rejected("ID3", "audio/mpeg"));
        assert!(!is_rejected("abc", "application/octet-stream"));
    }
}
