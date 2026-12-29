//! One `RingLog` record: cut to the segment's UTF-16 budget, fold LF into spaces and append the
//! final newline. File I/O and segment rotation stay on Android.

fn decode_units(units: &[u16]) -> String {
    let mut out = String::with_capacity(units.len());
    let mut index = 0;
    while index < units.len() {
        let unit = units[index];
        if (0xD800..=0xDBFF).contains(&unit)
            && index + 1 < units.len()
            && (0xDC00..=0xDFFF).contains(&units[index + 1])
        {
            let code =
                0x10000 + (((unit as u32 - 0xD800) << 10) | (units[index + 1] as u32 - 0xDC00));
            if let Some(ch) = char::from_u32(code) {
                out.push(ch);
            }
            index += 2;
        } else if (0xD800..=0xDFFF).contains(&unit) {
            out.push('?');
            index += 1;
        } else {
            if let Some(ch) = char::from_u32(unit as u32) {
                out.push(ch);
            }
            index += 1;
        }
    }
    out
}

pub fn prepare(record: &str, segment_limit: i64) -> Option<String> {
    if segment_limit <= 0 {
        return None;
    }
    let chars = ((segment_limit - 1) / 4).min(4096) as usize;
    let units: Vec<u16> = record.encode_utf16().collect();
    let take = units.len().min(chars);
    let text = decode_units(&units[..take]).replace('\n', " ");
    Some(format!("{text}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_segment_budget_caps_the_record() {
        let record = "a".repeat(300);
        let line = prepare(&record, 1024).unwrap();
        assert_eq!(256, line.len());
        assert!(line.ends_with('\n'));
        assert_eq!(255, line.trim_end_matches('\n').len());
    }

    #[test]
    fn newlines_become_spaces_but_carriage_returns_stay() {
        assert_eq!("a b\r\n", prepare("a\nb\r", 1024).unwrap());
    }

    #[test]
    fn short_records_get_one_final_newline() {
        assert_eq!("abc\n", prepare("abc", 1024).unwrap());
        assert_eq!("\n", prepare("", 1024).unwrap());
    }

    #[test]
    fn a_cut_surrogate_becomes_the_utf8_question_mark() {
        assert_eq!("?\n", prepare("😀", 5).unwrap());
    }

    #[test]
    fn an_invalid_budget_returns_to_java() {
        assert_eq!(None, prepare("a", 0));
        assert_eq!(None, prepare("a", -4));
    }
}
