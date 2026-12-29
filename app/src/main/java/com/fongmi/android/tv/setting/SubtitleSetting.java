package com.fongmi.android.tv.setting;

import android.content.Context;
import android.graphics.Color;
import android.text.TextUtils;
import android.view.accessibility.CaptioningManager;

import androidx.annotation.Nullable;
import androidx.media3.ui.CaptionStyleCompat;
import androidx.media3.ui.SubtitleView;

import com.fongmi.android.tv.api.config.VodConfig;
import com.github.catvod.rust.RustCore;
import com.github.catvod.utils.Prefers;

public class SubtitleSetting {

    public static final int STYLE_SOURCE_ORIGINAL = 0;
    public static final int STYLE_SOURCE_SYSTEM = 1;
    public static final int STYLE_SOURCE_CUSTOM = 2;
    public static final int SECONDARY_SUBTITLE_OFF = -2;
    public static final int SECONDARY_SUBTITLE_AUTO = -1;
    public static final float MIN_SCALE = 0.5f;
    public static final float MAX_SCALE = 2.0f;
    public static final float MIN_POSITION = -20.0f;
    public static final float MAX_POSITION = 30.0f;
    public static final float MIN_OPACITY = 0.0f;
    public static final float MAX_OPACITY = 1.0f;
    public static final float MIN_EDGE_WIDTH = 0.0f;
    public static final float MAX_EDGE_WIDTH = 6.0f;
    public static final float MIN_SHADOW = 0.0f;
    public static final float MAX_SHADOW = 8.0f;
    public static final float MIN_SECONDARY_POSITION = 0.0f;
    public static final float MAX_SECONDARY_POSITION = 150.0f;
    public static final int SUBTITLE_COLOR_WHITE = Color.WHITE;
    public static final int SUBTITLE_COLOR_YELLOW = 0xFFFFFF00;
    public static final int SUBTITLE_COLOR_CYAN = 0xFF00E5FF;
    public static final int SUBTITLE_COLOR_GREEN = 0xFF76FF03;
    public static final int SUBTITLE_COLOR_ORANGE = 0xFFFF9800;
    public static final int SUBTITLE_COLOR_PINK = 0xFFFF80AB;
    public static final int SUBTITLE_COLOR_RED = 0xFFFF5252;
    public static final int SUBTITLE_COLOR_BLUE = 0xFF64B5F6;
    public static final int SUBTITLE_COLOR_GRAY = 0xFFBDBDBD;
    public static final int SUBTITLE_COLOR_BLACK = Color.BLACK;
    public static final int SUBTITLE_BACKGROUND_DIM = 0x66000000;
    public static final int SUBTITLE_BACKGROUND_BLACK = 0xCC000000;
    public static final int SUBTITLE_BACKGROUND_GRAY = 0xCC202020;
    private static final int DEFAULT_TEXT_COLOR = SUBTITLE_COLOR_WHITE;
    private static final int DEFAULT_BACKGROUND_COLOR = Color.TRANSPARENT;
    private static final int DEFAULT_EDGE_TYPE = CaptionStyleCompat.EDGE_TYPE_OUTLINE;
    private static final int DEFAULT_EDGE_COLOR = SUBTITLE_COLOR_BLACK;
    private static final float DEFAULT_SCALE = 1.0f;
    private static final float DEFAULT_POSITION = 0.0f;
    private static final float DEFAULT_TEXT_OPACITY = 1.0f;
    private static final float DEFAULT_EDGE_OPACITY = 1.0f;
    private static final float DEFAULT_BACKGROUND_OPACITY = 1.0f;
    private static final float DEFAULT_EDGE_WIDTH = CaptionStyleCompat.DEFAULT_EDGE_WIDTH;
    private static final float DEFAULT_SHADOW = CaptionStyleCompat.DEFAULT_SHADOW_OFFSET;
    private static final int DEFAULT_SECONDARY_TRACK = SECONDARY_SUBTITLE_OFF;
    private static final float DEFAULT_SECONDARY_POSITION = 10.0f;

    public static String getSearchToken() {
        return Prefers.getString("subtitle_search_token", "");
    }

    public static String getEffectiveToken() {
        String userToken = getSearchToken();
        if (!TextUtils.isEmpty(userToken)) return userToken;
        return VodConfig.get().getConfig().getAssrt();
    }

    public static void putSearchToken(String token) {
        Prefers.put("subtitle_search_token", token);
    }

    public static int getStyleSource() {
        int legacy = Prefers.getBoolean("caption") ? STYLE_SOURCE_SYSTEM : STYLE_SOURCE_ORIGINAL;
        int raw = Prefers.getInt("subtitle_style_source", legacy);
        int rust = RustCore.subtitleStyleSource(raw);
        return rust >= 0 ? rust : Math.clamp(raw, STYLE_SOURCE_ORIGINAL, STYLE_SOURCE_CUSTOM);
    }

    public static void putStyleSource(int source) {
        int rust = RustCore.subtitleStyleSource(source);
        Prefers.put("subtitle_style_source", rust >= 0 ? rust : Math.clamp(source, STYLE_SOURCE_ORIGINAL, STYLE_SOURCE_CUSTOM));
    }

    public static boolean isSystemStyle() {
        return getStyleSource() == STYLE_SOURCE_SYSTEM;
    }

    public static boolean isCustomStyle() {
        return getStyleSource() == STYLE_SOURCE_CUSTOM;
    }

    public static float getScale() {
        float textSize = Prefers.getFloat("subtitle_text_size");
        float legacy = textSize == 0 ? DEFAULT_SCALE : textSize / SubtitleView.DEFAULT_TEXT_SIZE_FRACTION;
        float raw = Prefers.getFloat("subtitle_scale", legacy);
        float rust = RustCore.subtitleScale(raw);
        return !Float.isNaN(rust) ? rust : Math.clamp(raw, MIN_SCALE, MAX_SCALE);
    }

    public static float getScale(Context context) {
        float scale = getScale();
        if (scale == DEFAULT_SCALE) scale *= getSystemCaptionFontScale(context);
        return scale;
    }

    private static float getSystemCaptionFontScale(Context context) {
        if (!isSystemStyle()) return 1.0f;
        CaptioningManager manager = (CaptioningManager) context.getSystemService(Context.CAPTIONING_SERVICE);
        return manager == null ? 1.0f : manager.getFontScale();
    }

    public static void putScale(float value) {
        float rust = RustCore.subtitleScale(value);
        Prefers.put("subtitle_scale", !Float.isNaN(rust) ? rust : Math.clamp(value, MIN_SCALE, MAX_SCALE));
    }

    public static float getPosition() {
        float raw = Prefers.getFloat("subtitle_position", DEFAULT_POSITION);
        float rust = RustCore.subtitlePosition(raw);
        if (!Float.isNaN(rust)) return rust;
        float value = raw;
        if (value != 0 && Math.abs(value) < 0.5f) value *= 100.0f;
        return Math.clamp(value, MIN_POSITION, MAX_POSITION);
    }

    public static void putPosition(float value) {
        Prefers.put("subtitle_position", clampPosition(value));
    }

    public static int getTextBaseColor() {
        return Prefers.getInt("subtitle_foreground_color", DEFAULT_TEXT_COLOR);
    }

    public static void putTextColor(int color) {
        Prefers.put("subtitle_foreground_color", color);
    }

    public static int getTextColor() {
        return applyOpacity(getTextBaseColor(), getTextOpacity());
    }

    public static float getTextOpacity() {
        return getOpacity("subtitle_foreground_opacity", DEFAULT_TEXT_OPACITY);
    }

    public static void putTextOpacity(float opacity) {
        Prefers.put("subtitle_foreground_opacity", clampOpacity(opacity));
    }

    public static int getBackgroundBaseColor() {
        return Prefers.getInt("subtitle_background_color", DEFAULT_BACKGROUND_COLOR);
    }

    public static void putBackgroundColor(int color) {
        Prefers.put("subtitle_background_color", color);
    }

    public static int getBackgroundColor() {
        return applyOpacity(getBackgroundBaseColor(), getBackgroundOpacity());
    }

    public static float getBackgroundOpacity() {
        return getOpacity("subtitle_background_opacity", DEFAULT_BACKGROUND_OPACITY);
    }

    public static void putBackgroundOpacity(float opacity) {
        Prefers.put("subtitle_background_opacity", clampOpacity(opacity));
    }

    public static int getEdgeType() {
        return clampEdgeType(Prefers.getInt("subtitle_edge_type", DEFAULT_EDGE_TYPE));
    }

    public static void putEdgeType(int edgeType) {
        Prefers.put("subtitle_edge_type", clampEdgeType(edgeType));
    }

    public static int getEdgeBaseColor() {
        return Prefers.getInt("subtitle_edge_color", DEFAULT_EDGE_COLOR);
    }

    public static void putEdgeColor(int color) {
        Prefers.put("subtitle_edge_color", color);
    }

    public static int getEdgeColor() {
        return applyOpacity(getEdgeBaseColor(), getEdgeOpacity());
    }

    public static float getEdgeOpacity() {
        return getOpacity("subtitle_edge_opacity", DEFAULT_EDGE_OPACITY);
    }

    public static void putEdgeOpacity(float opacity) {
        Prefers.put("subtitle_edge_opacity", clampOpacity(opacity));
    }

    public static float getEdgeWidth() {
        float raw = Prefers.getFloat("subtitle_edge_width", DEFAULT_EDGE_WIDTH);
        float rust = RustCore.subtitleEdgeWidth(raw);
        return !Float.isNaN(rust) ? rust : Math.clamp(raw, MIN_EDGE_WIDTH, MAX_EDGE_WIDTH);
    }

    public static void putEdgeWidth(float value) {
        float rust = RustCore.subtitleEdgeWidth(value);
        Prefers.put("subtitle_edge_width", !Float.isNaN(rust) ? rust : Math.clamp(value, MIN_EDGE_WIDTH, MAX_EDGE_WIDTH));
    }

    public static float getShadow() {
        float raw = Prefers.getFloat("subtitle_shadow", DEFAULT_SHADOW);
        float rust = RustCore.subtitleShadow(raw);
        return !Float.isNaN(rust) ? rust : Math.clamp(raw, MIN_SHADOW, MAX_SHADOW);
    }

    public static void putShadow(float value) {
        float rust = RustCore.subtitleShadow(value);
        Prefers.put("subtitle_shadow", !Float.isNaN(rust) ? rust : Math.clamp(value, MIN_SHADOW, MAX_SHADOW));
    }

    public static int getSecondaryTrackId() {
        return clampSecondaryTrackId(Prefers.getInt("subtitle_secondary_track", DEFAULT_SECONDARY_TRACK));
    }

    public static void putSecondaryTrackId(int trackId) {
        Prefers.put("subtitle_secondary_track", clampSecondaryTrackId(trackId));
    }

    public static float getSecondaryPosition() {
        float raw = Prefers.getFloat("subtitle_secondary_position", DEFAULT_SECONDARY_POSITION);
        float rust = RustCore.subtitleSecondaryPosition(raw);
        return !Float.isNaN(rust) ? rust : Math.clamp(raw, MIN_SECONDARY_POSITION, MAX_SECONDARY_POSITION);
    }

    public static void putSecondaryPosition(float value) {
        float rust = RustCore.subtitleSecondaryPosition(value);
        Prefers.put("subtitle_secondary_position", !Float.isNaN(rust) ? rust : Math.clamp(value, MIN_SECONDARY_POSITION, MAX_SECONDARY_POSITION));
    }

    private static int clampSecondaryTrackId(int trackId) {
        int rust = RustCore.subtitleSecondaryTrack(trackId);
        if (rust != Integer.MIN_VALUE) return rust;
        return Math.max(trackId, SECONDARY_SUBTITLE_OFF);
    }

    private static float clampPosition(float value) {
        float rust = RustCore.subtitleBoundedPosition(value);
        return !Float.isNaN(rust) ? rust : Math.clamp(value, MIN_POSITION, MAX_POSITION);
    }

    private static int clampEdgeType(int value) {
        int rust = RustCore.subtitleEdgeType(value);
        if (rust != Integer.MIN_VALUE) return rust;
        return Math.clamp(value, CaptionStyleCompat.EDGE_TYPE_NONE, CaptionStyleCompat.EDGE_TYPE_DROP_SHADOW);
    }

    private static float getOpacity(String key, float defaultValue) {
        return clampOpacity(Prefers.getFloat(key, defaultValue));
    }

    private static float clampOpacity(float opacity) {
        float rust = RustCore.subtitleOpacity(opacity);
        return !Float.isNaN(rust) ? rust : Math.clamp(opacity, MIN_OPACITY, MAX_OPACITY);
    }

    private static int applyOpacity(int color, float opacity) {
        return Color.argb(Math.round(Color.alpha(color) * clampOpacity(opacity)), Color.red(color), Color.green(color), Color.blue(color));
    }

    public static boolean isStyleForced() {
        return getStyleSource() != STYLE_SOURCE_ORIGINAL;
    }

    public static boolean isScaleForced() {
        return getScale() != DEFAULT_SCALE;
    }

    public static boolean isScaleApplied() {
        return isSystemStyle() || isScaleForced();
    }

    public static boolean isPositionSet() {
        return getPosition() != DEFAULT_POSITION;
    }

    public static CaptionStyleCompat getStyle(Context context) {
        CaptioningManager manager = (CaptioningManager) context.getSystemService(Context.CAPTIONING_SERVICE);
        if (getStyleSource() == STYLE_SOURCE_ORIGINAL) return CaptionStyleCompat.DEFAULT;
        if (isSystemStyle()) return manager == null ? CaptionStyleCompat.DEFAULT : CaptionStyleCompat.createFromCaptionStyle(manager.getUserStyle());
        return new CaptionStyleCompat(getTextColor(), getBackgroundColor(), Color.TRANSPARENT, getEdgeType(), getEdgeColor(), null, getEdgeWidth(), getShadow());
    }

    public static void applyStyle(Context context, @Nullable SubtitleView subtitleView) {
        if (subtitleView == null) return;
        subtitleView.reset();
        subtitleView.setStyle(getStyle(context));
        subtitleView.setApplyEmbeddedStyles(!isStyleForced());
        subtitleView.setApplyEmbeddedFontSizes(true);
        if (isScaleApplied()) subtitleView.setTextSizeScale(getScale(context));
        if (isPositionSet()) subtitleView.setBottomPosition(getPosition() / 100.0f);
    }

    public static void resetAdjust() {
        Prefers.put("subtitle_scale", DEFAULT_SCALE);
        Prefers.put("subtitle_position", DEFAULT_POSITION);
    }

    public static void resetStyle() {
        Prefers.put("subtitle_style_source", STYLE_SOURCE_ORIGINAL);
        Prefers.put("subtitle_foreground_color", DEFAULT_TEXT_COLOR);
        Prefers.put("subtitle_background_color", DEFAULT_BACKGROUND_COLOR);
        Prefers.put("subtitle_edge_type", DEFAULT_EDGE_TYPE);
        Prefers.put("subtitle_edge_color", DEFAULT_EDGE_COLOR);
        Prefers.put("subtitle_foreground_opacity", DEFAULT_TEXT_OPACITY);
        Prefers.put("subtitle_background_opacity", DEFAULT_BACKGROUND_OPACITY);
        Prefers.put("subtitle_edge_opacity", DEFAULT_EDGE_OPACITY);
        Prefers.put("subtitle_edge_width", DEFAULT_EDGE_WIDTH);
        Prefers.put("subtitle_shadow", DEFAULT_SHADOW);
    }

    public static void resetAdvanced() {
        Prefers.put("subtitle_secondary_track", DEFAULT_SECONDARY_TRACK);
        Prefers.put("subtitle_secondary_position", DEFAULT_SECONDARY_POSITION);
    }

    public static void reset() {
        resetAdjust();
        resetStyle();
        resetAdvanced();
    }
}
