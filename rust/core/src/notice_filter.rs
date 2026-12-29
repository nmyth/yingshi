//! The source/plugin notice `请求异常` is dropped on both display roads. The text may carry one
//! short tail after punctuation, but a longer sentence that merely starts with it stays.

fn space(character: char) -> bool {
    matches!(
        character,
        ' ' | '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | '\u{3000}'
    )
}

fn punctuation(character: char) -> bool {
    matches!(character, ':' | '：' | ',' | '，' | '!' | '！' | '。' | '.')
}

pub fn unwanted(text: &str) -> bool {
    let rest = text.trim_start_matches(space);
    let Some(rest) = rest.strip_prefix("请求异常") else {
        return false;
    };
    if rest.chars().all(space) {
        return true;
    }
    let rest = rest.trim_start_matches(space);
    let mut characters = rest.chars();
    let Some(mark) = characters.next() else {
        return false;
    };
    if !punctuation(mark) {
        return false;
    }
    let tail: Vec<char> = characters.collect();
    let Some(end) = tail.iter().rposition(|&character| !space(character)) else {
        return true;
    };
    let payload: String = tail[..=end].iter().collect();
    payload.encode_utf16().count() <= 40 && !payload.contains('\n')
}

const BILI_GUEST: &str = "哔哩游客模式，可前往【哔哔】主页扫码登录解锁高分辨率";

fn ad_count(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("已过滤视频中广告") else {
        return false;
    };
    let rest = rest.trim_start_matches(space);
    let mut characters = rest.chars();
    let Some(open) = characters.next() else {
        return false;
    };
    if !matches!(open, '(' | '（') {
        return false;
    }
    let rest: String = characters.collect();
    let digits = rest
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .count();
    if digits == 0 {
        return false;
    }
    let rest = &rest[digits..];
    let Some(rest) = rest.strip_prefix("条") else {
        return false;
    };
    matches!(rest, ")" | "）")
}

fn danmaku_loaded(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("弹幕【") else {
        return false;
    };
    let Some(close) = rest.find('】') else {
        return false;
    };
    let name = &rest[..close];
    if name.is_empty() || name.contains('\n') || name.encode_utf16().count() > 80 {
        return false;
    }
    let Some(rest) = rest[close + '】'.len_utf8()..].strip_prefix("加载成功") else {
        return false;
    };
    if rest.is_empty() {
        return true;
    }
    let rest =
        rest.trim_start_matches(|character| space(character) || matches!(character, '，' | ','));
    let Some(rest) = rest.strip_prefix('共') else {
        return false;
    };
    let rest = rest.trim_start_matches(space);
    let digits = rest
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .count();
    if digits == 0 {
        return false;
    }
    rest[digits..].trim_start_matches(space) == "条"
}

/// The audited plugin notices: the Bilibili guest line, the ad-count line, the danmaku-loaded line
/// and the ordinary `请求异常` filter.
pub fn silent_notice(text: &str) -> bool {
    text == BILI_GUEST || ad_count(text) || danmaku_loaded(text) || unwanted(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bare_notice_and_short_tails_are_unwanted() {
        assert!(unwanted("请求异常"));
        assert!(unwanted(" 请求异常 "));
        assert!(unwanted("　请求异常　"));
        assert!(unwanted("请求异常！"));
        assert!(unwanted("请求异常，请稍后重试"));
        assert!(unwanted("请求异常: timeout"));
        assert!(unwanted(
            "请求异常，abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMN"
        ));
    }

    #[test]
    fn other_notices_are_kept() {
        assert!(!unwanted(""));
        assert!(!unwanted("请求"));
        assert!(!unwanted("网络请求异常"));
        assert!(!unwanted("请求异常次数过多已暂停该片源"));
        assert!(!unwanted("加载失败\n请求异常"));
        assert!(!unwanted("请求异常\n请到设置里重新扫码登录"));
        assert!(!unwanted(
            "请求异常，abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNO"
        ));
        assert!(!unwanted("请求异常 abc"));
    }

    #[test]
    fn the_audited_plugin_notices_are_silent() {
        assert!(silent_notice("已过滤视频中广告(12条)"));
        assert!(silent_notice("已过滤视频中广告（3条）"));
        assert!(silent_notice("已过滤视频中广告 (3条)"));
        assert!(!silent_notice("已过滤视频中广告(3条)，请登录"));
        assert!(!silent_notice("已过滤视频中广告"));
        assert!(silent_notice(
            "哔哩游客模式，可前往【哔哔】主页扫码登录解锁高分辨率"
        ));
        assert!(silent_notice("弹幕【嫁金钗-1】加载成功"));
        assert!(silent_notice(
            "弹幕【孤独的美食家 第十一季-1】加载成功 共94条"
        ));
        assert!(silent_notice(
            "弹幕【孤独的美食家 第十一季-1】加载成功  共94条"
        ));
        assert!(silent_notice("弹幕【嫁金钗-1】加载成功，共1261条"));
        assert!(!silent_notice("弹幕【嫁金钗-1】加载成功 共94条，请登录"));
        assert!(!silent_notice("弹幕【嫁金钗-1】加载成功 共条"));
        assert!(!silent_notice("弹幕【嫁金钗-1】加载失败"));
        assert!(!silent_notice("弹幕【】加载成功"));
        assert!(!silent_notice("提示：弹幕【嫁金钗-1】加载成功"));
        assert!(!silent_notice("哔哩登陆模式"));
        assert!(!silent_notice(""));
        assert!(silent_notice("请求异常，请稍后重试"));
    }
}
