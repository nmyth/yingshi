//! `RingLog` segment file names: `events-%019d-<uuid>.log`, and the strict
//! `events-[0-9]+-[a-f0-9-]+\.log` shape accepted when listing or resolving a segment.

pub fn segment_name(timestamp: i64, uuid: &str) -> String {
    format!("events-{timestamp:019}-{uuid}.log")
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn all_uuid_chars(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte) || byte == b'-')
}

pub fn valid(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("events-") else {
        return false;
    };
    let Some(body) = rest.strip_suffix(".log") else {
        return false;
    };
    let Some((digits, uuid)) = body.split_once('-') else {
        return false;
    };
    all_digits(digits) && all_uuid_chars(uuid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_name_is_zero_padded_to_nineteen_digits() {
        assert_eq!(
            "events-0000000000000000123-abc-def.log",
            segment_name(123, "abc-def")
        );
        assert_eq!(
            "events-0000001700000000000-abc.log",
            segment_name(1_700_000_000_000, "abc")
        );
    }

    #[test]
    fn the_generated_name_is_accepted() {
        let name = segment_name(1_700_000_000_000, "0f8fad5b-d9cb-469f-a165-70867728950e");
        assert!(valid(&name));
    }

    #[test]
    fn the_strict_shape_is_enforced() {
        assert!(valid("events-1-a.log"));
        assert!(valid("events-1--.log"));
        assert!(!valid("event-1-a.log"));
        assert!(!valid("events-1-a.txt"));
        assert!(!valid("events--a.log"));
        assert!(!valid("events-1-.log"));
        assert!(!valid("events-1-A.log"));
        assert!(!valid("events-1-a/b.log"));
        assert!(!valid("events-1a-b.log"));
        assert!(!valid(""));
    }
}
