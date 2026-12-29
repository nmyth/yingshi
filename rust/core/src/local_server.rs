//! Safety guards for the embedded local file server.

/// A single path component accepted for upload or folder creation.
pub fn valid_file_name(name: Option<&str>) -> bool {
    let Some(name) = name else {
        return false;
    };
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|character| matches!(character, '/' | '\\' | '\0'))
}

/// Loopback remote-address spellings reported by NanoHTTPD sessions.
pub fn is_loopback_address(address: Option<&str>) -> bool {
    let Some(address) = address else {
        return false;
    };
    address.starts_with("127.") || address == "::1" || address == "0:0:0:0:0:0:0:1"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_one_safe_component() {
        assert!(valid_file_name(Some("movie.mkv")));
        assert!(valid_file_name(Some(".hidden")));
        assert!(valid_file_name(Some("剧集 01.zip")));
        assert!(!valid_file_name(None));
        assert!(!valid_file_name(Some("")));
        assert!(!valid_file_name(Some(".")));
        assert!(!valid_file_name(Some("..")));
        assert!(!valid_file_name(Some("a/b")));
        assert!(!valid_file_name(Some("a\\b")));
        assert!(!valid_file_name(Some("a\0b")));
    }

    #[test]
    fn only_loopback_spellings_are_local_requests() {
        assert!(is_loopback_address(Some("127.0.0.1")));
        assert!(is_loopback_address(Some("127.42.1.2")));
        assert!(is_loopback_address(Some("::1")));
        assert!(is_loopback_address(Some("0:0:0:0:0:0:0:1")));
        assert!(!is_loopback_address(None));
        assert!(!is_loopback_address(Some("")));
        assert!(!is_loopback_address(Some("localhost")));
        assert!(!is_loopback_address(Some("192.168.1.8")));
        assert!(!is_loopback_address(Some("::2")));
    }
}
