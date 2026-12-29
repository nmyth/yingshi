//! Aggregate-search round reporting: the live progress line and the one-line diagnostic summary.
//! The worker pool, `Site` identity and exception classes stay on Android; these functions only
//! format the counters and the fixed error-family histogram they hand over.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The status shown while a round runs; `last_error` is already localized by the caller.
pub fn status(completed: i32, total: i32, hits: i32, failed: i32, last_error: &str) -> String {
    if total == 0 {
        return "没有启用的搜索源".to_string();
    }
    let mut line = format!(
        "{} {completed}/{total} · {hits} 个有效结果 · {failed} 个失败",
        if completed == total {
            "搜索完成"
        } else {
            "搜索中"
        }
    );
    if !last_error.is_empty() {
        line.push_str(" · ");
        line.push_str(last_error);
    }
    line
}

/// The most frequent error families, highest count first and then by name.
pub const ERROR_LIMIT: usize = 6;

pub fn error_histogram(errors: &BTreeMap<String, i64>) -> String {
    let mut entries: Vec<(&String, &i64)> = errors.iter().collect();
    entries.sort_by(|left, right| right.1.cmp(left.1).then_with(|| left.0.cmp(right.0)));
    entries.truncate(ERROR_LIMIT);
    entries
        .iter()
        .map(|(name, count)| format!("{name}:{count}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// The one-line round summary written to the diagnostic log when a round closes.
pub fn line(
    outcome: &str,
    completed: i32,
    total: i32,
    hits: i32,
    failed: i32,
    missing: i32,
    elapsed_ms: i64,
    errors: &BTreeMap<String, i64>,
) -> String {
    let mut line = format!(
        "outcome={outcome} asked={completed}/{total} hits={hits} failed={failed} missing={missing} ms={elapsed_ms}"
    );
    if !errors.is_empty() {
        line.push_str(" errors=");
        line.push_str(&error_histogram(errors));
    }
    line
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LineInput {
    outcome: String,
    completed: i32,
    total: i32,
    hits: i32,
    failed: i32,
    missing: i32,
    ms: i64,
    #[serde(default)]
    errors: BTreeMap<String, i64>,
}

pub fn parse_line(input: &str) -> Result<String, String> {
    let input: LineInput = serde_json::from_str(input).map_err(|error| error.to_string())?;
    Ok(line(
        &input.outcome,
        input.completed,
        input.total,
        input.hits,
        input.failed,
        input.missing,
        input.ms,
        &input.errors,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errors(items: &[(&str, i64)]) -> BTreeMap<String, i64> {
        items
            .iter()
            .map(|(name, count)| (name.to_string(), *count))
            .collect()
    }

    #[test]
    fn progress_names_the_outcome_and_the_last_error() {
        assert_eq!("没有启用的搜索源", status(0, 0, 0, 0, ""));
        assert_eq!(
            "搜索中 2/5 · 7 个有效结果 · 1 个失败",
            status(2, 5, 7, 1, "")
        );
        assert_eq!(
            "搜索完成 5/5 · 7 个有效结果 · 1 个失败 · 部分站点超时",
            status(5, 5, 7, 1, "部分站点超时")
        );
    }

    #[test]
    fn a_closed_round_reports_its_counters_and_no_errors() {
        assert_eq!(
            "outcome=done asked=5/5 hits=7 failed=1 missing=2 ms=1234",
            line("done", 5, 5, 7, 1, 2, 1234, &errors(&[]))
        );
    }

    #[test]
    fn the_histogram_is_count_descending_then_by_name_and_bounded() {
        let histogram = error_histogram(&errors(&[
            ("IOException", 2),
            ("TimeoutException", 5),
            ("RuntimeException", 2),
            ("SocketTimeoutException", 5),
            ("CancellationException", 1),
            ("ExecutionException", 1),
            ("Exception", 1),
        ]));
        assert_eq!(
            "SocketTimeoutException:5,TimeoutException:5,IOException:2,RuntimeException:2,CancellationException:1,Exception:1",
            histogram
        );
        assert_eq!(
            "outcome=stopped asked=1/4 hits=0 failed=1 missing=0 ms=9 errors=RuntimeException:3",
            line(
                "stopped",
                1,
                4,
                0,
                1,
                0,
                9,
                &errors(&[("RuntimeException", 3)])
            )
        );
    }

    #[test]
    fn the_json_form_matches_the_direct_arguments() {
        assert_eq!(
            line(
                "done",
                2,
                3,
                4,
                1,
                0,
                88,
                &errors(&[("IOException", 2)])
            ),
            parse_line(
                r#"{"outcome":"done","completed":2,"total":3,"hits":4,"failed":1,"missing":0,"ms":88,"errors":{"IOException":2}}"#
            )
            .unwrap()
        );
        assert!(parse_line("not json").is_err());
    }
}
