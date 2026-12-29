//! HTTP byte-range parsing for the local file server.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpRange {
    pub start: i64,
    pub end: i64,
    pub length: i64,
    pub valid: bool,
    pub requested: bool,
}

impl HttpRange {
    fn invalid() -> Self {
        Self {
            start: 0,
            end: 0,
            length: 0,
            valid: false,
            requested: false,
        }
    }
}

fn trim_java_ascii(value: &str) -> &str {
    value.trim_matches(|character: char| (character as u32) <= 0x20)
}

/// `None` asks Java to handle non-ASCII headers or an invalid file length.
pub fn parse(
    file_len: i64,
    range_header: Option<&str>,
    if_range: Option<&str>,
    etag: &str,
) -> Option<HttpRange> {
    if file_len < 0
        || !range_header.is_none_or(str::is_ascii)
        || !if_range.is_none_or(str::is_ascii)
        || !etag.is_ascii()
    {
        return None;
    }
    let mut range_header = range_header;
    if if_range.is_some_and(|value| value != etag) {
        range_header = None;
    }
    let Some(range_header) = range_header else {
        return Some(HttpRange {
            start: 0,
            end: file_len - 1,
            length: file_len,
            valid: true,
            requested: false,
        });
    };
    let Some(range) = range_header.strip_prefix("bytes=") else {
        return Some(HttpRange {
            start: 0,
            end: file_len - 1,
            length: file_len,
            valid: true,
            requested: false,
        });
    };
    let range = trim_java_ascii(range);
    if range.contains(',') {
        return Some(HttpRange::invalid());
    }
    let bounds: Vec<&str> = range.split('-').collect();
    if bounds.len() != 2 {
        return Some(HttpRange::invalid());
    }
    let first = trim_java_ascii(bounds[0]);
    let last = trim_java_ascii(bounds[1]);
    if first.is_empty() {
        let Ok(suffix) = last.parse::<i64>() else {
            return Some(HttpRange::invalid());
        };
        if file_len <= 0 || suffix <= 0 {
            return Some(HttpRange::invalid());
        }
        let length = suffix.min(file_len);
        return Some(HttpRange {
            start: file_len - length,
            end: file_len - 1,
            length,
            valid: true,
            requested: true,
        });
    }
    let Ok(start) = first.parse::<i64>() else {
        return Some(HttpRange::invalid());
    };
    let end = if last.is_empty() {
        file_len - 1
    } else {
        let Ok(end) = last.parse::<i64>() else {
            return Some(HttpRange::invalid());
        };
        end
    };
    if start < 0 || start >= file_len || end < start {
        return Some(HttpRange::invalid());
    }
    let end = end.min(file_len - 1);
    Some(HttpRange {
        start,
        end,
        length: end - start + 1,
        valid: true,
        requested: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_stale_range_headers_return_the_whole_file() {
        let whole = HttpRange {
            start: 0,
            end: 9,
            length: 10,
            valid: true,
            requested: false,
        };
        assert_eq!(Some(whole), parse(10, None, None, "etag"));
        assert_eq!(Some(whole), parse(10, Some("items=0-2"), None, "etag"));
        assert_eq!(
            Some(whole),
            parse(10, Some("bytes=2-4"), Some("old"), "etag")
        );
    }

    #[test]
    fn closed_open_and_suffix_ranges_are_resolved() {
        assert_eq!(
            Some(HttpRange {
                start: 2,
                end: 4,
                length: 3,
                valid: true,
                requested: true
            }),
            parse(10, Some("bytes= 2 - 4 "), Some("etag"), "etag")
        );
        assert_eq!(5, parse(10, Some("bytes=5-"), None, "etag").unwrap().length);
        assert_eq!(
            HttpRange {
                start: 7,
                end: 9,
                length: 3,
                valid: true,
                requested: true
            },
            parse(10, Some("bytes=-3"), None, "etag").unwrap()
        );
        assert_eq!(
            10,
            parse(10, Some("bytes=-30"), None, "etag").unwrap().length
        );
        assert_eq!(9, parse(10, Some("bytes=0-999"), None, "etag").unwrap().end);
    }

    #[test]
    fn invalid_ranges_are_rejected() {
        for header in [
            "bytes=1-2,4-5",
            "bytes=5-2",
            "bytes=-0",
            "bytes=10-",
            "bytes=abc",
            "bytes=1",
            "bytes=1+2",
        ] {
            assert!(
                !parse(10, Some(header), None, "etag").unwrap().valid,
                "{header}"
            );
        }
    }

    #[test]
    fn non_ascii_or_negative_lengths_use_the_java_fallback() {
        assert_eq!(None, parse(10, Some("bytes=1-2\u{3000}"), None, "etag"));
        assert_eq!(None, parse(10, None, None, "etag\u{0080}"));
        assert_eq!(None, parse(-1, None, None, "etag"));
    }
}
