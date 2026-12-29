//! Catch-up template tokens: which `${…}`/`{…}` placeholders exist and how each one is filled.
//! The common numeric date patterns are expanded here; URL appending stays on Android because it
//! owns `URI`.

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub token: String,
    pub kind: &'static str,
    pub format: String,
}

fn classify(group: &str) -> (&'static str, String) {
    let Some(open) = group.find('{') else {
        return ("none", String::new());
    };
    let Some(close) = group[open + 1..].find('}') else {
        return ("none", String::new());
    };
    let tag = &group[open + 1..open + 1 + close];
    if tag.is_empty() {
        return ("none", String::new());
    }
    let paren = tag.find(')');
    if tag.starts_with("(b") {
        if let Some(paren) = paren {
            return ("start", tag[paren + 1..].to_string());
        }
    }
    if tag.starts_with("(e") {
        if let Some(paren) = paren {
            return ("end", tag[paren + 1..].to_string());
        }
    }
    if tag.starts_with("utcend:") {
        return ("utcEnd", String::new());
    }
    if tag.starts_with("utc:") {
        return ("utcStart", String::new());
    }
    ("none", String::new())
}

pub fn tokens(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let (start, brace) =
            if bytes[index] == b'$' && index + 1 < bytes.len() && bytes[index + 1] == b'{' {
                (index, index + 1)
            } else if bytes[index] == b'{' {
                (index, index)
            } else {
                index += 1;
                continue;
            };
        let Some(close) = source[brace + 1..].find('}') else {
            index += 1;
            continue;
        };
        let end = brace + 1 + close + 1;
        let group = &source[start..end];
        let (kind, format) = classify(group);
        found.push(Token {
            token: group.to_string(),
            kind,
            format,
        });
        index = end;
    }
    found
}

pub fn tokens_json(source: &str) -> String {
    serde_json::to_string(&tokens(source)).unwrap_or_else(|_| "[]".to_string())
}

/// Days since the Unix epoch to a proleptic Gregorian date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if month <= 2 { year + 1 } else { year },
        month as u32,
        day as u32,
    )
}

fn numeric(out: &mut String, value: u32, count: usize) {
    if count == 1 {
        out.push_str(&value.to_string());
    } else {
        out.push_str(&format!("{value:02}"));
    }
}

struct Civil {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    millis: u32,
}

/// Only the patterns that appear in catch-up templates; everything else returns to Java.
fn push_field(out: &mut String, letter: char, count: usize, civil: &Civil) -> Option<()> {
    match letter {
        'y' if (1..=19).contains(&count) && civil.year >= 0 => {
            if count == 2 {
                out.push_str(&format!("{:02}", civil.year % 100));
            } else {
                out.push_str(&format!("{:0width$}", civil.year, width = count));
            }
        }
        'M' if count <= 2 => numeric(out, civil.month, count),
        'd' if count <= 2 => numeric(out, civil.day, count),
        'H' if count <= 2 => numeric(out, civil.hour, count),
        'h' if count <= 2 => numeric(
            out,
            if civil.hour % 12 == 0 {
                12
            } else {
                civil.hour % 12
            },
            count,
        ),
        'm' if count <= 2 => numeric(out, civil.minute, count),
        's' if count <= 2 => numeric(out, civil.second, count),
        'S' if (1..=9).contains(&count) => {
            let fraction = format!("{:09}", civil.millis * 1_000_000);
            out.push_str(&fraction[..count]);
        }
        _ => return None,
    }
    Some(())
}

fn format_pattern(pattern: &str, civil: &Civil) -> Option<String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\'' {
            index += 1;
            loop {
                if index >= chars.len() {
                    return None;
                }
                if chars[index] == '\'' {
                    if index + 1 < chars.len() && chars[index + 1] == '\'' {
                        out.push('\'');
                        index += 2;
                        continue;
                    }
                    index += 1;
                    break;
                }
                out.push(chars[index]);
                index += 1;
            }
        } else if ch.is_ascii_alphabetic() {
            let start = index;
            while index < chars.len() && chars[index] == ch {
                index += 1;
            }
            push_field(&mut out, ch, index - start, civil)?;
        } else if matches!(ch, '[' | ']' | '#' | '{' | '}') {
            return None;
        } else {
            out.push(ch);
            index += 1;
        }
    }
    Some(out)
}

fn format_time(millis: i64, pattern: &str, offset_seconds: i32) -> Option<String> {
    if pattern == "timestamp" {
        return Some((millis / 1000).to_string());
    }
    let local = millis.checked_add(offset_seconds as i64 * 1000)?;
    let days = local.div_euclid(86_400_000);
    let of_day = local.rem_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    let civil = Civil {
        year,
        month,
        day,
        hour: (of_day / 3_600_000) as u32,
        minute: (of_day / 60_000 % 60) as u32,
        second: (of_day / 1000 % 60) as u32,
        millis: (of_day % 1000) as u32,
    };
    format_pattern(pattern, &civil)
}

/// The fully expanded source, or null when a pattern needs Java's `DateTimeFormatter`.
pub fn format(
    source: &str,
    start_millis: i64,
    end_millis: i64,
    start_offset_seconds: i32,
    end_offset_seconds: i32,
) -> Option<String> {
    let mut result = source.to_string();
    for token in tokens(source) {
        let value = match token.kind {
            "start" => format_time(start_millis, &token.format, start_offset_seconds)?,
            "end" => format_time(end_millis, &token.format, end_offset_seconds)?,
            "utcStart" => (start_millis / 1000).to_string(),
            "utcEnd" => (end_millis / 1000).to_string(),
            _ => String::new(),
        };
        result = result.replace(&token.token, &value);
    }
    Some(result)
}

/// 1 when the plain substring already matches, -1 when Java must compile the regex.
pub fn match_flag(url: &str, regex: &str) -> i32 {
    if url.contains(regex) {
        1
    } else {
        -1
    }
}

fn safe_uri_text(url: &str) -> bool {
    let bytes = url.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'%' {
            if index + 2 >= bytes.len()
                || !bytes[index + 1].is_ascii_hexdigit()
                || !bytes[index + 2].is_ascii_hexdigit()
            {
                return false;
            }
            index += 3;
            continue;
        }
        if !byte.is_ascii()
            || byte <= b' '
            || byte == 0x7f
            || matches!(
                byte,
                b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}' | b'[' | b']'
            )
        {
            return false;
        }
        index += 1;
    }
    true
}

/// Appends a catch-up suffix, switching to `&` when the URL already has a query.
/// Returns None for URI text whose Java `URI.create` result is not safe to predict.
pub fn append(url: &str, result: &str) -> Option<String> {
    if !safe_uri_text(url) {
        return None;
    }
    let mut suffix = result.to_string();
    if let Some(query) = url.find('?') {
        let fragment = url.find('#').unwrap_or(url.len());
        if query < fragment && fragment > query + 1 {
            suffix = suffix.replace('?', "&");
        }
    }
    Some(format!("{url}{suffix}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_and_end_tokens_carry_their_format() {
        let found = tokens("?playseek=${(b)yyyyMMddHHmmss}-${(e)yyyyMMddHHmmss}");
        assert_eq!(2, found.len());
        assert_eq!("${(b)yyyyMMddHHmmss}", found[0].token);
        assert_eq!("start", found[0].kind);
        assert_eq!("yyyyMMddHHmmss", found[0].format);
        assert_eq!("end", found[1].kind);
    }

    #[test]
    fn utc_tokens_are_recognised_without_a_format() {
        let found = tokens("{utc:abc}{utcend:def}");
        assert_eq!("utcStart", found[0].kind);
        assert_eq!("utcEnd", found[1].kind);
        assert_eq!("", found[0].format);
    }

    #[test]
    fn unknown_empty_and_unclosed_tokens_stay_safe() {
        let found = tokens("{(foo)} {} ${(b)yyyy} ${(b)unclosed");
        assert_eq!(3, found.len());
        assert_eq!("none", found[0].kind);
        assert_eq!("none", found[1].kind);
        assert_eq!("start", found[2].kind);
        assert_eq!("yyyy", found[2].format);
    }

    #[test]
    fn json_carries_token_kind_and_format() {
        let json = tokens_json("${(b)yyyy}");
        assert!(json.contains("\"token\":\"${(b)yyyy}\""));
        assert!(json.contains("\"kind\":\"start\""));
        assert!(json.contains("\"format\":\"yyyy\""));
    }

    #[test]
    fn the_plain_contains_hit_avoids_the_regex_engine() {
        assert_eq!(1, match_flag("https://a/live.m3u8?x=/PLTV/", "/PLTV/"));
        assert_eq!(1, match_flag("anything", ""));
        assert_eq!(1, match_flag("路径/直播/", "直播"));
    }

    #[test]
    fn every_other_case_returns_to_the_java_regex() {
        assert_eq!(-1, match_flag("https://a/live.m3u8", "^https?://"));
        assert_eq!(-1, match_flag("https://a/live.m3u8", "/PLTV/"));
        assert_eq!(-1, match_flag("", "x"));
    }

    #[test]
    fn append_uses_an_ampersand_only_when_a_query_already_exists() {
        assert_eq!(
            Some("https://a/live?x=1&start=2".to_string()),
            append("https://a/live?x=1", "?start=2")
        );
        assert_eq!(
            Some("https://a/live?start=2".to_string()),
            append("https://a/live", "?start=2")
        );
        assert_eq!(
            Some("https://a/live??start=2".to_string()),
            append("https://a/live?", "?start=2")
        );
        assert_eq!(
            Some("https://a/live#frag?x?start=2".to_string()),
            append("https://a/live#frag?x", "?start=2")
        );
    }

    #[test]
    fn append_replaces_every_question_mark_in_the_suffix() {
        assert_eq!(
            Some("https://a/live?x=1&a=1&b=2".to_string()),
            append("https://a/live?x=1", "?a=1?b=2")
        );
    }

    #[test]
    fn append_accepts_a_valid_percent_escape() {
        assert_eq!(
            Some("https://a/live?q=%20&start=2".to_string()),
            append("https://a/live?q=%20", "?start=2")
        );
    }

    #[test]
    fn unsafe_uri_text_returns_to_the_java_uri_parser() {
        assert_eq!(None, append("https://a/live?q=%2", "?start=2"));
        assert_eq!(None, append("https://a/live path", "?start=2"));
        assert_eq!(None, append("https://例子/live", "?start=2"));
        assert_eq!(None, append("https://a/live?q=[x]", "?start=2"));
    }

    #[test]
    fn the_compact_playseek_pattern_expands_in_the_system_zone() {
        let start = 1_700_000_000_000;
        let end = start + 3_600_000;
        assert_eq!(
            Some("?playseek=20231115061320-20231115071320".to_string()),
            format(
                "?playseek=${(b)yyyyMMddHHmmss}-${(e)yyyyMMddHHmmss}",
                start,
                end,
                28_800,
                28_800
            )
        );
    }

    #[test]
    fn separators_padding_and_short_fields_follow_the_pattern() {
        let start = 1_704_164_645_000;
        assert_eq!(
            Some("2024-01-02 03:04:05".to_string()),
            format("${(b)yyyy-MM-dd HH:mm:ss}", start, start, 0, 0)
        );
        assert_eq!(
            Some("24/1/2 3:4:5".to_string()),
            format("${(b)yy/M/d H:m:s}", start, start, 0, 0)
        );
        assert_eq!(
            Some("2024年01月02日".to_string()),
            format("${(b)yyyy'年'MM'月'dd'日'}", start, start, 0, 0)
        );
    }

    #[test]
    fn the_twelve_hour_clock_and_fraction_work() {
        let midnight = 1_704_153_845_123;
        assert_eq!(
            Some("12:04:05.1".to_string()),
            format("${(b)h:mm:ss.S}", midnight, midnight, 0, 0)
        );
        assert_eq!(
            Some("123".to_string()),
            format("${(b)SSS}", midnight, midnight, 0, 0)
        );
        assert_eq!(
            Some("1230".to_string()),
            format("${(b)SSSS}", midnight, midnight, 0, 0)
        );
    }

    #[test]
    fn negative_offsets_move_the_date_back_across_midnight() {
        assert_eq!(
            Some("20231114141320".to_string()),
            format(
                "${(b)yyyyMMddHHmmss}",
                1_700_000_000_000,
                1_700_000_000_000,
                -28_800,
                -28_800
            )
        );
    }

    #[test]
    fn timestamp_and_utc_tokens_ignore_the_pattern() {
        let start = 1_704_164_645_000;
        let end = start + 3_600_000;
        assert_eq!(
            Some("1704164645".to_string()),
            format("${(b)timestamp}", start, end, 0, 0)
        );
        assert_eq!(
            Some("1704164645/1704168245".to_string()),
            format("{utc:a}/{utcend:b}", start, end, 0, 0)
        );
    }

    #[test]
    fn every_occurrence_of_a_token_is_replaced() {
        let start = 1_704_164_645_000;
        assert_eq!(
            Some("2024-2024".to_string()),
            format("${(b)yyyy}-${(b)yyyy}", start, start, 0, 0)
        );
    }

    #[test]
    fn unsupported_patterns_return_to_java() {
        let start = 1_704_164_645_000;
        assert_eq!(None, format("${(b)EEE}", start, start, 0, 0));
        assert_eq!(None, format("${(b)a}", start, start, 0, 0));
        assert_eq!(None, format("${(b)yyyy#MM}", start, start, 0, 0));
        assert_eq!(None, format("${(b)'yyyy}", start, start, 0, 0));
        assert_eq!(None, format("${(b)MMMM}", start, start, 0, 0));
    }

    #[test]
    fn an_empty_pattern_stays_empty() {
        let start = 1_704_164_645_000;
        assert_eq!(Some("x".to_string()), format("x${(b)}", start, start, 0, 0));
    }
}
