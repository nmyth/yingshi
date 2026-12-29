//! Subtitle archive and MIME detection: the `.srt` family, the `.zip` wrapper, the
//! query/fragment stripping used when a source hands over a full URL and the MIME kind selected
//! from a subtitle path. Cache paths, Media3 constants and unzip stay on Android.

use serde::Serialize;

const EXTENSIONS: [&str; 7] = [".srt", ".ass", ".ssa", ".vtt", ".ttml", ".xml", ".dfxp"];
const ZIP: &str = ".zip";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MimeKind {
    Empty,
    Vtt,
    Ssa,
    Ttml,
    SubRip,
}

impl MimeKind {
    pub fn code(self) -> i32 {
        match self {
            Self::Empty => 0,
            Self::Vtt => 1,
            Self::Ssa => 2,
            Self::Ttml => 3,
            Self::SubRip => 4,
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Plan {
    pub zip: bool,
    pub supported: bool,
    pub extension: String,
}

fn strip_url_suffix(url: &str) -> &str {
    let query = url.find('?').unwrap_or(url.len());
    let fragment = url.find('#').unwrap_or(url.len());
    &url[..query.min(fragment)]
}

fn has_extension(text: &str, extension: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let lower = text.trim().to_lowercase();
    let path = if lower.contains("://") {
        strip_url_suffix(&lower)
    } else {
        lower.as_str()
    };
    path.ends_with(extension)
}

fn is_subtitle(text: &str) -> bool {
    EXTENSIONS
        .iter()
        .any(|extension| has_extension(text, extension))
}

fn subtitle_extension(name: &str, url: &str) -> String {
    for extension in EXTENSIONS {
        if has_extension(name, extension) {
            return extension.to_string();
        }
    }
    for extension in EXTENSIONS {
        if has_extension(url, extension) {
            return extension.to_string();
        }
    }
    String::new()
}

pub fn plan(name: &str, url: &str) -> Plan {
    let zip = has_extension(name, ZIP) || has_extension(url, ZIP);
    Plan {
        zip,
        supported: is_subtitle(name) || is_subtitle(url) || zip,
        extension: if zip {
            ZIP.to_string()
        } else {
            subtitle_extension(name, url)
        },
    }
}

pub fn plan_json(name: &str, url: &str) -> String {
    serde_json::to_string(&plan(name, url)).unwrap_or_default()
}

pub fn mime_kind(path: Option<&str>) -> MimeKind {
    let Some(path) = path.filter(|value| !value.is_empty()) else {
        return MimeKind::Empty;
    };
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".vtt") {
        MimeKind::Vtt
    } else if lower.ends_with(".ssa") || lower.ends_with(".ass") {
        MimeKind::Ssa
    } else if lower.ends_with(".ttml") || lower.ends_with(".xml") || lower.ends_with(".dfxp") {
        MimeKind::Ttml
    } else {
        MimeKind::SubRip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_subtitles_are_recognized() {
        assert_eq!(
            plan("movie.srt", ""),
            Plan {
                zip: false,
                supported: true,
                extension: ".srt".to_string()
            }
        );
        assert_eq!(plan("", "https://a/movie.ASS").extension, ".ass");
    }

    #[test]
    fn url_queries_and_fragments_do_not_hide_the_extension() {
        let plan = plan("", "https://a/sub.srt?token=1#t=10");
        assert!(plan.supported);
        assert_eq!(plan.extension, ".srt");
    }

    #[test]
    fn zip_archives_are_supported_but_not_subtitles() {
        let plan = plan("", "https://a/subtitles.ZIP?x=1");
        assert!(plan.zip);
        assert!(plan.supported);
        assert_eq!(plan.extension, ".zip");
    }

    #[test]
    fn the_name_wins_over_the_url() {
        let plan = plan("ep.ass", "https://a/ep.srt");
        assert_eq!(plan.extension, ".ass");
    }

    #[test]
    fn whitespace_is_trimmed_before_matching() {
        assert!(plan(" ep.vtt ", "").supported);
        assert_eq!(plan("", " https://a/ep.dfxp ").extension, ".dfxp");
    }

    #[test]
    fn unrelated_text_is_refused() {
        let result = plan("movie.mkv", "https://a/movie.mkv");
        assert!(!result.zip);
        assert!(!result.supported);
        assert_eq!(result.extension, "");
        assert!(!plan("", "").supported);
    }

    #[test]
    fn json_bundle_matches_the_struct() {
        assert_eq!(
            plan_json("a.srt", ""),
            r#"{"zip":false,"supported":true,"extension":".srt"}"#
        );
    }

    #[test]
    fn subtitle_mime_uses_case_insensitive_extension_table() {
        assert_eq!(mime_kind(None), MimeKind::Empty);
        assert_eq!(mime_kind(Some("")), MimeKind::Empty);
        assert_eq!(mime_kind(Some("movie.VTT")), MimeKind::Vtt);
        assert_eq!(mime_kind(Some("movie.ssa")), MimeKind::Ssa);
        assert_eq!(mime_kind(Some("movie.ASS")), MimeKind::Ssa);
        assert_eq!(mime_kind(Some("movie.ttml")), MimeKind::Ttml);
        assert_eq!(mime_kind(Some("movie.XML")), MimeKind::Ttml);
        assert_eq!(mime_kind(Some("movie.dfxp")), MimeKind::Ttml);
        assert_eq!(mime_kind(Some("movie.srt")), MimeKind::SubRip);
        assert_eq!(mime_kind(Some("movie.mkv")), MimeKind::SubRip);
    }

    #[test]
    fn subtitle_mime_keeps_the_existing_path_semantics() {
        assert_eq!(
            mime_kind(Some("https://a/movie.vtt?token=1")),
            MimeKind::SubRip
        );
        assert_eq!(mime_kind(Some("folder.vtt/episode")), MimeKind::SubRip);
    }

    #[test]
    fn subtitle_mime_codes_are_stable_for_jni() {
        assert_eq!(MimeKind::Empty.code(), 0);
        assert_eq!(MimeKind::Vtt.code(), 1);
        assert_eq!(MimeKind::Ssa.code(), 2);
        assert_eq!(MimeKind::Ttml.code(), 3);
        assert_eq!(MimeKind::SubRip.code(), 4);
    }
}
