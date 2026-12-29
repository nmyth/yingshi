//! RFC 3986 reference resolution and the poster URL repairs observed in source fields.
//!
//! The original implementation is a small Android-free string resolver. It is ported here
//! byte-for-byte in behaviour so URLs built by JavaScript plugins, spiders and redirect
//! handlers keep the same meaning after the move to Rust.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Indices {
    scheme_colon: i64,
    path: usize,
    query: usize,
    fragment: usize,
}

fn indices(uri: &str) -> Indices {
    let length = uri.len();
    if uri.is_empty() {
        return Indices {
            scheme_colon: -1,
            path: 0,
            query: 0,
            fragment: 0,
        };
    }

    let fragment = uri.find('#').unwrap_or(length);
    let query = match uri.find('?') {
        Some(index) if index <= fragment => index,
        _ => fragment,
    };
    let scheme_limit = match uri.find('/') {
        Some(index) if index <= query => index,
        _ => query,
    };
    let scheme_colon = match uri.find(':') {
        Some(index) if index as i64 <= scheme_limit as i64 => index as i64,
        _ => -1,
    };

    let authority = scheme_colon + 2 < query as i64
        && length as i64 > scheme_colon + 2
        && uri.as_bytes()[(scheme_colon + 1) as usize] == b'/'
        && uri.as_bytes()[(scheme_colon + 2) as usize] == b'/';
    let path = if authority {
        let start = (scheme_colon + 3) as usize;
        match uri[start..].find('/').map(|index| start + index) {
            Some(index) if index <= query => index,
            _ => query,
        }
    } else {
        (scheme_colon + 1) as usize
    };

    Indices {
        scheme_colon,
        path,
        query,
        fragment,
    }
}

fn remove_dot_segments(bytes: &mut Vec<u8>, offset: usize, limit: usize) -> String {
    let mut limit = limit;
    if offset >= limit {
        return String::from_utf8_lossy(bytes).into_owned();
    }

    let mut offset = offset;
    if bytes[offset] == b'/' {
        offset += 1;
    }
    let mut segment_start = offset;
    let mut index = offset;
    while index <= limit {
        let next_segment_start = if index == limit {
            index
        } else if bytes[index] == b'/' {
            index + 1
        } else {
            index += 1;
            continue;
        };

        if index == segment_start + 1 && bytes[segment_start] == b'.' {
            bytes.drain(segment_start..next_segment_start);
            limit -= next_segment_start - segment_start;
            index = segment_start;
        } else if index == segment_start + 2
            && bytes[segment_start] == b'.'
            && bytes[segment_start + 1] == b'.'
        {
            let previous = if segment_start >= 2 {
                bytes[..=segment_start - 2]
                    .iter()
                    .rposition(|byte| *byte == b'/')
                    .map(|position| position + 1)
                    .unwrap_or(0)
            } else {
                0
            };
            let remove_from = previous.max(offset);
            if remove_from <= next_segment_start {
                bytes.drain(remove_from..next_segment_start);
                limit -= next_segment_start - remove_from;
                segment_start = previous;
                index = previous;
            } else {
                segment_start = next_segment_start;
                index = next_segment_start;
            }
        } else {
            index += 1;
            segment_start = index;
        }
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Resolves `reference` against `base` following RFC 3986 section 5.2.
pub fn resolve(base_uri: &str, reference_uri: &str) -> String {
    let reference = indices(reference_uri);
    if reference.scheme_colon != -1 {
        let mut bytes = reference_uri.as_bytes().to_vec();
        return remove_dot_segments(&mut bytes, reference.path, reference.query);
    }

    let base = indices(base_uri);
    if reference.fragment == 0 {
        return format!("{}{}", &base_uri[..base.fragment], reference_uri);
    }
    if reference.query == 0 {
        return format!("{}{}", &base_uri[..base.query], reference_uri);
    }

    let mut bytes;
    if reference.path != 0 {
        let base_limit = (base.scheme_colon + 1) as usize;
        let mut joined = String::with_capacity(base_limit + reference_uri.len());
        joined.push_str(&base_uri[..base_limit]);
        joined.push_str(reference_uri);
        bytes = joined.into_bytes();
        return remove_dot_segments(
            &mut bytes,
            base_limit + reference.path,
            base_limit + reference.query,
        );
    }
    if reference_uri.starts_with('/') {
        let mut joined = String::with_capacity(base.path + reference_uri.len());
        joined.push_str(&base_uri[..base.path]);
        joined.push_str(reference_uri);
        bytes = joined.into_bytes();
        return remove_dot_segments(&mut bytes, base.path, base.path + reference.query);
    }
    if base.scheme_colon + 2 < base.path as i64 && base.path == base.query {
        let mut joined = String::with_capacity(base.path + reference_uri.len() + 1);
        joined.push_str(&base_uri[..base.path]);
        joined.push('/');
        joined.push_str(reference_uri);
        bytes = joined.into_bytes();
        return remove_dot_segments(&mut bytes, base.path, base.path + reference.query + 1);
    }

    let last_slash = base_uri[..base.query].rfind('/');
    let base_limit = last_slash.map(|index| index + 1).unwrap_or(base.path);
    let mut joined = String::with_capacity(base_limit + reference_uri.len());
    joined.push_str(&base_uri[..base_limit]);
    joined.push_str(reference_uri);
    bytes = joined.into_bytes();
    remove_dot_segments(&mut bytes, base.path, base_limit + reference.query)
}

fn java_trim(value: &str) -> &str {
    value.trim_matches(|character: char| character <= '\u{0020}')
}

/// Repairs only malformed poster URL forms actually observed in source image fields.
pub fn normalize_poster(value: &str) -> String {
    let mut url = java_trim(value).to_string();
    if url.starts_with("/空https://") || url.starts_with("/空http://") {
        url = url
            .strip_prefix("/空")
            .expect("checked /空 prefix")
            .to_string();
    }
    if url.starts_with("//") {
        url = format!("https:{url}");
    }
    for host in ["img.ffzy888.com", "img.liangzipic.com"] {
        let origin = format!("https://{host}");
        let doubled = format!("{origin}/{origin}/");
        if url.starts_with(&doubled) {
            url = url[origin.len() + 1..].to_string();
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::{normalize_poster, resolve};

    fn check(base: &str, reference: &str, expected: &str) {
        assert_eq!(resolve(base, reference), expected, "{reference}");
    }

    #[test]
    fn resolves_rfc3986_examples() {
        let base = "http://a/b/c/d;p?q";
        check(base, "g", "http://a/b/c/g");
        check(base, "./g", "http://a/b/c/g");
        check(base, "g/", "http://a/b/c/g/");
        check(base, "/g", "http://a/g");
        check(base, "//g", "http://g");
        check(base, "?y", "http://a/b/c/d;p?y");
        check(base, "g?y", "http://a/b/c/g?y");
        check(base, "#s", "http://a/b/c/d;p?q#s");
        check(base, "g#s", "http://a/b/c/g#s");
        check(base, "g?y#s", "http://a/b/c/g?y#s");
        check(base, ";x", "http://a/b/c/;x");
        check(base, "g;x", "http://a/b/c/g;x");
        check(base, "g;x?y#s", "http://a/b/c/g;x?y#s");
        check(base, "", "http://a/b/c/d;p?q");
        check(base, ".", "http://a/b/c/");
        check(base, "./", "http://a/b/c/");
        check(base, "..", "http://a/b/");
        check(base, "../", "http://a/b/");
        check(base, "../g", "http://a/b/g");
        check(base, "../..", "http://a/");
        check(base, "../../", "http://a/");
        check(base, "../../g", "http://a/g");
    }

    #[test]
    fn resolves_abnormal_examples() {
        let base = "http://a/b/c/d;p?q";
        check(base, "../../../g", "http://a/g");
        check(base, "../../../../g", "http://a/g");
        check(base, "/./g", "http://a/g");
        check(base, "/../g", "http://a/g");
        check(base, "g.", "http://a/b/c/g.");
        check(base, ".g", "http://a/b/c/.g");
        check(base, "g..", "http://a/b/c/g..");
        check(base, "..g", "http://a/b/c/..g");
        check(base, "./../g", "http://a/b/g");
        check(base, "./g/.", "http://a/b/c/g/");
        check(base, "g/./h", "http://a/b/c/g/h");
        check(base, "g/../h", "http://a/b/c/h");
        check(base, "g;x=1/./y", "http://a/b/c/g;x=1/y");
        check(base, "g;x=1/../y", "http://a/b/c/y");
        check(base, "g?y/./x", "http://a/b/c/g?y/./x");
        check(base, "g?y/../x", "http://a/b/c/g?y/../x");
        check(base, "g#s/./x", "http://a/b/c/g#s/./x");
        check(base, "g#s/../x", "http://a/b/c/g#s/../x");
    }

    #[test]
    fn keeps_unicode_and_query_bytes_intact() {
        check(
            "https://example.com/目录/页面.html?q=测试",
            "../下一集.m3u8?x=1",
            "https://example.com/下一集.m3u8?x=1",
        );
        check(
            "https://example.com/a/b",
            "?名字=影视",
            "https://example.com/a/b?名字=影视",
        );
    }

    #[test]
    fn resolves_authority_forms() {
        check("http://a", "//b/c", "http://b/c");
        check("http://a", "g", "http://a/g");
        check(
            "https://example.com/api/v1/",
            "item/1",
            "https://example.com/api/v1/item/1",
        );
    }

    #[test]
    fn poster_urls_repair_the_observed_malformed_forms() {
        assert_eq!(
            "https://img.ffzy888.com/upload/a.jpg",
            normalize_poster("/空https://img.ffzy888.com/https://img.ffzy888.com/upload/a.jpg")
        );
        assert_eq!(
            "https://image.example/poster.jpg",
            normalize_poster(" //image.example/poster.jpg ")
        );
    }

    #[test]
    fn poster_urls_keep_queries_headers_and_data_uris() {
        let proxy = "https://proxy.example/?url=https://img.ffzy888.com/a.jpg@Referer=https://origin.example/";
        assert_eq!(proxy, normalize_poster(proxy));
        assert_eq!(
            "data:image/png;base64,test",
            normalize_poster("data:image/png;base64,test")
        );
        assert_eq!("", normalize_poster(""));
    }

    #[test]
    fn poster_trim_matches_java_string_trim() {
        assert_eq!("\u{3000}https://a", normalize_poster("\u{3000}https://a "));
        assert_eq!("https://a", normalize_poster("\u{0001} https://a \r\n"));
    }
}
