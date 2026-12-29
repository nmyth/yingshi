package com.fongmi.android.tv.player.effect.audio;

import com.github.catvod.rust.RustCore;

public final class AudioChannelMode {

    public static final int AUTO = 0;
    public static final int STEREO = 1;
    public static final int MONO = 2;
    public static final int REVERSE = 3;

    public static int clamp(int mode) {
        int rust = RustCore.audioChannelMode(mode);
        if (rust != Integer.MIN_VALUE) return rust;
        return Math.clamp(mode, AUTO, REVERSE);
    }

    public static boolean isAuto(int mode) {
        int rust = RustCore.audioChannelIsAuto(mode);
        if (rust >= 0) return rust == 1;
        return Math.clamp(mode, AUTO, REVERSE) == AUTO;
    }

    public static boolean canBalance(int mode) {
        int rust = RustCore.audioChannelCanBalance(mode);
        if (rust >= 0) return rust == 1;
        return Math.clamp(mode, AUTO, REVERSE) != MONO;
    }

    public static boolean isAvailable(int channelCount) {
        int rust = RustCore.audioChannelAvailableCount(channelCount);
        if (rust >= 0) return rust == 1;
        return channelCount >= 2 && channelCount <= 8;
    }

    public static boolean isAvailable(int mode, int channelCount) {
        int rust = RustCore.audioChannelAvailable(mode, channelCount);
        if (rust >= 0) return rust == 1;
        return isAvailableJava(mode, channelCount);
    }

    public static int resolve(int mode, int channelCount) {
        int rust = RustCore.audioChannelResolve(mode, channelCount);
        if (rust != Integer.MIN_VALUE) return rust;
        int resolved = Math.clamp(mode, AUTO, REVERSE);
        return isAvailableJava(resolved, channelCount) ? resolved : AUTO;
    }

    public static boolean canClip(int mode, int channelCount) {
        int rust = RustCore.audioChannelCanClip(mode, channelCount);
        if (rust >= 0) return rust == 1;
        int resolved = Math.clamp(mode, AUTO, REVERSE);
        if (!isAvailableJava(resolved, channelCount)) return false;
        return switch (resolved) {
            case MONO -> channelCount > 1;
            case STEREO, REVERSE -> channelCount > 2;
            default -> false;
        };
    }

    private static boolean isAvailableJava(int mode, int channelCount) {
        if (channelCount < 2 || channelCount > 8) return false;
        return switch (Math.clamp(mode, AUTO, REVERSE)) {
            case STEREO -> channelCount > 2;
            case AUTO, MONO, REVERSE -> true;
            default -> false;
        };
    }
}
