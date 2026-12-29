//! Crash-trail budgets: the newest-call window, the name/package-key shape and non-negative ages.
//! The memory-mapped file itself stays on Android because it outlives the process.

pub const MAX_CALLS: usize = 8;
pub const NAME_CAP: usize = 40;
pub const PACK_CAP: usize = 12;

/// Keep only `A-Za-z0-9_.$-`, then cap at 40 characters. Names never carry addresses or titles.
pub fn sanitize_name(value: &str) -> String {
    let mut out = String::with_capacity(value.len().min(NAME_CAP));
    for c in value.chars() {
        let keep = c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$' | '-');
        if keep {
            out.push(c);
        }
        if out.len() >= NAME_CAP {
            break;
        }
    }
    out
}

/// The plugin-package key is alphanumeric only and capped at 12 characters.
pub fn sanitize_pack(value: &str) -> String {
    let mut out = String::with_capacity(value.len().min(PACK_CAP));
    for c in value.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        }
        if out.len() >= PACK_CAP {
            break;
        }
    }
    out
}

/// Index of the first call to list: only the newest window is written, the count still says all.
pub fn newest_start(total: usize) -> usize {
    total.saturating_sub(MAX_CALLS)
}

/// A clock set back between write and exit record must not produce a negative age.
pub fn age(exit_time: i64, at: i64) -> i64 {
    exit_time.saturating_sub(at).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_everything_but_identifier_characters() {
        assert_eq!(
            sanitize_name("https://example.com/a b?x=1 片名"),
            "httpsexample.comabx1"
        );
        assert_eq!(
            sanitize_name("csp_AiNewMuOuGuard.search"),
            "csp_AiNewMuOuGuard.search"
        );
        assert_eq!(sanitize_name("a$b_c-d.e"), "a$b_c-d.e");
        assert_eq!(sanitize_name(""), "");
    }

    #[test]
    fn names_stop_at_forty_characters() {
        let long = "x".repeat(80);
        assert_eq!(sanitize_name(&long).len(), NAME_CAP);
        assert_eq!(sanitize_name(&long), "x".repeat(NAME_CAP));
    }

    #[test]
    fn package_keys_are_alphanumeric_and_short() {
        assert_eq!(sanitize_pack("1a2b3c4d"), "1a2b3c4d");
        assert_eq!(sanitize_pack(" \t#@"), "");
        assert_eq!(sanitize_pack("1a2b-3c4d!xyz"), "1a2b3c4dxyz");
        assert_eq!(sanitize_pack("0123456789abcdef"), "0123456789ab");
        assert_eq!(sanitize_pack(""), "");
    }

    #[test]
    fn only_the_newest_calls_are_listed() {
        assert_eq!(newest_start(0), 0);
        assert_eq!(newest_start(MAX_CALLS), 0);
        assert_eq!(newest_start(MAX_CALLS + 1), 1);
        assert_eq!(newest_start(70), 62);
        assert_eq!(newest_start(usize::MAX), usize::MAX - MAX_CALLS);
    }

    #[test]
    fn ages_never_go_negative_or_wrap() {
        assert_eq!(age(1_500, 400), 1_100);
        assert_eq!(age(100, 800), 0);
        assert_eq!(age(-1, 900), 0);
        assert_eq!(age(i64::MAX, i64::MIN), i64::MAX);
        assert_eq!(age(i64::MIN, i64::MAX), 0);
    }
}
