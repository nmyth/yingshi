//! Image data URIs: metadata validation and payload extraction for the image cache. Base64
//! decoding and the cache itself stay on Android because they own `android.util.Base64`.

use serde::Serialize;

#[derive(Debug, PartialEq, Serialize)]
pub struct DataUri {
    pub mime: String,
    pub payload: String,
}

fn valid_mime(mime: &str) -> bool {
    let Some(rest) = mime.strip_prefix("image/") else {
        return false;
    };
    !rest.is_empty()
        && rest.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'+' | b'-')
        })
}

pub fn parse(url: &str) -> Option<DataUri> {
    if !url
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("data:"))
    {
        return None;
    }
    let comma = url.find(',')?;
    if comma < 5 {
        return None;
    }
    let metadata = url[5..comma].to_lowercase();
    let mime = metadata
        .split_once(';')
        .map_or(metadata.as_str(), |pair| pair.0);
    if !valid_mime(mime) || !metadata.ends_with(";base64") {
        return None;
    }
    Some(DataUri {
        mime: mime.to_string(),
        payload: url[comma + 1..].to_string(),
    })
}

pub fn parse_json(url: &str) -> String {
    match parse(url) {
        Some(value) => serde_json::to_string(&value).unwrap_or_else(|_| "{}".to_string()),
        None => "{}".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_data_uris_extract_the_mime_and_payload() {
        assert_eq!(
            Some(DataUri {
                mime: "image/png".to_string(),
                payload: "AAAA".to_string(),
            }),
            parse("data:image/png;base64,AAAA")
        );
        assert_eq!(
            Some(DataUri {
                mime: "image/svg+xml".to_string(),
                payload: "AA==".to_string(),
            }),
            parse("DATA:IMAGE/SVG+XML;BASE64,AA==")
        );
    }

    #[test]
    fn non_image_or_non_base64_metadata_is_rejected() {
        assert!(parse("data:text/plain;base64,AAAA").is_none());
        assert!(parse("data:image/png,AAAA").is_none());
        assert!(parse("data:image/png;base64;charset=utf-8,AAAA").is_none());
        assert!(parse("data:image/;base64,AAAA").is_none());
        assert!(parse("data:image/png;base64").is_none());
        assert!(parse("https://a/x.png").is_none());
    }

    #[test]
    fn empty_payload_is_kept_for_the_java_length_check() {
        assert_eq!(
            Some(DataUri {
                mime: "image/gif".to_string(),
                payload: String::new(),
            }),
            parse("data:image/gif;base64,")
        );
    }

    #[test]
    fn json_is_empty_for_invalid_input() {
        assert_eq!("{}", parse_json("data:text/plain;base64,AAAA"));
        assert!(parse_json("data:image/webp;base64,UklGRg==").contains("\"mime\":\"image/webp\""));
    }
}
