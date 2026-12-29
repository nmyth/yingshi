//! Recovery rules for MPV's log-driven fallbacks: repeated gpu-next frame failures and FFmpeg's
//! refusal to open an HLS playlist with a non-standard name. Java owns log delivery, detector
//! instances and one-time retry state.

use crate::hls_policy;

pub const MPV_LOG_LEVEL_ERROR: i32 = 20;
pub const GPU_NEXT_FAILURES: i32 = 100;
pub const GPU_NEXT_WINDOW_MS: i64 = 3000;

const GPU_FRAME_FAILURES: [&str; 4] = [
    "Failed uploading frame",
    "Failed updating frames",
    "Failed mapping frame",
    "Failed creating framebuffer",
];
const HLS_PROBE_REFUSAL: &str = "Not detecting m3u8/hls with non standard extension";
const CANONICAL_HLS_MIME: &str = "application/x-mpegurl";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuStep {
    pub window_start_ms: i64,
    pub count: i32,
    pub triggered: bool,
    pub fire: bool,
}

pub fn gpu_frame_failure(prefix: Option<&str>, level: i32, text: Option<&str>) -> bool {
    let (Some(prefix), Some(text)) = (prefix, text) else {
        return false;
    };
    level <= MPV_LOG_LEVEL_ERROR
        && prefix.starts_with("vo/gpu-next")
        && GPU_FRAME_FAILURES
            .iter()
            .any(|failure| text.contains(failure))
}

pub fn gpu_failure_step(triggered: bool, count: i32, window_start_ms: i64, now_ms: i64) -> GpuStep {
    if triggered {
        return GpuStep {
            window_start_ms,
            count,
            triggered: true,
            fire: false,
        };
    }
    let reset = count == 0 || now_ms.wrapping_sub(window_start_ms) > GPU_NEXT_WINDOW_MS;
    let window_start_ms = if reset { now_ms } else { window_start_ms };
    let count = if reset { 1 } else { count.wrapping_add(1) };
    let fire = count >= GPU_NEXT_FAILURES;
    GpuStep {
        window_start_ms,
        count,
        triggered: fire,
        fire,
    }
}

pub fn hls_probe_refusal(level: i32, text: Option<&str>) -> bool {
    level <= MPV_LOG_LEVEL_ERROR && text.is_some_and(|value| value.contains(HLS_PROBE_REFUSAL))
}

/// 1 to retry as HLS, 0 not to retry, -1 when Java's URI parser must decide.
pub fn hls_retry_decision(
    format: Option<&str>,
    url: Option<&str>,
    attempted: bool,
    refused: bool,
) -> i32 {
    if attempted || format.is_some_and(|value| value.eq_ignore_ascii_case(CANONICAL_HLS_MIME)) {
        return 0;
    }
    if refused {
        return 1;
    }
    hls_policy::evidence(format.unwrap_or(""), url.unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(
        count: &mut i32,
        window_start_ms: &mut i64,
        triggered: &mut bool,
        amount: i32,
        start_ms: i64,
        step_ms: i64,
    ) -> i32 {
        let mut fires = 0;
        for index in 0..amount {
            if !gpu_frame_failure(
                Some(if index % 2 == 0 {
                    "vo/gpu-next"
                } else {
                    "vo/gpu-next/libplacebo"
                }),
                MPV_LOG_LEVEL_ERROR,
                Some(if index % 2 == 0 {
                    "Failed uploading frame!"
                } else {
                    "Failed creating framebuffer: GL_FRAMEBUFFER_INCOMPLETE_ATTACHMENT"
                }),
            ) {
                continue;
            }
            let next = gpu_failure_step(
                *triggered,
                *count,
                *window_start_ms,
                start_ms + i64::from(index) * step_ms,
            );
            *window_start_ms = next.window_start_ms;
            *count = next.count;
            *triggered = next.triggered;
            if next.fire {
                fires += 1;
            }
        }
        fires
    }

    #[test]
    fn gpu_only_per_frame_errors_from_gpu_next_count() {
        assert!(gpu_frame_failure(
            Some("vo/gpu-next"),
            MPV_LOG_LEVEL_ERROR,
            Some("Failed updating frames!")
        ));
        assert!(gpu_frame_failure(
            Some("vo/gpu-next/libplacebo"),
            MPV_LOG_LEVEL_ERROR,
            Some("Failed mapping frame id 3636 with PTS 92.600000")
        ));
        assert!(!gpu_frame_failure(
            Some("vo/gpu-next/libplacebo"),
            MPV_LOG_LEVEL_ERROR,
            Some("libplacebo compiled without LittleCMS 2 support!")
        ));
        assert!(!gpu_frame_failure(
            Some("vo/gpu"),
            MPV_LOG_LEVEL_ERROR,
            Some("Failed uploading frame!")
        ));
        assert!(!gpu_frame_failure(
            Some("vo/gpu-next"),
            50,
            Some("Failed uploading frame!")
        ));
        assert!(!gpu_frame_failure(
            None,
            MPV_LOG_LEVEL_ERROR,
            Some("Failed uploading frame!")
        ));
        assert!(!gpu_frame_failure(
            Some("vo/gpu-next"),
            MPV_LOG_LEVEL_ERROR,
            None
        ));
    }

    #[test]
    fn gpu_many_failures_in_a_short_window_trigger_once() {
        let mut count = 0;
        let mut window_start_ms = 0;
        let mut triggered = false;
        assert_eq!(
            1,
            feed(&mut count, &mut window_start_ms, &mut triggered, 500, 0, 3)
        );
        let next = gpu_failure_step(triggered, count, window_start_ms, 2000);
        assert!(!next.fire);
        assert!(next.triggered);
    }

    #[test]
    fn gpu_scattered_failures_do_not_trigger() {
        let mut count = 0;
        let mut window_start_ms = 0;
        let mut triggered = false;
        assert_eq!(
            0,
            feed(
                &mut count,
                &mut window_start_ms,
                &mut triggered,
                500,
                0,
                100
            )
        );
    }

    #[test]
    fn gpu_reset_and_window_boundary_are_preserved() {
        assert_eq!(
            GpuStep {
                window_start_ms: 0,
                count: GPU_NEXT_FAILURES,
                triggered: true,
                fire: true,
            },
            gpu_failure_step(false, GPU_NEXT_FAILURES - 1, 0, 3000)
        );
        assert_eq!(
            GpuStep {
                window_start_ms: 3001,
                count: 1,
                triggered: false,
                fire: false,
            },
            gpu_failure_step(false, GPU_NEXT_FAILURES - 1, 0, 3001)
        );
        assert_eq!(
            GpuStep {
                window_start_ms: 0,
                count: 1,
                triggered: false,
                fire: false,
            },
            gpu_failure_step(false, 0, 900, 0)
        );
        assert_eq!(
            GpuStep {
                window_start_ms: i64::MIN,
                count: 2,
                triggered: false,
                fire: false,
            },
            gpu_failure_step(false, 1, i64::MIN, i64::MAX)
        );
    }

    #[test]
    fn hls_probe_refusal_requires_error_level_and_the_observed_message() {
        let refusal =
            "Not detecting m3u8/hls with non standard extension and non standard mime type\n";
        assert!(hls_probe_refusal(MPV_LOG_LEVEL_ERROR, Some(refusal)));
        assert!(hls_probe_refusal(10, Some(refusal)));
        assert!(!hls_probe_refusal(30, Some(refusal)));
        assert!(!hls_probe_refusal(MPV_LOG_LEVEL_ERROR, None));
        assert!(!hls_probe_refusal(
            MPV_LOG_LEVEL_ERROR,
            Some("Failed to recognize file format.")
        ));
    }

    #[test]
    fn hls_retry_is_one_time_and_respects_refusal_and_canonical_hls() {
        assert_eq!(
            1,
            hls_retry_decision(None, Some("https://a/index.M3U8?x=1"), false, false)
        );
        assert_eq!(
            0,
            hls_retry_decision(None, Some("https://a/index.m3u8"), true, false)
        );
        assert_eq!(
            1,
            hls_retry_decision(None, Some("https://a/opaque"), false, true)
        );
        assert_eq!(
            0,
            hls_retry_decision(
                Some("application/x-mpegurl"),
                Some("https://a/opaque"),
                false,
                true
            )
        );
        assert_eq!(
            0,
            hls_retry_decision(
                Some("video/mp4"),
                Some("https://a/index.m3u8"),
                false,
                false
            )
        );
        assert_eq!(
            1,
            hls_retry_decision(
                Some(" application/x-mpegURL; charset=UTF-8 "),
                Some("https://a/video.mp4"),
                false,
                false
            )
        );
    }

    #[test]
    fn hls_retry_leaves_questionable_urls_to_java() {
        assert_eq!(
            -1,
            hls_retry_decision(None, Some("https://a/%zz.m3u8"), false, false)
        );
        assert_eq!(
            -1,
            hls_retry_decision(None, Some("custom:index.m3u8"), false, false)
        );
    }
}
