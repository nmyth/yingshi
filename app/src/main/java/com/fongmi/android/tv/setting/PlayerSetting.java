package com.fongmi.android.tv.setting;

import com.github.catvod.rust.RustCore;
import com.github.catvod.utils.Prefers;

public class PlayerSetting {

    public static boolean isHighestQualityPreferred() {
        return Prefers.getBoolean("ysc_highest_quality", true);
    }

    public static void putHighestQualityPreferred(boolean preferred) {
        Prefers.put("ysc_highest_quality", preferred);
    }

    public static final int ENGINE_EXO = 0;
    public static final int ENGINE_MPV = 1;
    public static final int RENDER_SURFACE = 0;
    public static final int RENDER_TEXTURE = 1;
    public static final int MIN_SCALE = 0;
    public static final int MAX_SCALE = 4;
    private static final int MIN_SIZE = 0;
    private static final int MAX_SIZE = 3;
    private static final int MIN_BUFFER = 1;
    private static final int MAX_BUFFER = 10;
    private static final int MIN_BACKGROUND = 0;
    private static final int MAX_BACKGROUND = 2;

    public static int getEngine() {
        // Exo/Media3 is the evidence-backed default: on the LDPlayer HEVC
        // matrix it reached the first frame faster, used less memory, and
        // completed without decoder/output errors.  A saved preference remains
        // authoritative, so users can still select MPV for compatibility.
        return clampEngine(Prefers.getInt("player_engine", ENGINE_EXO));
    }

    public static void putEngine(int engine) {
        Prefers.put("player_engine", clampEngine(engine));
        if (isExo() && DecodeSetting.isTunnel()) putRender(RENDER_SURFACE);
    }

    public static boolean isExo() {
        return getEngine() == ENGINE_EXO;
    }

    public static boolean isMpv() {
        return getEngine() == ENGINE_MPV;
    }

    public static boolean isDebug() {
        return Prefers.getBoolean("player_debug");
    }

    public static void putDebug(boolean debug) {
        Prefers.put("player_debug", debug);
    }

    public static boolean isMpvGpuNext() {
        return Prefers.getBoolean("mpv_gpu_next");
    }

    public static void putMpvGpuNext(boolean gpuNext) {
        Prefers.put("mpv_gpu_next", gpuNext);
    }

    // Highlight markers on the seek bar; off by default until the feature is confirmed on devices.
    public static boolean isChapterMarker() {
        return Prefers.getBoolean("chapter_marker", false);
    }

    public static void putChapterMarker(boolean marker) {
        Prefers.put("chapter_marker", marker);
    }

    public static boolean isMpvVulkan() {
        return Prefers.getBoolean("mpv_vulkan");
    }

    public static void putMpvVulkan(boolean vulkan) {
        Prefers.put("mpv_vulkan", vulkan);
    }

    public static int getRender() {
        return clampRender(Prefers.getInt("render", RENDER_SURFACE));
    }

    public static void putRender(int render) {
        Prefers.put("render", clampRender(render));
        if (isExo() && DecodeSetting.isTunnel() && getRender() == RENDER_TEXTURE) DecodeSetting.putTunnel(false);
    }

    public static int getSize() {
        return clampSize(Prefers.getInt("size", 2));
    }

    public static void putSize(int size) {
        Prefers.put("size", clampSize(size));
    }

    public static int getScale() {
        return clampScale(Prefers.getInt("scale"));
    }

    public static void putScale(int scale) {
        Prefers.put("scale", clampScale(scale));
    }

    public static int getBackground() {
        return clampBackground(Prefers.getInt("background", 2));
    }

    public static void putBackground(int background) {
        Prefers.put("background", clampBackground(background));
    }

    public static boolean isBackgroundOff() {
        return getBackground() == 0;
    }

    public static boolean isBackgroundOn() {
        return getBackground() == 1 || getBackground() == 2;
    }

    public static boolean isBackgroundPiP() {
        return getBackground() == 2;
    }

    public static int getBuffer() {
        return clampBuffer(Prefers.getInt("buffer"));
    }

    public static void putBuffer(int buffer) {
        Prefers.put("buffer", clampBuffer(buffer));
    }

    private static int clampEngine(int value) {
        int rust = RustCore.playerEngine(value);
        return rust == Integer.MIN_VALUE ? Math.clamp(value, ENGINE_EXO, ENGINE_MPV) : rust;
    }

    private static int clampRender(int value) {
        int rust = RustCore.playerRender(value);
        return rust == Integer.MIN_VALUE ? Math.clamp(value, RENDER_SURFACE, RENDER_TEXTURE) : rust;
    }

    private static int clampSize(int value) {
        int rust = RustCore.playerSize(value);
        return rust == Integer.MIN_VALUE ? Math.clamp(value, MIN_SIZE, MAX_SIZE) : rust;
    }

    private static int clampScale(int value) {
        int rust = RustCore.playerScale(value);
        return rust == Integer.MIN_VALUE ? Math.clamp(value, MIN_SCALE, MAX_SCALE) : rust;
    }

    private static int clampBackground(int value) {
        int rust = RustCore.playerBackground(value);
        return rust == Integer.MIN_VALUE ? Math.clamp(value, MIN_BACKGROUND, MAX_BACKGROUND) : rust;
    }

    private static int clampBuffer(int value) {
        int rust = RustCore.playerBuffer(value);
        return rust == Integer.MIN_VALUE ? Math.clamp(value, MIN_BUFFER, MAX_BUFFER) : rust;
    }
}
