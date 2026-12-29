//! AiDj source identity and the plugin's "no results" error family. The source beans and the
//! exception chain stay in Java because they own the live objects.

use sha2::{Digest, Sha256};

pub const NO_RESULTS: &str = "未获取到筛选结果";
const MAX_DEPTH: usize = 8;

pub fn signature(
    key: &str,
    kind: i32,
    api: &str,
    ext: &str,
    jar: &str,
    categories: &str,
    header: &str,
) -> String {
    let value = format!(
        "{}\0{}\0{}\0{}\0{}\0{}\0{}",
        key, kind, api, ext, jar, categories, header
    );
    let digest = Sha256::digest(value.as_bytes());
    let mut result = String::with_capacity(digest.len() * 2);
    for part in digest {
        result.push_str(&format!("{:02x}", part));
    }
    result
}

pub fn no_results(messages: &[Option<String>]) -> bool {
    messages
        .iter()
        .take(MAX_DEPTH)
        .flatten()
        .any(|message| message.contains(NO_RESULTS))
}

pub fn no_results_json(input: &str) -> Result<bool, String> {
    let messages: Vec<Option<String>> =
        serde_json::from_str(input).map_err(|error| error.to_string())?;
    Ok(no_results(&messages))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_source_signature_is_the_sha256_of_the_seven_nul_separated_fields() {
        assert_eq!(
            "8afe673f825401c9e1e3617762a97a08cd9585c3114f48892fff37ee0c82bef0",
            signature("k", 3, "csp_AiDj", "e", "j", "c", "h")
        );
        assert_ne!(
            signature("k", 3, "csp_AiDj", "e", "j", "c", "h"),
            signature("k", 3, "csp_AiDjGuard", "e", "j", "c", "h")
        );
    }

    #[test]
    fn the_no_results_phrase_is_found_inside_the_first_eight_messages() {
        assert!(no_results(&[Some("未获取到筛选结果".to_string())]));
        assert!(no_results(&[
            None,
            Some("outer".to_string()),
            Some("wrapper: 未获取到筛选结果".to_string()),
        ]));
        assert!(!no_results(&[Some("timeout".to_string()), None]));
        assert!(!no_results(&[]));
    }

    #[test]
    fn messages_beyond_the_depth_cap_cannot_match() {
        let mut messages = vec![Some("timeout".to_string()); MAX_DEPTH];
        messages.push(Some(NO_RESULTS.to_string()));
        assert!(!no_results(&messages));
    }

    #[test]
    fn the_json_entry_point_accepts_nulls() {
        assert!(no_results_json(r#"["outer",null,"未获取到筛选结果"]"#).unwrap());
        assert!(!no_results_json(r#"[]"#).unwrap());
        assert!(no_results_json("not json").is_err());
    }
}
