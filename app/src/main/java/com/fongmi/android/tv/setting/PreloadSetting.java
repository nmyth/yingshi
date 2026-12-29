package com.fongmi.android.tv.setting;

import com.fongmi.android.tv.R;
import com.fongmi.android.tv.utils.ResUtil;
import com.github.catvod.rust.RustCore;
import com.github.catvod.utils.Prefers;

public class PreloadSetting {

    public static final int MIN_THREADS = 1;
    public static final int MAX_THREADS = 10;
    public static final int MIN_SIZE_MB = 128;
    public static final int MAX_SIZE_MB = 4096;
    public static final int STEP_SIZE_MB = 128;
    public static final int MIN_TIME_SECONDS = 20;
    public static final int MAX_TIME_SECONDS = 120;
    public static final int STEP_TIME_SECONDS = 10;

    public static boolean isEnabled() {
        return Prefers.getBoolean("preload");
    }

    /**
     * Short dramas are commonly only a few minutes long. Keep their next-episode
     * preload useful on a fresh install, while respecting an explicit user choice.
     */
    public static boolean isEnabledForShortDrama() {
        return isEnabled() || !Prefers.getPrefers().contains("preload");
    }

    public static String getEnabledText() {
        return PlayerSetting.isExo() && !Prefers.getPrefers().contains("preload")
                ? ResUtil.getString(R.string.player_preload_short_drama_auto) : Setting.getSwitch(isEnabled());
    }

    public static String getNextEpisodeText() {
        return PlayerSetting.isExo() && !Prefers.getPrefers().contains("preload_next_episode")
                ? ResUtil.getString(R.string.player_preload_short_drama_auto) : Setting.getSwitch(isNextEpisodeEnabled());
    }

    public static void putEnabled(boolean preload) {
        Prefers.put("preload", preload);
    }

    public static boolean isNextEpisodeEnabled() {
        return Prefers.getBoolean("preload_next_episode");
    }

    public static boolean isNextEpisodeEnabledForShortDrama() {
        return isNextEpisodeEnabled() || !Prefers.getPrefers().contains("preload_next_episode");
    }

    public static void putNextEpisodeEnabled(boolean enabled) {
        Prefers.put("preload_next_episode", enabled);
    }

    public static int getThreads() {
        int raw = Prefers.getInt("preload_threads", MIN_THREADS);
        int rust = RustCore.preloadThreads(raw);
        return rust >= 0 ? rust : Math.clamp(raw, MIN_THREADS, MAX_THREADS);
    }

    public static void putThreads(int threads) {
        int rust = RustCore.preloadThreads(threads);
        Prefers.put("preload_threads", rust >= 0 ? rust : Math.clamp(threads, MIN_THREADS, MAX_THREADS));
    }

    public static int getSizeMb() {
        int input = Prefers.getInt("preload_size", MIN_SIZE_MB);
        int rust = RustCore.preloadSizeMb(input);
        if (rust >= 0) return rust;
        int size = Math.clamp(Prefers.getInt("preload_size", MIN_SIZE_MB), MIN_SIZE_MB, MAX_SIZE_MB);
        return Math.clamp(MIN_SIZE_MB + (long) Math.round((float) (size - MIN_SIZE_MB) / STEP_SIZE_MB) * STEP_SIZE_MB, MIN_SIZE_MB, MAX_SIZE_MB);
    }

    public static void putSizeMb(int size) {
        int rust = RustCore.preloadBoundedSizeMb(size);
        Prefers.put("preload_size", rust >= 0 ? rust : Math.clamp(size, MIN_SIZE_MB, MAX_SIZE_MB));
    }

    public static long getSizeBytes() {
        int raw = Prefers.getInt("preload_size", MIN_SIZE_MB);
        long rust = RustCore.preloadSizeBytes(raw);
        return rust >= 0 ? rust : getSizeMb() * 1024L * 1024L;
    }

    public static int getTimeSeconds() {
        int input = Prefers.getInt("preload_time", MAX_TIME_SECONDS);
        int rust = RustCore.preloadTimeSeconds(input);
        if (rust >= 0) return rust;
        int seconds = Math.clamp(Prefers.getInt("preload_time", MAX_TIME_SECONDS), MIN_TIME_SECONDS, MAX_TIME_SECONDS);
        return Math.clamp(MIN_TIME_SECONDS + (long) Math.round((float) (seconds - MIN_TIME_SECONDS) / STEP_TIME_SECONDS) * STEP_TIME_SECONDS, MIN_TIME_SECONDS, MAX_TIME_SECONDS);
    }

    public static void putTimeSeconds(int seconds) {
        int rust = RustCore.preloadBoundedTimeSeconds(seconds);
        Prefers.put("preload_time", rust >= 0 ? rust : Math.clamp(seconds, MIN_TIME_SECONDS, MAX_TIME_SECONDS));
    }

    public static long getDurationMs() {
        int raw = Prefers.getInt("preload_time", MAX_TIME_SECONDS);
        long rust = RustCore.preloadDurationMs(raw);
        return rust >= 0 ? rust : getTimeSeconds() * 1000L;
    }
}
