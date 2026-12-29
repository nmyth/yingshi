//! Live-playlist text primitives: M3U detection, `key="value"` attribute extraction, the
//! space-separated keyword fallback and the channel name after the last usable comma. Groups,
//! channels, catch-up beans and the setting state machine stay on Android.

/// Java's `String.trim`: only characters at or below U+0020.
fn trim(value: &str) -> &str {
    value.trim_matches(|character: char| character <= ' ')
}

/// Any line that carries `#EXTM3U` and no `#genre#`.
pub fn is_m3u(text: &str) -> bool {
    text.lines()
        .any(|line| line.contains("#EXTM3U") && !line.contains("#genre#"))
}

/// The value of `key="…"`, taking the rightmost complete occurrence like Java's greedy `.*`.
pub fn extract_attr(line: &str, key: &str) -> Option<String> {
    let line = trim(line);
    let needle = format!("{key}=\"");
    let mut cursor = line.len();
    while let Some(found) = line[..cursor].rfind(&needle) {
        let start = found + needle.len();
        if let Some(close) = line[start..].find('"') {
            return Some(trim(&line[start..start + close]).to_string());
        }
        cursor = found;
        if cursor == 0 {
            break;
        }
    }
    None
}

/// The text after the last comma that leaves something behind, like Java's `.*,(.+?)$`.
pub fn extract_name(line: &str) -> Option<String> {
    let line = trim(line);
    let mut cursor = line.len();
    while let Some(found) = line[..cursor].rfind(',') {
        let start = found + 1;
        if start < line.len() {
            return Some(trim(&line[start..]).to_string());
        }
        cursor = found;
        if cursor == 0 {
            break;
        }
    }
    None
}

/// The first space-separated token containing one of the keywords, cut at the second `=`.
pub fn extract_keyword(line: &str, keywords: &[&str]) -> String {
    for token in line.split(' ') {
        for keyword in keywords {
            if !token.contains(keyword) {
                continue;
            }
            let mut parts = token.split('=');
            let _ = parts.next();
            return parts.next().unwrap_or("").replace('"', "");
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m3u_needs_extm3u_and_rejects_a_genre_line() {
        assert!(is_m3u("#EXTM3U\n#EXTINF:-1,CCTV1\nhttp://a/1"));
        assert!(is_m3u("junk\n  #EXTM3U x\n"));
        assert!(!is_m3u("#EXTM3U #genre#\n#EXTINF:-1,CCTV1"));
        assert!(!is_m3u("#EXTINF:-1,CCTV1\nhttp://a/1"));
        assert!(!is_m3u(""));
    }

    #[test]
    fn attributes_take_the_rightmost_complete_value() {
        let line = r#"#EXTINF:-1 tvg-name="CCTV1" group-title="央视",CCTV1"#;
        assert_eq!(Some("CCTV1".to_string()), extract_attr(line, "tvg-name"));
        assert_eq!(Some("央视".to_string()), extract_attr(line, "group-title"));
        assert_eq!(
            Some("B".to_string()),
            extract_attr(r#"a tvg-id="A" tvg-id="B""#, "tvg-id")
        );
        assert_eq!(
            Some(String::new()),
            extract_attr(r#"a tvg-name="" b"#, "tvg-name")
        );
        assert_eq!(None, extract_attr("no attributes", "tvg-name"));
        assert_eq!(
            None,
            extract_attr(r#"a tvg-name="unterminated"#, "tvg-name")
        );
    }

    #[test]
    fn the_channel_name_follows_the_last_non_empty_comma() {
        assert_eq!(
            Some("CCTV1".to_string()),
            extract_name("#EXTINF:-1 tvg-name=\"CCTV1\",CCTV1")
        );
        assert_eq!(Some("b,".to_string()), extract_name("a,b,"));
        assert_eq!(None, extract_name("no comma"));
        assert_eq!(None, extract_name(""));
    }

    #[test]
    fn keyword_extraction_cuts_at_the_second_equals_sign() {
        let line = "x tvg-url=\"http://epg/1\" other";
        assert_eq!(
            "http://epg/1",
            extract_keyword(line, &["tvg-url=", "url-tvg="])
        );
        assert_eq!(
            "a",
            extract_keyword("url-tvg=a=b", &["tvg-url=", "url-tvg="])
        );
        assert_eq!("", extract_keyword("nothing", &["tvg-url="]));
        assert_eq!("", extract_keyword("tvg-url=", &["tvg-url="]));
    }
}
