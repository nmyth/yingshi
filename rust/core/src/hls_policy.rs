//! HLS evidence used by engine format recovery: an explicit HLS MIME or, for an unspecified
//! source, an `.m3u8` path. A generic I/O error alone must not reinterpret a URL.

const HLS_MIMES: [&str; 6] = [
    "application/x-mpegurl",
    "application/vnd.apple.mpegurl",
    "audio/mpegurl",
    "audio/x-mpegurl",
    "hls",
    "m3u8",
];

fn normalize_mime(format: &str) -> String {
    let base = match format.find(';') {
        Some(index) => &format[..index],
        None => format,
    };
    base.trim().to_lowercase()
}

fn is_hls_mime(mime: &str) -> bool {
    HLS_MIMES.contains(&mime)
}

fn is_unspecified_mime(mime: &str) -> bool {
    mime.is_empty() || mime == "application/octet-stream" || mime == "binary/octet-stream"
}

fn valid_scheme(scheme: &str) -> bool {
    let mut bytes = scheme.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return false,
    }
    bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
}

/// Characters `java.net.URI` rejects in the path; anything odd returns to Java.
fn safe_text(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte < 0x20 || byte == 0x7f || byte >= 0x80 {
            return false;
        }
        if byte == b'%' {
            if index + 2 >= bytes.len()
                || !bytes[index + 1].is_ascii_hexdigit()
                || !bytes[index + 2].is_ascii_hexdigit()
            {
                return false;
            }
            index += 3;
            continue;
        }
        if matches!(
            byte,
            b' ' | b'\\' | b'"' | b'<' | b'>' | b'{' | b'}' | b'|' | b'^' | b'`' | b'[' | b']'
        ) {
            return false;
        }
        index += 1;
    }
    true
}

fn path_of(url: &str) -> Option<&str> {
    if !safe_text(url) {
        return None;
    }
    let trimmed = url.trim();
    let cut = trimmed
        .find(|ch: char| matches!(ch, '?' | '#'))
        .unwrap_or(trimmed.len());
    let before = &trimmed[..cut];
    if let Some(rest) = before.strip_prefix("//") {
        return Some(authority_path(rest));
    }
    if let Some(scheme_end) = before.find("://") {
        if !valid_scheme(&before[..scheme_end]) {
            return None;
        }
        return Some(authority_path(&before[scheme_end + 3..]));
    }
    if before.contains(':') {
        return None;
    }
    Some(before)
}

fn authority_path(rest: &str) -> &str {
    match rest.find('/') {
        Some(index) => &rest[index..],
        None => "",
    }
}

/// 1 for HLS evidence, 0 for a confident negative, -1 when Java's URI parser must decide.
pub fn evidence(format: &str, url: &str) -> i32 {
    let mime = normalize_mime(format);
    if is_hls_mime(&mime) {
        return 1;
    }
    if !is_unspecified_mime(&mime) {
        return 0;
    }
    if url.trim().is_empty() {
        return 0;
    }
    match path_of(url) {
        Some(path) => i32::from(path.to_lowercase().ends_with(".m3u8")),
        None => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_explicit_hls_mime_wins_over_the_url() {
        assert_eq!(
            1,
            evidence("application/vnd.apple.mpegurl", "https://a/x.mp4")
        );
        assert_eq!(1, evidence("application/x-mpegurl; charset=utf-8", ""));
        assert_eq!(1, evidence("HLS", ""));
        assert_eq!(1, evidence("m3u8", ""));
    }

    #[test]
    fn other_explicit_mimes_are_a_negative() {
        assert_eq!(0, evidence("video/mp4", "https://a/x.m3u8"));
        assert_eq!(0, evidence("text/html; charset=utf-8", "https://a/x.m3u8"));
    }

    #[test]
    fn an_unspecified_source_uses_the_m3u8_path() {
        assert_eq!(1, evidence("", "https://a/x.m3u8?t=1"));
        assert_eq!(1, evidence("", "HTTPS://A/X.M3U8#frag"));
        assert_eq!(1, evidence("application/octet-stream", "https://a/x.m3u8"));
        assert_eq!(1, evidence("binary/octet-stream", "x.m3u8"));
        assert_eq!(1, evidence("", "//cdn.example/x.m3u8"));
        assert_eq!(0, evidence("", "https://a/x.mp4"));
        assert_eq!(0, evidence("", "https://a/b.m3u8/x.mp4"));
        assert_eq!(0, evidence("", "https://a"));
    }

    #[test]
    fn blank_sources_have_no_evidence() {
        assert_eq!(0, evidence("", ""));
        assert_eq!(0, evidence("", "   "));
    }

    #[test]
    fn questionable_urls_return_to_java() {
        assert_eq!(-1, evidence("", "https://a/b c.m3u8"));
        assert_eq!(-1, evidence("", "https://a/b\\c.m3u8"));
        assert_eq!(-1, evidence("", "https://a/b%2.m3u8"));
        assert_eq!(-1, evidence("", "mailto:x@y"));
    }
}
