//! Passive playback timing rules and the media-source label.
//!
//! The Java side owns the clock, the log sink and the session object; these functions decide
//! what a URL looks like, how much time to count and which state transition starts a buffer.

/// Where the media comes from, as labels only (never a host or an address).
pub fn via(url: Option<&str>) -> String {
    let value = url.unwrap_or("").trim();
    let Some(at) = value.find("://") else {
        return "via=other".to_string();
    };
    if at == 0 || at > 12 {
        return "via=other".to_string();
    }
    let scheme = value[..at].to_ascii_lowercase();
    if scheme.is_empty()
        || !scheme.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'+' || b == b'.' || b == b'-'
        })
    {
        return "via=other".to_string();
    }
    let rest = &value[at + 3..];
    let end = ['/', '?', '#']
        .iter()
        .filter_map(|c| rest.find(*c))
        .min()
        .unwrap_or(rest.len());
    let mut authority = &rest[..end];
    let mut path = rest[end..].to_ascii_lowercase();
    if let Some(query) = path.find('?') {
        path.truncate(query);
    }
    if let Some(at) = authority.rfind('@') {
        authority = &authority[at + 1..];
    }
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        match rest.find(']') {
            Some(close) => {
                let host = &rest[..close];
                let after = &rest[close + 1..];
                let port = after.strip_prefix(':').unwrap_or("");
                (host, port)
            }
            None => (authority, ""),
        }
    } else if let Some(colon) = authority.rfind(':') {
        if colon > 0 {
            (&authority[..colon], &authority[colon + 1..])
        } else {
            (authority, "")
        }
    } else {
        (authority, "")
    };
    let host = host.to_ascii_lowercase();
    let via = if host.starts_with("127.") || host == "localhost" || host == "::1" {
        if !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit()) {
            format!("local{port}")
        } else {
            "local".to_string()
        }
    } else if host.starts_with("10.") || host.starts_with("192.168.") || private_172(&host) {
        "lan".to_string()
    } else if host.is_empty() {
        "other".to_string()
    } else {
        "remote".to_string()
    };
    let kind = if path.ends_with(".m3u8") {
        "m3u8"
    } else if path.ends_with(".mpd") {
        "mpd"
    } else if [
        ".mp4", ".mkv", ".ts", ".flv", ".mov", ".avi", ".webm", ".m4v", ".rmvb",
    ]
    .iter()
    .any(|ext| path.ends_with(ext))
    {
        "file"
    } else {
        "other"
    };
    format!("via={via} scheme={scheme} kind={kind}")
}

fn private_172(host: &str) -> bool {
    let Some(rest) = host.strip_prefix("172.") else {
        return false;
    };
    let Some(dot) = rest.find('.') else {
        return false;
    };
    let Ok(second) = rest[..dot].parse::<u8>() else {
        return false;
    };
    (16..=31).contains(&second)
}

/// Time since the last mark, never negative.
pub fn account_delta(now: i64, mark: i64) -> i64 {
    now.wrapping_sub(mark).max(0)
}

/// 1 for played time, 2 for buffered time, 0 for neither.
pub fn count_kind(state: i32, play_requested: bool, ready: i64, seeking: bool) -> i32 {
    if play_requested && ready >= 0 && !seeking {
        if state == 3 {
            return 1;
        }
        if state == 2 {
            return 2;
        }
    }
    0
}

pub fn ready_at(next: i32, ready: i64, started: i64, mark: i64) -> i64 {
    if next == 3 && ready < 0 {
        mark.wrapping_sub(started)
    } else {
        ready
    }
}

pub fn starts_buffer(
    next: i32,
    state: i32,
    ready: i64,
    play_requested: bool,
    seeking: bool,
) -> bool {
    next == 2 && state != 2 && ready >= 0 && play_requested && !seeking
}

pub fn seeking_after_seek(state: i32) -> bool {
    state != 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_the_media_comes_from_is_said_in_labels_only() {
        assert_eq!(
            via(Some(
                "http://127.0.0.1:9978/proxy?do=ali&url=https://secret.example/a.m3u8"
            )),
            "via=local9978 scheme=http kind=other"
        );
        assert_eq!(
            via(Some("http://127.0.0.1:6677/play/abc.m3u8?token=1")),
            "via=local6677 scheme=http kind=m3u8"
        );
        assert_eq!(
            via(Some("https://cdn.secret.example/v/index.m3u8")),
            "via=remote scheme=https kind=m3u8"
        );
        assert_eq!(
            via(Some(
                "https://user:pass@secret.example:8443/v/Film.MKV?sign=x"
            )),
            "via=remote scheme=https kind=file"
        );
        assert_eq!(
            via(Some("http://192.168.1.20:5244/d/film.mp4")),
            "via=lan scheme=http kind=file"
        );
        assert_eq!(
            via(Some("http://[::1]/x")),
            "via=local scheme=http kind=other"
        );
        assert_eq!(
            via(Some("rtmp://live.secret.example/app/stream")),
            "via=remote scheme=rtmp kind=other"
        );
        assert_eq!(via(Some("magnet:?xt=urn:btih:abc")), "via=other");
        assert_eq!(via(None), "via=other");
        assert!(!via(Some("https://cdn.secret.example/v/index.m3u8")).contains("secret"));
    }

    #[test]
    fn private_172_ranges_are_lan_and_others_are_not() {
        assert!(private_172("172.16.0.1"));
        assert!(private_172("172.31.255.255"));
        assert!(!private_172("172.15.0.1"));
        assert!(!private_172("172.32.0.1"));
        assert!(!private_172("172.16"));
        assert!(!private_172("172.160.1.1"));
    }

    #[test]
    fn account_never_goes_negative() {
        assert_eq!(account_delta(1_500, 1_000), 500);
        assert_eq!(account_delta(1_000, 1_000), 0);
        assert_eq!(account_delta(500, 1_000), 0);
    }

    #[test]
    fn only_the_current_state_earns_time() {
        assert_eq!(count_kind(3, true, 10, false), 1);
        assert_eq!(count_kind(2, true, 10, false), 2);
        assert_eq!(count_kind(3, false, 10, false), 0);
        assert_eq!(count_kind(3, true, -1, false), 0);
        assert_eq!(count_kind(3, true, 10, true), 0);
        assert_eq!(count_kind(1, true, 10, false), 0);
    }

    #[test]
    fn readiness_is_stamped_once() {
        assert_eq!(ready_at(3, -1, 1_000, 1_250), 250);
        assert_eq!(ready_at(3, 250, 1_000, 2_000), 250);
        assert_eq!(ready_at(2, -1, 1_000, 2_000), -1);
    }

    #[test]
    fn a_buffer_starts_only_when_ready_and_playing() {
        assert!(starts_buffer(2, 3, 10, true, false));
        assert!(!starts_buffer(2, 2, 10, true, false));
        assert!(!starts_buffer(2, 3, -1, true, false));
        assert!(!starts_buffer(2, 3, 10, false, false));
        assert!(!starts_buffer(2, 3, 10, true, true));
        assert!(!starts_buffer(3, 3, 10, true, false));
    }

    #[test]
    fn a_buffered_seek_waits_for_the_next_ready_state() {
        assert!(seeking_after_seek(2));
        assert!(!seeking_after_seek(3));
    }
}
