//! External-player result routing and local file sharing decisions.

pub const ACTION_NONE: i32 = 0;
pub const ACTION_COMPLETED: i32 = 1;
pub const ACTION_SEEK: i32 = 2;

pub fn external_action(end_by: &str) -> i32 {
    match end_by {
        "playback_completion" => ACTION_COMPLETED,
        "user" => ACTION_SEEK,
        _ => ACTION_NONE,
    }
}

pub fn needs_file_share_uri(url: &str) -> bool {
    url.starts_with("file://") || url.starts_with('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_results_route_only_known_end_reasons() {
        assert_eq!(ACTION_COMPLETED, external_action("playback_completion"));
        assert_eq!(ACTION_SEEK, external_action("user"));
        assert_eq!(ACTION_NONE, external_action(""));
        assert_eq!(ACTION_NONE, external_action("system"));
        assert_eq!(ACTION_NONE, external_action("USER"));
    }

    #[test]
    fn local_and_file_urls_need_share_uri_conversion() {
        assert!(needs_file_share_uri("file:///sdcard/a.mp4"));
        assert!(needs_file_share_uri("/sdcard/a.mp4"));
        assert!(!needs_file_share_uri("https://example.com/a.mp4"));
        assert!(!needs_file_share_uri("content://media/a.mp4"));
        assert!(!needs_file_share_uri("FILE:///sdcard/a.mp4"));
    }
}
