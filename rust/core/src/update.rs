//! Validation and ABI selection for the published release manifest.
//!
//! Network I/O, GitHub JSON parsing and installation stay on Android. This
//! module owns the decision: the manifest must match the release asset byte
//! for byte, belong to this application/flavour and offer a package for the
//! device's ABI order.

use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

const MAX_MANIFEST_BYTES: usize = 262_144;
const MAX_APK_BYTES: u64 = 300_000_000;
pub const MIRROR_PROBE_MS: u64 = 20_000;
pub const MIRROR_MIN_BYTES_PER_SECOND: u64 = 128 * 1024;

/// A mirror that has run long enough to judge and averages below the GitHub fallback speed.
pub fn mirror_too_slow(elapsed_ms: u64, bytes: u64) -> bool {
    elapsed_ms >= MIRROR_PROBE_MS
        && bytes.saturating_mul(1000) < MIRROR_MIN_BYTES_PER_SECOND.saturating_mul(elapsed_ms)
}

pub fn kbps(bytes: u64, ms: u64) -> u64 {
    if ms == 0 {
        0
    } else {
        bytes.saturating_mul(1000) / 1024 / ms
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub schema_version: i32,
    pub package_name: String,
    pub flavor: String,
    pub version_code: i32,
    pub version_name: String,
    pub min_sdk: i32,
    pub size: u64,
    pub url: String,
    pub sha256: String,
    pub abis: Vec<String>,
    pub notes: String,
}

struct Asset {
    url: String,
    size: u64,
    sha256: Option<String>,
}

pub fn select_json(request: &str) -> Result<String, String> {
    let selection = select(request)?;
    serde_json::to_string(&selection).map_err(|_| "版本清单格式错误".to_string())
}

fn select(request: &str) -> Result<Selection, String> {
    let root: Value = serde_json::from_str(request).map_err(|_| "版本清单格式错误".to_string())?;
    let root = root
        .as_object()
        .ok_or_else(|| "版本清单格式错误".to_string())?;
    let tag = string(root, "tag")?;
    let version_name = string(root, "versionName")?;
    let notes = string(root, "notes")?;
    let web_root = string(root, "webRoot")?;
    let app_id = optional_string(root, "appId")?;
    let flavor = optional_string(root, "flavor")?;
    let sdk = number(root, "sdk", 0, i32::MAX as u64)?;

    let manifest = object(root, "manifest")?;
    let manifest_size = number(manifest, "size", 1, MAX_APK_BYTES)?;
    let manifest_sha = optional_string(manifest, "sha256")?;
    let manifest_json = match optional_string(root, "manifestJson")? {
        Some(value) if !value.is_empty() => value,
        _ => return Err("版本清单为空或过大".to_string()),
    };
    let manifest_bytes = manifest_json.as_bytes();
    if manifest_bytes.len() > MAX_MANIFEST_BYTES {
        return Err("版本清单过大".to_string());
    }
    if manifest_bytes.len() as u64 != manifest_size {
        return Err("版本清单大小或 SHA-256 与 GitHub 附件不符".to_string());
    }
    if let Some(expected) = manifest_sha {
        if !sha256_hex(manifest_bytes).eq_ignore_ascii_case(expected) {
            return Err("版本清单大小或 SHA-256 与 GitHub 附件不符".to_string());
        }
    }

    let assets = assets(root)?;
    let value: Value =
        serde_json::from_str(manifest_json).map_err(|_| "版本清单格式错误".to_string())?;
    let value = value
        .as_object()
        .ok_or_else(|| "版本清单格式错误".to_string())?;
    if value.contains_key("schemaVersion") && number(value, "schemaVersion", 1, 1)? != 1 {
        return Err("不支持此版本清单格式".to_string());
    }
    if string(value, "versionName")? != version_name {
        return Err("更新清单版本与发布标签不符".to_string());
    }
    if app_id.is_none()
        || flavor.is_none()
        || string(value, "applicationId")? != app_id.unwrap_or("")
        || string(value, "flavor")? != flavor.unwrap_or("")
    {
        return Err("更新不属于当前应用或设备版本".to_string());
    }
    if value.contains_key("releaseUrl")
        && string(value, "releaseUrl")? != format!("{web_root}tag/{tag}")
    {
        return Err("版本清单不属于当前正式版本".to_string());
    }
    let version_code = number(value, "versionCode", 1, i32::MAX as u64)? as i32;
    let min_sdk = if value.contains_key("minSdk") {
        number(value, "minSdk", 23, i32::MAX as u64)? as i32
    } else {
        23
    };
    if sdk < min_sdk as u64 {
        return Err("更新需要更高 Android 版本".to_string());
    }

    let packages = array(value, "packages")?;
    if packages.is_empty() || packages.len() > 32 {
        return Err("版本清单没有可用的安装包".to_string());
    }
    let mut available: HashMap<String, Selection> = HashMap::new();
    let mut files: HashSet<String> = HashSet::new();
    for element in packages {
        let item = element
            .as_object()
            .ok_or_else(|| "安装包清单格式错误".to_string())?;
        let abi = string(item, "abi")?.to_string();
        if !known_abi(&abi) {
            return Err("版本清单包含未知处理器架构".to_string());
        }
        let file = string(item, "file")?;
        if !safe_file(file) || !file.ends_with(".apk") {
            return Err("安装包文件名无效".to_string());
        }
        let asset = assets
            .get(file)
            .ok_or_else(|| "更新清单对应的安装包尚未发布".to_string())?;
        let size = number(item, "bytes", 1, MAX_APK_BYTES)?;
        let sha = string(item, "sha256")?;
        if !is_sha256(sha) {
            return Err("安装包 SHA-256 格式错误".to_string());
        }
        if size != asset.size
            || asset
                .sha256
                .as_deref()
                .is_some_and(|expected| !expected.eq_ignore_ascii_case(sha))
        {
            return Err("安装包大小或 SHA-256 与 GitHub 附件不符".to_string());
        }
        if !files.insert(file.to_string()) || available.contains_key(&abi) {
            return Err("版本清单包含重复的安装包或处理器架构".to_string());
        }
        available.insert(
            abi.clone(),
            Selection {
                schema_version: 1,
                package_name: app_id.unwrap_or("").to_string(),
                flavor: flavor.unwrap_or("").to_string(),
                version_code,
                version_name: version_name.to_string(),
                min_sdk,
                size,
                url: asset.url.clone(),
                sha256: sha.to_ascii_lowercase(),
                abis: vec![abi],
                notes: notes.to_string(),
            },
        );
    }

    let supported: Vec<&str> = match root.get("abis") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(values)) => {
            let mut list = Vec::with_capacity(values.len());
            for value in values {
                list.push(
                    value
                        .as_str()
                        .ok_or_else(|| "版本清单格式错误".to_string())?,
                );
            }
            list
        }
        Some(_) => return Err("版本清单格式错误".to_string()),
    };
    pick(available, &supported)
}

fn pick(available: HashMap<String, Selection>, abis: &[&str]) -> Result<Selection, String> {
    for abi in abis {
        if let Some(selection) = available.get(*abi) {
            return Ok(selection.clone());
        }
    }
    Err("该正式版本没有适合当前处理器的安装包".to_string())
}

fn assets(root: &Map<String, Value>) -> Result<HashMap<String, Asset>, String> {
    let values = array(root, "assets")?;
    let mut map = HashMap::new();
    for value in values {
        let item = value
            .as_object()
            .ok_or_else(|| "版本清单格式错误".to_string())?;
        let name = string(item, "name")?.to_string();
        let url = string(item, "url")?.to_string();
        let size = number(item, "size", 1, MAX_APK_BYTES)?;
        let sha256 = optional_string(item, "sha256")?.map(str::to_string);
        if let Some(sha) = sha256.as_deref() {
            if !is_sha256(sha) {
                return Err("版本清单格式错误".to_string());
            }
        }
        if map.insert(name, Asset { url, size, sha256 }).is_some() {
            return Err("版本清单格式错误".to_string());
        }
    }
    Ok(map)
}

fn object<'a>(root: &'a Map<String, Value>, name: &str) -> Result<&'a Map<String, Value>, String> {
    root.get(name)
        .and_then(Value::as_object)
        .ok_or_else(|| "版本清单格式错误".to_string())
}

fn array<'a>(root: &'a Map<String, Value>, name: &str) -> Result<&'a Vec<Value>, String> {
    root.get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("版本信息缺少附件列表：{name}"))
}

fn string<'a>(root: &'a Map<String, Value>, name: &str) -> Result<&'a str, String> {
    match optional_string(root, name)? {
        Some(value) if !value.is_empty() => Ok(value),
        _ => Err(format!("版本信息缺少有效字段：{name}")),
    }
}

fn optional_string<'a>(
    root: &'a Map<String, Value>,
    name: &str,
) -> Result<Option<&'a str>, String> {
    match root.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value)),
        Some(_) => Err(format!("版本信息字段格式错误：{name}")),
    }
}

fn number(root: &Map<String, Value>, name: &str, min: u64, max: u64) -> Result<u64, String> {
    let value = root
        .get(name)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("版本信息数字格式错误：{name}"))?;
    if value < min || value > max {
        return Err(format!("版本信息数字超出范围：{name}"));
    }
    Ok(value)
}

fn known_abi(value: &str) -> bool {
    matches!(value, "arm64-v8a" | "armeabi-v7a" | "x86" | "x86_64")
}

fn safe_file(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 200 || name.contains("..") {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return false;
    }
    bytes
        .iter()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const APP: &str = "com.yingshi.player";
    const ROOT: &str = "https://github.com/x/y/releases/";
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn manifest() -> Value {
        json!({
            "versionName": "1.0.3",
            "versionCode": 59,
            "applicationId": APP,
            "flavor": "leanback",
            "packages": [
                {"abi": "arm64-v8a", "file": "app-arm64.apk", "bytes": 10, "sha256": HASH},
                {"abi": "armeabi-v7a", "file": "app-arm32.apk", "bytes": 20, "sha256": HASH}
            ]
        })
    }

    fn request_with(manifest: &Value, overrides: Value) -> String {
        let text = manifest.to_string();
        let arm64 = format!("{ROOT}download/v1.0.3/app-arm64.apk");
        let arm32 = format!("{ROOT}download/v1.0.3/app-arm32.apk");
        let mut value = json!({
            "tag": "v1.0.3",
            "versionName": "1.0.3",
            "notes": "notes",
            "webRoot": ROOT,
            "manifest": {"size": text.len(), "sha256": null},
            "assets": [
                {"name": "app-arm64.apk", "url": arm64, "size": 10, "sha256": null},
                {"name": "app-arm32.apk", "url": arm32, "size": 20, "sha256": null}
            ],
            "manifestJson": text,
            "appId": APP,
            "flavor": "leanback",
            "sdk": 30,
            "abis": ["arm64-v8a", "armeabi-v7a"]
        });
        if let (Some(target), Some(extra)) = (value.as_object_mut(), overrides.as_object()) {
            for (key, item) in extra {
                target.insert(key.clone(), item.clone());
            }
        }
        value.to_string()
    }

    fn request(manifest: &Value) -> String {
        request_with(manifest, json!({}))
    }

    fn selected(manifest: &Value) -> Value {
        serde_json::from_str(&select_json(&request(manifest)).unwrap()).unwrap()
    }

    fn error(manifest: &Value) -> String {
        select(&request(manifest)).unwrap_err()
    }

    #[test]
    fn selects_the_first_supported_abi() {
        let value = selected(&manifest());
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["packageName"], APP);
        assert_eq!(value["flavor"], "leanback");
        assert_eq!(value["versionCode"], 59);
        assert_eq!(value["versionName"], "1.0.3");
        assert_eq!(value["minSdk"], 23);
        assert_eq!(value["size"], 10);
        assert_eq!(value["url"], format!("{ROOT}download/v1.0.3/app-arm64.apk"));
        assert_eq!(value["sha256"], HASH);
        assert_eq!(value["abis"], json!(["arm64-v8a"]));
        assert_eq!(value["notes"], "notes");
    }

    #[test]
    fn follows_the_device_abi_order() {
        let value: Value = serde_json::from_str(
            &select_json(&request_with(
                &manifest(),
                json!({"abis": ["armeabi-v7a", "arm64-v8a"]}),
            ))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(value["abis"], json!(["armeabi-v7a"]));
        assert_eq!(value["size"], 20);
    }

    #[test]
    fn rejects_a_manifest_for_another_application() {
        let text = manifest().to_string().replace(APP, "com.other.player");
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(error(&value), "更新不属于当前应用或设备版本");
    }

    #[test]
    fn rejects_a_mismatched_manifest_asset() {
        let request = request_with(
            &manifest(),
            json!({"manifest": {"size": 1, "sha256": null}}),
        );
        assert_eq!(
            select(&request).unwrap_err(),
            "版本清单大小或 SHA-256 与 GitHub 附件不符"
        );
        let request = request_with(
            &manifest(),
            json!({"manifest": {"size": 999, "sha256": HASH}}),
        );
        assert_eq!(
            select(&request).unwrap_err(),
            "版本清单大小或 SHA-256 与 GitHub 附件不符"
        );
    }

    #[test]
    fn rejects_an_unsupported_schema() {
        let mut value = manifest();
        value["schemaVersion"] = json!(2);
        assert_eq!(error(&value), "版本信息数字超出范围：schemaVersion");
        value["schemaVersion"] = json!("1");
        assert_eq!(error(&value), "版本信息数字格式错误：schemaVersion");
    }

    #[test]
    fn rejects_a_release_version_mismatch() {
        let mut value = manifest();
        value["versionName"] = json!("1.0.4");
        assert_eq!(error(&value), "更新清单版本与发布标签不符");
    }

    #[test]
    fn rejects_a_low_sdk_or_unknown_min_sdk() {
        let request = request_with(&manifest(), json!({"sdk": 22}));
        assert_eq!(select(&request).unwrap_err(), "更新需要更高 Android 版本");
        let mut value = manifest();
        value["minSdk"] = json!(22);
        assert_eq!(error(&value), "版本信息数字超出范围：minSdk");
    }

    #[test]
    fn rejects_a_file_outside_the_release_assets() {
        let mut value = manifest();
        value["packages"][0]["file"] = json!("missing.apk");
        assert_eq!(error(&value), "更新清单对应的安装包尚未发布");
        value["packages"][0]["file"] = json!("../app.apk");
        assert_eq!(error(&value), "安装包文件名无效");
    }

    #[test]
    fn rejects_an_unknown_abi_and_duplicates() {
        let mut value = manifest();
        value["packages"][0]["abi"] = json!("mips");
        assert_eq!(error(&value), "版本清单包含未知处理器架构");

        let mut value = manifest();
        value["packages"][1]["abi"] = json!("arm64-v8a");
        assert_eq!(error(&value), "版本清单包含重复的安装包或处理器架构");

        let mut value = manifest();
        value["packages"][1]["file"] = json!("app-arm64.apk");
        value["packages"][1]["bytes"] = json!(10);
        assert_eq!(error(&value), "版本清单包含重复的安装包或处理器架构");
    }

    #[test]
    fn rejects_size_and_digest_mismatches() {
        let mut value = manifest();
        value["packages"][0]["bytes"] = json!(11);
        assert_eq!(error(&value), "安装包大小或 SHA-256 与 GitHub 附件不符");

        let mut value = manifest();
        value["packages"][0]["sha256"] = json!("xyz");
        assert_eq!(error(&value), "安装包 SHA-256 格式错误");

        let arm64 = format!("{ROOT}download/v1.0.3/app-arm64.apk");
        let arm32 = format!("{ROOT}download/v1.0.3/app-arm32.apk");
        let request = request_with(
            &manifest(),
            json!({"assets": [
                {"name": "app-arm64.apk", "url": arm64, "size": 10, "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},
                {"name": "app-arm32.apk", "url": arm32, "size": 20, "sha256": null}
            ]}),
        );
        assert_eq!(
            select(&request).unwrap_err(),
            "安装包大小或 SHA-256 与 GitHub 附件不符"
        );
    }

    #[test]
    fn rejects_a_missing_package_for_the_device() {
        let request = request_with(&manifest(), json!({"abis": ["x86_64"]}));
        assert_eq!(
            select(&request).unwrap_err(),
            "该正式版本没有适合当前处理器的安装包"
        );
        let request = request_with(&manifest(), json!({"abis": null}));
        assert_eq!(
            select(&request).unwrap_err(),
            "该正式版本没有适合当前处理器的安装包"
        );
    }

    #[test]
    fn rejects_a_manifest_from_another_release() {
        let mut value = manifest();
        value["releaseUrl"] = json!(format!("{ROOT}tag/v1.0.2"));
        assert_eq!(error(&value), "版本清单不属于当前正式版本");
    }

    #[test]
    fn rejects_trailing_manifest_json() {
        let mut request: Value = serde_json::from_str(&request(&manifest())).unwrap();
        let bad = format!("{}x", manifest().to_string());
        request["manifestJson"] = json!(bad);
        request["manifest"]["size"] = json!(bad.len());
        let request = request.to_string();
        assert_eq!(select(&request).unwrap_err(), "版本清单格式错误");
    }

    #[test]
    fn lowercases_the_package_digest() {
        let mut value = manifest();
        value["packages"][0]["sha256"] = json!(HASH.to_uppercase());
        let selection: Value =
            serde_json::from_str(&select_json(&request(&value)).unwrap()).unwrap();
        assert_eq!(selection["sha256"], HASH);
    }

    #[test]
    fn mirror_speed_is_judged_only_after_the_probe_window() {
        assert!(!mirror_too_slow(MIRROR_PROBE_MS - 1, 0));
        // 68 KB/s, as measured on a TV's poor route to the mirror.
        assert!(mirror_too_slow(20_000, 68 * 1024 * 20));
        assert!(mirror_too_slow(154_000, 10_534_619));
        assert!(!mirror_too_slow(20_000, MIRROR_MIN_BYTES_PER_SECOND * 20));
        assert!(!mirror_too_slow(27_000, 84_665_061));
        assert!(!mirror_too_slow(60_000, 300 * 1024 * 60));
    }

    #[test]
    fn kbps_never_divides_by_zero() {
        assert_eq!(kbps(1000, 0), 0);
        assert_eq!(kbps(1_024_000, 1000), 1000);
    }
}
