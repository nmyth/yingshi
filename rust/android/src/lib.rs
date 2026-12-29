use std::panic::{catch_unwind, AssertUnwindSafe};

use jni::objects::{JByteArray, JClass, JIntArray, JShortArray, JString};
use jni::sys::{
    jboolean, jdouble, jfloat, jfloatArray, jint, jintArray, jlong, jlongArray, jshortArray,
    jstring,
};
use jni::JNIEnv;

fn to_jstring(env: &mut JNIEnv, value: String) -> jstring {
    match env.new_string(value) {
        Ok(string) => string.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn result_json(result: Result<String, String>) -> String {
    match result {
        Ok(value) => format!(r#"{{"ok":true,"data":{value}}}"#),
        Err(error) => format!(r#"{{"ok":false,"error":"{}"}}"#, escape(&error)),
    }
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn run_string(
    env: &mut JNIEnv,
    input: JString,
    action: impl FnOnce(&str) -> Result<String, String>,
) -> jstring {
    let input: String = match env.get_string(&input) {
        Ok(value) => value.into(),
        Err(error) => return to_jstring(env, result_json(Err(format!("read string: {error}")))),
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| action(&input)))
        .unwrap_or_else(|_| Err("rust panic".to_string()));
    to_jstring(env, result_json(outcome))
}

fn read_string(env: &mut JNIEnv, input: JString) -> Option<String> {
    env.get_string(&input).ok().map(Into::into)
}

fn read_optional_string(env: &mut JNIEnv, input: JString) -> Option<String> {
    if input.is_null() {
        None
    } else {
        env.get_string(&input).ok().map(Into::into)
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVersion(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    to_jstring(&mut env, ysc_core::version())
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeParseConfig(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    run_string(&mut env, input, |json| {
        let summary = ysc_core::config::parse_config(json).map_err(|error| error.to_string())?;
        serde_json::to_string(&summary).map_err(|error| error.to_string())
    })
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDetectHdr(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    run_string(&mut env, input, |json| {
        let track: ysc_core::hdr::TrackInput =
            serde_json::from_str(json).map_err(|error| error.to_string())?;
        let info = ysc_core::hdr::detect(&track);
        serde_json::to_string(&info).map_err(|error| error.to_string())
    })
}

/// Returns the resolved URL, or null when the native side cannot process the input.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResolveUrl(
    mut env: JNIEnv,
    _class: JClass,
    base: JString,
    reference: JString,
) -> jstring {
    let Some(base) = read_string(&mut env, base) else {
        return std::ptr::null_mut();
    };
    let Some(reference) = read_string(&mut env, reference) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::url::resolve(&base, &reference)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the first matching rule index, -1 for no match, or -2 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFindProxy(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    rules: JString,
) -> jint {
    let Some(host) = read_string(&mut env, host) else {
        return -2;
    };
    let Some(rules) = read_string(&mut env, rules) else {
        return -2;
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let rules: Vec<ysc_core::proxy::ProxyRule> =
            serde_json::from_str(&rules).map_err(|error| error.to_string())?;
        Ok::<_, String>(
            ysc_core::proxy::find_rule(&host, &rules)
                .map(|index| index as jint)
                .unwrap_or(-1),
        )
    }));
    match outcome {
        Ok(Ok(index)) => index,
        _ => -2,
    }
}

/// Returns the user-info for a proxy endpoint, or null when there is no match.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFindUserInfo(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    scheme: JString,
    endpoints: JString,
) -> jstring {
    let Some(host) = read_string(&mut env, host) else {
        return std::ptr::null_mut();
    };
    let Some(scheme) = read_string(&mut env, scheme) else {
        return std::ptr::null_mut();
    };
    let Some(endpoints) = read_string(&mut env, endpoints) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let endpoints: Vec<ysc_core::proxy::ProxyEndpoint> =
            serde_json::from_str(&endpoints).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::proxy::find_user_info(&host, &scheme, &endpoints))
    }));
    match outcome {
        Ok(Ok(Some(value))) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the mapped hostname, or null when the native side cannot process the input.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResolveDns(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    rules: JString,
) -> jstring {
    let Some(host) = read_string(&mut env, host) else {
        return std::ptr::null_mut();
    };
    let Some(rules) = read_string(&mut env, rules) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let rules: Vec<ysc_core::dns::DnsRule> =
            serde_json::from_str(&rules).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::dns::resolve_host(&host, &rules))
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns a JSON array of matching rule indices, or null when the input cannot be read.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFindHeaders(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    rules: JString,
) -> jstring {
    let Some(host) = read_string(&mut env, host) else {
        return std::ptr::null_mut();
    };
    let Some(rules) = read_string(&mut env, rules) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let rules: Vec<ysc_core::headers::HeaderRule> =
            serde_json::from_str(&rules).map_err(|error| error.to_string())?;
        let indices = ysc_core::headers::find_rules(&host, &rules);
        serde_json::to_string(&indices).map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the redirect action JSON, or null when the input cannot be read.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRedirectAction(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let Some(input) = read_string(&mut env, input) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let input: ysc_core::redirect::RedirectInput =
            serde_json::from_str(&input).map_err(|error| error.to_string())?;
        serde_json::to_string(&ysc_core::redirect::decide(&input))
            .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the quality rank of one label, or -1 when Java should use its own matcher.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeQualityRank(
    mut env: JNIEnv,
    _class: JClass,
    label: JString,
) -> jint {
    let Some(label) = read_string(&mut env, label) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback::rank_quality(&label)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Returns the preferred quality position, or -1 when Java should rank the labels itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHighestQuality(
    mut env: JNIEnv,
    _class: JClass,
    labels: JString,
    source_default: jint,
) -> jint {
    let Some(labels) = read_string(&mut env, labels) else {
        return -1;
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let labels: Vec<Option<String>> =
            serde_json::from_str(&labels).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::playback::highest_quality(&labels, source_default))
    }));
    match outcome {
        Ok(Ok(value)) => value as jint,
        _ => -1,
    }
}

/// Returns the next usable line index, -1 for none, or -2 when Java should choose itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeNextLine(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jint {
    let Some(input) = read_string(&mut env, input) else {
        return -2;
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let input: ysc_core::playback::LineInput =
            serde_json::from_str(&input).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::playback::next_line(&input))
    }));
    match outcome {
        Ok(Ok(Some(index))) => index as jint,
        Ok(Ok(None)) => -1,
        _ => -2,
    }
}

/// Returns the retry outcome JSON, or null when Java should run its own budget.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRetryTake(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let Some(input) = read_string(&mut env, input) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let input: ysc_core::playback::RetryInput =
            serde_json::from_str(&input).map_err(|error| error.to_string())?;
        serde_json::to_string(&ysc_core::playback::retry_step(&input))
            .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the first READY timestamp, or -1 when Java should keep its current value.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRetryReady(
    _env: JNIEnv,
    _class: JClass,
    ready_at: jlong,
    now: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback::retry_ready(ready_at, now)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Returns the normalized skip window JSON, or null when Java should use its own policy.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSkipNormalize(
    mut env: JNIEnv,
    _class: JClass,
    opening_ms: jlong,
    ending_ms: jlong,
    duration_ms: jlong,
) -> jstring {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let window = ysc_core::skip::normalize(opening_ms, ending_ms, duration_ms);
        serde_json::json!({
            "openingMs": window.opening_ms,
            "endingMs": window.ending_ms,
        })
        .to_string()
    }));
    match outcome {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the clamped start position, or -1 when Java should use its own policy.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSkipStart(
    _env: JNIEnv,
    _class: JClass,
    position_ms: jlong,
    opening_ms: jlong,
    ending_ms: jlong,
    duration_ms: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::skip::start_position(position_ms, opening_ms, ending_ms, duration_ms)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Returns 1 to advance, 0 to stay, or -1 when Java should use its own policy.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSkipAdvance(
    _env: JNIEnv,
    _class: JClass,
    position_ms: jlong,
    duration_ms: jlong,
    opening_ms: jlong,
    ending_ms: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        if ysc_core::skip::should_advance(position_ms, duration_ms, opening_ms, ending_ms) {
            1
        } else {
            0
        }
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Returns 1 when the record's skip times belong to the playing line, 0 when not, -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHistoryIsSkipLine(
    mut env: JNIEnv,
    _class: JClass,
    skip_flag: JString,
    vod_flag: JString,
) -> jint {
    let skip_flag = if skip_flag.is_null() {
        None
    } else {
        match read_string(&mut env, skip_flag) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    let vod_flag = if vod_flag.is_null() {
        None
    } else {
        match read_string(&mut env, vod_flag) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::is_skip_line(skip_flag.as_deref(), vod_flag.as_deref())
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns 1 when skip times may carry to the merge target, 0 when not, -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHistoryCarrySkip(
    mut env: JNIEnv,
    _class: JClass,
    skip_flag: JString,
    source_site: JString,
    target_site: JString,
    opening: jlong,
    ending: jlong,
) -> jint {
    let skip_flag = if skip_flag.is_null() {
        None
    } else {
        match read_string(&mut env, skip_flag) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    let Some(source_site) = read_string(&mut env, source_site) else {
        return -1;
    };
    let Some(target_site) = read_string(&mut env, target_site) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::carry_skip(
            skip_flag.as_deref(),
            &source_site,
            &target_site,
            opening,
            ending,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns 1 when two history rows should merge, 0 when not, -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHistoryShouldMerge(
    mut env: JNIEnv,
    _class: JClass,
    current_key: JString,
    current_duration: jlong,
    other_key: JString,
    other_duration: jlong,
    force: jboolean,
) -> jint {
    let Some(current_key) = read_string(&mut env, current_key) else {
        return -1;
    };
    let Some(other_key) = read_string(&mut env, other_key) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::should_merge(
            &current_key,
            current_duration,
            &other_key,
            other_duration,
            force != 0,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns 1 when progress is saveable, 0 when not, -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHistoryCanSave(
    _env: JNIEnv,
    _class: JClass,
    position: jlong,
    duration: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::can_save(position, duration)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns 1 when a scheduled progress save is due, 0 when throttled, -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHistoryCanScheduleSave(
    _env: JNIEnv,
    _class: JClass,
    now: jlong,
    save_time: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::can_schedule_save(now, save_time)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns 1 when the cached detail record is still usable, 0 when stale, -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCacheValid(
    _env: JNIEnv,
    _class: JClass,
    saved_version: jint,
    expected_version: jint,
    saved_at: jlong,
    now: jlong,
    ttl_ms: jlong,
    config_matches: jboolean,
    key_matches: jboolean,
    id_matches: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::cache_record_valid(
            saved_version,
            expected_version,
            saved_at,
            now,
            ttl_ms,
            config_matches != 0,
            key_matches != 0,
            id_matches != 0,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns how many old cache files to delete, or -1 on error.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCachePruneExcess(
    _env: JNIEnv,
    _class: JClass,
    total: jint,
    max_titles: jint,
) -> jint {
    if total < 0 || max_titles < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::history::prune_excess(total as usize, max_titles as usize)
    })) {
        Ok(value) => value as jint,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginMissingKeepMs(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    ysc_core::cache::MISSING_CLASS_KEEP_MS
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginLethalKeepMs(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    ysc_core::cache::LETHAL_CLASS_KEEP_MS
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeJarVerifiedKeepMs(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    ysc_core::cache::VERIFIED_PLUGIN_KEEP_MS
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginMissingMax(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    ysc_core::cache::MISSING_CLASS_MAX as jint
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginLethalMax(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    ysc_core::cache::LETHAL_CLASS_MAX as jint
}

/// 1 when fresh, 0 when stale or dated ahead, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginCacheFresh(
    _env: JNIEnv,
    _class: JClass,
    stored_at: jlong,
    now: jlong,
    keep_ms: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cache::plugin_record_fresh(stored_at, now, keep_ms)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Number of oldest entries to evict, or -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginCacheEvictions(
    _env: JNIEnv,
    _class: JClass,
    total: jint,
    max_entries: jint,
) -> jint {
    if total < 0 || max_entries < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cache::plugin_evictions(total as usize, max_entries as usize)
    })) {
        Ok(value) => value as jint,
        Err(_) => -1,
    }
}

/// Returns the plugin kind, or -1 when Java should route the API itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginKind(
    mut env: JNIEnv,
    _class: JClass,
    api: JString,
) -> jint {
    let Some(api) = read_string(&mut env, api) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::kind(&api))) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// 1 for an eight-byte dex magic header, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDexHeader(
    env: JNIEnv,
    _class: JClass,
    header: JByteArray,
) -> jint {
    let header = match env.convert_byte_array(header) {
        Ok(value) => value,
        Err(_) => return -1,
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::dex_header(&header))) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns the diagnostic API label, or null when Java should build it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginApiLabel(
    mut env: JNIEnv,
    _class: JClass,
    api: JString,
) -> jstring {
    let Some(api) = read_string(&mut env, api) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::api_label(&api))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the parsed JAR address/checksum JSON, or null when Java should split it itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeJarSpec(
    mut env: JNIEnv,
    _class: JClass,
    spec: JString,
) -> jstring {
    let Some(spec) = read_string(&mut env, spec) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let parsed = ysc_core::plugin::jar_spec(&spec);
        serde_json::to_string(&parsed).map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns 1 for a valid 32-digit hex checksum, 0 for invalid, -1 on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeChecksumValid(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::checksum_valid(&text))) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns the spider class name, or null when Java should split the API itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSpiderClass(
    mut env: JNIEnv,
    _class: JClass,
    api: JString,
) -> jstring {
    let Some(api) = read_string(&mut env, api) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::spider_class(&api))) {
        Ok(Some(value)) => to_jstring(&mut env, format!("com.github.catvod.spider.{value}")),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the short crash-trail package key, or null on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeShortKey(
    mut env: JNIEnv,
    _class: JClass,
    key: JString,
) -> jstring {
    let Some(key) = read_string(&mut env, key) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::plugin::short_key(&key).to_string()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the JAR source kind, or -1 when Java should classify it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeJarSource(
    mut env: JNIEnv,
    _class: JClass,
    address: JString,
) -> jint {
    let Some(address) = read_string(&mut env, address) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::jar_source(&address))) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Returns 1 when the detail names an ABI mismatch, 0 otherwise, -1 on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginAbiMismatch(
    mut env: JNIEnv,
    _class: JClass,
    detail: JString,
) -> jint {
    let Some(detail) = read_string(&mut env, detail) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::plugin::abi_mismatch(&detail))) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns the sanitized JavaScript failure description, or null on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeJsFailure(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jstring {
    if message.is_null() {
        return to_jstring(&mut env, String::new());
    }
    let Some(message) = read_string(&mut env, message) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::js_failure::describe(Some(&message))
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the declared line list JSON, or null when Java should split it itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVodFlags(
    mut env: JNIEnv,
    _class: JClass,
    play_from: JString,
    play_url: JString,
) -> jstring {
    let Some(play_from) = read_string(&mut env, play_from) else {
        return std::ptr::null_mut();
    };
    let Some(play_url) = read_string(&mut env, play_url) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::to_string(&ysc_core::vod::flags(&play_from, &play_url))
            .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns one line's episodes JSON, or null when Java should split it itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeEntries(
    mut env: JNIEnv,
    _class: JClass,
    urls: JString,
) -> jstring {
    let Some(urls) = read_string(&mut env, urls) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::to_string(&ysc_core::episode::entries(&urls)).map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the chosen episode index, -1 for none, -2 when Java should match it itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeSelect(
    mut env: JNIEnv,
    _class: JClass,
    names: JString,
    numbers: JString,
    remarks: JString,
    nearest: jboolean,
) -> jint {
    let Some(names) = read_string(&mut env, names) else {
        return -2;
    };
    let Some(numbers) = read_string(&mut env, numbers) else {
        return -2;
    };
    let Some(remarks) = read_string(&mut env, remarks) else {
        return -2;
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let names: Vec<String> = serde_json::from_str(&names).map_err(|error| error.to_string())?;
        let numbers: Vec<i32> =
            serde_json::from_str(&numbers).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::episode::select(
            &names,
            &numbers,
            &remarks,
            nearest != 0,
        ))
    }));
    match outcome {
        Ok(Ok(Some(index))) => index as jint,
        Ok(Ok(None)) => -1,
        _ => -2,
    }
}

/// Returns the episode-merge plan JSON, or null when Java should merge the lists itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeMerge(
    mut env: JNIEnv,
    _class: JClass,
    kept_names: JString,
    fresh_names: JString,
    fresh_urls: JString,
    playing: jint,
    rev: jboolean,
) -> jstring {
    let Some(kept_names) = read_string(&mut env, kept_names) else {
        return std::ptr::null_mut();
    };
    let Some(fresh_names) = read_string(&mut env, fresh_names) else {
        return std::ptr::null_mut();
    };
    let Some(fresh_urls) = read_string(&mut env, fresh_urls) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let kept_names: Vec<String> =
            serde_json::from_str(&kept_names).map_err(|error| error.to_string())?;
        let fresh_names: Vec<String> =
            serde_json::from_str(&fresh_names).map_err(|error| error.to_string())?;
        let fresh_urls: Vec<String> =
            serde_json::from_str(&fresh_urls).map_err(|error| error.to_string())?;
        let playing = if playing < 0 {
            None
        } else {
            Some(playing as usize)
        };
        serde_json::to_string(&ysc_core::episode::merge(
            &kept_names,
            &fresh_names,
            &fresh_urls,
            playing,
            rev != 0,
        ))
        .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the ordered search-card indices JSON, or null when Java should order them itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchOrder(
    mut env: JNIEnv,
    _class: JClass,
    ids: JString,
    titles: JString,
    keyword: JString,
    penalties: JString,
    limit: jint,
) -> jstring {
    let Some(ids) = read_string(&mut env, ids) else {
        return std::ptr::null_mut();
    };
    let Some(titles) = read_string(&mut env, titles) else {
        return std::ptr::null_mut();
    };
    let Some(keyword) = read_string(&mut env, keyword) else {
        return std::ptr::null_mut();
    };
    let Some(penalties) = read_string(&mut env, penalties) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let ids: Vec<String> = serde_json::from_str(&ids).map_err(|error| error.to_string())?;
        let titles: Vec<String> =
            serde_json::from_str(&titles).map_err(|error| error.to_string())?;
        let penalties: Vec<i32> =
            serde_json::from_str(&penalties).map_err(|error| error.to_string())?;
        serde_json::to_string(&ysc_core::search::order(
            &ids,
            &titles,
            &keyword,
            &penalties,
            limit.max(0) as usize,
        ))
        .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns one title's relevance score (lower is better), or -1 when Java should rank it itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRankScore(
    mut env: JNIEnv,
    _class: JClass,
    title: JString,
    keyword: JString,
) -> jint {
    let Some(title) = read_string(&mut env, title) else {
        return -1;
    };
    let Some(keyword) = read_string(&mut env, keyword) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ranker::score(&title, &keyword)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Returns the validated update selection, or a `{"ok":false,"error":...}` document.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSelectUpdate(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    run_string(&mut env, input, ysc_core::update::select_json)
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVersionNewer(
    mut env: JNIEnv,
    _class: JClass,
    candidate: JString,
    current: JString,
) -> jint {
    let candidate = read_string(&mut env, candidate).unwrap_or_default();
    let current = read_string(&mut env, current).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::release::newer(&candidate, &current)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVersionMandatory(
    mut env: JNIEnv,
    _class: JClass,
    minimum: JString,
    release: JString,
    current: JString,
) -> jint {
    let minimum = read_string(&mut env, minimum).unwrap_or_default();
    let release = read_string(&mut env, release).unwrap_or_default();
    let current = read_string(&mut env, current).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::release::mandatory(&minimum, &release, &current)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeReleaseNotes(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    run_string(&mut env, input, |text| {
        serde_json::to_string(&ysc_core::release::notes(text)).map_err(|error| error.to_string())
    })
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMirrorBase(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let value = read_string(&mut env, input).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::mirror::base(&value))) {
        Ok(Some(text)) => to_jstring(&mut env, text),
        Ok(None) => to_jstring(&mut env, String::new()),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMirrorAsset(
    mut env: JNIEnv,
    _class: JClass,
    directory: JString,
    github_url: JString,
) -> jstring {
    let directory = read_string(&mut env, directory).unwrap_or_default();
    let github_url = read_string(&mut env, github_url).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::mirror::asset_url(&directory, &github_url)
    })) {
        Ok(Some(text)) => to_jstring(&mut env, text),
        Ok(None) => to_jstring(&mut env, String::new()),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMirrorOwns(
    mut env: JNIEnv,
    _class: JClass,
    directory: JString,
    url: JString,
) -> jint {
    let directory = read_string(&mut env, directory).unwrap_or_default();
    let url = read_string(&mut env, url).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::mirror::owns(&directory, &url)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStorageRequired(
    _env: JNIEnv,
    _class: JClass,
    package_bytes: jlong,
) -> jlong {
    if package_bytes < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::storage::required(package_bytes as u64)
    })) {
        Ok(value) => value as jlong,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStorageEnough(
    _env: JNIEnv,
    _class: JClass,
    available: jlong,
    package_bytes: jlong,
) -> jint {
    if available < 0 || package_bytes < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::storage::enough(available as u64, package_bytes as u64)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeUpdateHttpValidate(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jstring {
    let url = read_string(&mut env, url).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::update_http::validate(&url))) {
        Ok(message) => to_jstring(&mut env, message),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeUpdateHttpIsRedirect(
    _env: JNIEnv,
    _class: JClass,
    code: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::update_http::is_redirect(code)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeUpdateHttpApiError(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    code: jint,
    remaining: JString,
    retry_after: JString,
) -> jstring {
    let host = read_string(&mut env, host).unwrap_or_default();
    let remaining = if remaining.is_null() {
        None
    } else {
        read_string(&mut env, remaining)
    };
    let retry_after = if retry_after.is_null() {
        None
    } else {
        read_string(&mut env, retry_after)
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::update_http::api_error(&host, code, remaining.as_deref(), retry_after.as_deref())
    })) {
        Ok(Some(message)) => to_jstring(&mut env, message.to_string()),
        Ok(None) => to_jstring(&mut env, String::new()),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStorageCacheFile(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::storage::cache_file(&name))) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStorageCacheExpired(
    _env: JNIEnv,
    _class: JClass,
    now: jlong,
    modified: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::storage::cache_expired(now, modified)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMaintenanceValidate(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    debug: jboolean,
) -> jstring {
    let url = read_string(&mut env, url).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::maintenance::validate(&url, debug != 0)
    })) {
        Ok(message) => to_jstring(&mut env, message),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMaintenanceTextError(
    mut env: JNIEnv,
    _class: JClass,
    status: jint,
    has_body: jboolean,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::maintenance::text_error(status, has_body != 0)
    })) {
        Ok(message) => to_jstring(&mut env, message),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCacheUpdateVersion(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cache::update_apk_version(&name)
    })) {
        Ok(Some(version)) => version,
        Ok(None) => -1,
        Err(_) => -2,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCacheInstalledUpdate(
    _env: JNIEnv,
    _class: JClass,
    version: jint,
    running: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cache::installed_update(version, running)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCachePluginStem(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jstring {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::cache::plugin_stem(&name))) {
        Ok(stem) => to_jstring(&mut env, stem),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCachePluginExpired(
    _env: JNIEnv,
    _class: JClass,
    newest: jlong,
    now: jlong,
    staging: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cache::plugin_expired(newest, now, staging != 0)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCacheOlderThan(
    _env: JNIEnv,
    _class: JClass,
    modified: jlong,
    cutoff: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cache::older_than(modified, cutoff)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLogDeviceInfoValid(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jint {
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::log_upload::device_info_valid(&value)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLogDeviceIdValid(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jint {
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::log_upload::device_id_valid(&value)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLogRejectedMessage(
    mut env: JNIEnv,
    _class: JClass,
    status: jint,
    reason: JString,
) -> jstring {
    let reason = read_string(&mut env, reason).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::log_upload::rejected_message(status, &reason)
    })) {
        Ok(message) => to_jstring(&mut env, message),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLogReason(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jstring {
    let text = read_string(&mut env, text).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::log_upload::reason(&text))) {
        Ok(reason) => to_jstring(&mut env, reason),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLogReceiptValid(
    mut env: JNIEnv,
    _class: JClass,
    persisted: jboolean,
    batch_id: JString,
    receipt_batch: JString,
    sent: jlong,
    receipt_bytes: jlong,
    digest: JString,
    receipt_sha: JString,
    report_id: JString,
) -> jint {
    if sent < 0 || receipt_bytes < 0 {
        return -1;
    }
    let batch_id = read_string(&mut env, batch_id).unwrap_or_default();
    let receipt_batch = read_string(&mut env, receipt_batch).unwrap_or_default();
    let digest = read_string(&mut env, digest).unwrap_or_default();
    let receipt_sha = read_string(&mut env, receipt_sha).unwrap_or_default();
    let report_id = read_string(&mut env, report_id).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::log_upload::receipt_valid(
            persisted != 0,
            &batch_id,
            &receipt_batch,
            sent as u64,
            receipt_bytes as u64,
            &digest,
            &receipt_sha,
            &report_id,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLogSanitize(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jstring {
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::log_sanitizer::clean(&value))) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashSummary(
    mut env: JNIEnv,
    _class: JClass,
    payload: JString,
) -> jstring {
    let payload = read_string(&mut env, payload).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_summary::java_summary(&payload)
    })) {
        Ok(Some(text)) => to_jstring(&mut env, text),
        Ok(None) | Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashTombstone(
    mut env: JNIEnv,
    _class: JClass,
    data: JByteArray,
) -> jstring {
    let data = match env.convert_byte_array(data) {
        Ok(value) => value,
        Err(_) => return std::ptr::null_mut(),
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::native_crash::summarize(&data)
    })) {
        Ok(Some(text)) => to_jstring(&mut env, text),
        Ok(None) | Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExternalPkg(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jstring {
    let name = read_optional_string(&mut env, name);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_control::pkg(name.as_deref())
    })) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExternalKeyName(
    mut env: JNIEnv,
    _class: JClass,
    code: JString,
) -> jstring {
    let code = read_optional_string(&mut env, code);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_control::key_name(code.as_deref())
    })) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExternalKeyDetail(
    mut env: JNIEnv,
    _class: JClass,
    code: JString,
    media: jboolean,
    virtual_device: jboolean,
    screen: JString,
) -> jstring {
    let code = read_optional_string(&mut env, code);
    let screen = read_optional_string(&mut env, screen);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_control::key_detail(
            code.as_deref(),
            media != 0,
            virtual_device != 0,
            screen.as_deref(),
        )
        .unwrap_or_default()
    })) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExternalHttpDetail(
    mut env: JNIEnv,
    _class: JClass,
    job: JString,
    kind: JString,
    remote: JString,
) -> jstring {
    let job = read_optional_string(&mut env, job);
    let kind = read_optional_string(&mut env, kind);
    let remote = read_optional_string(&mut env, remote);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_control::http_detail(job.as_deref(), kind.as_deref(), remote.as_deref())
            .unwrap_or_default()
    })) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExternalMediaKey(
    _env: JNIEnv,
    _class: JClass,
    code: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_control::media_key(code)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupParse(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jstring {
    let text = read_optional_string(&mut env, text);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::startup_guard::State::parse(text.as_deref()).encode()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupStarted(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
    on_purpose: jboolean,
) -> jstring {
    let text = read_optional_string(&mut env, state);
    match catch_unwind(AssertUnwindSafe(|| {
        let mut state = ysc_core::startup_guard::State::parse(text.as_deref());
        state.started(on_purpose != 0);
        state.encode()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupLoading(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
    automatic: jboolean,
) -> jstring {
    let text = read_optional_string(&mut env, state);
    match catch_unwind(AssertUnwindSafe(|| {
        let mut state = ysc_core::startup_guard::State::parse(text.as_deref());
        state.loading(automatic != 0);
        state.encode()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupDisarm(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
) -> jstring {
    let text = read_optional_string(&mut env, state);
    match catch_unwind(AssertUnwindSafe(|| {
        let mut state = ysc_core::startup_guard::State::parse(text.as_deref());
        state.disarm();
        state.encode()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupStable(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::startup_guard::State::default().encode()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupPaused(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
) -> jint {
    let text = read_optional_string(&mut env, state);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::startup_guard::State::parse(text.as_deref()).paused()
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupRetryFailed(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
) -> jint {
    let text = read_optional_string(&mut env, state);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::startup_guard::State::parse(text.as_deref()).retry_failed()
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeStartupOnPurpose(
    _env: JNIEnv,
    _class: JClass,
    reason: jint,
    exit_at: jlong,
    armed_at: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::startup_guard::on_purpose(reason, exit_at, armed_at)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLineBudgetTake(
    mut env: JNIEnv,
    _class: JClass,
    lines: jint,
    window_ms: jlong,
    window_start: jlong,
    used: jint,
    now: jlong,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        let mut budget =
            ysc_core::line_budget::Budget::from_parts(lines, window_ms, window_start, used);
        let allowed = budget.take(now);
        format!(
            "{} {} {}",
            if allowed { 1 } else { 0 },
            budget.window_start(),
            budget.used()
        )
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMemoryTrimRelevant(
    _env: JNIEnv,
    _class: JClass,
    level: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::memory_signal::trim_relevant(level)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMemoryShouldLog(
    mut env: JNIEnv,
    _class: JClass,
    last_level: JString,
    last_logged: jlong,
    level: JString,
    now: jlong,
) -> jstring {
    let last_level = read_string(&mut env, last_level).unwrap_or_default();
    let level = read_optional_string(&mut env, level).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        let mut repeat = ysc_core::memory_signal::Repeat::with_state(last_level, last_logged);
        let allowed = repeat.should_log(&level, now);
        format!(
            "{} {} {}",
            if allowed { 1 } else { 0 },
            repeat.last_logged(),
            repeat.last_level()
        )
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMemoryDetail(
    mut env: JNIEnv,
    _class: JClass,
    level: JString,
    avail_mb: jlong,
    threshold_mb: jlong,
    low: jboolean,
    java_mb: jlong,
    native_mb: jlong,
) -> jstring {
    let level = read_optional_string(&mut env, level).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::memory_signal::detail(
            &level,
            avail_mb,
            threshold_mb,
            low != 0,
            java_mb,
            native_mb,
        )
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackVia(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jstring {
    let url = read_optional_string(&mut env, url);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_health::via(url.as_deref())
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackAccountDelta(
    _env: JNIEnv,
    _class: JClass,
    now: jlong,
    mark: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_health::account_delta(now, mark)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackCountKind(
    _env: JNIEnv,
    _class: JClass,
    state: jint,
    play_requested: jboolean,
    ready: jlong,
    seeking: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_health::count_kind(state, play_requested != 0, ready, seeking != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackReadyAt(
    _env: JNIEnv,
    _class: JClass,
    next: jint,
    ready: jlong,
    started: jlong,
    mark: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_health::ready_at(next, ready, started, mark)
    })) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackStartsBuffer(
    _env: JNIEnv,
    _class: JClass,
    next: jint,
    state: jint,
    ready: jlong,
    play_requested: jboolean,
    seeking: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_health::starts_buffer(
            next,
            state,
            ready,
            play_requested != 0,
            seeking != 0,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackSeekingAfterSeek(
    _env: JNIEnv,
    _class: JClass,
    state: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_health::seeking_after_seek(state)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResourceFailureStatus(
    mut env: JNIEnv,
    _class: JClass,
    transient_type: jboolean,
    messages: JString,
) -> jint {
    let messages = read_string(&mut env, messages).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::resource_health::failure_status(transient_type != 0, &messages)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResourceIsCancellation(
    mut env: JNIEnv,
    _class: JClass,
    cancel_type: jboolean,
    messages: JString,
) -> jint {
    let messages = read_string(&mut env, messages).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::resource_health::is_cancellation(cancel_type != 0, &messages)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResourceDetailStatus(
    mut env: JNIEnv,
    _class: JClass,
    result_null: jboolean,
    has_msg: jboolean,
    message: JString,
    list_empty: jboolean,
    has_playable: jboolean,
) -> jint {
    let message = read_string(&mut env, message).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::resource_health::detail_status(
            result_null != 0,
            has_msg != 0,
            &message,
            list_empty != 0,
            has_playable != 0,
        )
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResourcePlaybackStatus(
    mut env: JNIEnv,
    _class: JClass,
    error_status: jint,
    result_null: jboolean,
    has_msg: jboolean,
    message: JString,
    url_empty: jboolean,
) -> jint {
    let message = read_string(&mut env, message).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::resource_health::playback_status(
            error_status,
            result_null != 0,
            has_msg != 0,
            &message,
            url_empty != 0,
        )
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResourceIsSearchCard(
    _env: JNIEnv,
    _class: JClass,
    has_id: jboolean,
    has_name: jboolean,
    folder: jboolean,
    action: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::resource_health::is_search_card(
            has_id != 0,
            has_name != 0,
            folder != 0,
            action != 0,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeUpdateMirrorTooSlow(
    _env: JNIEnv,
    _class: JClass,
    elapsed_ms: jlong,
    bytes: jlong,
) -> jint {
    if elapsed_ms < 0 || bytes < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::update::mirror_too_slow(elapsed_ms as u64, bytes as u64)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeUpdateKbps(
    _env: JNIEnv,
    _class: JClass,
    bytes: jlong,
    ms: jlong,
) -> jlong {
    if bytes < 0 || ms < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::update::kbps(bytes as u64, ms as u64)
    })) {
        Ok(value) => value as jlong,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSelfTest(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let outcome = catch_unwind(|| {
        let config = r#"{"sites":[{"key":"a","name":"A","api":"csp_X"},{"key":"b","name":"B","api":"https://b"}]}"#;
        let summary = ysc_core::config::parse_config(config).map_err(|error| error.to_string())?;
        let track: ysc_core::hdr::TrackInput = serde_json::from_str(
            r#"{"mime":"video/hevc","codecs":"hvc1.2.4.L120.90","width":1920,"height":1080,
                "colorTransfer":6,"colorSpace":6,"lumaBitdepth":10,"frameRate":23.976,"audioMime":"audio/ac3"}"#,
        )
        .map_err(|error| error.to_string())?;
        let info = ysc_core::hdr::detect(&track);
        let url = ysc_core::url::resolve("http://a/b/c/d;p?q", "../g");
        let proxy = ysc_core::proxy::find_rule(
            "cdn.example.com",
            &[ysc_core::proxy::ProxyRule {
                hosts: vec!["example.com".to_string()],
            }],
        );
        let dns = ysc_core::dns::resolve_host(
            "cdn.example.com",
            &[ysc_core::dns::DnsRule {
                pattern: "example.com".to_string(),
                target: "10.0.0.1".to_string(),
            }],
        );
        let headers = ysc_core::headers::find_rules(
            "cdn.example.com",
            &[ysc_core::headers::HeaderRule {
                host: "example.com".to_string(),
            }],
        );
        let user_info = ysc_core::proxy::find_user_info(
            "proxy.example.com",
            "http",
            &[ysc_core::proxy::ProxyEndpoint {
                scheme: "http".to_string(),
                host: "proxy.example.com".to_string(),
                user_info: Some("alice:secret".to_string()),
            }],
        );
        let redirect = ysc_core::redirect::decide(&ysc_core::redirect::RedirectInput {
            code: 302,
            method: "POST".to_string(),
            follow_ssl_redirects: true,
            source_scheme: "https".to_string(),
            source_host: "a.example.com".to_string(),
            source_port: 443,
            target_scheme: "https".to_string(),
            target_host: "a.example.com".to_string(),
            target_port: 443,
        });
        let quality = ysc_core::playback::highest_quality(
            &[
                Some("标清".to_string()),
                Some("1080P".to_string()),
                Some("4K".to_string()),
            ],
            0,
        );
        let line = ysc_core::playback::next_line(&ysc_core::playback::LineInput {
            failed: vec![true, false, false],
            needs_login: vec![false, false, false],
            lacks_episode: vec![false, true, false],
            start: 0,
        });
        let retry = ysc_core::playback::retry_step(&ysc_core::playback::RetryInput {
            previous_key: None,
            key: "line".to_string(),
            used: 0,
            ready_at: -1,
            now: 0,
            limit: ysc_core::playback::RETRIES,
        });
        let skip = ysc_core::skip::normalize(173_000, 7_000, 180_000);
        let skip_start = ysc_core::skip::start_position(179_000, 173_000, 7_000, 180_000);
        let merge = ysc_core::history::should_merge("a", 60_000, "b", 60_000, false);
        let cache = ysc_core::history::cache_record_valid(
            1,
            1,
            1_000,
            2_000,
            3_600_000,
            true,
            true,
            true,
        );
        let plugin_kind = ysc_core::plugin::kind("csp_Foo");
        let plugin_label = ysc_core::plugin::api_label("csp_Foo");
        let plugin_class = ysc_core::plugin::spider_class("csp_Foo");
        let jar = ysc_core::plugin::jar_spec("https://a/p.jar;md5;0123456789abcdef0123456789abcdef");
        let js = ysc_core::js_failure::describe(Some(
            "ReferenceError: net is not defined\n at init (https://a/x.js:1:1)",
        ));
        let season = ysc_core::episode::season("第二季 第22集");
        let episode = ysc_core::episode::select(
            &["第21集".to_string(), "第23集".to_string()],
            &[21, 23],
            "第22集",
            true,
        );
        let episode_merge = ysc_core::episode::merge(
            &["第1集", "第2集", "第3集"].map(str::to_string),
            &["第1集", "第2集", "第4集"].map(str::to_string),
            &["n0".to_string(), "n1".to_string(), "n2".to_string()],
            Some(2),
            false,
        );
        let lines = ysc_core::vod::flags("A$$$B", "https://a/1$$$https://a/2");
        let search = ysc_core::search::order(
            &["a|1", "a|1", "b|2", "c|3"].map(str::to_string),
            &["沙丘 2024", "沙丘 2024", "沙丘2", "完全不同"].map(str::to_string),
            "沙丘",
            &[0, 0, 1, 0],
            50,
        );
        Ok::<_, String>(serde_json::json!({
            "version": ysc_core::VERSION,
            "sites": summary.site_count,
            "hdr": info.hdr,
            "codec": info.video_codec,
            "url": url,
            "proxy": proxy,
            "dns": dns,
            "headers": headers,
            "userInfo": user_info,
            "redirect": redirect,
            "quality": quality,
            "line": line,
            "retry": retry,
            "skip": {"openingMs": skip.opening_ms, "endingMs": skip.ending_ms},
            "skipStart": skip_start,
            "history": {"merge": merge, "cache": cache},
            "plugin": {
                "kind": plugin_kind,
                "label": plugin_label,
                "class": plugin_class,
                "jar": jar,
                "md5": ysc_core::plugin::checksum_valid("0123456789abcdef0123456789ABCDEF"),
            },
            "jsFailure": js,
            "episode": {"season": season, "select": episode},
            "merge": episode_merge,
            "vod": lines,
            "search": search,
        }))
    })
    .unwrap_or_else(|_| Err("rust panic".to_string()));
    match outcome {
        Ok(value) => to_jstring(&mut env, value.to_string()),
        Err(error) => to_jstring(&mut env, format!(r#"{{"error":"{}"}}"#, escape(&error))),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDevicePayloadFit(
    _env: JNIEnv,
    _class: JClass,
    stage: jint,
    encoded_len: jint,
) -> jint {
    if encoded_len < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::device_report::fit(stage, encoded_len as usize)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDeviceFormatMb(
    mut env: JNIEnv,
    _class: JClass,
    bytes: jlong,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::device_report::format_mb(bytes)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDeviceDecoderRoom(
    _env: JNIEnv,
    _class: JClass,
    count: jint,
) -> jint {
    if count < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::device_report::decoder_room(count as usize)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMaintenanceReadOverBudget(
    _env: JNIEnv,
    _class: JClass,
    read: jint,
    chunk: jint,
    cap: jint,
) -> jint {
    if read < 0 || chunk < 0 || cap < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::maintenance::read_over_budget(read as usize, chunk as usize, cap as usize)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashTrailName(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jstring {
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_trail::sanitize_name(&value)
    })) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashTrailPack(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jstring {
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_trail::sanitize_pack(&value)
    })) {
        Ok(text) => to_jstring(&mut env, text),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashTrailNewestStart(
    _env: JNIEnv,
    _class: JClass,
    total: jint,
) -> jint {
    if total < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_trail::newest_start(total as usize)
    })) {
        Ok(value) => value as jint,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashTrailAge(
    _env: JNIEnv,
    _class: JClass,
    exit_time: jlong,
    at: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_trail::age(exit_time, at)
    })) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceBenchRemaining(
    _env: JNIEnv,
    _class: JClass,
    until: jlong,
    now: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_bench::remaining(until, now)
    })) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceBenchFailedRound(
    _env: JNIEnv,
    _class: JClass,
    rounds: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_bench::failed_round(rounds)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceBenchRestUntil(
    _env: JNIEnv,
    _class: JClass,
    now: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::source_bench::rest_until(now))) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceWarmupSkip(
    _env: JNIEnv,
    _class: JClass,
    on_home: jboolean,
    ready: jboolean,
    warmed: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_bench::warmup_skip(on_home != 0, ready != 0, warmed != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceWarmupSearchAllowed(
    _env: JNIEnv,
    _class: JClass,
    low_ram: jboolean,
    total_mem: jlong,
) -> jint {
    if total_mem < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_bench::search_allowed(low_ram != 0, total_mem)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceWarmupRecentCutoff(
    _env: JNIEnv,
    _class: JClass,
    now: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_bench::recent_cutoff(now)
    })) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchPageBlocked(
    _env: JNIEnv,
    _class: JClass,
    key_empty: jboolean,
    loading: jboolean,
    exhausted: jboolean,
    failed: jboolean,
    retry: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_paging::page_blocked(
            key_empty != 0,
            loading != 0,
            exhausted != 0,
            failed != 0,
            retry != 0,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchScanBlocked(
    _env: JNIEnv,
    _class: JClass,
    scanning: jboolean,
    empty_scans: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_paging::scan_blocked(scanning != 0, empty_scans)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchScrollBlocked(
    _env: JNIEnv,
    _class: JClass,
    force: jboolean,
    near_end: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_paging::scroll_blocked(force != 0, near_end != 0)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchRetryAllowed(
    _env: JNIEnv,
    _class: JClass,
    attempt: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_paging::retry_allowed(attempt)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchRetryDelay(
    _env: JNIEnv,
    _class: JClass,
    attempt: jint,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_paging::retry_delay(attempt)
    })) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceIdentity(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
) -> jstring {
    let text = read_string(&mut env, json).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::from_str::<ysc_core::source_identity::Identity>(&text)
            .map(|input| ysc_core::source_identity::identity(&input))
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherValidCoordinates(
    _env: JNIEnv,
    _class: JClass,
    latitude: jdouble,
    longitude: jdouble,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_location::valid_coordinates(latitude, longitude)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherChinese(
    mut env: JNIEnv,
    _class: JClass,
    country: JString,
) -> jint {
    let country = read_string(&mut env, country).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_location::chinese(&country)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherLanguage(
    mut env: JNIEnv,
    _class: JClass,
    country: JString,
) -> jstring {
    let country = read_string(&mut env, country).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_location::language(&country).to_string()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherBare(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jstring {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::weather_location::bare(&name))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherDisplayCity(
    mut env: JNIEnv,
    _class: JClass,
    city: JString,
    country: JString,
    has_han: jboolean,
) -> jstring {
    let city = read_string(&mut env, city).unwrap_or_default();
    let country = read_string(&mut env, country).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_location::display_city(&city, &country, has_han != 0)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherSameArea(
    _env: JNIEnv,
    _class: JClass,
    latitude: jdouble,
    longitude: jdouble,
    lat: jdouble,
    lon: jdouble,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_location::same_area(latitude, longitude, lat, lon)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherIpip(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
) -> jstring {
    let text = read_string(&mut env, json).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::from_str::<serde_json::Value>(&text)
            .map(|data| ysc_core::weather_location::ipip(&data))
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherPick(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
    province: JString,
    city: JString,
) -> jstring {
    let text = read_string(&mut env, json).unwrap_or_default();
    let province = read_string(&mut env, province).unwrap_or_default();
    let city = read_string(&mut env, city).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::from_str::<serde_json::Value>(&text)
            .map(|data| ysc_core::weather_location::pick(&data, &province, &city))
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceUrlStatus(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jint {
    let input = read_string(&mut env, input).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_input::url_status(&input)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceNameStatus(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_input::name_status(&name)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceMetadataName(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_input::metadata_name_ok(&name)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceFallback(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jstring {
    let url = read_string(&mut env, url).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| ysc_core::source_input::fallback(&url)));
    match outcome {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveFamily(
    mut env: JNIEnv,
    _class: JClass,
    flag: JString,
) -> jstring {
    let flag = read_string(&mut env, flag).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::family(&flag).to_string()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveExpired(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let message = read_string(&mut env, message).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::expired(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveMissing(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let message = read_string(&mut env, message).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::missing(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveLoginNeeded(
    mut env: JNIEnv,
    _class: JClass,
    flag: JString,
    said: JString,
    never: jboolean,
) -> jstring {
    let flag = read_string(&mut env, flag).unwrap_or_default();
    let said = read_string(&mut env, said).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::login_needed(&flag, &said, never != 0)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveLoginText(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
) -> jstring {
    let json = read_string(&mut env, json).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::login_text_json(&json)
    }));
    match outcome {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveStatusText(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
    scanned: jboolean,
    failing: jboolean,
    known: jboolean,
) -> jstring {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::status_text(&name, scanned != 0, failing != 0, known != 0)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveFailedCount(
    _env: JNIEnv,
    _class: JClass,
    current: jint,
    ok: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::failed_count(current, ok != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDriveEntryFirst(
    _env: JNIEnv,
    _class: JClass,
    saved_null: jboolean,
    needs_scan: jboolean,
    saved_scanned: jboolean,
    first_scanned: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::drive_logins::entry_uses_first(
            saved_null != 0,
            needs_scan != 0,
            saved_scanned != 0,
            first_scanned != 0,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherKind(
    _env: JNIEnv,
    _class: JClass,
    code: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::weather_info::kind(code))) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherDescribe(
    mut env: JNIEnv,
    _class: JClass,
    code: jint,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_info::describe(code).to_string()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherFromWwo(
    _env: JNIEnv,
    _class: JClass,
    code: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::weather_info::from_wwo(code))) {
        Ok(value) => value,
        Err(_) => -2,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherDaylight(
    _env: JNIEnv,
    _class: JClass,
    latitude: jdouble,
    longitude: jdouble,
    utc_millis: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::weather_info::daylight(latitude, longitude, utc_millis)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeWeatherWttr(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
) -> jstring {
    let json = read_string(&mut env, json).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::weather_info::wttr(&json))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceGateWait(
    _env: JNIEnv,
    _class: JClass,
    configured_empty: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_gate::gate_waits(configured_empty != 0)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceSearchable(
    _env: JNIEnv,
    _class: JClass,
    flag: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::source_gate::searchable(flag))) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceAutomaticName(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_gate::automatic_name(&name)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceUsableName(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_gate::usable_name(&name)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceMetadataTooLarge(
    _env: JNIEnv,
    _class: JClass,
    bytes: jint,
) -> jint {
    if bytes < 0 {
        return -1;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_gate::metadata_too_large(bytes as usize)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCloudChooseIndex(
    mut env: JNIEnv,
    _class: JClass,
    labels_json: JString,
    quark: jboolean,
    baidu: jboolean,
) -> jint {
    let json = read_string(&mut env, labels_json).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::from_str::<Vec<String>>(&json).map(|labels| {
            ysc_core::cloud_login::choose_index(&labels, quark != 0, baidu != 0) as jint
        })
    }));
    match outcome {
        Ok(Ok(value)) => value,
        _ => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCloudRepeatBlocked(
    _env: JNIEnv,
    _class: JClass,
    last_pick: jlong,
    now: jlong,
    window: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cloud_login::repeat_blocked(last_pick, now, window)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCloudWaitUpdate(
    mut env: JNIEnv,
    _class: JClass,
    showing: jboolean,
    total: jlong,
    since: jlong,
    now: jlong,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        let (total, since) = ysc_core::cloud_login::wait_update(showing != 0, total, since, now);
        format!("{},{}", total, since)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCloudPaused(
    _env: JNIEnv,
    _class: JClass,
    total: jlong,
    since: jlong,
    now: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::cloud_login::paused_millis(total, since, now)
    })) {
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

/// Returns `empty_rounds,paused` after one category page, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryScanStep(
    mut env: JNIEnv,
    _class: JClass,
    empty_rounds: jint,
    before: jint,
    after: jint,
    more: jboolean,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        let (rounds, paused) =
            ysc_core::discovery_budget::scan_step(empty_rounds, before, after, more != 0);
        format!("{},{}", rounds, paused as i32)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns `next,exhausted` after one raw page, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourcePageStep(
    mut env: JNIEnv,
    _class: JClass,
    next: jint,
    exhausted: jboolean,
    empty: jboolean,
    added: jboolean,
    page_count: jint,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        let (next, done) = ysc_core::discovery_budget::page_step(
            next,
            exhausted != 0,
            empty != 0,
            added != 0,
            page_count,
        );
        format!("{},{}", next, done as i32)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the follow-up episode identity, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowEpisodeKey(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
    url: JString,
    unknown: jint,
) -> jstring {
    let name = read_string(&mut env, name).unwrap_or_default();
    let url = read_string(&mut env, url).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_budget::follow_key(&name, &url, unknown.max(0) as usize)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the slot JSON array, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeTitleSlots(
    mut env: JNIEnv,
    _class: JClass,
    title: JString,
    readings: JString,
) -> jstring {
    let title = read_string(&mut env, title).unwrap_or_default();
    let readings = read_string(&mut env, readings).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let readings: std::collections::HashMap<String, String> =
            serde_json::from_str(&readings).map_err(|error| error.to_string())?;
        let readings: std::collections::HashMap<char, String> = readings
            .into_iter()
            .filter_map(|(han, reading)| han.chars().next().map(|c| (c, reading)))
            .collect();
        serde_json::to_string(&ysc_core::title_initials::slots(&title, &readings))
            .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the title prefix through the count-th slot, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeTitlePrefix(
    mut env: JNIEnv,
    _class: JClass,
    title: JString,
    count: jint,
) -> jstring {
    let title = read_string(&mut env, title).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::title_initials::prefix(&title, count.max(0) as usize)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns the first matching slot, -1 for no match, or -2 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeTitleIndex(
    mut env: JNIEnv,
    _class: JClass,
    slots: JString,
    query: JString,
) -> jint {
    let slots = read_string(&mut env, slots).unwrap_or_default();
    let query = read_string(&mut env, query).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let slots: Vec<String> = serde_json::from_str(&slots).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::title_initials::index_of(&slots, &query))
    }));
    match outcome {
        Ok(Ok(value)) => value,
        _ => -2,
    }
}

/// Returns the Douban hot-word JSON, "" when empty, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHotDouban(
    mut env: JNIEnv,
    _class: JClass,
    body: JString,
) -> jstring {
    let body = read_string(&mut env, body).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::hot_rank::from_douban(&body))) {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the 360kan hot-word JSON, "" when empty, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHot360(
    mut env: JNIEnv,
    _class: JClass,
    body: JString,
    category: jint,
) -> jstring {
    let body = read_string(&mut env, body).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::hot_rank::from_360(&body, category)
    })) {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when the title is due, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowDue(
    _env: JNIEnv,
    _class: JClass,
    has_entry: jboolean,
    count: jint,
    checked: jlong,
    now: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::is_due(has_entry != 0, count, checked, now)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns `updated,count` after one check, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowChecked(
    mut env: JNIEnv,
    _class: JClass,
    previous: jint,
    count: jint,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::checked(previous, count)
    })) {
        Ok((updated, count)) => to_jstring(&mut env, format!("{},{}", updated as i32, count)),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The stored count after the user opened the title, or -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowSeen(
    _env: JNIEnv,
    _class: JClass,
    previous: jint,
    count: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::seen(previous, count)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// 1 when the delivery still matches the stored count, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowAnnounced(
    _env: JNIEnv,
    _class: JClass,
    entry_count: jint,
    delivered_count: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::announced(entry_count, delivered_count)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The update notice sentence, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowNotice(
    mut env: JNIEnv,
    _class: JClass,
    updates: jint,
    first_name: JString,
) -> jstring {
    let first_name = read_string(&mut env, first_name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::notice(&first_name, updates.max(0) as usize)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// 1 when the title may be checked, 0 when it must be skipped, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowTitleAllowed(
    mut env: JNIEnv,
    _class: JClass,
    site_present: jboolean,
    vod_id: JString,
) -> jint {
    let vod_id = read_string(&mut env, vod_id).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::title_allowed(site_present != 0, &vod_id)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when a recent series history row may be followed, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFollowRecent(
    mut env: JNIEnv,
    _class: JClass,
    create_time: jlong,
    oldest: jlong,
    name: JString,
    remarks: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    let remarks = read_string(&mut env, remarks).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::follow_list::recent_history(create_time, oldest, &name, &remarks)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Returns the `(slot,item)` order plan JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceOrder(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let input = read_string(&mut env, input).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let input: ysc_core::source_order::OrderInput =
            serde_json::from_str(&input).map_err(|error| error.to_string())?;
        serde_json::to_string(&input.plan()).map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the round-summary JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRoundSummary(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let input = read_string(&mut env, input).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::round_stats::parse_summary(&input)
    })) {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the fixed error family for a Throwable family chain, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRoundError(
    mut env: JNIEnv,
    _class: JClass,
    names: JString,
) -> jstring {
    let names = read_string(&mut env, names).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let names: Vec<String> = serde_json::from_str(&names).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::round_stats::error_type(&names).to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns the matched titles as a JSON array, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeShortDramaMatch(
    mut env: JNIEnv,
    _class: JClass,
    entries: JString,
    query: JString,
    limit: jint,
) -> jstring {
    let entries = read_string(&mut env, entries).unwrap_or_default();
    let query = read_string(&mut env, query).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let entries: Vec<ysc_core::short_drama_match::EntryInput> =
            serde_json::from_str(&entries).map_err(|error| error.to_string())?;
        serde_json::to_string(&ysc_core::short_drama_match::match_entries(
            &entries,
            &query,
            limit.max(0) as usize,
        ))
        .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// Returns `{"term":...}` with a string or null, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeShortDramaSearchTerm(
    mut env: JNIEnv,
    _class: JClass,
    title: JString,
    query: JString,
    initials: JString,
    pinyin: JString,
) -> jstring {
    let title = read_string(&mut env, title).unwrap_or_default();
    let query = read_string(&mut env, query).unwrap_or_default();
    let initials = read_string(&mut env, initials).unwrap_or_default();
    let pinyin = read_string(&mut env, pinyin).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let initials: Vec<String> =
            serde_json::from_str(&initials).map_err(|error| error.to_string())?;
        let term = ysc_core::short_drama_match::search_term(&title, &query, &initials, &pinyin);
        serde_json::to_string(&serde_json::json!({ "term": term }))
            .map_err(|error| error.to_string())
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when the title contains the query, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeShortDramaContains(
    mut env: JNIEnv,
    _class: JClass,
    title: JString,
    query: JString,
    initials: JString,
    pinyin: JString,
) -> jint {
    let title = read_string(&mut env, title).unwrap_or_default();
    let query = read_string(&mut env, query).unwrap_or_default();
    let initials = read_string(&mut env, initials).unwrap_or_default();
    let pinyin = read_string(&mut env, pinyin).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let initials: Vec<String> =
            serde_json::from_str(&initials).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::short_drama_match::contains(
            &title, &query, &initials, &pinyin,
        ))
    }));
    match outcome {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 when any explicit restricted label is present, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeContentAdult(
    mut env: JNIEnv,
    _class: JClass,
    values: JString,
) -> jint {
    let values = read_string(&mut env, values).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let values: Vec<String> =
            serde_json::from_str(&values).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::content_gate::is_adult(&values))
    }));
    match outcome {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 for an adult numeric age in a declared age facet, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeContentAdultAge(
    mut env: JNIEnv,
    _class: JClass,
    key: JString,
    label: JString,
    values: JString,
) -> jint {
    let key = read_string(&mut env, key).unwrap_or_default();
    let label = read_string(&mut env, label).unwrap_or_default();
    let values = read_string(&mut env, values).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let values: Vec<String> =
            serde_json::from_str(&values).map_err(|error| error.to_string())?;
        Ok::<_, String>(ysc_core::content_gate::is_adult_age_choice(
            &key, &label, &values,
        ))
    }));
    match outcome {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

macro_rules! content_kind {
    ($name:ident, $fun:path) => {
        #[no_mangle]
        pub extern "system" fn $name(mut env: JNIEnv, _class: JClass, label: JString) -> jint {
            let label = read_string(&mut env, label).unwrap_or_default();
            match catch_unwind(AssertUnwindSafe(|| $fun(&label))) {
                Ok(true) => 1,
                Ok(false) => 0,
                Err(_) => -1,
            }
        }
    };
}

content_kind!(
    Java_com_github_catvod_rust_RustCore_nativeContentMovie,
    ysc_core::content_gate::is_movie
);
content_kind!(
    Java_com_github_catvod_rust_RustCore_nativeContentTelevision,
    ysc_core::content_gate::is_television
);
content_kind!(
    Java_com_github_catvod_rust_RustCore_nativeContentVariety,
    ysc_core::content_gate::is_variety
);

/// 1 when the explicit metadata marks adult content, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeContentMetadata(
    mut env: JNIEnv,
    _class: JClass,
    metadata: JString,
) -> jint {
    let metadata = read_string(&mut env, metadata).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::content_gate::is_adult_metadata_json(&metadata)
    })) {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

fn json_strings(env: &mut JNIEnv, input: JString) -> Result<Vec<String>, String> {
    let input = read_string(env, input).unwrap_or_default();
    serde_json::from_str(&input).map_err(|error| error.to_string())
}

/// 1 when the selected term matches a label/part, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryMatchesText(
    mut env: JNIEnv,
    _class: JClass,
    selected: JString,
    labels: JString,
) -> jint {
    let selected = read_string(&mut env, selected).unwrap_or_default();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let labels = json_strings(&mut env, labels)?;
        Ok::<_, String>(ysc_core::discovery_terms::matches_text(&selected, &labels))
    }));
    match outcome {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 when any label part is a known genre, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryHasGenre(
    mut env: JNIEnv,
    _class: JClass,
    labels: JString,
) -> jint {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let labels = json_strings(&mut env, labels)?;
        Ok::<_, String>(ysc_core::discovery_terms::has_genre(&labels))
    }));
    match outcome {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 when the selected region matches the metadata area, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryRegionMatches(
    mut env: JNIEnv,
    _class: JClass,
    selected: JString,
    metadata: JString,
) -> jint {
    let selected = read_string(&mut env, selected).unwrap_or_default();
    let metadata = read_string(&mut env, metadata).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::region_matches(&selected, &metadata)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the selected year range contains a metadata year, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryYearMatches(
    mut env: JNIEnv,
    _class: JClass,
    selected: JString,
    metadata: JString,
) -> jint {
    let selected = read_string(&mut env, selected).unwrap_or_default();
    let metadata = read_string(&mut env, metadata).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::year_matches(&selected, &metadata)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the selected sort equals the label/value, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoverySortEquivalent(
    mut env: JNIEnv,
    _class: JClass,
    selected: JString,
    label: JString,
    value: JString,
) -> jint {
    let selected = read_string(&mut env, selected).unwrap_or_default();
    let label = read_string(&mut env, label).unwrap_or_default();
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::sort_equivalent(&selected, &label, &value)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when two genre labels are equivalent, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryTextEquivalent(
    mut env: JNIEnv,
    _class: JClass,
    left: JString,
    right: JString,
) -> jint {
    let left = read_string(&mut env, left).unwrap_or_default();
    let right = read_string(&mut env, right).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::text_equivalent(&left, &right)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when two region labels are equivalent, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryRegionEquivalent(
    mut env: JNIEnv,
    _class: JClass,
    left: JString,
    right: JString,
) -> jint {
    let left = read_string(&mut env, left).unwrap_or_default();
    let right = read_string(&mut env, right).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::region_equivalent(&left, &right)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when two year labels are equivalent, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryYearEquivalent(
    mut env: JNIEnv,
    _class: JClass,
    left: JString,
    right: JString,
) -> jint {
    let left = read_string(&mut env, left).unwrap_or_default();
    let right = read_string(&mut env, right).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::year_equivalent(&left, &right)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The region carried by a category name, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryCategoryRegion(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jstring {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_terms::category_region(&name)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The planned discovery queries, or null when Java must run its fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryPlan(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
    categories: JString,
    adult_site: jboolean,
) -> jstring {
    let Some(state) = read_string(&mut env, state) else {
        return std::ptr::null_mut();
    };
    let Some(categories) = read_string(&mut env, categories) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_planner::plan_json(&state, &categories, adult_site != 0)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when the discovery item is accepted, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryAccept(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jint {
    let Some(input) = read_string(&mut env, input) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_planner::accepts_json(&input)
    })) {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// The planned Douban discovery requests, or null when Java must run its fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryCatalogRequests(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
    page: jint,
) -> jstring {
    let Some(state) = read_string(&mut env, state) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_catalog::requests_json(&state, page)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when the HTTP status means the web endpoint refused this client, 0 when not.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryCatalogRefused(
    _env: JNIEnv,
    _class: JClass,
    code: jint,
) -> jint {
    if ysc_core::discovery_catalog::refused(code) {
        1
    } else {
        0
    }
}

/// The end of the ten-minute web refusal window, measured on the Java nanosecond clock.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryCatalogBlockedUntil(
    _env: JNIEnv,
    _class: JClass,
    now: jlong,
) -> jlong {
    ysc_core::discovery_catalog::web_blocked_until(now)
}

/// 1 when the mobile fallback is currently preferred, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryCatalogFallback(
    _env: JNIEnv,
    _class: JClass,
    has_fallback: jboolean,
    now: jlong,
    blocked_until: jlong,
) -> jint {
    if ysc_core::discovery_catalog::fallback_effective(has_fallback != 0, now, blocked_until) {
        1
    } else {
        0
    }
}

/// 1 when a partial catalog still declares the saved AiDj selection, 0 when not, -1 for a
/// Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaSelectionRestorable(
    mut env: JNIEnv,
    _class: JClass,
    catalog: JString,
    scope: JString,
    saved: JString,
) -> jint {
    let catalog = read_string(&mut env, catalog).unwrap_or_default();
    let scope = read_string(&mut env, scope).unwrap_or_default();
    let saved = read_string(&mut env, saved).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_gate::selection_restorable_json(&catalog, &scope, &saved)
    })) {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 when both AiDj queries select the same type and non-empty facets, 0 when not, -1 for a
/// Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaSameQuery(
    mut env: JNIEnv,
    _class: JClass,
    first: JString,
    second: JString,
) -> jint {
    let first = read_string(&mut env, first).unwrap_or_default();
    let second = read_string(&mut env, second).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_gate::same_query_json(&first, &second)
    })) {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 when the saved AiDj choices are declared by this native catalog, 0 when not, -1 for a
/// Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaNativeEligible(
    mut env: JNIEnv,
    _class: JClass,
    catalog: JString,
    scope: JString,
    saved: JString,
) -> jint {
    let catalog = read_string(&mut env, catalog).unwrap_or_default();
    let scope = read_string(&mut env, scope).unwrap_or_default();
    let saved = read_string(&mut env, saved).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_gate::native_state_eligible_json(&catalog, &scope, &saved)
    })) {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// 1 when a saved AiDj state is safe for the cold default page, 0 when not, -1 for a Java
/// fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaDefaultEligible(
    mut env: JNIEnv,
    _class: JClass,
    saved: JString,
) -> jint {
    let saved = read_string(&mut env, saved).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_gate::default_state_eligible(&saved)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The next AiDj page cursor as `{"next":..,"unproductive":..,"exhausted":..}`, or null for a
/// Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaPageStep(
    mut env: JNIEnv,
    _class: JClass,
    next: jint,
    unproductive: jint,
    page_count: jint,
    added: jboolean,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_gate::page_step_json(next, unproductive, page_count, added != 0)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// A fresh AiDj state for the catalog's first type, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaStateNew(
    mut env: JNIEnv,
    _class: JClass,
    catalog: JString,
    scope: JString,
) -> jstring {
    let catalog = read_string(&mut env, catalog).unwrap_or_default();
    let scope = read_string(&mut env, scope).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_state::new_state_json(&catalog, &scope)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// `{"changed":bool,"state":{...}}` after one AiDj selection, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaStateSelect(
    mut env: JNIEnv,
    _class: JClass,
    catalog: JString,
    state: JString,
    key: JString,
    value: JString,
) -> jstring {
    let catalog = read_string(&mut env, catalog).unwrap_or_default();
    let state = read_string(&mut env, state).unwrap_or_default();
    let key = read_string(&mut env, key).unwrap_or_default();
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_state::select_json(&catalog, &state, &key, &value)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The AiDj state after applying saved choices, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaStateRestore(
    mut env: JNIEnv,
    _class: JClass,
    catalog: JString,
    state: JString,
    saved: JString,
) -> jstring {
    let catalog = read_string(&mut env, catalog).unwrap_or_default();
    let state = read_string(&mut env, state).unwrap_or_default();
    let saved = read_string(&mut env, saved).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_state::restore_json(&catalog, &state, &saved)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The canonical saved AiDj state JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaStateSerialize(
    mut env: JNIEnv,
    _class: JClass,
    state: JString,
) -> jstring {
    let state = read_string(&mut env, state).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_state::serialize_json(&state)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The saved AiDj state reduced to its type, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaStateTypeOnly(
    mut env: JNIEnv,
    _class: JClass,
    saved: JString,
) -> jstring {
    let saved = read_string(&mut env, saved).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_state::type_only(&saved)
    })) {
        Ok(json) => to_jstring(&mut env, json),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The normalized AiDj catalog JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaCatalogNormalize(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let input = read_string(&mut env, input).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_catalog::normalize_json(&input)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// One AiDj metadata cache lookup, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaCacheGet(
    mut env: JNIEnv,
    _class: JClass,
    policy: JString,
    scope: jlong,
    signature: JString,
    now: jlong,
) -> jstring {
    let policy = read_string(&mut env, policy).unwrap_or_default();
    let signature = read_string(&mut env, signature).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_cache::get_json(&policy, scope, &signature, now)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// One AiDj metadata cache insert, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaCachePut(
    mut env: JNIEnv,
    _class: JClass,
    policy: JString,
    scope: jlong,
    signature: JString,
    retained: jboolean,
    now: jlong,
) -> jstring {
    let policy = read_string(&mut env, policy).unwrap_or_default();
    let signature = read_string(&mut env, signature).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_cache::put_json(&policy, scope, &signature, retained != 0, now)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The empty AiDj metadata cache policy, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaCacheReset(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    to_jstring(&mut env, ysc_core::ai_drama_cache::reset_json())
}

/// The clamped source-discovery worker budget in milliseconds, or -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceDiscoveryBudgetMillis(
    _env: JNIEnv,
    _class: JClass,
    timeout: jlong,
) -> jlong {
    ysc_core::source_discovery_policy::budget_millis(timeout)
}

/// 1 when another source-discovery retry is allowed, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceDiscoveryRetryAvailable(
    _env: JNIEnv,
    _class: JClass,
    attempts: jint,
) -> jint {
    if ysc_core::source_discovery_policy::retry_available(attempts) {
        1
    } else {
        0
    }
}

/// The next source-discovery retry count, or -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceDiscoveryRetryStart(
    _env: JNIEnv,
    _class: JClass,
    manual: jboolean,
    attempts: jint,
) -> jint {
    ysc_core::source_discovery_policy::retry_start(manual != 0, attempts)
}

/// One revision-scoped source-discovery cache lookup, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceDiscoveryCacheGet(
    mut env: JNIEnv,
    _class: JClass,
    revision: jlong,
    scope: jlong,
    present: jboolean,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_discovery_policy::cache_get_json(revision, scope, present != 0)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// One revision-scoped source-discovery cache insert, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceDiscoveryCachePut(
    mut env: JNIEnv,
    _class: JClass,
    revision: jlong,
    scope: jlong,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_discovery_policy::cache_put_json(revision, scope)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The normalized source-discovery categories, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceDiscoveryCategories(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let input = read_string(&mut env, input).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_discovery_catalog::map_json(&input)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The AiDj source signature, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaSignature(
    mut env: JNIEnv,
    _class: JClass,
    key: JString,
    kind: jint,
    api: JString,
    ext: JString,
    jar: JString,
    categories: JString,
    header: JString,
) -> jstring {
    let key = read_string(&mut env, key).unwrap_or_default();
    let api = read_string(&mut env, api).unwrap_or_default();
    let ext = read_string(&mut env, ext).unwrap_or_default();
    let jar = read_string(&mut env, jar).unwrap_or_default();
    let categories = read_string(&mut env, categories).unwrap_or_default();
    let header = read_string(&mut env, header).unwrap_or_default();
    let signature =
        ysc_core::ai_drama_source::signature(&key, kind, &api, &ext, &jar, &categories, &header);
    to_jstring(&mut env, signature)
}

/// 1 when the AiDj cause-chain messages contain the no-results phrase, 0 when not, -1 for a
/// Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAiDramaNoResults(
    mut env: JNIEnv,
    _class: JClass,
    messages: JString,
) -> jint {
    let messages = read_string(&mut env, messages).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ai_drama_source::no_results_json(&messages)
    })) {
        Ok(Ok(true)) => 1,
        Ok(Ok(false)) => 0,
        _ => -1,
    }
}

/// The discovery filter defaults as a JSON object, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryStateNew(
    mut env: JNIEnv,
    _class: JClass,
    groups: JString,
) -> jstring {
    let groups = read_string(&mut env, groups).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_state::new_state_json(&groups)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// `{"changed":bool,"values":{...}}` after one discovery filter choice, or null for a fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryStateSelect(
    mut env: JNIEnv,
    _class: JClass,
    groups: JString,
    values: JString,
    key: JString,
    value: JString,
) -> jstring {
    let groups = read_string(&mut env, groups).unwrap_or_default();
    let values = read_string(&mut env, values).unwrap_or_default();
    let key = read_string(&mut env, key).unwrap_or_default();
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_state::select_json(&groups, &values, &key, &value)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The discovery filter values after applying saved JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryStateRestore(
    mut env: JNIEnv,
    _class: JClass,
    groups: JString,
    values: JString,
    saved: JString,
) -> jstring {
    let groups = read_string(&mut env, groups).unwrap_or_default();
    let values = read_string(&mut env, values).unwrap_or_default();
    let saved = read_string(&mut env, saved).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_state::restore_json(&groups, &values, &saved)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The content-free saved discovery filter JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryStateSerialize(
    mut env: JNIEnv,
    _class: JClass,
    values: JString,
) -> jstring {
    let values = read_string(&mut env, values).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_state::serialize_json(&values)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// The normalized discovery page JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryParse(
    mut env: JNIEnv,
    _class: JClass,
    body: JString,
) -> jstring {
    let body = read_string(&mut env, body).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::discovery_parse::parse_json(&body)
    })) {
        Ok(Ok(json)) => to_jstring(&mut env, json),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when another discovery page follows, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDiscoveryHasMore(
    _env: JNIEnv,
    _class: JClass,
    total: jint,
    raw_count: jint,
    start: jint,
    page_size: jint,
) -> jint {
    if ysc_core::discovery_parse::has_more(total, raw_count, start, page_size) {
        1
    } else {
        0
    }
}

/// The search containment rank (0 exact, 1 prefix, 2 contained, 3 unrelated), or -1 for a
/// Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchRank(
    mut env: JNIEnv,
    _class: JClass,
    candidate: JString,
    target: JString,
) -> jint {
    let candidate = read_string(&mut env, candidate).unwrap_or_default();
    let target = read_string(&mut env, target).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_rank::rank(&candidate, &target)
    })) {
        Ok(rank) => rank,
        Err(_) => -1,
    }
}

/// The bounded longest common substring length, or -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchLongestOverlap(
    mut env: JNIEnv,
    _class: JClass,
    candidate: JString,
    query: JString,
) -> jint {
    let candidate = read_string(&mut env, candidate).unwrap_or_default();
    let query = read_string(&mut env, query).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_rank::longest_overlap(&candidate, &query)
    })) {
        Ok(overlap) => overlap,
        Err(_) => -1,
    }
}

/// The parsed season number, -1 when invalid, or -2 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchSeasonNumber(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jint {
    let value = read_string(&mut env, value).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_rank::season_number(&value)
    })) {
        Ok(number) => number,
        Err(_) => -2,
    }
}

/// 1 when the score identifies the clicked work, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchAccepts(
    _env: JNIEnv,
    _class: JClass,
    score: jint,
) -> jint {
    if ysc_core::search_rank::accepts(score) {
        1
    } else {
        0
    }
}

/// NFKC plus quality-token removal, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchWithoutQuality(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jstring {
    let Some(value) = read_string(&mut env, value) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ranker::without_quality(&value)
    })) {
        Ok(result) => to_jstring(&mut env, result),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Removes isolated year decorations from an already quality-stripped source, or null when Java
/// must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchStripDecorations(
    mut env: JNIEnv,
    _class: JClass,
    source: JString,
    target: JString,
    normalized_source: JString,
) -> jstring {
    let Some(source) = read_string(&mut env, source) else {
        return std::ptr::null_mut();
    };
    let Some(target) = read_string(&mut env, target) else {
        return std::ptr::null_mut();
    };
    let Some(normalized_source) = read_string(&mut env, normalized_source) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ranker::strip_decorations(&source, &target, &normalized_source)
    })) {
        Ok(result) => to_jstring(&mut env, result),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The first isolated year decoration, an empty string when none, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchDecoratedYear(
    mut env: JNIEnv,
    _class: JClass,
    source: JString,
    target: JString,
    normalized_source: JString,
) -> jstring {
    let Some(source) = read_string(&mut env, source) else {
        return std::ptr::null_mut();
    };
    let Some(target) = read_string(&mut env, target) else {
        return std::ptr::null_mut();
    };
    let Some(normalized_source) = read_string(&mut env, normalized_source) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ranker::decorated_year(&source, &target, &normalized_source).unwrap_or_default()
    })) {
        Ok(result) => to_jstring(&mut env, result),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The aggregate-search progress line, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchStatus(
    mut env: JNIEnv,
    _class: JClass,
    completed: jint,
    total: jint,
    hits: jint,
    failed: jint,
    last_error: JString,
) -> jstring {
    let Some(last_error) = read_string(&mut env, last_error) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_round::status(completed, total, hits, failed, &last_error)
    })) {
        Ok(result) => to_jstring(&mut env, result),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The closed-round diagnostic line, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchRound(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let Some(input) = read_string(&mut env, input) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_round::parse_line(&input)
    })) {
        Ok(Ok(result)) => to_jstring(&mut env, result),
        _ => std::ptr::null_mut(),
    }
}

fn poster_string(env: &mut JNIEnv, action: impl FnOnce() -> String) -> jstring {
    match catch_unwind(AssertUnwindSafe(action)) {
        Ok(value) => to_jstring(env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Declared totals only (`共24集`), or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterTotalEpisodes(
    mut env: JNIEnv,
    _class: JClass,
    remarks: JString,
) -> jstring {
    let Some(remarks) = read_string(&mut env, remarks) else {
        return std::ptr::null_mut();
    };
    poster_string(&mut env, || {
        ysc_core::poster_label::total_episodes(&remarks)
    })
}

/// Totals then update progress then an episode name, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterEpisodes(
    mut env: JNIEnv,
    _class: JClass,
    remarks: JString,
) -> jstring {
    let Some(remarks) = read_string(&mut env, remarks) else {
        return std::ptr::null_mut();
    };
    poster_string(&mut env, || ysc_core::poster_label::episodes(&remarks))
}

/// History remarks as an episode label, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterHistory(
    mut env: JNIEnv,
    _class: JClass,
    remarks: JString,
) -> jstring {
    let Some(remarks) = read_string(&mut env, remarks) else {
        return std::ptr::null_mut();
    };
    poster_string(&mut env, || ysc_core::poster_label::history(&remarks))
}

/// `20:19` / `1:02:03`, an empty string when not meaningful, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterWatched(
    mut env: JNIEnv,
    _class: JClass,
    position: jlong,
    duration: jlong,
) -> jstring {
    poster_string(&mut env, || {
        ysc_core::poster_label::watched(position, duration)
    })
}

/// The card rating, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterRating(
    mut env: JNIEnv,
    _class: JClass,
    remarks: JString,
    score: JString,
) -> jstring {
    let Some(remarks) = read_string(&mut env, remarks) else {
        return std::ptr::null_mut();
    };
    let Some(score) = read_string(&mut env, score) else {
        return std::ptr::null_mut();
    };
    poster_string(&mut env, || {
        ysc_core::poster_label::rating(&remarks, &score)
    })
}

/// The source label, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterSource(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
    key: JString,
) -> jstring {
    let Some(name) = read_string(&mut env, name) else {
        return std::ptr::null_mut();
    };
    let Some(key) = read_string(&mut env, key) else {
        return std::ptr::null_mut();
    };
    poster_string(&mut env, || ysc_core::poster_label::source(&name, &key))
}

/// The combined card label, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterText(
    mut env: JNIEnv,
    _class: JClass,
    remarks: JString,
    score: JString,
) -> jstring {
    let Some(remarks) = read_string(&mut env, remarks) else {
        return std::ptr::null_mut();
    };
    let Some(score) = read_string(&mut env, score) else {
        return std::ptr::null_mut();
    };
    poster_string(&mut env, || ysc_core::poster_label::text(&remarks, &score))
}

/// The season an episode name states, -1 when none, or -2 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeSeason(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let Some(name) = read_string(&mut env, name) else {
        return -2;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::episode::season(&name))) {
        Ok(value) => value,
        Err(_) => -2,
    }
}

/// The episode match score (0-100), or -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeScore(
    mut env: JNIEnv,
    _class: JClass,
    candidate: JString,
    candidate_number: jint,
    wanted: JString,
    wanted_number: jint,
) -> jint {
    let Some(candidate) = read_string(&mut env, candidate) else {
        return -1;
    };
    let Some(wanted) = read_string(&mut env, wanted) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::episode::score(&candidate, candidate_number, &wanted, wanted_number)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// The episode number parsed from a name, -1 when none, or -2 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeNumber(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -2;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::episode::number(&text))) {
        Ok(value) => value,
        Err(_) => -2,
    }
}

/// 1 for an M3U playlist, 0 for a text playlist, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLiveIsM3u(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::live_parse::is_m3u(&text))) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// A `key="value"` attribute, empty when absent, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLiveExtractAttr(
    mut env: JNIEnv,
    _class: JClass,
    line: JString,
    key: JString,
) -> jstring {
    let Some(line) = read_string(&mut env, line) else {
        return std::ptr::null_mut();
    };
    let Some(key) = read_string(&mut env, key) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::live_parse::extract_attr(&line, &key).unwrap_or_default()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The channel name after the last usable comma, empty when absent, or null when Java must fall
/// back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLiveExtractName(
    mut env: JNIEnv,
    _class: JClass,
    line: JString,
) -> jstring {
    let Some(line) = read_string(&mut env, line) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::live_parse::extract_name(&line).unwrap_or_default()
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The first space-separated token containing one of the newline-separated keywords, or null when
/// Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLiveExtractKeyword(
    mut env: JNIEnv,
    _class: JClass,
    line: JString,
    keywords: JString,
) -> jstring {
    let Some(line) = read_string(&mut env, line) else {
        return std::ptr::null_mut();
    };
    let Some(keywords) = read_string(&mut env, keywords) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let keywords: Vec<&str> = keywords.split('\n').collect();
        ysc_core::live_parse::extract_keyword(&line, &keywords)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// 1 when both the source and display reach 59 fps, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFrameSupports60(
    _env: JNIEnv,
    _class: JClass,
    source_fps: jfloat,
    display_refresh_hz: jfloat,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::frame_diagnostics::supports_60fps(source_fps, display_refresh_hz)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The first likely rate limit, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFrameRateStatus(
    mut env: JNIEnv,
    _class: JClass,
    source_fps: jfloat,
    display_refresh_hz: jfloat,
    rendered_per_second: jlong,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::frame_diagnostics::rate_status(
            source_fps,
            display_refresh_hz,
            rendered_per_second,
        )
    })) {
        Ok(value) => to_jstring(&mut env, value.to_string()),
        Err(_) => std::ptr::null_mut(),
    }
}

/// One sampled counter delta plus the advanced state, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFrameSample(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let Some(input) = read_string(&mut env, input) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::frame_diagnostics::sample_json(&input)
    })) {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// 1 for the fixed success messages, 0 for anything else, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResponseSuccess(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let Some(message) = read_string(&mut env, message) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::response_schema::success_message(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the decoded JSON `error` field is meaningful, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResponseIsError(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jint {
    let Some(value) = read_string(&mut env, value) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let value = serde_json::from_str(&value).unwrap_or(serde_json::Value::Null);
        ysc_core::response_schema::is_error(&value)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// `{ok,playable,url}` for a validated player URL, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeResponsePlayableUrl(
    mut env: JNIEnv,
    _class: JClass,
    value: JString,
) -> jstring {
    let Some(value) = read_string(&mut env, value) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::response_schema::playable_url_json(&value)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// 1 when the message is an explicit search stop, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchFailureExplicitStop(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let Some(message) = read_string(&mut env, message) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_failure::explicit_stop(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the message is the runner's own `Timed out` deadline, 0 when not, -1 on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchFailureDeadline(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let Some(message) = read_string(&mut env, message) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_failure::deadline(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the message is a transport timeout, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchFailureTimeout(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let Some(message) = read_string(&mut env, message) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_failure::timeout(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the TLS message is deterministic (certificate/hostname/trust/pin), 0 otherwise, -1 on
/// fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchFailureTlsTerminal(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jint {
    let Some(message) = read_string(&mut env, message) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_failure::tls_terminal(&message)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The trimmed remark label, empty for a bare zero score, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVodRemarkLabel(
    mut env: JNIEnv,
    _class: JClass,
    remarks: JString,
) -> jstring {
    let Some(remarks) = read_string(&mut env, remarks) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::vod::remark_label(&remarks))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// 1 when the notice is the unwanted `请求异常` line, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeNoticeUnwanted(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::notice_filter::unwanted(&text)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 for a YouTube host, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExtractorYoutube(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
) -> jint {
    let Some(host) = read_string(&mut env, host) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::extractor_match::youtube(&host)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 for a Thunder/magnet/ed2k/torrent URL, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExtractorThunder(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jint {
    let Some(url) = read_string(&mut env, url) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::extractor_match::thunder(&url)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 for a Force `p2p`–`p9p`/`mitv` scheme, 0 when not, -1 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExtractorForce(
    mut env: JNIEnv,
    _class: JClass,
    scheme: JString,
) -> jint {
    let Some(scheme) = read_string(&mut env, scheme) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::extractor_match::force(&scheme)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// A scalar setting update (`{ua,referer,origin,parse,click,format,forceKey}`), or null when the
/// line belongs to Java or must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLiveSetting(
    mut env: JNIEnv,
    _class: JClass,
    line: JString,
) -> jstring {
    let Some(line) = read_string(&mut env, line) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::live_setting::setting_json(&line)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when the plugin notice is one of the audited informational lines, 0 when not, -1 on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeNoticeSilent(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::notice_filter::silent_notice(&text)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The eight-digit date, empty when absent, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuDate(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jstring {
    let Some(text) = read_string(&mut env, text) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::danmaku::date(&text))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The episode label number, -1 when absent, -2 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuEpisodeNumber(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -2;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku::episode_number(&text)
    })) {
        Ok(value) => value,
        Err(_) => -2,
    }
}

/// The playing episode's number, -1 when absent, -2 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuWantedNumber(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jint {
    let Some(text) = read_string(&mut env, text) else {
        return -2;
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::danmaku::wanted_number(&text))) {
        Ok(value) => value,
        Err(_) => -2,
    }
}

/// The picked result index, -1 for none, -2 when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuPick(
    mut env: JNIEnv,
    _class: JClass,
    names: JString,
    episode: JString,
) -> jint {
    let Some(names) = read_string(&mut env, names) else {
        return -2;
    };
    let Some(episode) = read_string(&mut env, episode) else {
        return -2;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku::pick_json(&names, &episode)
    })) {
        Ok(Ok(value)) => value,
        _ => -2,
    }
}

/// The numbers-only search outcome line, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuOutcome(
    mut env: JNIEnv,
    _class: JClass,
    names: JString,
    picked: jint,
    episode: JString,
) -> jstring {
    let Some(names) = read_string(&mut env, names) else {
        return std::ptr::null_mut();
    };
    let Some(episode) = read_string(&mut env, episode) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku::outcome_json(&names, picked, &episode)
    })) {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// The kept result indices after empty/duplicate filtering, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuSelect(
    mut env: JNIEnv,
    _class: JClass,
    urls: JString,
    limit: jint,
) -> jstring {
    let Some(urls) = read_string(&mut env, urls) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku::select_json(&urls, limit.max(0) as usize)
    })) {
        Ok(Ok(value)) => to_jstring(&mut env, serde_json::to_string(&value).unwrap_or_default()),
        _ => std::ptr::null_mut(),
    }
}

/// The catch-up template tokens as `[{token,kind,format}]`, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCatchupTokens(
    mut env: JNIEnv,
    _class: JClass,
    source: JString,
) -> jstring {
    let Some(source) = read_string(&mut env, source) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::catchup::tokens_json(&source))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The image data URI as `{mime,payload}`, `{}` when invalid, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeImageData(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jstring {
    let Some(url) = read_string(&mut env, url) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::image_data::parse_json(&url))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The repaired poster URL, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePosterNormalize(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jstring {
    let Some(url) = read_string(&mut env, url) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::url::normalize_poster(&url))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The image request as `{url,headers}`, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeImageRequest(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jstring {
    let Some(url) = read_string(&mut env, url) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::image_request::parse_json(&url)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// The subtitle archive plan as `{zip,supported,extension}`, or null for the Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitlePlan(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
    url: JString,
) -> jstring {
    let Some(name) = read_string(&mut env, name) else {
        return std::ptr::null_mut();
    };
    let Some(url) = read_string(&mut env, url) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle::plan_json(&name, &url)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The subtitle MIME kind (0 empty, 1 VTT, 2 SSA, 3 TTML, 4 SRT fallback), or -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleMime(
    mut env: JNIEnv,
    _class: JClass,
    path: JString,
) -> jint {
    let path = if path.is_null() {
        None
    } else {
        match read_string(&mut env, path) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle::mime_kind(path.as_deref()).code()
    })) {
        Ok(kind) => kind,
        Err(_) => -1,
    }
}

/// The search lane count, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchLanes(
    _env: JNIEnv,
    _class: JClass,
    total_bytes: jlong,
    low_ram: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_capacity::lanes(total_bytes, low_ram != 0)
    })) {
        Ok(lanes) => lanes,
        Err(_) => -1,
    }
}

/// The expanded catch-up source, or null when Java's formatter must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCatchupFormat(
    mut env: JNIEnv,
    _class: JClass,
    source: JString,
    start_millis: jlong,
    end_millis: jlong,
    start_offset_seconds: jint,
    end_offset_seconds: jint,
) -> jstring {
    let Some(source) = read_string(&mut env, source) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::catchup::format(
            &source,
            start_millis,
            end_millis,
            start_offset_seconds,
            end_offset_seconds,
        )
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// 1 for HLS evidence, 0 for no evidence, -1 when Java's URI parser must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHlsEvidence(
    mut env: JNIEnv,
    _class: JClass,
    format: JString,
    url: JString,
) -> jint {
    let format = read_string(&mut env, format).unwrap_or_default();
    let url = read_string(&mut env, url).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::hls_policy::evidence(&format, &url)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// 1 for a gpu-next frame failure, 0 otherwise, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMpvGpuFrameFailure(
    mut env: JNIEnv,
    _class: JClass,
    prefix: JString,
    level: jint,
    text: JString,
) -> jint {
    let prefix = if prefix.is_null() {
        None
    } else {
        match read_string(&mut env, prefix) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    let text = if text.is_null() {
        None
    } else {
        match read_string(&mut env, text) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::mpv_recovery::gpu_frame_failure(prefix.as_deref(), level, text.as_deref())
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// `[windowStartMs, count, triggered, fire]`, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMpvGpuFailureStep(
    env: JNIEnv,
    _class: JClass,
    triggered: jboolean,
    count: jint,
    window_start_ms: jlong,
    now_ms: jlong,
) -> jlongArray {
    let step = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::mpv_recovery::gpu_failure_step(triggered != 0, count, window_start_ms, now_ms)
    })) {
        Ok(step) => step,
        Err(_) => return std::ptr::null_mut(),
    };
    let values = [
        step.window_start_ms,
        i64::from(step.count),
        if step.triggered { 1 } else { 0 },
        if step.fire { 1 } else { 0 },
    ];
    let output = match env.new_long_array(values.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_long_array_region(&output, 0, &values).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// 1 for FFmpeg's HLS probe refusal, 0 otherwise, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMpvHlsProbeRefusal(
    mut env: JNIEnv,
    _class: JClass,
    level: jint,
    text: JString,
) -> jint {
    let text = if text.is_null() {
        None
    } else {
        match read_string(&mut env, text) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::mpv_recovery::hls_probe_refusal(level, text.as_deref())
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 to retry as HLS, 0 not to retry, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMpvHlsRetryAllowed(
    mut env: JNIEnv,
    _class: JClass,
    format: JString,
    url: JString,
    attempted: jboolean,
    refused: jboolean,
) -> jint {
    let format = if format.is_null() {
        None
    } else {
        match read_string(&mut env, format) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    let url = if url.is_null() {
        None
    } else {
        match read_string(&mut env, url) {
            Some(value) => Some(value),
            None => return -1,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::mpv_recovery::hls_retry_decision(
            format.as_deref(),
            url.as_deref(),
            attempted != 0,
            refused != 0,
        )
    })) {
        Ok(decision) => decision,
        Err(_) => -1,
    }
}

/// The media seek increment in milliseconds, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMediaSeekInterval(
    _env: JNIEnv,
    _class: JClass,
    held_ms: jlong,
    repeat_count: jint,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::media_seek::interval_ms(held_ms, repeat_count)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// 1 when the decoder/mime/size is a software-HEVC 4K target, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHevcTarget(
    mut env: JNIEnv,
    _class: JClass,
    decoder: JString,
    mime: JString,
    width: jint,
    height: jint,
) -> jint {
    let decoder = read_string(&mut env, decoder).unwrap_or_default();
    let mime = read_string(&mut env, mime).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::software_hevc::is_target(&decoder, &mime, width, height)
    })) {
        Ok(value) => jint::from(value),
        Err(_) => -1,
    }
}

/// 1 when the MPV fallback is allowed, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHevcAllowed(
    mut env: JNIEnv,
    _class: JClass,
    mpv_available: jboolean,
    drm: jboolean,
    scheme: JString,
) -> jint {
    let scheme = read_string(&mut env, scheme).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::software_hevc::is_allowed(mpv_available != 0, drm != 0, &scheme)
    })) {
        Ok(value) => jint::from(value),
        Err(_) => -1,
    }
}

/// 1 when the runtime ABI is ARM, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHevcArmRuntime(
    mut env: JNIEnv,
    _class: JClass,
    abis: JString,
) -> jint {
    let abis = read_string(&mut env, abis).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::software_hevc::is_arm_runtime(&abis)
    })) {
        Ok(value) => jint::from(value),
        Err(_) => -1,
    }
}

/// The non-negative palette index, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeColorIndex(
    mut env: JNIEnv,
    _class: JClass,
    key: JString,
    size: jint,
) -> jint {
    if size <= 0 {
        return -1;
    }
    let key = read_string(&mut env, key).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::color_index::palette_index(&key, size as usize)
    })) {
        Ok(value) => value as jint,
        Err(_) => -1,
    }
}

/// 1 when the playback log line may be written, 0 when it is suppressed, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackLogAllow(
    _env: JNIEnv,
    _class: JClass,
    active: jboolean,
    error: jboolean,
    logged: jint,
    ordinary_logged: jint,
    previous_ms: jlong,
    now_ms: jlong,
    interval_ms: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_log::allow(
            active != 0,
            error != 0,
            logged,
            ordinary_logged,
            previous_ms,
            now_ms,
            interval_ms,
        )
    })) {
        Ok(value) => jint::from(value),
        Err(_) => -1,
    }
}

/// The anonymous install ID for this seed, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDeviceIdFromSeed(
    mut env: JNIEnv,
    _class: JClass,
    seed: JByteArray,
) -> jstring {
    let seed = match env.convert_byte_array(seed) {
        Ok(value) => value,
        Err(_) => return std::ptr::null_mut(),
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::device_id::from_seed(&seed))) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The text with its last `count` units dropped, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDropLast(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
    count: jint,
) -> jstring {
    let Some(text) = read_string(&mut env, text) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::text_trim::drop_last(&text, count)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// One prepared ring-log record including the final newline, or null for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRingLogRecord(
    mut env: JNIEnv,
    _class: JClass,
    record: JString,
    segment_limit: jlong,
) -> jstring {
    let Some(record) = read_string(&mut env, record) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ring_log::prepare(&record, segment_limit)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// The segment file name for this timestamp and UUID, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRingLogSegmentName(
    mut env: JNIEnv,
    _class: JClass,
    timestamp: jlong,
    uuid: JString,
) -> jstring {
    let uuid = read_string(&mut env, uuid).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::ring_segment::segment_name(timestamp, &uuid)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// 1 when the segment name matches the accepted shape, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeRingLogSegmentValid(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = read_string(&mut env, name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| ysc_core::ring_segment::valid(&name))) {
        Ok(value) => jint::from(value),
        Err(_) => -1,
    }
}

/// The sanitized error class name (`none`, `unknown` or the simple name), or null for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackLoadErrorType(
    mut env: JNIEnv,
    _class: JClass,
    has_error: jboolean,
    simple_name: JString,
) -> jstring {
    let simple_name = read_string(&mut env, simple_name).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_load::sanitize_error_type(has_error != 0, &simple_name)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The load observation line, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackLoadLine(
    mut env: JNIEnv,
    _class: JClass,
    task_id: jlong,
    bytes_loaded: jlong,
    duration_ms: jlong,
    retry_count: jint,
    data_type: jint,
    track_type: jint,
    was_canceled: jboolean,
    http_status: jint,
    error_type: JString,
    logged: jint,
    suppressed: jlong,
) -> jstring {
    let error_type = read_string(&mut env, error_type).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_load::load_line(
            task_id,
            bytes_loaded,
            duration_ms,
            retry_count,
            data_type,
            track_type,
            was_canceled != 0,
            http_status,
            &error_type,
            logged,
            suppressed,
        )
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The bandwidth observation line, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackBandwidthLine(
    mut env: JNIEnv,
    _class: JClass,
    sample_ms: jlong,
    bytes: jlong,
    bitrate_estimate: jlong,
    logged: jint,
    suppressed: jlong,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::playback_load::bandwidth_line(
            sample_ms,
            bytes,
            bitrate_estimate,
            logged,
            suppressed,
        )
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// The formatted refresh rate, or null when Java must fall back.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeFormatRefreshRate(
    mut env: JNIEnv,
    _class: JClass,
    rate: jfloat,
) -> jstring {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::refresh_rate::format_refresh_rate(rate)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// The next crash-upload attempt (-1 when exhausted), or -2 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCrashUploadNextAttempt(
    _env: JNIEnv,
    _class: JClass,
    done: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_state::next_attempt(done)
    })) {
        Ok(-1) => -1,
        Ok(value) => value,
        Err(_) => -2,
    }
}

/// 1 when the native exit matches the trail window, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginDeathEnded(
    _env: JNIEnv,
    _class: JClass,
    native_crash: jboolean,
    trail_at: jlong,
    exit_at: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::crash_state::ended(native_crash != 0, trail_at, exit_at)
    })) {
        Ok(value) => jint::from(value),
        Err(_) => -1,
    }
}

/// The danmaku response plan as `{tooLarge,capacity,charset}`, or null for the Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuResponsePlan(
    mut env: JNIEnv,
    _class: JClass,
    content_length: jlong,
    content_type: JString,
) -> jstring {
    let content_type = read_optional_string(&mut env, content_type).unwrap_or_default();
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku_http::plan_json(content_length, &content_type)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// 1 when the next chunk crosses the response cap, 0 when it fits, -1 on fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuChunkOver(
    _env: JNIEnv,
    _class: JClass,
    total: jlong,
    count: jlong,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku_http::chunk_over(total, count)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the plain substring matches, -1 when Java must compile the regex.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCatchupMatch(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    regex: JString,
) -> jint {
    let Some(url) = read_string(&mut env, url) else {
        return -1;
    };
    let Some(regex) = read_string(&mut env, regex) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::catchup::match_flag(&url, &regex)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// The URL with its catch-up suffix, or null when Java must parse the URI.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCatchupAppend(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    result: JString,
) -> jstring {
    let Some(url) = read_string(&mut env, url) else {
        return std::ptr::null_mut();
    };
    let Some(result) = read_string(&mut env, result) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::catchup::append(&url, &result)
    })) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// The sampled traffic rate in KiB/s, or -1 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeTrafficKibPerSecond(
    _env: JNIEnv,
    _class: JClass,
    now_rx_kib: jlong,
    last_rx_kib: jlong,
    now_ms: jlong,
    last_ms: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::traffic::sample_kib_per_second(now_rx_kib, last_rx_kib, now_ms, last_ms)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// 1 for framework/proxy classes, 0 for names that need probing, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePluginGuardSystemOrProxy(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let Some(name) = read_string(&mut env, name) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::plugin_guard::is_system_or_proxy(&name)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// The non-negative preload start position, or -1 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVodPreloadStart(
    _env: JNIEnv,
    _class: JClass,
    opening_ms: jlong,
    position_ms: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::vod::preload_start(opening_ms, position_ms)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// The clamped search budget in milliseconds, or -1 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchScopeBudget(
    _env: JNIEnv,
    _class: JClass,
    limit_ms: jlong,
    requested_ms: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_scope::budget_millis(limit_ms, requested_ms)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Remaining search time in milliseconds (zero when expired), or -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSearchScopeRemaining(
    _env: JNIEnv,
    _class: JClass,
    deadline_ns: jlong,
    now_ns: jlong,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::search_scope::remaining_millis(deadline_ns, now_ns)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// The throughput in Mbps, or -1.0 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMediaProbeMbps(
    _env: JNIEnv,
    _class: JClass,
    bytes: jlong,
    elapsed_ms: jlong,
) -> jdouble {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::media_probe::mbps(bytes, elapsed_ms)
    })) {
        Ok(value) => value,
        Err(_) => -1.0,
    }
}

/// 1 when the sample is HTML/JSON, 0 when it can be media, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeMediaProbeRejected(
    mut env: JNIEnv,
    _class: JClass,
    prefix: JString,
    content_type: JString,
) -> jint {
    let Some(prefix) = read_string(&mut env, prefix) else {
        return -1;
    };
    let Some(content_type) = read_string(&mut env, content_type) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::media_probe::is_rejected(&prefix, &content_type)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when the default sniffer accepts the URL, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSnifferDefaultVideo(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jint {
    let Some(url) = read_string(&mut env, url) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::sniffer::is_default_video(&url)
    })) {
        Ok(Some(true)) => 1,
        Ok(Some(false)) => 0,
        _ => -1,
    }
}

/// Packed `(displayed count, range size)`, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeRangePlan(
    _env: JNIEnv,
    _class: JClass,
    count: jint,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::episode_ranges::plan(count))) {
        Ok((count, size)) => {
            let packed = (u64::from(count as u32) << 32) | u64::from(size as u32);
            packed as jlong
        }
        Err(_) => -1,
    }
}

/// The best column count among 6/4/2, or -1 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeEpisodeRangeColumns(
    _env: JNIEnv,
    _class: JClass,
    widest_label: jint,
    grid_width: jint,
    gap: jint,
    card_padding: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::episode_ranges::columns(widest_label, grid_width, gap, card_padding)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Clamped and step-aligned preload cache size in MB, or -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadSizeMb(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::size_mb(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Clamped and step-aligned preload cache time in seconds, or -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadTimeSeconds(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::time_seconds(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Bounded preload worker count, or -1 when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadThreads(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::threads(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Bounded stored preload size, or -1 when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadBoundedSizeMb(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::bounded_size_mb(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Bounded stored preload time, or -1 when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadBoundedTimeSeconds(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::bounded_time_seconds(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Quantized preload cache size in bytes, or -1 when Java must convert it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadSizeBytes(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::size_bytes(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Quantized preload cache duration in milliseconds, or -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreloadDurationMs(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jlong {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::preload_settings::duration_ms(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// The next playback-speed preset, or -1.0 when Java must choose it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSpeedNextPreset(
    _env: JNIEnv,
    _class: JClass,
    speed: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::speed::next_preset(speed))) {
        Ok(value) => value,
        Err(_) => -1.0,
    }
}

/// Preferred text-language score, or -1 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePreferredTextLanguageScore(
    mut env: JNIEnv,
    _class: JClass,
    preferred: JString,
    preferred_language: JString,
    preferred_chinese: jboolean,
    preferred_traditional: jboolean,
    language: JString,
    track_language: JString,
    track_chinese: jboolean,
    track_traditional: jboolean,
) -> jint {
    let Some(preferred) = read_string(&mut env, preferred) else {
        return -1;
    };
    let Some(preferred_language) = read_string(&mut env, preferred_language) else {
        return -1;
    };
    let Some(language) = read_string(&mut env, language) else {
        return -1;
    };
    let Some(track_language) = read_string(&mut env, track_language) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::lang::score(
            &preferred,
            &preferred_language,
            preferred_chinese != 0,
            preferred_traditional != 0,
            &language,
            &track_language,
            track_chinese != 0,
            track_traditional != 0,
        )
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// A semantic playback orientation code, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackOrientationScreen(
    _env: JNIEnv,
    _class: JClass,
    portrait: jboolean,
    landscape: jboolean,
    rotation_90: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::orientation::screen(portrait != 0, landscape != 0, rotation_90 != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// A semantic playback orientation code, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackOrientationRotate(
    _env: JNIEnv,
    _class: JClass,
    landscape: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::orientation::rotate(landscape != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// A semantic playback orientation code, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackOrientationEnterFullscreen(
    _env: JNIEnv,
    _class: JClass,
    portrait_video: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::orientation::enter_fullscreen(portrait_video != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// A semantic playback orientation code, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackOrientationExitFullscreen(
    _env: JNIEnv,
    _class: JClass,
    portrait_mode: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::orientation::exit_fullscreen(portrait_mode != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// A semantic playback orientation code, or -1 when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackOrientationPlayer(
    _env: JNIEnv,
    _class: JClass,
    rotate: jboolean,
    allow_full_user: jboolean,
    landscape: jboolean,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::orientation::player(rotate != 0, allow_full_user != 0, landscape != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// A normalized subtitle position, or NaN when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitlePosition(
    _env: JNIEnv,
    _class: JClass,
    value: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_layout::position(value)
    })) {
        Ok(value) => value,
        Err(_) => f32::NAN,
    }
}

/// An MPV subtitle position, or -1.0 when Java must calculate it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleMpvPosition(
    _env: JNIEnv,
    _class: JClass,
    position: jfloat,
    is_set: jboolean,
) -> jdouble {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_layout::mpv_position(position, is_set != 0)
    })) {
        Ok(value) => value,
        Err(_) => -1.0,
    }
}

/// A clamped secondary track id, or i32::MIN when Java must decide.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleSecondaryTrack(
    _env: JNIEnv,
    _class: JClass,
    track_id: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_layout::secondary_track_id(track_id)
    })) {
        Ok(value) => value,
        Err(_) => i32::MIN,
    }
}

/// The external-player result action, or -1 when Java must inspect the string.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeExternalPlaybackAction(
    mut env: JNIEnv,
    _class: JClass,
    end_by: JString,
) -> jint {
    let Some(end_by) = read_string(&mut env, end_by) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_playback::external_action(&end_by)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// 1 when the URL needs FileProvider sharing, 0 when not, -1 for Java.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativePlaybackFileShareUri(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jint {
    let Some(url) = read_string(&mut env, url) else {
        return -1;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::external_playback::needs_file_share_uri(&url)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Clamped subtitle style source, or -1 when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleStyleSource(
    _env: JNIEnv,
    _class: JClass,
    value: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_style::style_source(value)
    })) {
        Ok(value) => value,
        Err(_) => -1,
    }
}

/// Clamped subtitle scale, or NaN when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleScale(
    _env: JNIEnv,
    _class: JClass,
    value: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::subtitle_style::scale(value))) {
        Ok(value) => value,
        Err(_) => f32::NAN,
    }
}

/// Clamped subtitle opacity, or NaN when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleOpacity(
    _env: JNIEnv,
    _class: JClass,
    value: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_style::opacity(value)
    })) {
        Ok(value) => value,
        Err(_) => f32::NAN,
    }
}

/// Clamped subtitle edge width, or NaN when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleEdgeWidth(
    _env: JNIEnv,
    _class: JClass,
    value: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_style::edge_width(value)
    })) {
        Ok(value) => value,
        Err(_) => f32::NAN,
    }
}

/// Clamped subtitle shadow, or NaN when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleShadow(
    _env: JNIEnv,
    _class: JClass,
    value: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| ysc_core::subtitle_style::shadow(value))) {
        Ok(value) => value,
        Err(_) => f32::NAN,
    }
}

/// Clamped secondary-subtitle position, or NaN when Java must clamp it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSubtitleSecondaryPosition(
    _env: JNIEnv,
    _class: JClass,
    value: jfloat,
) -> jfloat {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::subtitle_style::secondary_position(value)
    })) {
        Ok(value) => value,
        Err(_) => f32::NAN,
    }
}

macro_rules! clamped_float {
    ($name:ident, $fun:path) => {
        #[no_mangle]
        pub extern "system" fn $name(_env: JNIEnv, _class: JClass, value: jfloat) -> jfloat {
            match catch_unwind(AssertUnwindSafe(|| $fun(value))) {
                Ok(value) => value,
                Err(_) => f32::NAN,
            }
        }
    };
}

macro_rules! clamped_int {
    ($name:ident, $fun:path) => {
        #[no_mangle]
        pub extern "system" fn $name(_env: JNIEnv, _class: JClass, value: jint) -> jint {
            match catch_unwind(AssertUnwindSafe(|| $fun(value))) {
                Ok(value) => value,
                Err(_) => i32::MIN,
            }
        }
    };
}

macro_rules! clamped_long {
    ($name:ident, $fun:path) => {
        #[no_mangle]
        pub extern "system" fn $name(_env: JNIEnv, _class: JClass, value: jlong) -> jlong {
            match catch_unwind(AssertUnwindSafe(|| $fun(value))) {
                Ok(value) => value,
                Err(_) => i64::MIN,
            }
        }
    };
}

macro_rules! clamped_bool {
    ($name:ident, $fun:path) => {
        #[no_mangle]
        pub extern "system" fn $name(_env: JNIEnv, _class: JClass, value: jint) -> jint {
            match catch_unwind(AssertUnwindSafe(|| $fun(value))) {
                Ok(true) => 1,
                Ok(false) => 0,
                Err(_) => -1,
            }
        }
    };
}

clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTextScale,
    ysc_core::danmaku_settings::text_scale
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTransparency,
    ysc_core::danmaku_settings::transparency
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuShadowTransparency,
    ysc_core::danmaku_settings::shadow_transparency
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuStrokeWidthMultiplier,
    ysc_core::danmaku_settings::stroke_width_multiplier
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuProjectionOffset,
    ysc_core::danmaku_settings::projection_offset
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuProjectionTransparency,
    ysc_core::danmaku_settings::projection_transparency
);
clamped_long!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuDurationMs,
    ysc_core::danmaku_settings::duration_ms
);
clamped_long!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuFixedDurationMs,
    ysc_core::danmaku_settings::fixed_duration_ms
);
clamped_long!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTimeOffsetMs,
    ysc_core::danmaku_settings::time_offset_ms
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuMaxOnScreen,
    ysc_core::danmaku_settings::max_on_screen
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuScrollAreaRatio,
    ysc_core::danmaku_settings::scroll_area_ratio
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuMaxScrollLines,
    ysc_core::danmaku_settings::max_scroll_lines
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuMaxTopLines,
    ysc_core::danmaku_settings::max_top_lines
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuMaxBottomLines,
    ysc_core::danmaku_settings::max_bottom_lines
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuLineSpacing,
    ysc_core::danmaku_settings::line_spacing
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuScrollGapRatio,
    ysc_core::danmaku_settings::scroll_gap_ratio
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTvScrollAreaRatio,
    ysc_core::danmaku_settings::tv_scroll_area_ratio
);
clamped_long!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTvDurationMs,
    ysc_core::danmaku_settings::tv_duration_ms
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTvTextScale,
    ysc_core::danmaku_settings::tv_text_scale
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeDanmakuTvTransparency,
    ysc_core::danmaku_settings::tv_transparency
);

/// TV line cap, or `i32::MIN` when Java must apply the cap.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeDanmakuTvLineCap(
    _env: JNIEnv,
    _class: JClass,
    lines: jint,
    max: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::danmaku_settings::tv_line_cap(lines, max)
    })) {
        Ok(value) => value,
        Err(_) => i32::MIN,
    }
}

clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeVideoEffectPreset,
    ysc_core::video_effects::preset
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoSaturation,
    ysc_core::video_effects::saturation
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoContrast,
    ysc_core::video_effects::contrast
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoBrightness,
    ysc_core::video_effects::brightness
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoSharpness,
    ysc_core::video_effects::sharpness
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoShadow,
    ysc_core::video_effects::shadow
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoGamma,
    ysc_core::video_effects::gamma
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoHue,
    ysc_core::video_effects::hue
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoTemperature,
    ysc_core::video_effects::temperature
);

clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativePlayerEngine,
    ysc_core::setting_bounds::engine
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativePlayerRender,
    ysc_core::setting_bounds::render
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativePlayerSize,
    ysc_core::setting_bounds::player_size
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativePlayerScale,
    ysc_core::setting_bounds::scale
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativePlayerBackground,
    ysc_core::setting_bounds::background
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativePlayerBuffer,
    ysc_core::setting_bounds::buffer
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeSettingWall,
    ysc_core::setting_bounds::wall
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeSettingWallType,
    ysc_core::setting_bounds::wall_type
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeSettingSiteMode,
    ysc_core::setting_bounds::site_mode
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeSettingSyncMode,
    ysc_core::setting_bounds::sync_mode
);

clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioEffectPreset,
    ysc_core::audio_settings::preset
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioStability,
    ysc_core::audio_settings::stability
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioDialogue,
    ysc_core::audio_settings::dialogue
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioBoost,
    ysc_core::audio_settings::boost
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioPreamp,
    ysc_core::audio_settings::preamp
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioCenterGain,
    ysc_core::audio_settings::center_gain
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioBalance,
    ysc_core::audio_settings::balance
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeAudioChannelMode,
    ysc_core::audio_settings::channel_mode
);
clamped_bool!(
    Java_com_github_catvod_rust_RustCore_nativeAudioChannelIsAuto,
    ysc_core::audio_settings::channel_is_auto
);
clamped_bool!(
    Java_com_github_catvod_rust_RustCore_nativeAudioChannelCanBalance,
    ysc_core::audio_settings::channel_can_balance
);
clamped_bool!(
    Java_com_github_catvod_rust_RustCore_nativeAudioChannelAvailableCount,
    ysc_core::audio_settings::channel_count_available
);

/// 1 when the mode is available for this channel count, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAudioChannelAvailable(
    _env: JNIEnv,
    _class: JClass,
    mode: jint,
    channel_count: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::audio_settings::channel_available(mode, channel_count)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Resolved channel mode, or `i32::MIN` when Java must resolve it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAudioChannelResolve(
    _env: JNIEnv,
    _class: JClass,
    mode: jint,
    channel_count: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::audio_settings::channel_resolve(mode, channel_count)
    })) {
        Ok(value) => value,
        Err(_) => i32::MIN,
    }
}

/// 1 when the channel layout can be clipped, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAudioChannelCanClip(
    _env: JNIEnv,
    _class: JClass,
    mode: jint,
    channel_count: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::audio_settings::channel_can_clip(mode, channel_count)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeSubtitleBoundedPosition,
    ysc_core::subtitle_layout::bounded_position
);
clamped_int!(
    Java_com_github_catvod_rust_RustCore_nativeSubtitleEdgeType,
    ysc_core::subtitle_style::edge_type
);

/// Snapped equalizer level, or i32::MIN when Java must apply its clamp and rounding.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAudioBandSnapToStep(
    _env: JNIEnv,
    _class: JClass,
    level: jint,
    min_level: jint,
    max_level: jint,
    step_size: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::audio_effects::snap_to_step(level, min_level, max_level, step_size)
    })) {
        Ok(Some(value)) => value,
        _ => i32::MIN,
    }
}

/// `[balance, preamp, positiveBandGain]`, or null when Java must derive the effect config.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAudioEffectDerived(
    env: JNIEnv,
    _class: JClass,
    balance: jint,
    mode: jint,
    preamp: jint,
    levels: JShortArray,
) -> jintArray {
    let length = match env.get_array_length(&levels) {
        Ok(length) => length as usize,
        Err(_) => return std::ptr::null_mut(),
    };
    let mut values = vec![0i16; length];
    if length > 0 && env.get_short_array_region(&levels, 0, &mut values).is_err() {
        return std::ptr::null_mut();
    }
    let derived = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::audio_settings::effect_derived(balance, mode, preamp, &values)
    })) {
        Ok(derived) => derived,
        Err(_) => return std::ptr::null_mut(),
    };
    let output = match env.new_int_array(derived.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_int_array_region(&output, 0, &derived).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// Parsed range as `[start, end, length, valid, requested]`, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeHttpRange(
    mut env: JNIEnv,
    _class: JClass,
    file_len: jlong,
    range_header: JString,
    if_range: JString,
    etag: JString,
) -> jlongArray {
    let range_header = if range_header.is_null() {
        None
    } else {
        match read_string(&mut env, range_header) {
            Some(value) => Some(value),
            None => return std::ptr::null_mut(),
        }
    };
    let if_range = if if_range.is_null() {
        None
    } else {
        match read_string(&mut env, if_range) {
            Some(value) => Some(value),
            None => return std::ptr::null_mut(),
        }
    };
    let Some(etag) = read_string(&mut env, etag) else {
        return std::ptr::null_mut();
    };
    let parsed = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::http_range::parse(
            file_len,
            range_header.as_deref(),
            if_range.as_deref(),
            &etag,
        )
    })) {
        Ok(Some(parsed)) => parsed,
        _ => return std::ptr::null_mut(),
    };
    let values = [
        parsed.start,
        parsed.end,
        parsed.length,
        if parsed.valid { 1 } else { 0 },
        if parsed.requested { 1 } else { 0 },
    ];
    let output = match env.new_long_array(values.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_long_array_region(&output, 0, &values).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// 1 for a safe single upload/folder name, 0 when rejected, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLocalValidName(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jint {
    let name = if name.is_null() {
        None
    } else {
        match read_string(&mut env, name) {
            Some(value) => Some(value),
            None => return 0,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::local_server::valid_file_name(name.as_deref())
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 for a loopback remote address, 0 when remote/missing, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeLocalLoopbackAddress(
    mut env: JNIEnv,
    _class: JClass,
    address: JString,
) -> jint {
    let address = if address.is_null() {
        None
    } else {
        match read_string(&mut env, address) {
            Some(value) => Some(value),
            None => return 0,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::local_server::is_loopback_address(address.as_deref())
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Computed preset levels, or null when Java must apply the preset curves.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAudioPresetLevels(
    env: JNIEnv,
    _class: JClass,
    preset: jint,
    min_level: jint,
    max_level: jint,
    center_milli_hz: JIntArray,
) -> jshortArray {
    let length = match env.get_array_length(&center_milli_hz) {
        Ok(length) => length as usize,
        Err(_) => return std::ptr::null_mut(),
    };
    let mut centers = vec![0i32; length];
    if length > 0
        && env
            .get_int_array_region(&center_milli_hz, 0, &mut centers)
            .is_err()
    {
        return std::ptr::null_mut();
    }
    let levels = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::audio_settings::preset_levels(preset, min_level, max_level, &centers)
    })) {
        Ok(levels) => levels,
        Err(_) => return std::ptr::null_mut(),
    };
    let output = match env.new_short_array(levels.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_short_array_region(&output, 0, &levels).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// Built-in video-effect profile values, or null when Java must use its profile table.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVideoEffectProfile(
    env: JNIEnv,
    _class: JClass,
    preset: jint,
) -> jfloatArray {
    let values = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::video_effects::profile(preset)
    })) {
        Ok(values) => values,
        Err(_) => return std::ptr::null_mut(),
    };
    let output = match env.new_float_array(values.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_float_array_region(&output, 0, &values).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// Wrapped browse index, or i32::MIN when Java must apply its own rule.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeBrowseWrapIndex(
    _env: JNIEnv,
    _class: JClass,
    current: jint,
    delta: jint,
    count: jint,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::browse::wrap_index(current, delta, count)
    })) {
        Ok(Some(value)) => value,
        _ => i32::MIN,
    }
}

/// 1 when a loopback server returned an HTTP error, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeSourceRefusal(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    status: jint,
) -> jint {
    let host = read_optional_string(&mut env, host);
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::source_refusal::is_refusal(host.as_deref(), status)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Coarse diagnostics host label, or null when Java must classify it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeNetTraceLabel(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
) -> jstring {
    let Some(host) = read_string(&mut env, host) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| ysc_core::net_trace::host_label(&host))) {
        Ok(label) => to_jstring(&mut env, label.to_string()),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Fixed exception keyword, or null when Java must use its redacting readable fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeNetTraceReasonKeyword(
    mut env: JNIEnv,
    _class: JClass,
    message: JString,
) -> jstring {
    let Some(message) = read_string(&mut env, message) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::net_trace::reason_keyword(&message)
    })) {
        Ok(Some(keyword)) => to_jstring(&mut env, keyword.to_string()),
        Ok(None) | Err(_) => std::ptr::null_mut(),
    }
}

/// Browse half-open range `[from, to]`, or null when Java must slice the list itself.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeBrowsePageRange(
    env: JNIEnv,
    _class: JClass,
    page: jint,
    page_size: jint,
    size: jint,
) -> jintArray {
    let values = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::browse::page_range(page, page_size, size)
    })) {
        Ok(Some(values)) => values,
        _ => return std::ptr::null_mut(),
    };
    let output = match env.new_int_array(values.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_int_array_region(&output, 0, &values).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// Resolved card style as `[kind, ratio]`, or null when Java must build it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeCardStyle(
    env: JNIEnv,
    _class: JClass,
    land: jint,
    circle: jint,
    ratio: jfloat,
) -> jfloatArray {
    let values = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::card_style::resolve(land, circle, ratio)
    })) {
        Ok(values) => values,
        Err(_) => return std::ptr::null_mut(),
    };
    let output = match env.new_float_array(values.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_float_array_region(&output, 0, &values).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

/// Video color matrix, or null when Java must build it.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVideoColorMatrix(
    env: JNIEnv,
    _class: JClass,
    saturation: jfloat,
    contrast: jfloat,
    brightness: jfloat,
    temperature: jfloat,
) -> jfloatArray {
    let values = match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::video_effects::color_matrix(saturation, contrast, brightness, temperature)
    })) {
        Ok(values) => values,
        Err(_) => return std::ptr::null_mut(),
    };
    let output = match env.new_float_array(values.len() as i32) {
        Ok(output) => output,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_float_array_region(&output, 0, &values).is_err() {
        return std::ptr::null_mut();
    }
    output.into_raw()
}

clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoRedGain,
    ysc_core::video_effects::red_gain
);
clamped_float!(
    Java_com_github_catvod_rust_RustCore_nativeVideoBlueGain,
    ysc_core::video_effects::blue_gain
);

/// 1 when the color parameters are neutral, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVideoColorNoOp(
    _env: JNIEnv,
    _class: JClass,
    saturation: jfloat,
    contrast: jfloat,
    brightness: jfloat,
    temperature: jfloat,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::video_effects::color_no_op(saturation, contrast, brightness, temperature)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when tone parameters are neutral, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVideoToneNoOp(
    _env: JNIEnv,
    _class: JClass,
    gamma: jfloat,
    hue: jfloat,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::video_effects::tone_no_op(gamma, hue)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when detail parameters are neutral, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVideoDetailNoOp(
    _env: JNIEnv,
    _class: JClass,
    sharpness: jfloat,
    shadow: jfloat,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::video_effects::detail_no_op(sharpness, shadow)
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// 1 when every effect group is neutral, 0 when not, -1 for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeVideoEffectNoOp(
    _env: JNIEnv,
    _class: JClass,
    saturation: jfloat,
    contrast: jfloat,
    brightness: jfloat,
    temperature: jfloat,
    gamma: jfloat,
    hue: jfloat,
    sharpness: jfloat,
    shadow: jfloat,
) -> jint {
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::video_effects::is_no_op(
            saturation,
            contrast,
            brightness,
            temperature,
            gamma,
            hue,
            sharpness,
            shadow,
        )
    })) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Digest challenge JSON, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAuthDigestChallenge(
    mut env: JNIEnv,
    _class: JClass,
    challenge: JString,
) -> jstring {
    let Some(challenge) = read_string(&mut env, challenge) else {
        return std::ptr::null_mut();
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        serde_json::to_string(&ysc_core::auth::parse_challenge(&challenge))
    }));
    match outcome {
        Ok(Ok(value)) => to_jstring(&mut env, value),
        _ => std::ptr::null_mut(),
    }
}

/// String to hash for a Digest response, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAuthDigestInput(
    mut env: JNIEnv,
    _class: JClass,
    ha1: JString,
    ha2: JString,
    nonce: JString,
    nc: JString,
    cnonce: JString,
    qop: JString,
) -> jstring {
    let Some(ha1) = read_string(&mut env, ha1) else {
        return std::ptr::null_mut();
    };
    let Some(ha2) = read_string(&mut env, ha2) else {
        return std::ptr::null_mut();
    };
    let Some(nonce) = read_string(&mut env, nonce) else {
        return std::ptr::null_mut();
    };
    let Some(nc) = read_string(&mut env, nc) else {
        return std::ptr::null_mut();
    };
    let Some(cnonce) = read_string(&mut env, cnonce) else {
        return std::ptr::null_mut();
    };
    let Some(qop) = read_string(&mut env, qop) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::auth::response_input(&ha1, &ha2, &nonce, &nc, &cnonce, &qop)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Complete Digest Authorization header, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeAuthDigestHeader(
    mut env: JNIEnv,
    _class: JClass,
    username: JString,
    realm: JString,
    nonce: JString,
    uri: JString,
    nc: JString,
    cnonce: JString,
    qop: JString,
    response: JString,
    opaque: JString,
) -> jstring {
    let Some(username) = read_string(&mut env, username) else {
        return std::ptr::null_mut();
    };
    let Some(realm) = read_string(&mut env, realm) else {
        return std::ptr::null_mut();
    };
    let Some(nonce) = read_string(&mut env, nonce) else {
        return std::ptr::null_mut();
    };
    let Some(uri) = read_string(&mut env, uri) else {
        return std::ptr::null_mut();
    };
    let Some(nc) = read_string(&mut env, nc) else {
        return std::ptr::null_mut();
    };
    let Some(cnonce) = read_string(&mut env, cnonce) else {
        return std::ptr::null_mut();
    };
    let Some(qop) = read_string(&mut env, qop) else {
        return std::ptr::null_mut();
    };
    let Some(response) = read_string(&mut env, response) else {
        return std::ptr::null_mut();
    };
    let opaque = if opaque.is_null() {
        None
    } else {
        match read_string(&mut env, opaque) {
            Some(value) => Some(value),
            None => return std::ptr::null_mut(),
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::auth::build_header(
            &username,
            &realm,
            &nonce,
            &uri,
            &nc,
            &cnonce,
            &qop,
            &response,
            opaque.as_deref(),
        )
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Configuration script-path repair, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeConfigDecodeFix(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    data: JString,
) -> jstring {
    let Some(url) = read_string(&mut env, url) else {
        return std::ptr::null_mut();
    };
    let Some(data) = read_string(&mut env, data) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::config_decode::repair_script_paths(&url, &data)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Text after the first base64-payload marker, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeConfigDecodeExtract(
    mut env: JNIEnv,
    _class: JClass,
    data: JString,
) -> jstring {
    let Some(data) = read_string(&mut env, data) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::config_decode::extract_base64_payload(&data)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Zero-padded 16-character block, or null for a Java fallback.
#[no_mangle]
pub extern "system" fn Java_com_github_catvod_rust_RustCore_nativeConfigDecodePad(
    mut env: JNIEnv,
    _class: JClass,
    key: JString,
) -> jstring {
    let Some(key) = read_string(&mut env, key) else {
        return std::ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| {
        ysc_core::config_decode::pad_block(&key)
    })) {
        Ok(value) => to_jstring(&mut env, value),
        Err(_) => std::ptr::null_mut(),
    }
}
