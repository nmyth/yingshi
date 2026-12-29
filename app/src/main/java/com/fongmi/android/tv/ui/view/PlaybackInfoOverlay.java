package com.fongmi.android.tv.ui.view;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.text.TextPaint;
import android.text.style.ReplacementSpan;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;

import androidx.annotation.Nullable;

import com.fongmi.android.tv.player.hdr.HdrInfo;

import java.util.Locale;

/**
 * The short startup badge. It is attached to the video container, positioned over the actual
 * picture rectangle, never takes focus and never takes a touch.
 */
public final class PlaybackInfoOverlay extends LinearLayout {

    private static final long SHOW_MS = 3_500;
    private static final long ASPECT_SHOW_MS = 2_500;

    private final TextView videoLine;
    private final TextView detailLine;
    private final TextView audioLine;
    private final Runnable hide = this::fadeOut;
    @Nullable
    private HdrInfo info;
    @Nullable
    private String aspect;

    public PlaybackInfoOverlay(Context context) {
        super(context);
        setOrientation(VERTICAL);
        setGravity(Gravity.START);
        setPadding(dp(10), dp(7), dp(10), dp(7));
        setBackground(background());
        setClickable(false);
        setFocusable(false);
        setFocusableInTouchMode(false);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        setElevation(dp(8));
        videoLine = line();
        audioLine = line();
        detailLine = line();
        addView(videoLine);
        LayoutParams params = new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(2);
        addView(detailLine, params);
        params = new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(2);
        addView(audioLine, params);
        setVisibility(GONE);
    }

    public void show(HdrInfo info) {
        this.info = info;
        render();
        removeCallbacks(hide);
        setVisibility(VISIBLE);
        setAlpha(0f);
        animate().cancel();
        animate().alpha(1f).setDuration(160).start();
        postDelayed(hide, SHOW_MS);
    }

    /** Called from the background black-bar pass; the result never delays the first frame. */
    public void setAspect(@Nullable String aspect) {
        if (aspect == null || aspect.isBlank() || aspect.equals(this.aspect)) return;
        this.aspect = aspect;
        if (getVisibility() != VISIBLE || info == null) return;
        render();
        removeCallbacks(hide);
        postDelayed(hide, ASPECT_SHOW_MS);
    }

    public void hideNow() {
        removeCallbacks(hide);
        animate().cancel();
        setVisibility(GONE);
    }

    /**
     * Places the badge at the top-left of the real picture while staying inside the display safe
     * area. Both rectangles are relative to this view's parent.
     */
    public void position(Rect picture, Rect safe) {
        if (getVisibility() != VISIBLE) return;
        measure(MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED), MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED));
        int pad = dp(12);
        int left = Math.max(picture.left + pad, safe.left + pad);
        int top = Math.max(picture.top + pad, safe.top + pad);
        int maxRight = Math.max(left, picture.right - pad - getMeasuredWidth());
        int maxBottom = Math.max(top, picture.bottom - pad - getMeasuredHeight());
        setX(Math.min(left, maxRight));
        setY(Math.min(top, maxBottom));
    }

    private void render() {
        HdrInfo value = info;
        if (value == null) return;
        SpannableStringBuilder video = new SpannableStringBuilder();
        badge(video, value.resolution, value.resolution.startsWith("4K") || value.resolution.startsWith("8K") ? 0xE6B45309 : 0xCC374151);
        badge(video, value.videoCodec, 0xCC1D4ED8);
        if (value.hdr != null) badge(video, value.hdr, hdrColor(value.hdr));
        if (value.dolbyVision && value.dvProfile == 7 && value.dvEnhancementLayer) badge(video, "EL", 0xCC6D28D9);
        videoLine.setText(video);

        SpannableStringBuilder detail = new SpannableStringBuilder();
        if (value.bitDepth != null) badge(detail, value.bitDepth, 0xCC0F766E);
        if (value.frameRate != null) append(detail, value.frameRate);
        if (aspect != null) append(detail, aspect);
        detailLine.setVisibility(detail.length() == 0 ? GONE : VISIBLE);
        detailLine.setText(detail);

        SpannableStringBuilder audio = new SpannableStringBuilder();
        if (value.audioCodec == null) {
            audioLine.setVisibility(GONE);
            return;
        }
        audioLine.setVisibility(VISIBLE);
        badge(audio, value.audioCodec, isImmersive(value.audioCodec) ? 0xE6B45309 : 0xCC15803D);
        if (value.channels != null) badge(audio, value.channels, 0xCC374151);
        if (value.language != null) append(audio, value.language);
        if (value.audioCount > 0) append(audio, "音轨 " + Math.max(1, value.audioIndex) + "/" + value.audioCount);
        audioLine.setText(audio);
    }

    private void fadeOut() {
        animate().cancel();
        animate().alpha(0f).setDuration(220).withEndAction(() -> setVisibility(GONE)).start();
    }

    private TextView line() {
        TextView view = new TextView(getContext());
        view.setTextColor(Color.WHITE);
        view.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        view.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        view.setIncludeFontPadding(false);
        view.setLineSpacing(dp(7), 1f);
        view.setSingleLine(true);
        return view;
    }

    private GradientDrawable background() {
        GradientDrawable drawable = new GradientDrawable();
        drawable.setColor(0xB8000000);
        drawable.setCornerRadius(dp(11));
        drawable.setStroke(dp(1), 0x33FFFFFF);
        return drawable;
    }

    private void badge(SpannableStringBuilder text, String label, int color) {
        int start = text.length();
        text.append(label);
        text.setSpan(new BadgeSpan(color), start, text.length(), Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
        text.append("  ");
    }

    private static void append(SpannableStringBuilder text, String value) {
        text.append(value).append("  ");
    }

    private static boolean isImmersive(String codec) {
        String lower = codec.toLowerCase(Locale.ROOT);
        return lower.contains("atmos") || lower.contains("dts:x");
    }

    private static int hdrColor(String hdr) {
        String lower = hdr.toLowerCase(Locale.ROOT);
        if (lower.contains("dolby")) return 0xE6A21CAF;
        if (lower.contains("vivid")) return 0xE6DC2626;
        if (lower.contains("hdr10+")) return 0xE6C026D3;
        if (lower.contains("hlg")) return 0xE6089482;
        return 0xE67C3AED;
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    private final class BadgeSpan extends ReplacementSpan {

        private final int background;
        private final float radius;
        private final int padH;
        private final int padV;

        private BadgeSpan(int background) {
            this.background = background;
            this.radius = dp(4);
            this.padH = dp(4);
            this.padV = dp(2);
        }

        @Override
        public int getSize(Paint paint, CharSequence text, int start, int end, Paint.FontMetricsInt fm) {
            Paint copy = new TextPaint(paint);
            copy.setTypeface(Typeface.create(paint.getTypeface(), Typeface.BOLD));
            return (int) copy.measureText(text, start, end) + padH * 2;
        }

        @Override
        public void draw(Canvas canvas, CharSequence text, int start, int end, float x, int top, int y, int bottom, Paint paint) {
            TextPaint copy = new TextPaint(paint);
            copy.setTypeface(Typeface.create(paint.getTypeface(), Typeface.BOLD));
            copy.setColor(Color.WHITE);
            float width = copy.measureText(text, start, end);
            Paint.FontMetrics fm = copy.getFontMetrics();
            RectF rect = new RectF(x, y + fm.ascent - padV, x + width + padH * 2, y + fm.descent + padV);
            Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
            fill.setColor(background);
            canvas.drawRoundRect(rect, radius, radius, fill);
            canvas.drawText(text, start, end, x + padH, y, copy);
        }
    }
}
