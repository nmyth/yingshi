package com.fongmi.android.tv.discovery;

import com.github.catvod.rust.RustCore;

import java.util.Collection;
import java.util.HashSet;
import java.util.Set;

/** Tracks raw pages: a filtered empty page does not mean that the source is exhausted. */
public final class SourcePageCursor {
    private final Set<String> identities = new HashSet<>();
    private int next = 1;
    private boolean exhausted;
    public int next() { return next; }
    public boolean exhausted() { return exhausted; }
    public void accept(Collection<String> rawIds, int pageCount) {
        if (exhausted) return;
        boolean added = false;
        for (String id : rawIds) if (id != null && !id.isEmpty() && identities.add(id)) added = true;
        String rust = RustCore.sourcePageStep(next, exhausted, rawIds.isEmpty(), added, pageCount);
        if (rust != null) {
            int comma = rust.indexOf(',');
            if (comma > 0) {
                try {
                    next = Integer.parseInt(rust.substring(0, comma));
                    exhausted = Integer.parseInt(rust.substring(comma + 1)) == 1;
                    return;
                } catch (NumberFormatException ignored) {
                }
            }
        }
        exhausted = rawIds.isEmpty() || !added || pageCount > 0 && next >= pageCount || next >= 500;
        next++;
    }
    // Failure does not advance: the same raw page must be retried.
}
