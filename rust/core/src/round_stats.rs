//! Aggregate debug counters for one discovery round. Only fixed error families and numbers are
//! kept: source identity, metadata text and exception messages never enter the summary. The
//! `Throwable` walk and the live counters stay on Android.

use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const ERROR_TYPES: [&str; 9] = [
    "TimeoutException",
    "SocketTimeoutException",
    "InterruptedIOException",
    "IOException",
    "CancellationException",
    "RejectedExecutionException",
    "ExecutionException",
    "RuntimeException",
    "Exception",
];

/// The fixed family of the first error, unwrapping an `ExecutionException` cause like Java.
pub fn error_type(names: &[String]) -> &'static str {
    let Some(first) = names.first().map(String::as_str) else {
        return "Exception";
    };
    if first == "ExecutionException" && names.len() > 1 {
        return error_type(&names[1..]);
    }
    ERROR_TYPES
        .iter()
        .copied()
        .find(|known| *known == first)
        .unwrap_or("Exception")
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryInput {
    #[serde(default)]
    pub tab: i64,
    #[serde(default)]
    pub adult: bool,
    #[serde(default)]
    pub round: i64,
    #[serde(default)]
    pub retry: bool,
    #[serde(default)]
    pub configured_sources: i64,
    #[serde(default)]
    pub initialized_sources: i64,
    #[serde(default)]
    pub failed_sources: i64,
    #[serde(default)]
    pub unsupported_sources: i64,
    #[serde(default)]
    pub declared_categories: i64,
    #[serde(default)]
    pub adult_categories: i64,
    #[serde(default)]
    pub explicit_queries: i64,
    #[serde(default)]
    pub fallback_queries: i64,
    #[serde(default)]
    pub item_kind_required_queries: i64,
    #[serde(default)]
    pub round_raw_items: i64,
    #[serde(default)]
    pub round_raw_adult_item_evidence: i64,
    #[serde(default)]
    pub round_accepted_items: i64,
    #[serde(default)]
    pub round_rejected_items: i64,
    #[serde(default)]
    pub round_unknown_kind_rejected: i64,
    #[serde(default)]
    pub visible_items: i64,
    #[serde(default)]
    pub more: bool,
    #[serde(default)]
    pub errors: BTreeMap<String, i64>,
}

impl SummaryInput {
    pub fn summary(&self) -> String {
        let errors: BTreeMap<&str, i64> = self
            .errors
            .iter()
            .filter(|(name, _)| ERROR_TYPES.contains(&name.as_str()))
            .map(|(name, count)| (name.as_str(), *count))
            .collect();
        let value = json!({
            "tab": self.tab,
            "adult": self.adult,
            "round": self.round,
            "retry": self.retry,
            "configured_sources": self.configured_sources,
            "initialized_sources": self.initialized_sources,
            "failed_sources": self.failed_sources,
            "unsupported_sources": self.unsupported_sources,
            "declared_categories": self.declared_categories,
            "adult_categories": self.adult_categories,
            "explicit_queries": self.explicit_queries,
            "fallback_queries": self.fallback_queries,
            "item_kind_required_queries": self.item_kind_required_queries,
            "round_raw_items": self.round_raw_items,
            "round_raw_adult_item_evidence": self.round_raw_adult_item_evidence,
            "round_accepted_items": self.round_accepted_items,
            "round_rejected_items": self.round_rejected_items,
            "round_unknown_kind_rejected": self.round_unknown_kind_rejected,
            "visible_items": self.visible_items,
            "more": self.more,
            "round_errors": errors,
        });
        serde_json::to_string(&value).unwrap_or_default()
    }
}

pub fn parse_summary(input: &str) -> Result<String, String> {
    let input: SummaryInput = serde_json::from_str(input).map_err(|error| error.to_string())?;
    Ok(input.summary())
}

pub fn summary_value(input: &str) -> Result<Value, String> {
    let input: SummaryInput = serde_json::from_str(input).map_err(|error| error.to_string())?;
    Ok(serde_json::from_str(&input.summary()).unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(input: &str) -> Value {
        summary_value(input).unwrap()
    }

    #[test]
    fn execution_exception_unwraps_to_its_cause_family() {
        assert_eq!(
            "SocketTimeoutException",
            error_type(&[
                "ExecutionException".to_string(),
                "SocketTimeoutException".to_string()
            ])
        );
        assert_eq!(
            "IOException",
            error_type(&[
                "ExecutionException".to_string(),
                "ExecutionException".to_string(),
                "IOException".to_string()
            ])
        );
        assert_eq!(
            "ExecutionException",
            error_type(&["ExecutionException".to_string()])
        );
        assert_eq!(
            "RuntimeException",
            error_type(&["RuntimeException".to_string()])
        );
        assert_eq!(
            "Exception",
            error_type(&["PrivateSourceFailure".to_string()])
        );
        assert_eq!("Exception", error_type(&[]));
    }

    #[test]
    fn summary_carries_the_round_counters_and_histogram() {
        let value = summary(
            r#"{"tab":5,"adult":true,"round":3,"retry":false,"configuredSources":4,
                "initializedSources":3,"failedSources":1,"unsupportedSources":1,
                "declaredCategories":12,"adultCategories":2,"explicitQueries":3,
                "fallbackQueries":6,"itemKindRequiredQueries":1,"roundRawItems":4,
                "roundRawAdultItemEvidence":3,"roundAcceptedItems":1,"roundRejectedItems":3,
                "roundUnknownKindRejected":1,"visibleItems":7,"more":true,
                "errors":{"SocketTimeoutException":1,"IOException":2,"PrivateSourceFailure":9}}"#,
        );
        assert_eq!(4, value["round_raw_items"]);
        assert_eq!(3, value["round_raw_adult_item_evidence"]);
        assert_eq!(1, value["round_accepted_items"]);
        assert_eq!(3, value["round_rejected_items"]);
        assert_eq!(1, value["round_unknown_kind_rejected"]);
        assert_eq!(3, value["explicit_queries"]);
        assert_eq!(6, value["fallback_queries"]);
        assert_eq!(12, value["declared_categories"]);
        assert_eq!(2, value["adult_categories"]);
        assert_eq!(7, value["visible_items"]);
        assert_eq!(true, value["more"]);
        assert_eq!(1, value["round_errors"]["SocketTimeoutException"]);
        assert_eq!(2, value["round_errors"]["IOException"]);
        assert!(value["round_errors"].get("PrivateSourceFailure").is_none());
    }

    #[test]
    fn the_histogram_contains_only_fixed_families() {
        let value = summary(
            r#"{"errors":{"IOException":1,"SocketTimeoutException":1,"RuntimeException":1,
                "https://private.invalid/token":4}}"#,
        );
        let errors = value["round_errors"].as_object().unwrap();
        assert_eq!(3, errors.len());
        assert!(!value.to_string().contains("private"));
    }

    #[test]
    fn a_fresh_round_starts_at_zero() {
        let value = summary("{}");
        assert_eq!(0, value["round_raw_items"]);
        assert_eq!(0, value["round_raw_adult_item_evidence"]);
        assert_eq!(0, value["round_errors"].as_object().unwrap().len());
        assert_eq!(false, value["more"]);
    }

    #[test]
    fn malformed_input_is_reported_to_the_java_fallback() {
        assert!(parse_summary("not json").is_err());
    }
}
