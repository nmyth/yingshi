package com.fongmi.android.tv.diagnostics;

import com.github.catvod.rust.RustCore;
import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

/**
 * Computes bounded, privacy-safe deltas for decoder counters.
 *
 * <p>Media3 exposes decoder counters as cumulative values. Keeping the previous
 * sample here makes a short diagnostic window useful without retaining a media
 * item, URL, title or request headers. Counter resets are detected and reported
 * instead of producing misleading negative frame counts.</p>
 */
public final class PlaybackFrameDiagnostics {

    private static final long MIN_RATE_WINDOW_MS = 1000;
    private static final Gson GSON = new Gson();

    static final class State {
        boolean initialized;
        boolean playbackActive;
        boolean rateWindowInterrupted = true;
        long sampleAtMs;
        long rendered;
        long dropped;
        long skipped;
        long processingOffsetUs;
        long processingFrames;
    }

    /**
     * Returns whether a source can be presented at 60 fps on a display. This is
     * deliberately a capability check, not an interpolation claim: a 24/30 fps
     * source remains 24/30 fps even when the panel is 60 Hz or faster.
     */
    public static boolean supports60Fps(float sourceFps, float displayRefreshHz) {
        int rust = RustCore.frameSupports60(sourceFps, displayRefreshHz);
        if (rust >= 0) return rust == 1;
        return isPositiveFinite(sourceFps) && sourceFps >= 59.0f
                && isPositiveFinite(displayRefreshHz) && displayRefreshHz >= 59.0f;
    }

    /**
     * Classifies the first likely limit seen in a diagnostic sample. The
     * rendered rate is a decoder-counter rate, so this method never labels a
     * sample as surface-perfect; Surface/Flinger evidence is still required for
     * a final presentation-rate claim.
     */
    public static String rateStatus(float sourceFps, float displayRefreshHz,
                                    long renderedPerSecond) {
        String rust = RustCore.frameRateStatus(sourceFps, displayRefreshHz, renderedPerSecond);
        if (rust != null) return rust;
        if (!isPositiveFinite(sourceFps)) return "unknown_source";
        if (renderedPerSecond < 0) return "sample_unavailable";
        if (isPositiveFinite(displayRefreshHz) && displayRefreshHz + 1.0f < sourceFps) {
            return "display_limited";
        }
        if (renderedPerSecond >= 0) {
            float tolerance = Math.max(2.0f, sourceFps * 0.05f);
            if (renderedPerSecond + tolerance < sourceFps) return "decoder_or_surface_limited";
        }
        return supports60Fps(sourceFps, displayRefreshHz) ? "60fps_capable" : "source_supported";
    }

    public record Delta(long elapsedMs, long renderedDelta, long droppedDelta, long skippedDelta,
                        long maxConsecutiveDropped, long processingOffsetDeltaUs,
                        long processingFramesDelta, boolean baseline, boolean counterReset,
                        boolean rateEligible, long renderedPerSecond) {
        /**
         * Returns the decoder's observed rendered-frame rate for this sample window.
         * A negative value means that the window is too short, inactive, interrupted
         * by a seek/state change, or contains a counter reset. This is a decoder-counter
         * rate, not a Surface presentation-rate measurement.
         */
        public String toLogString() {
            return "frameBaseline=" + baseline
                    + " frameCounterReset=" + counterReset
                    + " frameRateEligible=" + rateEligible
                    + " frameElapsedMs=" + elapsedMs
                    + " renderedDelta=" + renderedDelta
                    + " renderedPerSec=" + renderedPerSecond()
                    + " droppedDelta=" + droppedDelta
                    + " skippedDelta=" + skippedDelta
                    + " maxConsecutiveDropped=" + maxConsecutiveDropped
                    + " processingFramesDelta=" + processingFramesDelta
                    + " processingOffsetDeltaUs=" + processingOffsetDeltaUs;
        }
    }

    private State state = new State();

    public void reset() {
        state = new State();
    }

    /** State changes invalidate only the rate window; cumulative counter deltas remain intact. */
    public void setPlaybackActive(boolean active) {
        if (state.playbackActive != active) invalidateRateWindow();
        state.playbackActive = active;
    }

    /** Also used for buffered seeks and Surface changes that need not change isPlaying. */
    public void invalidateRateWindow() {
        state.rateWindowInterrupted = true;
    }

    public Delta sample(long nowMs, long renderedOutputBuffers, long droppedBuffers,
                        long skippedOutputBuffers, long maxConsecutiveDroppedBuffers,
                        long totalProcessingOffsetUs, long processingOffsetFrames) {
        JsonObject input = new JsonObject();
        input.add("state", GSON.toJsonTree(state));
        input.addProperty("nowMs", nowMs);
        input.addProperty("renderedOutputBuffers", renderedOutputBuffers);
        input.addProperty("droppedBuffers", droppedBuffers);
        input.addProperty("skippedOutputBuffers", skippedOutputBuffers);
        input.addProperty("maxConsecutiveDroppedBuffers", maxConsecutiveDroppedBuffers);
        input.addProperty("totalProcessingOffsetUs", totalProcessingOffsetUs);
        input.addProperty("processingOffsetFrames", processingOffsetFrames);
        String rust = RustCore.frameSample(input.toString());
        if (rust != null) {
            try {
                JsonObject result = JsonParser.parseString(rust).getAsJsonObject();
                JsonObject advanced = result.getAsJsonObject("state");
                JsonObject delta = result.getAsJsonObject("delta");
                if (advanced != null && delta != null) {
                    state = GSON.fromJson(advanced, State.class);
                    return new Delta(delta.get("elapsedMs").getAsLong(),
                            delta.get("renderedDelta").getAsLong(),
                            delta.get("droppedDelta").getAsLong(),
                            delta.get("skippedDelta").getAsLong(),
                            delta.get("maxConsecutiveDropped").getAsLong(),
                            delta.get("processingOffsetDeltaUs").getAsLong(),
                            delta.get("processingFramesDelta").getAsLong(),
                            delta.get("baseline").getAsBoolean(),
                            delta.get("counterReset").getAsBoolean(),
                            delta.get("rateEligible").getAsBoolean(),
                            delta.get("renderedPerSecond").getAsLong());
                }
            } catch (RuntimeException ignored) {
            }
        }
        long currentRendered = nonNegative(renderedOutputBuffers);
        long currentDropped = nonNegative(droppedBuffers);
        long currentSkipped = nonNegative(skippedOutputBuffers);
        long currentProcessingFrames = nonNegative(processingOffsetFrames);
        long currentMaxConsecutiveDropped = nonNegative(maxConsecutiveDroppedBuffers);
        long currentOffset = totalProcessingOffsetUs;
        long currentAtMs = nonNegative(nowMs);

        if (!state.initialized) {
            state.initialized = true;
            state.rateWindowInterrupted = !state.playbackActive;
            state.sampleAtMs = currentAtMs;
            state.rendered = currentRendered;
            state.dropped = currentDropped;
            state.skipped = currentSkipped;
            state.processingOffsetUs = currentOffset;
            state.processingFrames = currentProcessingFrames;
            return new Delta(0, currentRendered, currentDropped, currentSkipped,
                    currentMaxConsecutiveDropped, currentOffset, currentProcessingFrames,
                    true, false, false, -1);
        }

        long elapsed = Math.max(0, currentAtMs - state.sampleAtMs);
        // DecoderCounters can be reset when a renderer is recreated. Do not turn
        // that reset into a negative delta; expose the new values as this sample.
        boolean counterReset = currentRendered < state.rendered
                || currentDropped < state.dropped
                || currentSkipped < state.skipped
                || currentProcessingFrames < state.processingFrames;
        long renderedDelta = counterReset ? currentRendered : currentRendered - state.rendered;
        long droppedDelta = counterReset ? currentDropped : currentDropped - state.dropped;
        long skippedDelta = counterReset ? currentSkipped : currentSkipped - state.skipped;
        long processingFramesDelta = counterReset
                ? currentProcessingFrames : currentProcessingFrames - state.processingFrames;
        long offsetDelta = counterReset ? currentOffset : currentOffset - state.processingOffsetUs;
        boolean rateEligible = state.playbackActive && !state.rateWindowInterrupted && !counterReset
                && elapsed >= MIN_RATE_WINDOW_MS;

        state.sampleAtMs = currentAtMs;
        state.rateWindowInterrupted = !state.playbackActive;
        state.rendered = currentRendered;
        state.dropped = currentDropped;
        state.skipped = currentSkipped;
        state.processingOffsetUs = currentOffset;
        state.processingFrames = currentProcessingFrames;
        return new Delta(elapsed, renderedDelta, droppedDelta, skippedDelta,
                currentMaxConsecutiveDropped, offsetDelta, processingFramesDelta,
                false, counterReset, rateEligible,
                renderedPerSecond(rateEligible, elapsed, renderedDelta));
    }

    private static long renderedPerSecond(boolean rateEligible, long elapsedMs, long renderedDelta) {
        if (!rateEligible || elapsedMs < MIN_RATE_WINDOW_MS) return -1;
        if (renderedDelta <= 0) return 0;
        if (renderedDelta > Long.MAX_VALUE / 1000) return Long.MAX_VALUE;
        return (renderedDelta * 1000) / elapsedMs;
    }

    private static long nonNegative(long value) {
        return Math.max(0, value);
    }

    private static boolean isPositiveFinite(float value) {
        return Float.isFinite(value) && value > 0;
    }
}
