package com.fongmi.android.tv.player.hdr;

import androidx.annotation.Nullable;

/** The picture and selected-audio facts shown when playback starts. */
public final class HdrInfo {

    public final String videoCodec;
    public final String resolution;
    public final String hdr;
    public final String frameRate;
    public final String bitDepth;
    public final String audioCodec;
    public final String channels;
    public final String language;
    public final int audioIndex;
    public final int audioCount;
    public final boolean hdrPicture;
    public final boolean dolbyVision;
    public final int dvProfile;
    public final int dvCompatibilityId;
    public final boolean dvEnhancementLayer;

    HdrInfo(
            String videoCodec,
            String resolution,
            @Nullable String hdr,
            @Nullable String frameRate,
            @Nullable String bitDepth,
            @Nullable String audioCodec,
            @Nullable String channels,
            @Nullable String language,
            int audioIndex,
            int audioCount,
            boolean hdrPicture,
            boolean dolbyVision,
            int dvProfile,
            int dvCompatibilityId,
            boolean dvEnhancementLayer) {
        this.videoCodec = videoCodec;
        this.resolution = resolution;
        this.hdr = hdr;
        this.frameRate = frameRate;
        this.bitDepth = bitDepth;
        this.audioCodec = audioCodec;
        this.channels = channels;
        this.language = language;
        this.audioIndex = audioIndex;
        this.audioCount = audioCount;
        this.hdrPicture = hdrPicture;
        this.dolbyVision = dolbyVision;
        this.dvProfile = dvProfile;
        this.dvCompatibilityId = dvCompatibilityId;
        this.dvEnhancementLayer = dvEnhancementLayer;
    }
}
