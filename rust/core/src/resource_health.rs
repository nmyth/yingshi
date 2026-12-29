//! Resource-health classification: transient versus invalid, cancellation and detail/playback gates.
//!
//! The Java side owns the live exception types, `Vod`/`Result` objects and the TTL maps; these
//! functions decide what the observed text means.

use std::sync::OnceLock;

use regex::Regex;

pub const AVAILABLE: i32 = 0;
pub const INVALID: i32 = 1;
pub const TRANSIENT: i32 = 2;

fn http_status_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\b(?:401|403|429|5\d\d)\b").expect("valid status pattern"))
}

fn contains_any(value: &str, tokens: &[&str]) -> bool {
    tokens.iter().any(|token| value.contains(token))
}

pub fn failure_status(transient_type: bool, messages: &str) -> i32 {
    if transient_type {
        return TRANSIENT;
    }
    let message = messages.to_lowercase();
    if contains_any(
        &message,
        &[
            "timeout",
            "timed out",
            "socket",
            "connection",
            "unknown host",
            "dns",
            "network",
            "tls",
            "ssl",
            "proxy",
            "cancel",
            "interrupted",
            "captcha",
            "challenge",
            "forbidden",
            "unauthorized",
            "permission",
            "login",
            "sign in",
            "验证码",
            "验证失败",
            "网络",
            "超时",
            "连接",
            "登录",
            "登陆",
            "权限",
            "频繁",
            "限流",
        ],
    ) || http_status_re().is_match(&message)
    {
        return TRANSIENT;
    }
    // An API route or signed media URL returning 404/410 is not proof that the resource itself
    // disappeared. Only an explicit resource error is.
    if contains_any(
        &message,
        &[
            "resource not found",
            "video not found",
            "resource expired",
            "资源不存在",
            "资源失效",
            "资源已失效",
            "资源无效",
            "资源已过期",
            "资源已删除",
            "资源已下架",
            "影片不存在",
            "视频不存在",
            "内容不存在",
            "分享已取消",
            "分享已失效",
            "分享不存在",
            "链接已失效",
            "文件已删除",
        ],
    ) {
        return INVALID;
    }
    TRANSIENT
}

pub fn is_cancellation(cancel_type: bool, messages: &str) -> bool {
    cancel_type
        || contains_any(
            &messages.to_lowercase(),
            &["canceled", "cancelled", "interrupted"],
        )
}

pub fn detail_status(
    result_null: bool,
    has_msg: bool,
    message: &str,
    list_empty: bool,
    has_playable: bool,
) -> i32 {
    if result_null {
        return TRANSIENT;
    }
    if has_msg {
        return failure_status(false, message);
    }
    if list_empty {
        return INVALID;
    }
    if has_playable {
        AVAILABLE
    } else {
        INVALID
    }
}

pub fn playback_status(
    error_status: i32,
    result_null: bool,
    has_msg: bool,
    message: &str,
    url_empty: bool,
) -> i32 {
    if error_status >= 0 {
        return error_status;
    }
    if result_null {
        return TRANSIENT;
    }
    if has_msg {
        return failure_status(false, message);
    }
    if url_empty {
        INVALID
    } else {
        AVAILABLE
    }
}

pub fn is_search_card(has_id: bool, has_name: bool, folder: bool, action: bool) -> bool {
    has_id && has_name && !folder && !action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_text_is_transient_and_explicit_missing_text_is_invalid() {
        assert_eq!(failure_status(false, " timed out"), TRANSIENT);
        assert_eq!(failure_status(false, " HTTP 404"), TRANSIENT);
        assert_eq!(failure_status(false, "资源已下架"), INVALID);
        assert_eq!(failure_status(false, "请登录后查看，资源不存在"), TRANSIENT);
        assert_eq!(
            failure_status(false, "HTTP 403 resource not found"),
            TRANSIENT
        );
        assert_eq!(failure_status(false, "invalid JSON"), TRANSIENT);
        assert_eq!(failure_status(true, "资源不存在"), TRANSIENT);
    }

    #[test]
    fn cancellation_can_come_from_the_type_or_the_text() {
        assert!(is_cancellation(true, ""));
        assert!(is_cancellation(false, " Canceled"));
        assert!(is_cancellation(false, "outer interrupted"));
        assert!(!is_cancellation(false, "timeout"));
    }

    #[test]
    fn detail_status_needs_a_response_and_a_playable_episode() {
        assert_eq!(detail_status(true, false, "", false, false), TRANSIENT);
        assert_eq!(
            detail_status(false, true, "HTTP 503", false, false),
            TRANSIENT
        );
        assert_eq!(detail_status(false, false, "", true, false), INVALID);
        assert_eq!(detail_status(false, false, "", false, false), INVALID);
        assert_eq!(detail_status(false, false, "", false, true), AVAILABLE);
    }

    #[test]
    fn playback_status_prefers_the_error_then_the_result() {
        assert_eq!(
            playback_status(TRANSIENT, false, false, "", false),
            TRANSIENT
        );
        assert_eq!(playback_status(-1, true, false, "", false), TRANSIENT);
        assert_eq!(
            playback_status(-1, false, true, "HTTP 503", false),
            TRANSIENT
        );
        assert_eq!(playback_status(-1, false, false, "", true), INVALID);
        assert_eq!(playback_status(-1, false, false, "", false), AVAILABLE);
    }

    #[test]
    fn navigation_rows_are_not_search_cards() {
        assert!(!is_search_card(false, true, false, false));
        assert!(!is_search_card(true, true, true, false));
        assert!(!is_search_card(true, true, false, true));
        assert!(is_search_card(true, true, false, false));
    }
}
