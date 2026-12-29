package com.fongmi.android.tv.playback.vod;

import com.github.catvod.rust.RustCore;
import com.google.gson.Gson;

import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Objects;

/**
 * In-place retries left for the playing line before falling back to the next one (user 2026-10-31:
 * retry twice, then switch). A line that then plays for a minute gets its retries back, so rare
 * hiccups in a long film are each retried too.
 */
final class VodRetryBudget {

    static final int RETRIES = 2;
    static final long REFILL_MS = 60_000;
    private static final Gson GSON = new Gson();

    private String request;
    private int used;
    // First READY since the last failure, -1 until then.
    private long readyAt = -1;

    /** Whether this failure of {@code playing} may retry the same line; counts the retry when it may. */
    boolean take(VodPlayRequest playing, long now) {
        return take(playing, now, RETRIES);
    }

    /** As {@link #take(VodPlayRequest, long)}, with at most {@code limit} retries for this kind of failure. */
    boolean take(VodPlayRequest playing, long now, int limit) {
        if (playing == null) return false;
        String key = key(playing);
        RustCore.RetryOutcome outcome = RustCore.retryTake(input(key, now, limit));
        if (outcome != null) {
            request = key;
            used = outcome.used;
            readyAt = outcome.readyAt;
            return outcome.allowed;
        }
        if (!Objects.equals(key, request) || (readyAt >= 0 && now - readyAt >= REFILL_MS)) {
            request = key;
            used = 0;
        }
        readyAt = -1;
        if (used >= limit) return false;
        used++;
        return true;
    }

    /** Retries taken for the request in hand. */
    int used() {
        return used;
    }

    void ready(long now) {
        long first = RustCore.retryReady(readyAt, now);
        if (first >= 0) readyAt = first;
        else if (readyAt < 0) readyAt = now;
    }

    private String input(String key, long now, int limit) {
        Map<String, Object> input = new LinkedHashMap<>();
        input.put("previousKey", request);
        input.put("key", key);
        input.put("used", used);
        input.put("readyAt", readyAt);
        input.put("now", now);
        input.put("limit", limit);
        return GSON.toJson(input);
    }

    private static String key(VodPlayRequest request) {
        return request.getKey() + "\u0000" + request.getFlag() + "\u0000" + request.getId();
    }
}
