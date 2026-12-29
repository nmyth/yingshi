//! Guards for the protected Exo software-HEVC to MPV fallback. The decoder families, the 4K
//! target check, the DRM/SMB exclusions and the ARM-primary runtime gate are decided here.

const VIDEO_HEVC_MIME: &str = "video/hevc";

pub fn is_software_decoder(name: &str) -> bool {
    if name.trim().is_empty() {
        return false;
    }
    let name = name.to_lowercase();
    name.starts_with("ffmpeg")
        || name.starts_with("omx.google.")
        || name.starts_with("c2.android.")
        || name.starts_with("c2.google.")
        || name.contains("software")
        || name.starts_with("sw.")
}

pub fn is_target(decoder: &str, mime: &str, width: i32, height: i32) -> bool {
    if !is_software_decoder(decoder) {
        return false;
    }
    if mime != VIDEO_HEVC_MIME {
        return false;
    }
    if width <= 0 || height <= 0 {
        return false;
    }
    width.min(height) >= 2160 && width.max(height) >= 3840
}

pub fn is_allowed(mpv_available: bool, drm: bool, scheme: &str) -> bool {
    mpv_available && !drm && !scheme.eq_ignore_ascii_case("smb")
}

/// `abis` is the newline-joined `Build.SUPPORTED_ABIS`; the first entry is the runtime ABI.
pub fn is_arm_runtime(abis: &str) -> bool {
    if abis.is_empty() {
        return true;
    }
    let primary = abis.split('\n').next().unwrap_or_default();
    primary.eq_ignore_ascii_case("arm64-v8a") || primary.eq_ignore_ascii_case("armeabi-v7a")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_requires_a_software_decoder_hevc_and_4k() {
        assert!(is_target(
            "ffmpegLavc63.3.100-hevc",
            "video/hevc",
            3840,
            2160
        ));
        assert!(is_target(
            "ffmpegLavc63.3.100-hevc",
            "video/hevc",
            2160,
            3840
        ));
        assert!(is_target(
            "OMX.google.hevc.decoder",
            "video/hevc",
            3840,
            2160
        ));
        assert!(is_target(
            "c2.android.hevc.decoder",
            "video/hevc",
            3840,
            2160
        ));
        assert!(!is_target(
            "ffmpegLavc63.3.100-hevc",
            "video/hevc",
            1920,
            1080
        ));
        assert!(!is_target(
            "OMX.qcom.video.decoder.hevc",
            "video/hevc",
            3840,
            2160
        ));
        assert!(!is_target(
            "ffmpegLavc63.3.100-hevc",
            "video/avc",
            3840,
            2160
        ));
        assert!(!is_target("", "video/hevc", 3840, 2160));
    }

    #[test]
    fn software_names_match_case_insensitively() {
        assert!(is_software_decoder("FFMPEG-LAVC-hevc"));
        assert!(is_software_decoder("decoder.software.hevc"));
        assert!(is_software_decoder("c2.google.hevc.decoder"));
        assert!(is_software_decoder("sw.hevc"));
        assert!(!is_software_decoder("OMX.qcom.video.decoder.hevc"));
        assert!(!is_software_decoder(""));
        assert!(!is_software_decoder("   "));
    }

    #[test]
    fn fallback_needs_mpv_and_excludes_drm_and_smb() {
        assert!(is_allowed(true, false, "https"));
        assert!(!is_allowed(false, false, "https"));
        assert!(!is_allowed(true, true, "https"));
        assert!(!is_allowed(true, false, "smb"));
        assert!(!is_allowed(true, false, "SMB"));
    }

    #[test]
    fn only_arm_primary_runtimes_are_eligible() {
        assert!(is_arm_runtime("arm64-v8a\narmeabi-v7a"));
        assert!(is_arm_runtime("armeabi-v7a"));
        assert!(!is_arm_runtime("x86_64\nx86"));
        assert!(!is_arm_runtime("x86_64\narm64-v8a"));
        assert!(!is_arm_runtime("x86\narmeabi-v7a"));
        assert!(is_arm_runtime(""));
        assert!(!is_arm_runtime("\narm64-v8a"));
    }
}
