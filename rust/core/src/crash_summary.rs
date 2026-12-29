//! Java crash summaries: exception type/message, the top frames of each cause and a short chain.
//!
//! The caller passes an already bounded payload (type, message, frame strings); this module
//! applies the depth/frame budget so a crash cannot flood the diagnostic log.

use serde_json::Value;

pub const MAX_CAUSES: usize = 3;
pub const TOP_FRAMES: usize = 12;
pub const CAUSE_FRAMES: usize = 4;

/// Formats `{"causes":[{"type":"...","message":"...","frames":["..."]}]}`.
/// Returns `None` for a malformed payload so the caller can use its Java fallback.
pub fn java_summary(payload: &str) -> Option<String> {
    let document: Value = serde_json::from_str(payload).ok()?;
    let causes = document.get("causes")?.as_array()?;
    let mut text = String::new();
    for (depth, cause) in causes.iter().take(MAX_CAUSES).enumerate() {
        if depth > 0 {
            text.push_str(" | caused by ");
        }
        let kind = cause.get("type").and_then(Value::as_str).unwrap_or("");
        let message = match cause.get("message") {
            Some(Value::Null) | None => "null".to_string(),
            Some(value) => value.as_str().unwrap_or("null").to_string(),
        };
        text.push_str(kind);
        text.push_str(": ");
        text.push_str(&message);
        let frames = cause
            .get("frames")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let count = frames
            .len()
            .min(if depth == 0 { TOP_FRAMES } else { CAUSE_FRAMES });
        for frame in &frames[..count] {
            text.push_str(" at ");
            text.push_str(frame.as_str().unwrap_or(""));
        }
        if frames.len() > count {
            text.push_str(&format!(" ...{} more", frames.len() - count));
        }
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn payload(causes: Value) -> String {
        json!({ "causes": causes }).to_string()
    }

    fn cause(kind: &str, message: Value, frames: Vec<String>) -> Value {
        json!({ "type": kind, "message": message, "frames": frames })
    }

    #[test]
    fn keeps_the_top_frames_and_the_cause_chain() {
        let out = java_summary(&payload(json!([
            cause(
                "java.lang.IllegalStateException",
                json!("outer"),
                vec!["C.m(C.java:1)".to_string(), "C.n(C.java:2)".to_string()]
            ),
            cause(
                "java.io.IOException",
                json!("inner"),
                vec!["D.p(D.java:3)".to_string()]
            )
        ])))
        .unwrap();
        assert_eq!(
            out,
            "java.lang.IllegalStateException: outer at C.m(C.java:1) at C.n(C.java:2) | caused by java.io.IOException: inner at D.p(D.java:3)"
        );
    }

    #[test]
    fn first_cause_keeps_twelve_frames_and_later_causes_four() {
        let first: Vec<String> = (0..40).map(|i| format!("C.m{i}(C.java:{i})")).collect();
        let second: Vec<String> = (0..9).map(|i| format!("D.m{i}(D.java:{i})")).collect();
        let out = java_summary(&payload(json!([
            cause("E", json!("a"), first),
            cause("F", json!("b"), second)
        ])))
        .unwrap();
        assert!(out.contains("C.m11(C.java:11)"));
        assert!(!out.contains("C.m12(C.java:12)"));
        assert!(out.contains("...28 more"));
        assert!(out.contains("D.m3(D.java:3)"));
        assert!(!out.contains("D.m4(D.java:4)"));
        assert!(out.contains("...5 more"));
    }

    #[test]
    fn only_three_causes_are_kept() {
        let causes: Vec<Value> = (0..5)
            .map(|i| cause("E", json!(format!("level{i}")), vec!["m()".to_string()]))
            .collect();
        let out = java_summary(&payload(json!(causes))).unwrap();
        assert!(out.contains("level2"));
        assert!(!out.contains("level3"));
        assert_eq!(out.matches(" | caused by ").count(), 2);
    }

    #[test]
    fn a_null_message_reads_like_java() {
        let out = java_summary(&payload(json!([cause("E", Value::Null, vec![])]))).unwrap();
        assert_eq!(out, "E: null");
    }

    #[test]
    fn malformed_payload_asks_for_the_java_fallback() {
        assert!(java_summary("not json").is_none());
        assert!(java_summary("{}").is_none());
        assert!(java_summary(r#"{"causes":{}}"#).is_none());
    }

    #[test]
    fn unicode_and_frame_limits_are_preserved() {
        let out = java_summary(&payload(json!([cause(
            "E",
            json!("播放失败：第 3 集"),
            vec!["C.m(C.java:1)".to_string()]
        )])))
        .unwrap();
        assert_eq!(out, "E: 播放失败：第 3 集 at C.m(C.java:1)");
    }
}
