//! Default video-URL recognition used after configurable host rules have not decided.

use regex::Regex;
use std::sync::OnceLock;

fn sniffer() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"https?://[^ \t\n\x0B\x0C\r]{12,}\.(?:m3u8|mp4|mkv|flv|mp3|m4a|aac|mpd)(?:\?[^\r\n]*)?|https?://[^\r\n]*?video/tos[^ \t\n\x0B\x0C\r]*|rtmp:[^ \t\n\x0B\x0C\r]+",
        )
        .expect("default sniffer regex")
    })
}

/// Returns `None` for non-ASCII input so Java's UTF-16 regex remains authoritative there.
pub fn is_default_video(url: &str) -> Option<bool> {
    if !url.is_ascii() {
        return None;
    }
    if url.contains("url=http") || url.contains("v=http") || url.contains(".html") {
        return Some(false);
    }
    Some(sniffer().is_match(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_extensions_need_a_real_path_after_the_scheme() {
        assert_eq!(Some(true), is_default_video("http://example.com/video.mp4"));
        assert_eq!(
            Some(true),
            is_default_video("https://example.com/video.m3u8?token=abc")
        );
        assert_eq!(Some(false), is_default_video("http://a/b.mp4"));
    }

    #[test]
    fn special_video_paths_and_rtmp_are_recognized() {
        assert_eq!(Some(true), is_default_video("https://a/video/tos/object"));
        assert_eq!(Some(true), is_default_video("rtmp://a/live/stream"));
    }

    #[test]
    fn wrapper_pages_and_whitespace_are_rejected() {
        assert_eq!(
            Some(false),
            is_default_video("https://example.com/video.html?url=http://a/b.mp4")
        );
        assert_eq!(
            Some(false),
            is_default_video("https://example.com/video.html")
        );
        assert_eq!(Some(false), is_default_video("https://example.com/a b.mp4"));
    }

    #[test]
    fn non_ascii_input_returns_to_java() {
        assert_eq!(None, is_default_video("https://example.com/影视.mp4"));
    }
}
