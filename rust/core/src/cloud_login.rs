//! Cloud-login chooser and wait accounting: which drive option wins, whether a repeat pick is
//! still inside its window, and how long source login dialogs kept a play address waiting. The
//! dialog views, `SystemClock` and plugin storage stay on Android.

/// A drive that already has login data wins; otherwise the first option.
pub fn choose_index(labels: &[String], quark: bool, baidu: bool) -> usize {
    for (index, label) in labels.iter().enumerate() {
        if quark && label.contains('夸') {
            return index;
        }
        if baidu && label.contains("嘟嘟") {
            return index;
        }
    }
    0
}

/// A second automatic pick inside the window would fight the user.
pub fn repeat_blocked(last_pick: i64, now: i64, window: i64) -> bool {
    now.wrapping_sub(last_pick) < window
}

/// `total,since` after one frame; `since` is -1 while no dialog is showing.
pub fn wait_update(showing: bool, total: i64, since: i64, now: i64) -> (i64, i64) {
    if showing && since < 0 {
        (total, now)
    } else if !showing && since >= 0 {
        (total.wrapping_add(now.wrapping_sub(since)), -1)
    } else {
        (total, since)
    }
}

/// Monotonic milliseconds spent in source login dialogs so far.
pub fn paused_millis(total: i64, since: i64, now: i64) -> i64 {
    if since < 0 {
        total
    } else {
        total.wrapping_add(now.wrapping_sub(since))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn a_drive_with_login_data_wins_otherwise_the_first() {
        let options = labels(&["夸父扫码登录", "优汐扫码登录", "嘟嘟扫码登录"]);
        assert_eq!(choose_index(&options, false, false), 0);
        assert_eq!(choose_index(&options, false, true), 2);
        assert_eq!(choose_index(&options, true, false), 0);
        assert_eq!(choose_index(&options, true, true), 0);
        assert_eq!(
            choose_index(&labels(&["优汐扫码登录", "嘟嘟扫码登录"]), false, true),
            1
        );
        assert_eq!(choose_index(&[], true, true), 0);
    }

    #[test]
    fn a_repeat_pick_is_blocked_inside_its_window() {
        assert!(repeat_blocked(1_000, 1_500, 2_000));
        assert!(repeat_blocked(1_000, 2_999, 2_000));
        assert!(!repeat_blocked(1_000, 3_000, 2_000));
        assert!(!repeat_blocked(1_000, 9_000, 2_000));
    }

    #[test]
    fn a_dialog_opens_once_and_closes_once() {
        assert_eq!(wait_update(true, 0, -1, 1_000), (0, 1_000));
        assert_eq!(wait_update(true, 0, 1_000, 1_200), (0, 1_000));
        assert_eq!(wait_update(false, 0, 1_000, 1_700), (700, -1));
        assert_eq!(wait_update(false, 700, -1, 2_000), (700, -1));
    }

    #[test]
    fn paused_time_grows_while_the_dialog_is_open() {
        assert_eq!(paused_millis(700, -1, 9_000), 700);
        assert_eq!(paused_millis(700, 1_000, 1_300), 1_000);
        assert_eq!(paused_millis(0, 0, 0), 0);
    }
}
