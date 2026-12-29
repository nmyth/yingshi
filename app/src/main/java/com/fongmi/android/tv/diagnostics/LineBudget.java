package com.fongmi.android.tv.diagnostics;

import com.github.catvod.rust.RustCore;

/**
 * At most so many lines of one kind per window. A search over an aggregate configuration wrote one
 * source_search_failed line per failing source, 7930 of a 20559-line log (Xiaomi TV, 2026-11-23); the
 * totals are in search_round, and the first lines of each minute still name sources.
 */
public final class LineBudget {

    private final int lines;
    private final long windowMs;
    private long windowStart = Long.MIN_VALUE;
    private int used;

    public LineBudget(int lines, long windowMs) {
        this.lines = lines;
        this.windowMs = windowMs;
    }

    public synchronized boolean take(long now) {
        String rust = RustCore.lineBudgetTake(lines, windowMs, windowStart, used, now);
        if (rust != null) {
            String[] parts = rust.split(" ");
            if (parts.length == 3) {
                try {
                    boolean allowed = "1".equals(parts[0]);
                    windowStart = Long.parseLong(parts[1]);
                    used = Integer.parseInt(parts[2]);
                    return allowed;
                } catch (NumberFormatException ignored) {
                }
            }
        }
        if (windowStart == Long.MIN_VALUE || now - windowStart >= windowMs || now < windowStart) {
            windowStart = now;
            used = 0;
        }
        return used++ < lines;
    }
}
