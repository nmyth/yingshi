//! Diagnostic-log upload policy: safe headers, the receiver's refusal message and the receipt check.
//!
//! OkHttp owns the request, gzip packing and the response body; this module decides what may be
//! sent and whether the receiver actually persisted the batch.

use std::sync::OnceLock;

use regex::Regex;

fn device_info_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"\A[A-Za-z0-9_-]{1,8000}\z").expect("valid device-info pattern")
    })
}

fn device_id_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"\A[0-9A-Z]{4}-[0-9A-Z]{4}\z").expect("valid device-id pattern")
    })
}

fn report_id_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\A[A-Za-z0-9-]{1,80}\z").expect("valid report-id pattern"))
}

fn error_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r#""error"\s*:\s*"([A-Za-z ]{1,40})""#).expect("valid error pattern")
    })
}

pub fn device_info_valid(value: &str) -> bool {
    device_info_re().is_match(value)
}

pub fn device_id_valid(value: &str) -> bool {
    device_id_re().is_match(value)
}

/// The receiver answered, but did not take the batch.
pub fn rejected_message(status: i32, reason: &str) -> String {
    let detail = if reason.is_empty() {
        format!("HTTP {status}")
    } else {
        format!("HTTP {status} {reason}")
    };
    if status >= 500 {
        format!("日志服务器暂时不可用（{detail}），日志已保留，请稍后再试")
    } else {
        format!("日志服务器未接受这批日志（{detail}），日志已保留")
    }
}

/// The receiver's own word for a refusal ({"error": "Checksum mismatch"}), letters and spaces only.
pub fn reason(text: &str) -> String {
    error_re()
        .captures(text)
        .and_then(|value| value.get(1))
        .map(|value| value.as_str().trim().to_string())
        .unwrap_or_default()
}

/// True only when the receipt confirms exactly the batch that was sent.
#[allow(clippy::too_many_arguments)]
pub fn receipt_valid(
    persisted: bool,
    batch_id: &str,
    receipt_batch: &str,
    sent: u64,
    receipt_bytes: u64,
    digest: &str,
    receipt_sha: &str,
    report_id: &str,
) -> bool {
    persisted
        && batch_id == receipt_batch
        && sent == receipt_bytes
        && digest == receipt_sha
        && report_id_re().is_match(report_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_safe_header_values() {
        assert!(device_info_valid("eyJtb2RlbCI6IlRWIn0"));
        assert!(!device_info_valid("bad value\r\nX-Evil: 1"));
        assert!(!device_info_valid(""));
        assert!(device_id_valid("K7Q2-9MZD"));
        assert!(!device_id_valid("k7q2/../x"));
        assert!(!device_id_valid("K7Q2-9MZ"));
    }

    #[test]
    fn names_the_status_and_keeps_the_log() {
        assert_eq!(
            rejected_message(502, ""),
            "日志服务器暂时不可用（HTTP 502），日志已保留，请稍后再试"
        );
        assert_eq!(
            rejected_message(400, "Checksum mismatch"),
            "日志服务器未接受这批日志（HTTP 400 Checksum mismatch），日志已保留"
        );
    }

    #[test]
    fn extracts_only_letters_and_spaces_from_the_error_field() {
        assert_eq!(
            reason(r#"{"error": "Checksum mismatch"}"#),
            "Checksum mismatch"
        );
        assert_eq!(reason(r#"{"error": "<script>x</script>"}"#), "");
        assert_eq!(reason("Internal Server Error"), "");
        assert_eq!(reason(r#"{"error": "  Too long  "}"#), "Too long");
    }

    #[test]
    fn confirms_only_the_exact_batch() {
        let batch = "batch-1";
        let digest = "a".repeat(64);
        assert!(receipt_valid(
            true, batch, batch, 100, 100, &digest, &digest, "report-1"
        ));
        assert!(!receipt_valid(
            false, batch, batch, 100, 100, &digest, &digest, "report-1"
        ));
        assert!(!receipt_valid(
            true, batch, "other", 100, 100, &digest, &digest, "report-1"
        ));
        assert!(!receipt_valid(
            true, batch, batch, 100, 99, &digest, &digest, "report-1"
        ));
        assert!(!receipt_valid(
            true, batch, batch, 100, 100, &digest, "b", "report-1"
        ));
        assert!(!receipt_valid(
            true, batch, batch, 100, 100, &digest, &digest, "<bad>"
        ));
    }
}
