use serde::{Deserialize, Serialize};

const COLOR_TRANSFER_ST2084: i32 = 6;
const COLOR_TRANSFER_HLG: i32 = 7;
#[allow(dead_code)]
const COLOR_SPACE_BT2020: i32 = 6;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInput {
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub codecs: String,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(default)]
    pub rotation: i32,
    #[serde(default)]
    pub color_transfer: i32,
    #[serde(default)]
    pub color_space: i32,
    #[serde(default)]
    pub luma_bitdepth: i32,
    #[serde(default)]
    pub frame_rate: f32,
    #[serde(default)]
    pub dv_config: String,
    #[serde(default)]
    pub hdr10_plus: bool,
    #[serde(default)]
    pub vivid: bool,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub audio_mime: String,
    #[serde(default)]
    pub audio_codecs: String,
    #[serde(default)]
    pub channels: i32,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub audio_index: i32,
    #[serde(default)]
    pub audio_count: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HdrInfo {
    pub video_codec: String,
    pub resolution: String,
    pub hdr: String,
    pub frame_rate: Option<String>,
    pub bit_depth: Option<String>,
    pub audio_codec: Option<String>,
    pub channels: Option<String>,
    pub language: Option<String>,
    pub audio_index: i32,
    pub audio_count: i32,
    pub hdr_picture: bool,
    pub dolby_vision: bool,
    pub dv_profile: i32,
    pub dv_compatibility_id: i32,
    pub dv_enhancement_layer: bool,
}

fn lower(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

pub fn video_codec(mime: &str, codecs: &str) -> String {
    let codecs = lower(codecs);
    let mime = lower(mime);
    if codecs.starts_with("dav1") {
        return "AV1".into();
    }
    if codecs.starts_with("dvhe") || codecs.starts_with("dvh1") || codecs.starts_with("dvav") {
        return "HEVC".into();
    }
    if mime.contains("dolby-vision") {
        return "HEVC".into();
    }
    if mime.contains("avc") || mime.contains("h264") {
        return "H.264".into();
    }
    if mime.contains("hevc")
        || mime.contains("h265")
        || codecs.starts_with("hvc1")
        || codecs.starts_with("hev1")
    {
        return "HEVC".into();
    }
    if mime.contains("vvc") || mime.contains("h266") {
        return "VVC".into();
    }
    if mime.contains("av01") || mime.contains("av1") {
        return "AV1".into();
    }
    if mime.contains("avs3") {
        return "AVS3".into();
    }
    if mime.contains("avs2") {
        return "AVS2".into();
    }
    if mime.contains("vp9") || codecs.starts_with("vp09") {
        return "VP9".into();
    }
    if mime.contains("mpeg2") {
        return "MPEG-2".into();
    }
    if mime.contains("mp4v") {
        return "MPEG-4".into();
    }
    if mime.contains("webp") {
        return "Animated WebP".into();
    }
    "VIDEO".into()
}

pub fn resolution(width: i32, height: i32, rotation: i32) -> String {
    let (width, height) = if rotation % 180 != 0 {
        (height, width)
    } else {
        (width, height)
    };
    if width >= 7680 || height >= 4320 {
        "8K".into()
    } else if width >= 3840 || height >= 2160 {
        "4K".into()
    } else if width >= 2560 || height >= 1440 {
        "1440p".into()
    } else if width >= 1920 || height >= 1080 {
        "1080p".into()
    } else if width >= 1280 || height >= 720 {
        "720p".into()
    } else if height > 0 {
        format!("{height}p")
    } else {
        "VIDEO".into()
    }
}

pub fn bit_depth(luma: i32, codecs: &str) -> Option<String> {
    let depth = luma.max(codec_bit_depth(codecs));
    (depth > 8).then(|| format!("{depth}-bit"))
}

fn codec_bit_depth(codecs: &str) -> i32 {
    let parts: Vec<String> = lower(codecs).split('.').map(str::to_string).collect();
    let parse = |value: &str| {
        value
            .get(0..2)
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0)
    };
    match parts.first().map(String::as_str) {
        Some("hvc1") | Some("hev1") => match parts.get(1).and_then(|p| p.parse::<i32>().ok()) {
            Some(2) => 10,
            Some(1) | Some(3) => 8,
            _ => 0,
        },
        Some("av01") | Some("dav1") => parts.get(2).map(|p| parse(p)).unwrap_or(0),
        Some("vp09") => parts.get(2).map(|p| parse(p)).unwrap_or(0),
        _ => 0,
    }
}

pub fn frame_rate(value: f32) -> Option<String> {
    if value <= 0.0 {
        return None;
    }
    let rounded = value.round();
    if (value - rounded).abs() < 0.001 {
        Some(format!("{rounded:.0} fps"))
    } else {
        Some(format!("{value:.3} fps"))
    }
}

fn dv_bytes(hex: &str) -> Option<Vec<u8>> {
    let cleaned: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if cleaned.len() < 10 {
        return None;
    }
    (0..cleaned.len() / 2)
        .map(|i| u8::from_str_radix(&cleaned[i * 2..i * 2 + 2], 16).ok())
        .collect()
}

fn dolby_vision_label(profile: i32, compatibility: i32) -> String {
    match profile {
        5 => "Dolby Vision P5".into(),
        7 => "Dolby Vision P7".into(),
        8 => match compatibility {
            1 => "Dolby Vision P8.1".into(),
            2 => "Dolby Vision P8.2".into(),
            4 => "Dolby Vision P8.4".into(),
            _ => "Dolby Vision P8".into(),
        },
        9 => "Dolby Vision P9".into(),
        10 => "Dolby Vision P10".into(),
        _ if profile > 0 => format!("Dolby Vision P{profile}"),
        _ => "Dolby Vision".into(),
    }
}

pub fn audio_codec(mime: &str, codecs: &str) -> Option<String> {
    let mime = lower(mime);
    let codecs = lower(codecs);
    if mime.is_empty() {
        return None;
    }
    let label = if mime.contains("eac3") || mime.contains("e-ac3") {
        if codecs.contains("joc") || codecs.contains("atmos") {
            "Dolby Atmos"
        } else {
            "E-AC-3"
        }
    } else if mime.contains("ac3") || mime.contains("ac-3") {
        "AC-3"
    } else if mime.contains("truehd") {
        if codecs.contains("atmos") {
            "Dolby Atmos"
        } else {
            "TrueHD"
        }
    } else if mime.contains("dts") {
        if codecs.contains("dtsx") || codecs.contains("dts:x") {
            "DTS:X"
        } else if mime.contains("hd_ma") || mime.contains("hd-ma") {
            "DTS-HD MA"
        } else if mime.contains("hd") {
            "DTS-HD"
        } else {
            "DTS"
        }
    } else if mime.contains("opus") {
        "Opus"
    } else if mime.contains("flac") {
        "FLAC"
    } else if mime.contains("mpeg") && mime.contains("l3") || mime.contains("mp3") {
        "MP3"
    } else if mime.contains("aac") || mime.contains("mp4a") {
        "AAC"
    } else if mime.contains("vorbis") {
        "Vorbis"
    } else if mime.contains("pcm") {
        "PCM"
    } else {
        return None;
    };
    Some(label.into())
}

pub fn channels(count: i32) -> Option<String> {
    if count <= 0 {
        return None;
    }
    Some(match count {
        1 => "1.0".into(),
        2 => "2.0".into(),
        3 => "2.1".into(),
        4 => "4.0".into(),
        5 => "5.0".into(),
        6 => "5.1".into(),
        7 => "6.1".into(),
        8 => "7.1".into(),
        other => format!("{other}ch"),
    })
}

pub fn language(label: &str, code: &str) -> Option<String> {
    let label = label.trim();
    if !label.is_empty() && !label.eq_ignore_ascii_case("und") {
        return Some(label.to_string());
    }
    let code = lower(code);
    if code.is_empty() || code == "und" || code == "unknown" {
        return None;
    }
    let mapped = if code.starts_with("zh") || code == "chi" || code == "zho" || code == "cmn" {
        "国语"
    } else if code.starts_with("yue") {
        "粤语"
    } else if code.starts_with("en") || code == "eng" {
        "英语"
    } else if code.starts_with("ja") || code == "jpn" {
        "日语"
    } else if code.starts_with("ko") || code == "kor" {
        "韩语"
    } else if code.starts_with("fr") || code == "fra" || code == "fre" {
        "法语"
    } else if code.starts_with("de") || code == "deu" || code == "ger" {
        "德语"
    } else if code.starts_with("es") || code == "spa" {
        "西语"
    } else if code.starts_with("ru") || code == "rus" {
        "俄语"
    } else if code.starts_with("th") || code == "tha" {
        "泰语"
    } else {
        return Some(code.to_uppercase());
    };
    Some(mapped.into())
}

pub fn detect(input: &TrackInput) -> HdrInfo {
    let codecs = lower(&input.codecs);
    let mime = lower(&input.mime);
    let dv_config = dv_bytes(&input.dv_config);
    let mut dv_profile = 0;
    let mut dv_compatibility = 0;
    let mut dv_el = false;
    if let Some(bytes) = dv_config.as_ref() {
        if bytes.len() >= 5 {
            dv_profile = ((bytes[2] >> 1) & 0x7F) as i32;
            dv_compatibility = ((bytes[4] >> 4) & 0x0F) as i32;
            dv_el = (bytes[3] & 0x02) != 0;
        }
    }
    let mut dolby_vision = mime.contains("dolby-vision")
        || codecs.starts_with("dvhe")
        || codecs.starts_with("dvh1")
        || codecs.starts_with("dvav")
        || codecs.starts_with("dav1");
    if dv_profile == 0 && dolby_vision {
        dv_profile = codecs
            .split('.')
            .nth(1)
            .and_then(|p| p.parse().ok())
            .unwrap_or(0);
    }
    if dv_profile > 0 {
        dolby_vision = true;
    }
    let hdr = if dolby_vision {
        dolby_vision_label(dv_profile, dv_compatibility)
    } else if input.vivid {
        "HDR Vivid".into()
    } else if input.hdr10_plus {
        "HDR10+".into()
    } else if input.color_transfer == COLOR_TRANSFER_HLG {
        "HLG".into()
    } else if input.color_transfer == COLOR_TRANSFER_ST2084 {
        "HDR10".into()
    } else {
        "SDR".into()
    };
    let hdr_picture = hdr != "SDR";
    HdrInfo {
        video_codec: video_codec(&input.mime, &input.codecs),
        resolution: resolution(input.width, input.height, input.rotation),
        hdr,
        frame_rate: frame_rate(input.frame_rate),
        bit_depth: bit_depth(input.luma_bitdepth, &input.codecs),
        audio_codec: audio_codec(&input.audio_mime, &input.audio_codecs),
        channels: channels(input.channels),
        language: language(&input.label, &input.language),
        audio_index: input.audio_index,
        audio_count: input.audio_count,
        hdr_picture,
        dolby_vision,
        dv_profile,
        dv_compatibility_id: dv_compatibility,
        dv_enhancement_layer: dv_el,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hevc_hdr10() -> TrackInput {
        TrackInput {
            mime: "video/hevc".into(),
            codecs: "hvc1.2.4.L120.90".into(),
            width: 1920,
            height: 1080,
            color_transfer: COLOR_TRANSFER_ST2084,
            color_space: COLOR_SPACE_BT2020,
            luma_bitdepth: 8,
            frame_rate: 23.976_025,
            audio_mime: "audio/ac3".into(),
            channels: 6,
            language: "eng".into(),
            audio_index: 2,
            audio_count: 2,
            ..Default::default()
        }
    }

    #[test]
    fn reads_hevc_main10_hdr10() {
        let info = detect(&hevc_hdr10());
        assert_eq!(info.video_codec, "HEVC");
        assert_eq!(info.resolution, "1080p");
        assert_eq!(info.hdr, "HDR10");
        assert_eq!(info.bit_depth.as_deref(), Some("10-bit"));
        assert_eq!(info.frame_rate.as_deref(), Some("23.976 fps"));
        assert_eq!(info.audio_codec.as_deref(), Some("AC-3"));
        assert_eq!(info.channels.as_deref(), Some("5.1"));
        assert_eq!(info.language.as_deref(), Some("英语"));
        assert_eq!(info.audio_index, 2);
    }

    #[test]
    fn reads_dolby_vision_p81_from_dvcc() {
        // profile_idc = 8 (0x10 >> 1), bl_signal_compatibility_id = 1 (0x10 >> 4).
        let input = TrackInput {
            mime: "video/dolby-vision".into(),
            codecs: "dvhe.08.06".into(),
            dv_config: "0100100010000000".into(),
            width: 3840,
            height: 2160,
            color_transfer: COLOR_TRANSFER_ST2084,
            luma_bitdepth: 10,
            ..Default::default()
        };
        let info = detect(&input);
        assert!(info.dolby_vision);
        assert_eq!(info.dv_profile, 8);
        assert_eq!(info.dv_compatibility_id, 1);
        assert_eq!(info.hdr, "Dolby Vision P8.1");
        assert_eq!(info.resolution, "4K");
    }

    #[test]
    fn reads_hlg_and_sdr() {
        let hlg = TrackInput {
            mime: "video/hevc".into(),
            codecs: "hvc1.2.4.L120.90".into(),
            color_transfer: COLOR_TRANSFER_HLG,
            luma_bitdepth: 10,
            ..Default::default()
        };
        assert_eq!(detect(&hlg).hdr, "HLG");
        let sdr = TrackInput {
            mime: "video/avc".into(),
            codecs: "avc1.64001E".into(),
            width: 640,
            height: 360,
            ..Default::default()
        };
        let info = detect(&sdr);
        assert_eq!(info.hdr, "SDR");
        assert_eq!(info.video_codec, "H.264");
        assert_eq!(info.bit_depth, None);
    }

    #[test]
    fn maps_av1_and_vp9_bit_depth() {
        assert_eq!(bit_depth(0, "av01.0.10M.08").as_deref(), Some("10-bit"));
        assert_eq!(bit_depth(0, "vp09.00.10.08").as_deref(), Some("10-bit"));
        assert_eq!(bit_depth(0, "av01.0.04M.08"), None);
    }

    #[test]
    fn unknown_transfer_is_sdr() {
        let info = detect(&TrackInput {
            mime: "video/avc".into(),
            color_transfer: -1,
            ..Default::default()
        });
        assert_eq!(info.hdr, "SDR");
        assert!(!info.hdr_picture);
    }
}
