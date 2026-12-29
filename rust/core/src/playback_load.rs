//! Observation lines for the bounded playback load diagnostics: sanitized error class names and
//! the fixed `key=value` field order with non-negative clamps.

pub fn sanitize_error_type(has_error: bool, simple_name: &str) -> String {
    if !has_error {
        return "none".to_string();
    }
    if simple_name.is_empty()
        || simple_name.encode_utf16().count() > 80
        || !simple_name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
    {
        "unknown".to_string()
    } else {
        simple_name.to_string()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn load_line(
    task_id: i64,
    bytes_loaded: i64,
    duration_ms: i64,
    retry_count: i32,
    data_type: i32,
    track_type: i32,
    was_canceled: bool,
    http_status: i32,
    error_type: &str,
    logged: i32,
    suppressed: i64,
) -> String {
    let task = if task_id >= 0 { task_id } else { -1 };
    let bytes = bytes_loaded.max(0);
    let duration = duration_ms.max(0);
    let status = if (100..=599).contains(&http_status) {
        http_status
    } else {
        -1
    };
    format!(
        "taskId={task} bytes={bytes} durationMs={duration} retryCount={retry_count} dataType={data_type} trackType={track_type} wasCanceled={was_canceled} httpStatus={status} errorType={error_type} observation={logged} suppressed={suppressed}"
    )
}

pub fn bandwidth_line(
    sample_ms: i64,
    bytes: i64,
    bitrate_estimate: i64,
    logged: i32,
    suppressed: i64,
) -> String {
    let sample = sample_ms.max(0);
    let bytes = bytes.max(0);
    let bitrate = if bitrate_estimate >= 0 {
        bitrate_estimate
    } else {
        -1
    };
    format!(
        "sampleMs={sample} bytes={bytes} bitrateEstimate={bitrate} observation={logged} suppressed={suppressed}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_types_are_sanitized() {
        assert_eq!("none", sanitize_error_type(false, ""));
        assert_eq!("none", sanitize_error_type(false, "Ignored"));
        assert_eq!(
            "IllegalStateException",
            sanitize_error_type(true, "IllegalStateException")
        );
        assert_eq!("IOException", sanitize_error_type(true, "IOException"));
        assert_eq!("Outer$Inner", sanitize_error_type(true, "Outer$Inner"));
        assert_eq!("unknown", sanitize_error_type(true, ""));
        assert_eq!("unknown", sanitize_error_type(true, "has space"));
        assert_eq!("unknown", sanitize_error_type(true, "错误"));
        assert_eq!("unknown", sanitize_error_type(true, &"A".repeat(81)));
    }

    #[test]
    fn load_lines_clamp_and_keep_the_field_order() {
        assert_eq!(
            "taskId=-1 bytes=0 durationMs=0 retryCount=-1 dataType=1 trackType=2 wasCanceled=true httpStatus=-1 errorType=IOException observation=7 suppressed=3",
            load_line(-5, -10, -3, -1, 1, 2, true, 999, "IOException", 7, 3)
        );
        assert_eq!(
            "taskId=12 bytes=4096 durationMs=1500 retryCount=2 dataType=1 trackType=1 wasCanceled=false httpStatus=404 errorType=none observation=4 suppressed=0",
            load_line(12, 4096, 1500, 2, 1, 1, false, 404, "none", 4, 0)
        );
    }

    #[test]
    fn bandwidth_lines_clamp_negative_values() {
        assert_eq!(
            "sampleMs=0 bytes=0 bitrateEstimate=-1 observation=4 suppressed=1",
            bandwidth_line(-5, -2, -9, 4, 1)
        );
        assert_eq!(
            "sampleMs=1200 bytes=4096 bitrateEstimate=12000 observation=4 suppressed=1",
            bandwidth_line(1200, 4096, 12000, 4, 1)
        );
    }
}
