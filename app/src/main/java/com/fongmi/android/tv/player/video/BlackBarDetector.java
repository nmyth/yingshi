package com.fongmi.android.tv.player.video;

import android.graphics.Bitmap;
import android.graphics.Color;
import android.os.Handler;
import android.os.Looper;
import android.view.PixelCopy;
import android.view.SurfaceView;
import android.view.TextureView;
import android.view.View;

import androidx.annotation.Nullable;

import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Measures encoded letterbox/pillarbox bars after the first picture is on screen. The capture and
 * the row scan run off the playback path, so a slow device never delays the first frame.
 */
public final class BlackBarDetector {

    public interface Callback {
        void onResult(@Nullable String aspect);
    }

    private static final long FIRST_DELAY_MS = 800;
    private static final int BLACK = 30;

    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService scan = Executors.newSingleThreadExecutor(runnable -> {
        Thread thread = new Thread(runnable, "playback-black-bars");
        thread.setPriority(Thread.MIN_PRIORITY);
        thread.setDaemon(true);
        return thread;
    });
    private int generation;

    public void detect(View surface, Callback callback) {
        int current = ++generation;
        main.postDelayed(() -> capture(surface, current, callback, 0), FIRST_DELAY_MS);
    }

    public void cancel() {
        generation++;
    }

    public void release() {
        generation++;
        main.removeCallbacksAndMessages(null);
        scan.shutdownNow();
    }

    private void capture(View surface, int current, Callback callback, int attempt) {
        if (current != generation || surface.getWidth() <= 0 || surface.getHeight() <= 0) {
            if (current == generation && attempt < 4) {
                main.postDelayed(() -> capture(surface, current, callback, attempt + 1), 400);
            }
            return;
        }
        int width = Math.min(surface.getWidth(), 480);
        int height = Math.max(1, Math.round(width * (surface.getHeight() / (float) surface.getWidth())));
        if (surface instanceof SurfaceView view) {
            Bitmap bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
            try {
                PixelCopy.request(view, bitmap, result -> {
                    if (current != generation) {
                        bitmap.recycle();
                        return;
                    }
                    if (result == PixelCopy.SUCCESS) scan(bitmap, callback);
                    else {
                        bitmap.recycle();
                        if (attempt < 4) main.postDelayed(() -> capture(surface, current, callback, attempt + 1), 400);
                    }
                }, main);
            } catch (IllegalArgumentException error) {
                bitmap.recycle();
                if (attempt < 4) main.postDelayed(() -> capture(surface, current, callback, attempt + 1), 400);
            }
        } else if (surface instanceof TextureView view) {
            Bitmap bitmap = view.getBitmap(width, height);
            if (bitmap == null) {
                if (attempt < 4) main.postDelayed(() -> capture(surface, current, callback, attempt + 1), 400);
                return;
            }
            scan(bitmap, callback);
        }
    }

    private void scan(Bitmap bitmap, Callback callback) {
        try {
            int width = bitmap.getWidth();
            int height = bitmap.getHeight();
            int top = 0;
            while (top < height / 3 && blackRow(bitmap, top)) top++;
            int bottom = height - 1;
            while (bottom > height * 2 / 3 && blackRow(bitmap, bottom)) bottom--;
            int left = 0;
            while (left < width / 3 && blackColumn(bitmap, left)) left++;
            int right = width - 1;
            while (right > width * 2 / 3 && blackColumn(bitmap, right)) right--;

            int topBar = top >= height * 0.01f ? top : 0;
            int bottomBar = height - 1 - bottom >= height * 0.01f ? height - 1 - bottom : 0;
            int leftBar = left >= width * 0.01f ? left : 0;
            int rightBar = width - 1 - right >= width * 0.01f ? width - 1 - right : 0;
            if (topBar + bottomBar < height * 0.02f && leftBar + rightBar < width * 0.02f) {
                main.post(() -> callback.onResult(null));
                return;
            }
            int contentWidth = width - leftBar - rightBar;
            int contentHeight = height - topBar - bottomBar;
            if (contentWidth <= 0 || contentHeight <= 0) {
                main.post(() -> callback.onResult(null));
                return;
            }
            String aspect = aspect((float) contentWidth / contentHeight);
            main.post(() -> callback.onResult(aspect));
        } finally {
            bitmap.recycle();
        }
    }

    private static boolean blackRow(Bitmap bitmap, int y) {
        int width = bitmap.getWidth();
        int step = Math.max(1, width / 64);
        int black = 0;
        int samples = 0;
        for (int x = 0; x < width; x += step) {
            if (black(bitmap.getPixel(x, y))) black++;
            samples++;
        }
        return samples > 0 && black >= samples * 0.90f;
    }

    private static boolean blackColumn(Bitmap bitmap, int x) {
        int height = bitmap.getHeight();
        int step = Math.max(1, height / 64);
        int black = 0;
        int samples = 0;
        for (int y = 0; y < height; y += step) {
            if (black(bitmap.getPixel(x, y))) black++;
            samples++;
        }
        return samples > 0 && black >= samples * 0.90f;
    }

    private static boolean black(int color) {
        return Color.red(color) < BLACK && Color.green(color) < BLACK && Color.blue(color) < BLACK;
    }

    private static String aspect(float ratio) {
        if (ratio > 2.30f && ratio < 2.48f) return "2.39:1";
        if (ratio > 2.70f && ratio < 2.84f) return "2.76:1";
        if (ratio > 1.82f && ratio < 1.89f) return "1.85:1";
        if (ratio > 1.74f && ratio < 1.81f) return "16:9";
        if (ratio > 1.30f && ratio < 1.36f) return "4:3";
        return String.format(Locale.ROOT, "%.2f:1", ratio);
    }
}
