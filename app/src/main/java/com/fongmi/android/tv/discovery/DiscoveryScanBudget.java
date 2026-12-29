package com.fongmi.android.tv.discovery;

import com.github.catvod.rust.RustCore;

/** Pauses automatic paging after consecutive rounds without new visible cards. */
public final class DiscoveryScanBudget {
    private static final int MAX_EMPTY_ROUNDS = 3;
    private int emptyRounds;
    private boolean paused;

    public void reset() { emptyRounds = 0; paused = false; }

    public void accept(int before, int after, boolean more) {
        String rust = RustCore.discoveryScanStep(emptyRounds, before, after, more);
        if (rust != null) {
            int comma = rust.indexOf(',');
            if (comma > 0) {
                try {
                    emptyRounds = Integer.parseInt(rust.substring(0, comma));
                    paused = Integer.parseInt(rust.substring(comma + 1)) == 1;
                    return;
                } catch (NumberFormatException ignored) {
                }
            }
        }
        emptyRounds = more && after <= before ? emptyRounds + 1 : 0;
        paused = more && emptyRounds >= MAX_EMPTY_ROUNDS;
    }

    public boolean paused() { return paused; }
}
