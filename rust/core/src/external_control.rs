//! External-control diagnostics: which key/HTTP/package events may become a log line.
//!
//! Lines name packages, key names and view ids only: never a title, a keyword or an address.

use std::sync::OnceLock;

use regex::Regex;

fn package_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\A[A-Za-z0-9_.]{1,80}\z").expect("valid package pattern"))
}

fn control_type_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\A[a-z]{1,12}\z").expect("valid control type pattern"))
}

/// A package name as it is, bounded; anything that is not one becomes "?".
pub fn pkg(name: Option<&str>) -> String {
    match name {
        Some(value) if package_re().is_match(value) => value.to_string(),
        _ => "?".to_string(),
    }
}

pub fn key_name(code: Option<&str>) -> String {
    match code {
        None => "?".to_string(),
        Some(value) => value.strip_prefix("KEYCODE_").unwrap_or(value).to_string(),
    }
}

/// The line for a key press, or `None` when it is an ordinary press on the remote.
pub fn key_detail(
    code: Option<&str>,
    media: bool,
    virtual_device: bool,
    screen: Option<&str>,
) -> Option<String> {
    if !media && !virtual_device {
        return None;
    }
    // A key the system could not name tells nothing, and a Sony BRAVIA sends them from a virtual
    // device all the time: they used up every minute's lines.
    if !media && code == Some("KEYCODE_UNKNOWN") {
        return None;
    }
    Some(format!(
        "via=key key={} dev={} screen={}",
        key_name(code),
        if virtual_device { "virtual" } else { "device" },
        screen.unwrap_or("")
    ))
}

/// Only the three actions a person or an automation asks for; plugin chatter is not logged.
pub fn http_detail(job: Option<&str>, kind: Option<&str>, remote: Option<&str>) -> Option<String> {
    let job = job?;
    let local = matches!(
        remote,
        None | Some("127.") | Some("::1") | Some("0:0:0:0:0:0:0:1")
    ) || remote.is_some_and(|value| value.starts_with("127."));
    match job {
        "control" => Some(format!(
            "via=http do=control type={} from={}",
            match kind {
                Some(value) if control_type_re().is_match(value) => value,
                _ => "other",
            },
            if local { "local" } else { "lan" }
        )),
        "search" | "push" => Some(format!(
            "via=http do={job} from={}",
            if local { "local" } else { "lan" }
        )),
        _ => None,
    }
}

/// AndroidKeyEvent media/assist/search codes.
pub fn media_key(code: i32) -> bool {
    matches!(
        code,
        126 | 127
            | 85
            | 86
            | 87
            | 88
            | 89
            | 90
            | 272
            | 273
            | 274
            | 275
            | 130
            | 128
            | 222
            | 175
            | 84
            | 231
            | 219
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_press_on_the_remote_is_not_logged() {
        assert!(key_detail(
            Some("KEYCODE_DPAD_CENTER"),
            false,
            false,
            Some("VideoActivity")
        )
        .is_none());
        assert!(key_detail(Some("KEYCODE_BACK"), false, false, Some("HomeActivity")).is_none());
    }

    #[test]
    fn a_media_key_is_logged_from_any_device() {
        assert_eq!(
            key_detail(
                Some("KEYCODE_MEDIA_PAUSE"),
                true,
                false,
                Some("VideoActivity")
            )
            .unwrap(),
            "via=key key=MEDIA_PAUSE dev=device screen=VideoActivity"
        );
        assert_eq!(
            key_detail(
                Some("KEYCODE_MEDIA_NEXT"),
                true,
                true,
                Some("VideoActivity")
            )
            .unwrap(),
            "via=key key=MEDIA_NEXT dev=virtual screen=VideoActivity"
        );
    }

    #[test]
    fn a_remote_key_another_app_injected_is_logged() {
        assert_eq!(
            key_detail(
                Some("KEYCODE_DPAD_CENTER"),
                false,
                true,
                Some("VideoActivity")
            )
            .unwrap(),
            "via=key key=DPAD_CENTER dev=virtual screen=VideoActivity"
        );
        assert_eq!(
            key_detail(Some("1234"), false, true, Some("")).unwrap(),
            "via=key key=1234 dev=virtual screen="
        );
    }

    #[test]
    fn a_key_the_system_could_not_name_is_not_logged() {
        assert!(key_detail(Some("KEYCODE_UNKNOWN"), false, true, Some("HomeActivity")).is_none());
        assert!(key_detail(Some("KEYCODE_UNKNOWN"), false, false, Some("HomeActivity")).is_none());
        assert!(key_detail(Some("KEYCODE_UNKNOWN"), true, true, Some("HomeActivity")).is_some());
    }

    #[test]
    fn only_control_search_and_push_requests_are_logged() {
        assert_eq!(
            http_detail(Some("control"), Some("pause"), Some("192.168.1.20")).unwrap(),
            "via=http do=control type=pause from=lan"
        );
        assert_eq!(
            http_detail(Some("control"), Some("next"), Some("127.0.0.1")).unwrap(),
            "via=http do=control type=next from=local"
        );
        assert_eq!(
            http_detail(Some("control"), Some("http://x/y?z"), Some("10.0.0.2")).unwrap(),
            "via=http do=control type=other from=lan"
        );
        assert_eq!(
            http_detail(Some("control"), None, Some("10.0.0.2")).unwrap(),
            "via=http do=control type=other from=lan"
        );
        assert_eq!(
            http_detail(Some("search"), Some("anything"), Some("192.168.1.20")).unwrap(),
            "via=http do=search from=lan"
        );
        assert_eq!(
            http_detail(Some("push"), None, None).unwrap(),
            "via=http do=push from=local"
        );
        assert!(http_detail(Some("refresh"), Some("detail"), Some("127.0.0.1")).is_none());
        assert!(http_detail(Some("danmaku"), None, Some("127.0.0.1")).is_none());
        assert!(http_detail(None, None, Some("127.0.0.1")).is_none());
    }

    #[test]
    fn a_package_name_is_kept_and_anything_else_is_not() {
        assert_eq!(
            pkg(Some("com.xiaomi.voicecontrol")),
            "com.xiaomi.voicecontrol"
        );
        assert_eq!(
            pkg(Some("android.media.session.MediaController")),
            "android.media.session.MediaController"
        );
        assert_eq!(pkg(None), "?");
        assert_eq!(pkg(Some("http://example.com/a b")), "?");
        assert_eq!(pkg(Some(&"x".repeat(81))), "?");
    }

    #[test]
    fn key_names_drop_the_prefix_and_null_is_unknown() {
        assert_eq!(key_name(Some("KEYCODE_MEDIA_PLAY")), "MEDIA_PLAY");
        assert_eq!(key_name(Some("1234")), "1234");
        assert_eq!(key_name(Some("")), "");
        assert_eq!(key_name(None), "?");
    }

    #[test]
    fn media_keys_match_the_java_switch() {
        for code in [
            126, 127, 85, 86, 87, 88, 89, 90, 272, 273, 274, 275, 130, 128, 222, 175, 84, 231, 219,
        ] {
            assert!(media_key(code), "{code}");
        }
        for code in [0, 4, 23, 66, 129] {
            assert!(!media_key(code), "{code}");
        }
    }
}
