package com.fongmi.android.tv.player.hdr;

import androidx.annotation.Nullable;
import androidx.media3.common.C;
import androidx.media3.common.ColorInfo;
import androidx.media3.common.Format;
import androidx.media3.common.MimeTypes;
import androidx.media3.common.Player;
import androidx.media3.common.Tracks;
import androidx.media3.common.VideoSize;
import androidx.media3.common.util.CodecSpecificDataUtil;

import com.github.catvod.rust.RustCore;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.util.Locale;

/**
 * Reads the selected tracks and turns their container/bitstream metadata into the labels shown by
 * {@link com.fongmi.android.tv.ui.view.PlaybackInfoOverlay}.
 *
 * <p>Dolby Vision, HDR10+ and HDR Vivid metadata can be carried out of band (initialization data)
 * or in per-frame SEI. The container record is authoritative when present. HDR10+ SEI is only
 * available while decoding, so an HDR10 stream without that record is reported as HDR10 rather
 * than guessing.
 */
public final class HdrDetector {

    private static final byte[] HDR10_PLUS_PREFIX = {(byte) 0xB5, 0x00, 0x3C, 0x00, 0x01, 0x04};
    private static final byte[] HDR_VIVID_PREFIX = {0x26, 0x00, 0x04};

    private HdrDetector() {
    }

    /** Returns null until the player has both a video format and a selected video track. */
    public static @Nullable HdrInfo detect(Player player) {
        return detect(player, player.getVideoSize());
    }

    public static @Nullable HdrInfo detect(Player player, @Nullable VideoSize size) {
        Tracks tracks = player.getCurrentTracks();
        Format video = null;
        Format videoFallback = null;
        Format audio = null;
        int audioIndex = 0;
        int audioCount = 0;
        int seenAudio = 0;
        for (Tracks.Group group : tracks.getGroups()) {
            if (group.getType() == C.TRACK_TYPE_VIDEO) {
                for (int i = 0; i < group.length; i++) {
                    if (videoFallback == null) videoFallback = group.getTrackFormat(i);
                    if (group.isTrackSelected(i)) video = group.getTrackFormat(i);
                }
            } else if (group.getType() == C.TRACK_TYPE_AUDIO) {
                for (int i = 0; i < group.length; i++) {
                    audioCount++;
                    if (group.isTrackSelected(i)) {
                        audio = group.getTrackFormat(i);
                        audioIndex = seenAudio + i + 1;
                    }
                }
                seenAudio += group.length;
            }
        }
        if (video == null) video = videoFallback;
        if (video == null || video.sampleMimeType == null) return null;
        return detect(video, audio, audioIndex, audioCount, size);
    }

    public static HdrInfo detect(
            Format video,
            @Nullable Format audio,
            int audioIndex,
            int audioCount,
            @Nullable VideoSize size) {
        HdrInfo rust = detectRust(video, audio, audioIndex, audioCount, size);
        return rust != null ? rust : detectJava(video, audio, audioIndex, audioCount, size);
    }

    /** Rust owns the decision when its library is present; the Java path stays as the fallback. */
    private static @Nullable HdrInfo detectRust(
            Format video,
            @Nullable Format audio,
            int audioIndex,
            int audioCount,
            @Nullable VideoSize size) {
        if (!RustCore.available()) return null;
        try {
            JsonObject json = new JsonObject();
            json.addProperty("mime", video.sampleMimeType);
            json.addProperty("codecs", video.codecs);
            json.addProperty("width", size != null && size.width > 0 ? size.width : video.width);
            json.addProperty("height", size != null && size.height > 0 ? size.height : video.height);
            json.addProperty("rotation", video.rotationDegrees);
            if (video.colorInfo != null) {
                json.addProperty("colorTransfer", video.colorInfo.colorTransfer);
                json.addProperty("colorSpace", video.colorInfo.colorSpace);
                json.addProperty("lumaBitdepth", video.colorInfo.lumaBitdepth);
            }
            json.addProperty("frameRate", video.frameRate);
            byte[] dvConfig = dolbyVisionConfig(video);
            if (dvConfig != null) json.addProperty("dvConfig", hex(dvConfig));
            json.addProperty("hdr10Plus", hasHdr10Plus(video));
            json.addProperty("vivid", hasHdrVivid(video));
            if (audio != null) {
                json.addProperty("audioMime", audio.sampleMimeType);
                json.addProperty("audioCodecs", audio.codecs);
                json.addProperty("channels", audio.channelCount);
                json.addProperty("language", audio.language);
                json.addProperty("label", audio.label);
            }
            json.addProperty("audioIndex", audioIndex);
            json.addProperty("audioCount", audioCount);
            JsonObject root = JsonParser.parseString(RustCore.detectHdr(json.toString())).getAsJsonObject();
            if (!root.has("ok") || !root.get("ok").getAsBoolean()) return null;
            JsonObject data = root.getAsJsonObject("data");
            return new HdrInfo(
                    data.get("videoCodec").getAsString(),
                    data.get("resolution").getAsString(),
                    data.get("hdr").getAsString(),
                    optString(data, "frameRate"),
                    optString(data, "bitDepth"),
                    optString(data, "audioCodec"),
                    optString(data, "channels"),
                    optString(data, "language"),
                    data.get("audioIndex").getAsInt(),
                    data.get("audioCount").getAsInt(),
                    data.get("hdrPicture").getAsBoolean(),
                    data.get("dolbyVision").getAsBoolean(),
                    data.get("dvProfile").getAsInt(),
                    data.get("dvCompatibilityId").getAsInt(),
                    data.get("dvEnhancementLayer").getAsBoolean());
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static @Nullable String optString(JsonObject object, String name) {
        return object.has(name) && !object.get(name).isJsonNull() ? object.get(name).getAsString() : null;
    }

    private static String hex(byte[] data) {
        StringBuilder text = new StringBuilder(data.length * 2);
        for (byte value : data) text.append(String.format(Locale.ROOT, "%02x", value));
        return text.toString();
    }

    private static HdrInfo detectJava(
            Format video,
            @Nullable Format audio,
            int audioIndex,
            int audioCount,
            @Nullable VideoSize size) {
        Picture picture = picture(video, size);
        byte[] dvConfig = dolbyVisionConfig(video);
        int dvProfile = dvProfile(video, dvConfig);
        int dvCompatibility = dvConfig == null ? 0 : (dvConfig[4] >> 4) & 0x0F;
        boolean dvEl = dvConfig != null && (dvConfig[3] & 0x02) != 0;

        String hdr = null;
        boolean dolbyVision = false;
        if (isDolbyVision(video) || dvProfile > 0) {
            dolbyVision = true;
            hdr = dolbyVisionLabel(dvProfile, dvCompatibility);
        } else if (hasHdrVivid(video)) {
            hdr = "HDR Vivid";
        } else if (hasHdr10Plus(video)) {
            hdr = "HDR10+";
        } else {
            int transfer = transfer(video);
            if (transfer == C.COLOR_TRANSFER_HLG) {
                hdr = "HLG";
            } else if (transfer == C.COLOR_TRANSFER_ST2084) {
                hdr = "HDR10";
            } else if (isBt2020(video) && video.colorInfo != null && video.colorInfo.hdrStaticInfo != null) {
                hdr = "HDR10";
            } else {
                hdr = "SDR";
            }
        }

        return new HdrInfo(
                videoCodec(video),
                picture.resolution,
                hdr,
                frameRate(video),
                bitDepth(video),
                audioCodec(audio),
                channels(audio),
                language(audio),
                audioIndex,
                audioCount,
                hdr != null && !"SDR".equals(hdr),
                dolbyVision,
                dvProfile,
                dvCompatibility,
                dvEl);
    }

    public static String videoCodec(Format format) {
        String codecs = lower(format.codecs);
        if (codecs.startsWith("dav1")) return "AV1";
        if (codecs.startsWith("dvhe") || codecs.startsWith("dvh1") || codecs.startsWith("dvav")) return "HEVC";
        String mime = format.sampleMimeType;
        if (mime == null) return "VIDEO";
        switch (mime) {
            case MimeTypes.VIDEO_H264:
                return "H.264";
            case MimeTypes.VIDEO_H265:
                return "HEVC";
            case MimeTypes.VIDEO_H266:
                return "VVC";
            case MimeTypes.VIDEO_AV1:
                return "AV1";
            case MimeTypes.VIDEO_AVS2:
                return "AVS2";
            case MimeTypes.VIDEO_AVS3:
                return "AVS3";
            case MimeTypes.VIDEO_VP9:
                return "VP9";
            case MimeTypes.VIDEO_VP8:
                return "VP8";
            case MimeTypes.VIDEO_MPEG2:
                return "MPEG-2";
            case MimeTypes.VIDEO_MP4V:
                return "MPEG-4";
            case MimeTypes.VIDEO_DOLBY_VISION:
                return "HEVC";
            case MimeTypes.IMAGE_WEBP:
                return "Animated WebP";
            default:
                return mime.substring(mime.indexOf('/') + 1).toUpperCase(Locale.ROOT);
        }
    }

    public static @Nullable String audioCodec(@Nullable Format format) {
        if (format == null || format.sampleMimeType == null) return null;
        String codecs = lower(format.codecs);
        String mime = format.sampleMimeType;
        switch (mime) {
            case MimeTypes.AUDIO_E_AC3_JOC:
                return "Dolby Atmos";
            case MimeTypes.AUDIO_E_AC3:
                return codecs.contains("joc") || codecs.contains("atmos") ? "Dolby Atmos" : "E-AC-3";
            case MimeTypes.AUDIO_AC3:
                return "AC-3";
            case MimeTypes.AUDIO_TRUEHD:
                return codecs.contains("atmos") ? "Dolby Atmos" : "TrueHD";
            case MimeTypes.AUDIO_DTS:
                return codecs.contains("dtsx") || codecs.contains("dts:x") ? "DTS:X" : "DTS";
            case MimeTypes.AUDIO_DTS_HD:
                return codecs.contains("dtsx") || codecs.contains("dts:x") ? "DTS:X" : "DTS-HD";
            case MimeTypes.AUDIO_DTS_HD_MA:
                return codecs.contains("dtsx") || codecs.contains("dts:x") ? "DTS:X" : "DTS-HD MA";
            case MimeTypes.AUDIO_DTS_EXPRESS:
                return "DTS Express";
            case MimeTypes.AUDIO_AAC:
                return "AAC";
            case MimeTypes.AUDIO_MPEG:
                return "MP3";
            case MimeTypes.AUDIO_OPUS:
                return "Opus";
            case MimeTypes.AUDIO_FLAC:
                return "FLAC";
            case MimeTypes.AUDIO_VORBIS:
                return "Vorbis";
            case MimeTypes.AUDIO_ALAC:
                return "ALAC";
            case MimeTypes.AUDIO_AV3A:
                return "AV3A";
            default:
                return mime.substring(mime.indexOf('/') + 1).toUpperCase(Locale.ROOT);
        }
    }

    public static @Nullable String channels(@Nullable Format format) {
        if (format == null || format.channelCount <= 0) return null;
        return switch (format.channelCount) {
            case 1 -> "1.0";
            case 2 -> "2.0";
            case 3 -> "2.1";
            case 4 -> "4.0";
            case 5 -> "5.0";
            case 6 -> "5.1";
            case 7 -> "6.1";
            case 8 -> "7.1";
            default -> format.channelCount + "ch";
        };
    }

    public static @Nullable String language(@Nullable Format format) {
        if (format == null) return null;
        String label = format.label;
        if (label != null && !label.isBlank() && !"und".equalsIgnoreCase(label.trim())) return label.trim();
        String code = lower(format.language);
        if (code.isEmpty() || "und".equals(code) || "unknown".equals(code)) return null;
        if (code.startsWith("zh") || code.equals("chi") || code.equals("zho") || code.equals("cmn")) return "国语";
        if (code.startsWith("yue")) return "粤语";
        if (code.startsWith("en") || code.equals("eng")) return "英语";
        if (code.startsWith("ja") || code.equals("jpn")) return "日语";
        if (code.startsWith("ko") || code.equals("kor")) return "韩语";
        if (code.startsWith("fr") || code.equals("fra") || code.equals("fre")) return "法语";
        if (code.startsWith("de") || code.equals("deu") || code.equals("ger")) return "德语";
        if (code.startsWith("es") || code.equals("spa")) return "西语";
        if (code.startsWith("ru") || code.equals("rus")) return "俄语";
        if (code.startsWith("th") || code.equals("tha")) return "泰语";
        return code.toUpperCase(Locale.ROOT);
    }

    private static Picture picture(Format format, @Nullable VideoSize size) {
        int width = size != null && size.width > 0 ? size.width : format.width;
        int height = size != null && size.height > 0 ? size.height : format.height;
        if (format.rotationDegrees % 180 != 0) {
            int swap = width;
            width = height;
            height = swap;
        }
        String resolution;
        if (width >= 7680 || height >= 4320) resolution = "8K";
        else if (width >= 3840 || height >= 2160) resolution = "4K";
        else if (width >= 2560 || height >= 1440) resolution = "1440p";
        else if (width >= 1920 || height >= 1080) resolution = "1080p";
        else if (width >= 1280 || height >= 720) resolution = "720p";
        else if (height > 0) resolution = height + "p";
        else resolution = "VIDEO";
        return new Picture(resolution);
    }

    private static @Nullable String frameRate(Format format) {
        if (format.frameRate <= 0) return null;
        float rate = format.frameRate;
        if (Math.abs(rate - Math.round(rate)) < 0.001f) return Math.round(rate) + " fps";
        return String.format(Locale.ROOT, "%.3f fps", rate);
    }

    private static @Nullable String bitDepth(Format format) {
        int depth = format.colorInfo == null ? 0 : format.colorInfo.lumaBitdepth;
        depth = Math.max(depth, bitDepthFromCodecs(format.codecs));
        if (depth <= 0) return null;
        return depth > 8 ? depth + "-bit" : null;
    }

    /** Codec strings carry the profile for the codecs whose containers omit the bit depth. */
    private static int bitDepthFromCodecs(@Nullable String codecs) {
        if (codecs == null) return 0;
        String[] parts = lower(codecs).split("\\.");
        try {
            if (parts.length >= 2 && (parts[0].startsWith("hvc1") || parts[0].startsWith("hev1"))) {
                int profile = Integer.parseInt(parts[1]);
                if (profile == 2) return 10;
                if (profile == 1 || profile == 3) return 8;
            }
            if (parts.length >= 3 && (parts[0].startsWith("av01") || parts[0].startsWith("dav1"))) {
                return Integer.parseInt(parts[2].substring(0, Math.min(2, parts[2].length())));
            }
            if (parts.length >= 3 && parts[0].startsWith("vp09")) {
                return Integer.parseInt(parts[2].substring(0, Math.min(2, parts[2].length())));
            }
        } catch (NumberFormatException ignored) {
        }
        return 0;
    }

    private static int transfer(Format format) {
        return format.colorInfo == null ? Format.NO_VALUE : format.colorInfo.colorTransfer;
    }

    private static boolean isBt2020(Format format) {
        return format.colorInfo != null && format.colorInfo.colorSpace == C.COLOR_SPACE_BT2020;
    }

    private static boolean isDolbyVision(Format format) {
        if (MimeTypes.VIDEO_DOLBY_VISION.equals(format.sampleMimeType)) return true;
        String codecs = lower(format.codecs);
        return codecs.startsWith("dvhe") || codecs.startsWith("dvh1") || codecs.startsWith("dav1") || codecs.startsWith("dvav");
    }

    private static @Nullable byte[] dolbyVisionConfig(Format format) {
        if (!MimeTypes.VIDEO_DOLBY_VISION.equals(format.sampleMimeType)) return null;
        byte[] config = CodecSpecificDataUtil.getDolbyVisionCsd(format);
        if (config != null) return config;
        for (byte[] data : format.initializationData) {
            if (isDolbyVisionRecord(data)) return data;
        }
        return null;
    }

    private static boolean isDolbyVisionRecord(byte[] data) {
        if (data == null || data.length < 5) return false;
        if (data[0] != 1 || data[1] != 0) return false;
        int profile = (data[2] >> 1) & 0x7F;
        return profile >= 1 && profile <= 10;
    }

    private static int dvProfile(Format format, @Nullable byte[] config) {
        if (config != null && config.length >= 3) return (config[2] >> 1) & 0x7F;
        String codecs = lower(format.codecs);
        if (!isDolbyVision(format) && !codecs.startsWith("dvhe") && !codecs.startsWith("dvh1") && !codecs.startsWith("dav1")) {
            return 0;
        }
        String[] parts = codecs.split("\\.");
        if (parts.length > 1) {
            try {
                return Integer.parseInt(parts[1]);
            } catch (NumberFormatException ignored) {
            }
        }
        return 0;
    }

    private static String dolbyVisionLabel(int profile, int compatibility) {
        return switch (profile) {
            case 5 -> "Dolby Vision P5";
            case 7 -> "Dolby Vision P7";
            case 8 -> switch (compatibility) {
                case 1 -> "Dolby Vision P8.1";
                case 2 -> "Dolby Vision P8.2";
                case 4 -> "Dolby Vision P8.4";
                default -> "Dolby Vision P8";
            };
            case 9 -> "Dolby Vision P9";
            case 10 -> "Dolby Vision P10";
            default -> profile > 0 ? "Dolby Vision P" + profile : "Dolby Vision";
        };
    }

    private static boolean hasHdr10Plus(Format format) {
        for (byte[] data : format.initializationData) if (contains(data, HDR10_PLUS_PREFIX)) return true;
        String codecs = lower(format.codecs);
        return codecs.contains("hdr10+") || codecs.contains("hdr10plus");
    }

    private static boolean hasHdrVivid(Format format) {
        for (byte[] data : format.initializationData) {
            int at = indexOf(data, HDR_VIVID_PREFIX);
            while (at >= 0) {
                int code = at + HDR_VIVID_PREFIX.length;
                if (code < data.length && data[code] >= 1 && data[code] <= 7) return true;
                at = indexOf(data, HDR_VIVID_PREFIX, at + 1);
            }
        }
        String codecs = lower(format.codecs);
        return codecs.contains("hdr vivid") || codecs.contains("hdrvivid") || codecs.contains("cuva");
    }

    private static boolean contains(byte[] data, byte[] needle) {
        return indexOf(data, needle) >= 0;
    }

    private static int indexOf(byte[] data, byte[] needle) {
        return indexOf(data, needle, 0);
    }

    private static int indexOf(byte[] data, byte[] needle, int from) {
        if (data == null || needle == null || needle.length == 0 || data.length < needle.length) return -1;
        outer:
        for (int i = Math.max(0, from); i <= data.length - needle.length; i++) {
            for (int j = 0; j < needle.length; j++) {
                if (data[i + j] != needle[j]) continue outer;
            }
            return i;
        }
        return -1;
    }

    private static String lower(@Nullable String value) {
        return value == null ? "" : value.toLowerCase(Locale.ROOT);
    }

    private record Picture(String resolution) {
    }
}
