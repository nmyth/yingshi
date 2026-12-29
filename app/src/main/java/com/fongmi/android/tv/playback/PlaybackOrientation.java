package com.fongmi.android.tv.playback;

import android.content.Context;
import android.content.pm.ActivityInfo;
import android.content.res.Configuration;
import android.view.Surface;

import com.fongmi.android.tv.utils.ResUtil;
import com.github.catvod.rust.RustCore;

public final class PlaybackOrientation {

    public static int getScreenOrientation(Context context) {
        int rotation = ResUtil.getDisplay(context).getRotation();
        int orientation = context.getResources().getConfiguration().orientation;
        int rust = RustCore.playbackOrientationScreen(orientation == Configuration.ORIENTATION_PORTRAIT,
                orientation == Configuration.ORIENTATION_LANDSCAPE, rotation == Surface.ROTATION_90);
        if (rust >= 0) return resolve(rust, ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED);
        if (orientation == Configuration.ORIENTATION_PORTRAIT) return ActivityInfo.SCREEN_ORIENTATION_PORTRAIT;
        if (orientation == Configuration.ORIENTATION_LANDSCAPE && rotation == Surface.ROTATION_90) return ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE;
        if (orientation == Configuration.ORIENTATION_LANDSCAPE) return ActivityInfo.SCREEN_ORIENTATION_REVERSE_LANDSCAPE;
        return ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED;
    }

    public static int getRotateOrientation(Context context) {
        int rust = RustCore.playbackOrientationRotate(ResUtil.isLand(context));
        if (rust >= 0) return resolve(rust, ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
        if (ResUtil.isLand(context)) return ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT;
        return ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE;
    }

    public static int getEnterFullscreenOrientation(boolean portraitVideo) {
        int rust = RustCore.playbackOrientationEnterFullscreen(portraitVideo);
        if (rust >= 0) return resolve(rust, ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
        if (portraitVideo) return ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT;
        return ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE;
    }

    public static int getExitFullscreenOrientation(boolean portMode) {
        int rust = RustCore.playbackOrientationExitFullscreen(portMode);
        if (rust >= 0) return resolve(rust, ActivityInfo.SCREEN_ORIENTATION_FULL_USER);
        if (portMode) return ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT;
        return ActivityInfo.SCREEN_ORIENTATION_FULL_USER;
    }

    public static int getLockOrientation(Context context, boolean lock, boolean rotate) {
        if (lock) return getScreenOrientation(context);
        int rust = RustCore.playbackOrientationPlayer(rotate, false, ResUtil.isLand(context));
        return rust >= 0 ? resolve(rust, ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT) : getPlayerOrientation(context, rotate);
    }

    public static int getLockOrientation(Context context, boolean lock, boolean rotate, boolean allowFullUser) {
        if (lock) return getScreenOrientation(context);
        int rust = RustCore.playbackOrientationPlayer(rotate, allowFullUser, ResUtil.isLand(context));
        if (rust >= 0) return resolve(rust, ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT);
        if (!rotate && allowFullUser) return ActivityInfo.SCREEN_ORIENTATION_FULL_USER;
        return getPlayerOrientation(context, rotate);
    }

    public static int getPortAutoRotateOrientation() {
        return ActivityInfo.SCREEN_ORIENTATION_FULL_USER;
    }

    public static int getLandAutoRotateOrientation() {
        return ActivityInfo.SCREEN_ORIENTATION_USER_LANDSCAPE;
    }

    public static int getPortraitVideoSizeOrientation() {
        return ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT;
    }

    public static int getLandscapeVideoSizeOrientation() {
        return ActivityInfo.SCREEN_ORIENTATION_USER_LANDSCAPE;
    }

    public static int getPlayerOrientation(Context context, boolean rotate) {
        int rust = RustCore.playbackOrientationPlayer(rotate, false, ResUtil.isLand(context));
        if (rust >= 0) return resolve(rust, ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT);
        if (rotate || !ResUtil.isLand(context)) return ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT;
        return ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE;
    }

    private static int resolve(int code, int fallback) {
        switch (code) {
            case 0: return ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED;
            case 1: return ActivityInfo.SCREEN_ORIENTATION_PORTRAIT;
            case 2: return ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE;
            case 3: return ActivityInfo.SCREEN_ORIENTATION_REVERSE_LANDSCAPE;
            case 4: return ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT;
            case 5: return ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE;
            case 6: return ActivityInfo.SCREEN_ORIENTATION_FULL_USER;
            default: return fallback;
        }
    }
}
