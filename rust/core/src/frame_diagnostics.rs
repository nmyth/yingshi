//! Decoder-counter diagnostics: whether 60 fps can be presented, the first likely rate limit and
//! the baseline/reset/eligibility state machine behind the per-second frame sample. The media3
//! renderer and its counters stay on Android.

use serde::{Deserialize, Serialize};

pub const MIN_RATE_WINDOW_MS: i64 = 1_000;

fn positive_finite(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

/// A capability check, not an interpolation claim: the source itself must reach 59 fps.
pub fn supports_60fps(source_fps: f32, display_refresh_hz: f32) -> bool {
    positive_finite(source_fps)
        && source_fps >= 59.0
        && positive_finite(display_refresh_hz)
        && display_refresh_hz >= 59.0
}

/// The first likely limit seen in a sample; never claims surface-perfect presentation.
pub fn rate_status(
    source_fps: f32,
    display_refresh_hz: f32,
    rendered_per_second: i64,
) -> &'static str {
    if !positive_finite(source_fps) {
        return "unknown_source";
    }
    if rendered_per_second < 0 {
        return "sample_unavailable";
    }
    if positive_finite(display_refresh_hz) && display_refresh_hz + 1.0 < source_fps {
        return "display_limited";
    }
    let tolerance = 2.0f32.max(source_fps * 0.05);
    if rendered_per_second as f32 + tolerance < source_fps {
        return "decoder_or_surface_limited";
    }
    if supports_60fps(source_fps, display_refresh_hz) {
        "60fps_capable"
    } else {
        "source_supported"
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub initialized: bool,
    pub playback_active: bool,
    pub rate_window_interrupted: bool,
    pub sample_at_ms: i64,
    pub rendered: i64,
    pub dropped: i64,
    pub skipped: i64,
    pub processing_offset_us: i64,
    pub processing_frames: i64,
}

impl State {
    pub fn new() -> Self {
        Self {
            rate_window_interrupted: true,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Delta {
    pub elapsed_ms: i64,
    pub rendered_delta: i64,
    pub dropped_delta: i64,
    pub skipped_delta: i64,
    pub max_consecutive_dropped: i64,
    pub processing_offset_delta_us: i64,
    pub processing_frames_delta: i64,
    pub baseline: bool,
    pub counter_reset: bool,
    pub rate_eligible: bool,
    pub rendered_per_second: i64,
}

/// The decoder's observed rendered rate; -1 when the window is too short, inactive or reset.
pub fn rendered_per_second(rate_eligible: bool, elapsed_ms: i64, rendered_delta: i64) -> i64 {
    if !rate_eligible || elapsed_ms < MIN_RATE_WINDOW_MS {
        return -1;
    }
    if rendered_delta <= 0 {
        return 0;
    }
    if rendered_delta > i64::MAX / 1_000 {
        return i64::MAX;
    }
    rendered_delta * 1_000 / elapsed_ms
}

fn non_negative(value: i64) -> i64 {
    value.max(0)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleInput {
    pub now_ms: i64,
    pub rendered_output_buffers: i64,
    pub dropped_buffers: i64,
    pub skipped_output_buffers: i64,
    pub max_consecutive_dropped_buffers: i64,
    pub total_processing_offset_us: i64,
    pub processing_offset_frames: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SampleRequest {
    state: State,
    #[serde(flatten)]
    input: SampleInput,
}

impl State {
    pub fn set_playback_active(&mut self, active: bool) {
        if self.playback_active != active {
            self.rate_window_interrupted = true;
        }
        self.playback_active = active;
    }

    pub fn sample(&mut self, input: SampleInput) -> Delta {
        let current_rendered = non_negative(input.rendered_output_buffers);
        let current_dropped = non_negative(input.dropped_buffers);
        let current_skipped = non_negative(input.skipped_output_buffers);
        let current_processing_frames = non_negative(input.processing_offset_frames);
        let current_max_consecutive_dropped = non_negative(input.max_consecutive_dropped_buffers);
        let current_offset = input.total_processing_offset_us;
        let current_at_ms = non_negative(input.now_ms);

        if !self.initialized {
            self.initialized = true;
            self.rate_window_interrupted = !self.playback_active;
            self.sample_at_ms = current_at_ms;
            self.rendered = current_rendered;
            self.dropped = current_dropped;
            self.skipped = current_skipped;
            self.processing_offset_us = current_offset;
            self.processing_frames = current_processing_frames;
            return Delta {
                elapsed_ms: 0,
                rendered_delta: current_rendered,
                dropped_delta: current_dropped,
                skipped_delta: current_skipped,
                max_consecutive_dropped: current_max_consecutive_dropped,
                processing_offset_delta_us: current_offset,
                processing_frames_delta: current_processing_frames,
                baseline: true,
                counter_reset: false,
                rate_eligible: false,
                rendered_per_second: -1,
            };
        }

        let elapsed = (current_at_ms - self.sample_at_ms).max(0);
        let counter_reset = current_rendered < self.rendered
            || current_dropped < self.dropped
            || current_skipped < self.skipped
            || current_processing_frames < self.processing_frames;
        let rendered_delta = if counter_reset {
            current_rendered
        } else {
            current_rendered - self.rendered
        };
        let dropped_delta = if counter_reset {
            current_dropped
        } else {
            current_dropped - self.dropped
        };
        let skipped_delta = if counter_reset {
            current_skipped
        } else {
            current_skipped - self.skipped
        };
        let processing_frames_delta = if counter_reset {
            current_processing_frames
        } else {
            current_processing_frames - self.processing_frames
        };
        let offset_delta = if counter_reset {
            current_offset
        } else {
            current_offset - self.processing_offset_us
        };
        let rate_eligible = self.playback_active
            && !self.rate_window_interrupted
            && !counter_reset
            && elapsed >= MIN_RATE_WINDOW_MS;

        self.sample_at_ms = current_at_ms;
        self.rate_window_interrupted = !self.playback_active;
        self.rendered = current_rendered;
        self.dropped = current_dropped;
        self.skipped = current_skipped;
        self.processing_offset_us = current_offset;
        self.processing_frames = current_processing_frames;

        Delta {
            elapsed_ms: elapsed,
            rendered_delta,
            dropped_delta,
            skipped_delta,
            max_consecutive_dropped: current_max_consecutive_dropped,
            processing_offset_delta_us: offset_delta,
            processing_frames_delta,
            baseline: false,
            counter_reset,
            rate_eligible,
            rendered_per_second: rendered_per_second(rate_eligible, elapsed, rendered_delta),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SampleOutput {
    state: State,
    delta: Delta,
}

pub fn sample_json(input: &str) -> Result<String, String> {
    let request: SampleRequest = serde_json::from_str(input).map_err(|error| error.to_string())?;
    let mut state = request.state;
    let delta = state.sample(request.input);
    serde_json::to_string(&SampleOutput { state, delta }).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(now: i64, rendered: i64, dropped: i64) -> SampleInput {
        SampleInput {
            now_ms: now,
            rendered_output_buffers: rendered,
            dropped_buffers: dropped,
            skipped_output_buffers: 0,
            max_consecutive_dropped_buffers: 3,
            total_processing_offset_us: 500,
            processing_offset_frames: 2,
        }
    }

    #[test]
    fn sixty_fps_needs_both_a_fast_source_and_display() {
        assert!(supports_60fps(60.0, 60.0));
        assert!(supports_60fps(59.9, 120.0));
        assert!(!supports_60fps(30.0, 120.0));
        assert!(!supports_60fps(60.0, 50.0));
        assert!(!supports_60fps(f32::NAN, 60.0));
        assert!(!supports_60fps(f32::INFINITY, 60.0));
        assert!(!supports_60fps(60.0, 0.0));
    }

    #[test]
    fn the_first_likely_limit_is_named() {
        assert_eq!("unknown_source", rate_status(0.0, 60.0, 60));
        assert_eq!("sample_unavailable", rate_status(60.0, 60.0, -1));
        assert_eq!("display_limited", rate_status(60.0, 50.0, 50));
        assert_eq!("decoder_or_surface_limited", rate_status(60.0, 60.0, 50));
        assert_eq!("60fps_capable", rate_status(60.0, 60.0, 60));
        assert_eq!("source_supported", rate_status(24.0, 60.0, 24));
    }

    #[test]
    fn the_first_sample_is_a_baseline() {
        let mut state = State::new();
        state.set_playback_active(true);
        let delta = state.sample(input(1_000, 100, 1));
        assert!(delta.baseline);
        assert_eq!(0, delta.elapsed_ms);
        assert_eq!(100, delta.rendered_delta);
        assert_eq!(-1, delta.rendered_per_second);
        assert!(state.initialized);
    }

    #[test]
    fn a_clean_second_is_rate_eligible() {
        let mut state = State::new();
        state.set_playback_active(true);
        let _ = state.sample(input(1_000, 100, 1));
        let delta = state.sample(input(2_000, 160, 2));
        assert!(!delta.baseline);
        assert!(!delta.counter_reset);
        assert!(delta.rate_eligible);
        assert_eq!(1_000, delta.elapsed_ms);
        assert_eq!(60, delta.rendered_delta);
        assert_eq!(60, delta.rendered_per_second);
    }

    #[test]
    fn a_counter_reset_is_reported_not_a_negative_delta() {
        let mut state = State::new();
        state.set_playback_active(true);
        let _ = state.sample(input(1_000, 100, 1));
        let delta = state.sample(input(2_000, 20, 0));
        assert!(delta.counter_reset);
        assert_eq!(20, delta.rendered_delta);
        assert!(!delta.rate_eligible);
        assert_eq!(-1, delta.rendered_per_second);
    }

    #[test]
    fn pausing_invalidates_only_the_rate_window() {
        let mut state = State::new();
        state.set_playback_active(true);
        let _ = state.sample(input(1_000, 100, 1));
        state.set_playback_active(false);
        let delta = state.sample(input(2_000, 160, 2));
        assert!(!delta.rate_eligible);
        assert_eq!(60, delta.rendered_delta);
        state.set_playback_active(true);
        let delta = state.sample(input(3_000, 220, 3));
        assert!(!delta.rate_eligible);
        let delta = state.sample(input(4_000, 280, 4));
        assert!(delta.rate_eligible);
    }

    #[test]
    fn the_json_round_trip_carries_the_state_forward() {
        let mut state = State::new();
        state.set_playback_active(true);
        let first = sample_json(
            r#"{"state":{"initialized":false,"playbackActive":true,"rateWindowInterrupted":true,"sampleAtMs":0,"rendered":0,"dropped":0,"skipped":0,"processingOffsetUs":0,"processingFrames":0},"nowMs":1000,"renderedOutputBuffers":100,"droppedBuffers":1,"skippedOutputBuffers":0,"maxConsecutiveDroppedBuffers":3,"totalProcessingOffsetUs":500,"processingOffsetFrames":2}"#,
        )
        .unwrap();
        assert!(first.contains("\"baseline\":true"));
        let second = sample_json(
            r#"{"state":{"initialized":true,"playbackActive":true,"rateWindowInterrupted":false,"sampleAtMs":1000,"rendered":100,"dropped":1,"skipped":0,"processingOffsetUs":500,"processingFrames":2},"nowMs":2000,"renderedOutputBuffers":160,"droppedBuffers":2,"skippedOutputBuffers":0,"maxConsecutiveDroppedBuffers":3,"totalProcessingOffsetUs":600,"processingOffsetFrames":3}"#,
        )
        .unwrap();
        assert!(second.contains("\"renderedPerSecond\":60"));
        assert!(sample_json("not json").is_err());
    }
}
