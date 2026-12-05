//! Tauri commands and active-source dispatch helpers.

use super::manifest::{
    decode_package_input, encode_share_code, is_safe_id, validate_package, MAX_PACKAGE_JSON_BYTES,
};
use super::runtime::{host_http_request, invoke_source, invoke_source_for_check};
use super::store::{InstalledSourceSummary, SourceStateSnapshot, TrustedPublisherSummary};
use super::subscription::{
    build_maccms_package, parse_subscription, probe_maccms_channels, probe_maccms_site,
    SubscriptionPreview, SubscriptionProbeResult, SubscriptionSiteInput, MAX_SUBSCRIPTION_ITEMS,
};
use super::verify::{key_fingerprint, verify_package_with_trusted_keys, SignatureInfo};
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64_URL;
use base64::Engine;
use super::store_arc;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

static PENDING_DEEP_LINK: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

#[cfg(all(desktop, not(target_env = "ohos")))]
pub(crate) fn set_pending_deep_link(url: String) {
    if let Ok(mut guard) = PENDING_DEEP_LINK.lock() {
        *guard = Some(url);
    }
}

#[tauri::command]
pub fn source_take_deep_link() -> Option<String> {
    PENDING_DEEP_LINK
        .lock()
        .ok()
        .and_then(|mut guard| guard.take())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceUpdateOutcome {
    pub updated: bool,
    pub from_version: String,
    pub to_version: String,
    pub summary: InstalledSourceSummary,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceTestOutcome {
    pub ok: bool,
    pub ms: u64,
    pub method: String,
    pub item_count: usize,
    pub sample_title: Option<String>,
    pub error: Option<String>,
}

const MAX_SOURCE_DIRECTORY_BYTES: usize = 512 * 1024;
const MAX_SOURCE_DIRECTORY_ITEMS: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceDirectoryCatalog {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub updated_at: Option<String>,
    pub sources: Vec<SourceDirectoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceDirectoryEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub license: String,
    pub package_url: String,
    #[serde(default)]
    pub homepage_url: Option<String>,
    #[serde(default)]
    pub publisher_key_fingerprint: Option<String>,
}

fn validate_source_directory_catalog(
    mut catalog: SourceDirectoryCatalog,
    directory_url: &url::Url,
) -> Result<SourceDirectoryCatalog, String> {
    if catalog.schema_version != 1 {
        return Err("ไม่รองรับ Source Directory schema version นี้".into());
    }
    catalog.name = catalog.name.trim().to_string();
    if catalog.name.is_empty() || catalog.name.len() > 96 {
        return Err("ชื่อ Source Directory ไม่ถูกต้อง".into());
    }
    if catalog.description.len() > 512 {
        return Err("คำอธิบาย Source Directory ยาวเกินกำหนด".into());
    }
    if catalog.updated_at.as_ref().is_some_and(|value| value.len() > 64 || value.chars().any(char::is_control)) {
        return Err("วันอัปเดต Source Directory ไม่ถูกต้อง".into());
    }
    if catalog.sources.len() > MAX_SOURCE_DIRECTORY_ITEMS {
        return Err(format!("Source Directory มีรายการเกิน {MAX_SOURCE_DIRECTORY_ITEMS} รายการ"));
    }

    let directory_origin = directory_url.origin().ascii_serialization();
    let mut seen = HashSet::new();
    for item in &mut catalog.sources {
        item.id = item.id.trim().to_string();
        item.name = item.name.trim().to_string();
        item.package_url = item.package_url.trim().to_string();
        if !is_safe_id(&item.id) || !seen.insert(item.id.clone()) {
            return Err("Source Directory มี ID ไม่ถูกต้องหรือซ้ำกัน".into());
        }
        if item.name.is_empty() || item.name.len() > 96 || item.package_url.is_empty() {
            return Err(format!("ข้อมูล Source {} ไม่ครบถ้วน", item.id));
        }
        for (field, value, max) in [
            ("description", &item.description, 512usize),
            ("author", &item.author, 96usize),
            ("version", &item.version, 40usize),
            ("category", &item.category, 48usize),
            ("language", &item.language, 32usize),
            ("license", &item.license, 96usize),
        ] {
            if value.len() > max || value.chars().any(char::is_control) {
                return Err(format!("ข้อมูล {field} ของ Source {} ไม่ถูกต้อง", item.id));
            }
        }

        if item.package_url.len() > 2048 {
            return Err(format!("URL แพ็กเกจของ {} ยาวเกินกำหนด", item.name));
        }
        let package_url = crate::network_policy::parse_target_with_mode(&item.package_url, true)?;
        if package_url.scheme() != "https"
            || package_url.origin().ascii_serialization() != directory_origin
        {
            return Err(format!(
                "ลิงก์แพ็กเกจของ {} ต้องเป็น HTTPS และอยู่ origin เดียวกับไดเรกทอรี",
                item.name
            ));
        }
        if let Some(homepage) = item.homepage_url.as_deref() {
            if homepage.len() > 2048 {
                return Err(format!("URL หน้าแรกของ {} ยาวเกินกำหนด", item.name));
            }
            let parsed = crate::network_policy::parse_target_with_mode(homepage, true)?;
            if parsed.scheme() != "https" {
                return Err(format!("ลิงก์หน้าแรกของ {} ต้องใช้ HTTPS", item.name));
            }
        }
        if let Some(fingerprint) = item.publisher_key_fingerprint.as_deref() {
            let groups: Vec<&str> = fingerprint.split(':').collect();
            let colon_shape_valid = !fingerprint.contains(':')
                || (groups.len() == 32 && groups.iter().all(|group| group.len() == 2));
            let normalized = fingerprint.replace(':', "");
            if !colon_shape_valid || normalized.len() != 64 || !normalized.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(format!("SHA-256 Fingerprint ของ {} ต้องเป็นเลขฐาน 16 จำนวน 64 ตัว", item.name));
            }
        }
    }
    Ok(catalog)
}

fn parse_deep_link_target(raw: &str) -> Option<String> {
    let parsed = url::Url::parse(raw).ok()?;
    if !parsed.scheme().eq_ignore_ascii_case("hghubx") {
        return None;
    }
    let host = parsed.host_str().unwrap_or("");
    let path = parsed.path().trim_matches('/');
    if !host.eq_ignore_ascii_case("import") && !path.eq_ignore_ascii_case("import") {
        return None;
    }
    for (k, v) in parsed.query_pairs() {
        if matches!(k.as_ref(), "url" | "src" | "code") && !v.trim().is_empty() {
            return Some(v.trim().to_string());
        }
    }
    None
}

fn expand_import_urls(trimmed: &str) -> Option<Vec<String>> {
    if let Some(inner) = parse_deep_link_target(trimmed) {
        return expand_import_urls(&inner);
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        return Some(vec![trimmed.to_string()]);
    }
    // Bare host/path shorthand (e.g. `example.com/source.json`)
    if !trimmed.starts_with('{')
        && !trimmed.starts_with("hghubx-src://")
        && !trimmed.chars().any(char::is_whitespace)
    {
        if let Some((host, path)) = trimmed.split_once('/') {
            if host.contains('.') && !host.contains(':') && !path.is_empty() {
                return Some(vec![format!("https://{trimmed}")]);
            }
        }
    }
    None
}

async fn resolve_raw_input(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if let Some(inner) = parse_deep_link_target(trimmed) {
        if !inner.starts_with("http://")
            && !inner.starts_with("https://")
            && expand_import_urls(&inner).is_none()
        {
            return Ok(inner);
        }
    }
    if let Some(urls) = expand_import_urls(trimmed) {
        let mut last_err = String::from("拉取远程视频源失败");
        for url in urls {
            match host_http_request(
                "GET",
                &url,
                &HashMap::new(),
                None,
                None,
                MAX_PACKAGE_JSON_BYTES * 2,
                15,
            )
            .await
            {
                Ok(resp) => {
                    let status = resp.get("status").and_then(Value::as_u64).unwrap_or(0);
                    if (200..300).contains(&status) {
                        let text = resp
                            .get("text")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let ct = resp
                            .get("headers")
                            .and_then(|h| h.get("content-type"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        let head = text.trim_start().as_bytes();
                        let looks_html = ct.starts_with("text/html")
                            || head.get(..14).is_some_and(|b| b.eq_ignore_ascii_case(b"<!doctype html"))
                            || head.get(..5).is_some_and(|b| b.eq_ignore_ascii_case(b"<html"));
                        if looks_html {
                            return Err("该链接返回的是网页而非视频源文件，请填写原始文件链接或直接粘贴分享口令".into());
                        }
                        return Ok(text.to_string());
                    }
                    last_err = format!("拉取远程视频源失败（HTTP {status}）");
                }
                Err(e) => last_err = e,
            }
        }
        return Err(last_err);
    }
    Ok(trimmed.to_string())
}

pub(crate) async fn import_source_raw(
    input: &str,
    activate: bool,
) -> Result<InstalledSourceSummary, String> {
    let raw = resolve_raw_input(input).await?;
    if parse_subscription(&raw, &HashSet::new())?.is_some() {
        return Err("这是订阅清单，暂不支持在此直接导入；请在手机/电脑端「视频源管理」中导入订阅后，再推送或同步到电视".into());
    }
    let pkg = decode_package_input(&raw)?;
    validate_package(&pkg)?;
    let store = store_arc();
    let sig_info = verify_package_with_trusted_keys(&pkg, store.allow_untrusted(), &store.trusted_publisher_keys())?;
    // Smoke-test loading & optional init() inside QuickJS before installing!
    invoke_source(store.clone(), pkg.clone(), "init", json!({}), Some(6)).await?;
    let summary = store.install(pkg, sig_info, activate)?;
    if activate {
        let _ = store.activate(Some(summary.id.clone()));
        sync_active_source_side_effects();
        return Ok(InstalledSourceSummary { active: true, ..summary });
    }
    sync_active_source_side_effects();
    Ok(summary)
}

/// Fetch a metadata-only community directory. Directory and package URLs must be HTTPS;
/// redirects are pinned to the directory origin and catalog size is bounded.
#[tauri::command]
pub async fn source_directory_fetch(url: String) -> Result<SourceDirectoryCatalog, String> {
    let raw_url = url.trim();
    if raw_url.len() > 2048 {
        return Err("URL Source Directory ยาวเกินกำหนด".into());
    }
    let parsed = crate::network_policy::parse_target_with_mode(raw_url, true)?;
    if parsed.scheme() != "https" {
        return Err("Source Directory ต้องใช้ HTTPS เท่านั้น".into());
    }
    let origin = parsed.origin().ascii_serialization();
    let response = host_http_request(
        "GET",
        parsed.as_str(),
        &HashMap::new(),
        None,
        Some(std::slice::from_ref(&origin)),
        MAX_SOURCE_DIRECTORY_BYTES,
        10,
    )
    .await?;
    let status = response.get("status").and_then(Value::as_u64).unwrap_or(0);
    if !(200..300).contains(&status) {
        return Err(format!("โหลด Source Directory ไม่สำเร็จ (HTTP {status})"));
    }
    let body = response
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| "Source Directory ไม่มีเนื้อหา".to_string())?;
    let content_type = response
        .get("headers")
        .and_then(|h| h.get("content-type"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let head = body.trim_start().as_bytes();
    if content_type.starts_with("text/html")
        || head.get(..14).is_some_and(|b| b.eq_ignore_ascii_case(b"<!doctype html"))
        || head.get(..5).is_some_and(|b| b.eq_ignore_ascii_case(b"<html"))
    {
        return Err("ลิงก์นี้เป็นหน้าเว็บ ไม่ใช่ไฟล์ JSON ของ Source Directory".into());
    }
    let catalog: SourceDirectoryCatalog = serde_json::from_str(body)
        .map_err(|_| "รูปแบบ Source Directory JSON ไม่ถูกต้อง".to_string())?;
    validate_source_directory_catalog(catalog, &parsed)
}

#[tauri::command]
pub async fn source_state() -> Result<SourceStateSnapshot, String> {
    Ok(store_arc().snapshot())
}

#[tauri::command]
pub async fn source_trusted_publishers() -> Result<Vec<TrustedPublisherSummary>, String> {
    Ok(store_arc().trusted_publishers())
}

#[tauri::command]
pub async fn source_trust_publisher(
    id: String,
    name: String,
    public_key: String,
    expected_fingerprint: String,
) -> Result<Vec<TrustedPublisherSummary>, String> {
    let id = id.trim();
    let name = name.trim();
    let public_key = public_key.trim();
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) {
        return Err("Trusted Publisher ID ต้องยาว 1–64 ตัวและใช้ a-z, 0-9, จุด, ขีดกลาง หรือขีดล่าง".into());
    }
    if name.is_empty() || name.len() > 96 || name.chars().any(char::is_control) {
        return Err("ชื่อ Trusted Publisher ไม่ถูกต้อง".into());
    }
    let decoded = B64_URL.decode(public_key.as_bytes())
        .map_err(|_| "Public Key ต้องเป็น Base64URL แบบไม่มี padding".to_string())?;
    if decoded.len() != 32 || B64_URL.encode(&decoded) != public_key {
        return Err("Ed25519 Public Key ต้องมี 32 ไบต์และอยู่ในรูปแบบ Base64URL มาตรฐาน".into());
    }
    let actual_fingerprint = key_fingerprint(&decoded);
    let expected = expected_fingerprint.trim().to_ascii_lowercase().replace(':', "");
    if expected.len() != 64 || expected != actual_fingerprint.replace(':', "") {
        return Err(format!("Fingerprint SHA-256 ไม่ตรงกัน — ค่าที่คำนวณได้คือ {actual_fingerprint}"));
    }
    store_arc().add_trusted_publisher(
        id.to_string(), name.to_string(), public_key.to_string(), actual_fingerprint,
    )
}

#[tauri::command]
pub async fn source_untrust_publisher(fingerprint: String) -> Result<Vec<TrustedPublisherSummary>, String> {
    let normalized = fingerprint.trim().to_ascii_lowercase();
    store_arc().remove_trusted_publisher(&normalized)
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SourceResolveResult {
    Imported { summary: Box<InstalledSourceSummary> },
    Subscription { preview: SubscriptionPreview },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionImportFailure {
    pub name: String,
    pub api: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionImportOutcome {
    pub imported: Vec<InstalledSourceSummary>,
    pub failed: Vec<SubscriptionImportFailure>,
    pub active_source_id: Option<String>,
}

#[tauri::command]
pub async fn source_import(input: String, activate: Option<bool>) -> Result<InstalledSourceSummary, String> {
    import_source_raw(&input, activate.unwrap_or(false)).await
}

#[tauri::command]
pub async fn source_resolve_import(
    input: String,
    activate: Option<bool>,
) -> Result<SourceResolveResult, String> {
    let raw = resolve_raw_input(&input).await?;
    let installed_ids: HashSet<String> = store_arc()
        .snapshot()
        .sources
        .into_iter()
        .map(|s| s.id)
        .collect();
    if let Some(preview) = parse_subscription(&raw, &installed_ids)? {
        return Ok(SourceResolveResult::Subscription { preview });
    }
    let pkg = decode_package_input(&raw)?;
    validate_package(&pkg)?;
    let store = store_arc();
    let sig_info = verify_package_with_trusted_keys(&pkg, store.allow_untrusted(), &store.trusted_publisher_keys())?;
    invoke_source(store.clone(), pkg.clone(), "init", json!({}), Some(6)).await?;
    let should_activate = activate.unwrap_or(false);
    let summary = store.install(pkg, sig_info, should_activate)?;
    if should_activate {
        let _ = store.activate(Some(summary.id.clone()));
        sync_active_source_side_effects();
        return Ok(SourceResolveResult::Imported {
            summary: Box::new(InstalledSourceSummary { active: true, ..summary }),
        });
    }
    sync_active_source_side_effects();
    Ok(SourceResolveResult::Imported { summary: Box::new(summary) })
}

#[tauri::command]
pub async fn source_probe_subscription(
    items: Vec<SubscriptionSiteInput>,
) -> Result<Vec<SubscriptionProbeResult>, String> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    if items.len() > MAX_SUBSCRIPTION_ITEMS {
        return Err(format!("单次最多检测 {MAX_SUBSCRIPTION_ITEMS} 个站点"));
    }
    let sem = Arc::new(Semaphore::new(6));
    let mut join_set = JoinSet::new();
    for (idx, site) in items.into_iter().enumerate() {
        let permit_sem = Arc::clone(&sem);
        let id = site.id.unwrap_or_else(|| site.api.clone());
        let api = site.api;
        join_set.spawn(async move {
            let _permit = permit_sem.acquire_owned().await.ok();
            (idx, probe_maccms_site(id, &api).await)
        });
    }
    let mut out = Vec::new();
    while let Some(res) = join_set.join_next().await {
        if let Ok(entry) = res {
            out.push(entry);
        }
    }
    out.sort_by_key(|(idx, _)| *idx);
    Ok(out.into_iter().map(|(_, r)| r).collect())
}

#[tauri::command]
pub async fn source_import_subscription(
    items: Vec<SubscriptionSiteInput>,
    activate_first: Option<bool>,
) -> Result<SubscriptionImportOutcome, String> {
    if items.is_empty() {
        return Err("请至少选择一个站点".into());
    }
    if items.len() > MAX_SUBSCRIPTION_ITEMS {
        return Err(format!("单次最多导入 {MAX_SUBSCRIPTION_ITEMS} 个站点"));
    }

    // Probe each selected site's MacCMS categories concurrently (bounded) so category shelves
    // appear immediately; timeouts fall back cleanly to `catalog: None`.
    let sem = Arc::new(Semaphore::new(4));
    let mut join_set = JoinSet::new();
    for (idx, site) in items.into_iter().enumerate() {
        let permit_sem = Arc::clone(&sem);
        join_set.spawn(async move {
            let _permit = permit_sem.acquire_owned().await.ok();
            let catalog = match crate::network_policy::parse_target(site.api.trim()) {
                Ok(parsed) if parsed.scheme() == "https" => {
                    let origin = parsed.origin().ascii_serialization();
                    probe_maccms_channels(site.api.trim(), &origin).await
                }
                _ => None,
            };
            (idx, site, catalog)
        });
    }

    let mut probed = Vec::new();
    while let Some(res) = join_set.join_next().await {
        if let Ok(entry) = res {
            probed.push(entry);
        }
    }
    probed.sort_by_key(|(idx, _, _)| *idx);

    let store = store_arc();
    let mut imported = Vec::new();
    let mut failed = Vec::new();
    let should_activate_first = activate_first.unwrap_or(true);
    let mut activated_id: Option<String> = None;

    for (_, site, catalog) in probed {
        let pkg = match build_maccms_package(&site, catalog) {
            Ok(p) => p,
            Err(error) => {
                failed.push(SubscriptionImportFailure {
                    name: site.name,
                    api: site.api,
                    error,
                });
                continue;
            }
        };
        // This adapter's JavaScript is bundled in the client; only the user-provided
        // API endpoint is external. Mark it as built-in rather than an unsigned plugin.
        let sig_info = SignatureInfo {
            status: "built_in".into(),
            key_id: "hghubx-maccms-adapter".into(),
            fingerprint: String::new(),
        };
        if let Err(error) = invoke_source(store.clone(), pkg.clone(), "init", json!({}), Some(6)).await {
            failed.push(SubscriptionImportFailure {
                name: site.name,
                api: site.api,
                error,
            });
            continue;
        }
        let activate_this = should_activate_first && activated_id.is_none();
        match store.install(pkg, sig_info, activate_this) {
            Ok(mut summary) => {
                if activate_this {
                    let _ = store.activate(Some(summary.id.clone()));
                    summary.active = true;
                    activated_id = Some(summary.id.clone());
                }
                imported.push(summary);
            }
            Err(error) => {
                failed.push(SubscriptionImportFailure {
                    name: site.name,
                    api: site.api,
                    error,
                });
            }
        }
    }

    if imported.is_empty() {
        let first_err = failed
            .first()
            .map(|f| f.error.clone())
            .unwrap_or_else(|| "导入失败".into());
        return Err(first_err);
    }

    sync_active_source_side_effects();
    let active_source_id = store.snapshot().active_source_id;
    Ok(SubscriptionImportOutcome {
        imported,
        failed,
        active_source_id,
    })
}

fn sync_active_source_side_effects() {
    crate::media::clear_caches();
    let origin = active_default_origin();
    crate::net::sync_base_for_source(&origin, false);
}

#[tauri::command]
pub async fn source_activate(id: Option<String>) -> Result<SourceStateSnapshot, String> {
    let snap = store_arc().activate(id)?;
    sync_active_source_side_effects();
    Ok(snap)
}

#[tauri::command]
pub async fn source_rollback(id: String) -> Result<InstalledSourceSummary, String> {
    let res = store_arc().rollback(&id)?;
    sync_active_source_side_effects();
    Ok(res)
}

#[tauri::command]
pub async fn source_remove(id: String) -> Result<SourceStateSnapshot, String> {
    let snap = store_arc().remove(&id)?;
    sync_active_source_side_effects();
    Ok(snap)
}

#[tauri::command]
pub async fn source_remove_many(ids: Vec<String>) -> Result<SourceStateSnapshot, String> {
    let (snap, _) = store_arc().remove_many(&ids)?;
    sync_active_source_side_effects();
    Ok(snap)
}

#[tauri::command]
pub async fn source_set_allow_untrusted(allow: bool) -> Result<SourceStateSnapshot, String> {
    store_arc().set_allow_untrusted(allow)
}

#[tauri::command]
pub async fn source_export_share_code(id: String) -> Result<String, String> {
    let pkg = store_arc()
        .get_package(&id)
        .ok_or_else(|| "视频源不存在".to_string())?;
    encode_share_code(&pkg)
}

#[tauri::command]
pub async fn source_check_update(id: String) -> Result<SourceUpdateOutcome, String> {
    let store = store_arc();
    let current = store
        .get_package(&id)
        .ok_or_else(|| "视频源不存在".to_string())?;
    if current.update_urls.is_empty() {
        return Err("该视频源未配置更新链接（updateUrls）；请直接复制新口令覆盖导入".into());
    }
    let from_version = current.manifest.version.clone();
    let mut last_err = String::from("所有更新链接均不可用");
    for url in &current.update_urls {
        match resolve_raw_input(url).await {
            Ok(raw) => {
                let candidate = match decode_package_input(&raw) {
                    Ok(p) => p,
                    Err(e) => { last_err = e; continue; }
                };
                if candidate.manifest.id != id {
                    last_err = "远程视频源 id 与当前源不一致，已拒绝覆盖".into();
                    continue;
                }
                if let Err(e) = validate_package(&candidate) {
                    last_err = e;
                    continue;
                }
                let sig_info = match verify_package_with_trusted_keys(&candidate, store.allow_untrusted(), &store.trusted_publisher_keys()) {
                    Ok(s) => s,
                    Err(e) => { last_err = e; continue; }
                };
                if !store.is_newer_than_installed(&id, &candidate.manifest.version) {
                    let snap = store.snapshot();
                    let summary = snap
                        .sources
                        .into_iter()
                        .find(|s| s.id == id)
                        .ok_or_else(|| "视频源不存在".to_string())?;
                    return Ok(SourceUpdateOutcome {
                        updated: false,
                        from_version: from_version.clone(),
                        to_version: from_version,
                        summary,
                    });
                }
                if let Err(e) = invoke_source(store.clone(), candidate.clone(), "init", json!({}), Some(6)).await {
                    last_err = format!("新版视频源初始化失败，已保留旧版：{e}");
                    continue;
                }
                let origins_changed = current.manifest.network.origins != candidate.manifest.network.origins;
                let to_version = candidate.manifest.version.clone();
                let summary = store.install(candidate, sig_info, false)?;
                if summary.active {
                    crate::media::clear_caches();
                    if origins_changed || crate::net::base().is_empty() {
                        crate::net::sync_base_for_source(&active_default_origin(), false);
                    }
                }
                return Ok(SourceUpdateOutcome {
                    updated: true,
                    from_version,
                    to_version,
                    summary,
                });
            }
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

#[tauri::command]
pub async fn source_test(id: String, query: Option<String>) -> Result<SourceTestOutcome, String> {
    let store = store_arc();
    let pkg = store
        .get_package(&id)
        .ok_or_else(|| "视频源不存在".to_string())?;
    let started = Instant::now();
    let q = query.unwrap_or_default().trim().to_string();
    let (method, input) = if !q.is_empty() {
        ("search", json!({ "q": q, "page": 1, "size": 5, "kind": "video" }))
    } else if pkg.manifest.capabilities.home {
        ("home", json!({ "page": 1, "size": 5 }))
    } else if pkg.manifest.capabilities.posts {
        ("posts", json!({ "page": 1, "size": 5 }))
    } else if pkg.manifest.capabilities.catalog.tags {
        ("hotTags", json!({}))
    } else if pkg.manifest.capabilities.catalog.rankings {
        ("rank", json!({ "kind": "hot" }))
    } else {
        ("search", json!({ "q": "", "page": 1, "size": 5, "kind": "video" }))
    };
    let result = invoke_source_for_check(store, pkg, method, input).await.and_then(|val| {
        let items = val.get("items").and_then(Value::as_array)
            .ok_or_else(|| "视频源返回的数据缺少条目列表".to_string())?;
        let sample_title = items.first()
            .and_then(|v| v.get("title").or_else(|| v.get("name")))
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok((items.len(), sample_title))
    });
    let ok = result.is_ok();
    let (item_count, sample_title, error) = match result {
        Ok((count, title)) => (count, title, None),
        Err(e) => (0, None, Some(e)),
    };
    Ok(SourceTestOutcome {
        ok,
        ms: started.elapsed().as_millis() as u64,
        method: method.into(),
        item_count,
        sample_title,
        error,
    })
}

/* ───────────────────── Pure-shell active-source dispatch ───────────────────── */

pub(crate) fn active_origins() -> Vec<String> {
    store_arc()
        .active_package()
        .map(|p| p.manifest.network.origins)
        .unwrap_or_default()
}

pub(crate) fn active_allowed_origins() -> Vec<String> {
    store_arc()
        .active_package()
        .map(|p| {
            let mut origins = p.manifest.network.origins;
            origins.extend(p.manifest.network.publish_origins);
            origins
        })
        .unwrap_or_default()
}

pub(crate) fn active_default_origin() -> String {
    active_origins().into_iter().next().unwrap_or_default()
}

pub(crate) fn active_source_id() -> String {
    store_arc()
        .active_package()
        .map(|p| p.manifest.id)
        .unwrap_or_default()
}

pub(crate) fn active_source_id_opt() -> Option<String> {
    let id = active_source_id();
    (!id.is_empty()).then_some(id)
}

pub(crate) fn active_supports_account() -> bool {
    store_arc()
        .active_package()
        .map(|p| p.manifest.capabilities.account)
        .unwrap_or(true)
}

pub(crate) struct PersistedLineMatch<'a> {
    pub(crate) base: &'a str,
    pub(crate) custom: bool,
    pub(crate) saved_source_id: Option<&'a str>,
    pub(crate) active_source_id: &'a str,
    pub(crate) active_supports_lines: bool,
    pub(crate) active_origins: &'a [String],
    pub(crate) inactive_origins: &'a [String],
    pub(crate) trusted_mirror: bool,
    pub(crate) boot: bool,
}

pub(crate) fn persisted_line_matches_source(ctx: &PersistedLineMatch<'_>) -> bool {
    if ctx.base.is_empty() || ctx.active_source_id.is_empty() {
        return false;
    }
    if let Some(saved) = ctx.saved_source_id {
        if saved != ctx.active_source_id {
            return false;
        }
    }
    let is_active_fixed = ctx.active_origins.iter().any(|o| o.eq_ignore_ascii_case(ctx.base));
    if !ctx.boot {
        return is_active_fixed || ctx.trusted_mirror;
    }
    if ctx.saved_source_id.is_some() || is_active_fixed || ctx.trusted_mirror {
        return true;
    }
    if ctx.inactive_origins.iter().any(|o| o.eq_ignore_ascii_case(ctx.base)) {
        return false;
    }
    ctx.custom || ctx.active_supports_lines
}

pub(crate) fn accepts_persisted_line(
    base: &str,
    custom: bool,
    saved_source_id: Option<&str>,
    boot: bool,
) -> bool {
    let snap = store_arc().snapshot();
    let Some(active) = snap.sources.iter().find(|s| s.active) else {
        return false;
    };
    let normalize = |raw: &String| crate::net::normalize_base(raw).unwrap_or_else(|| raw.trim_end_matches('/').to_string());
    let active_origins: Vec<String> = active.origins.iter().map(normalize).collect();
    let inactive_origins: Vec<String> = snap
        .sources
        .iter()
        .filter(|s| s.id != active.id)
        .flat_map(|s| s.origins.iter().map(normalize))
        .collect();
    persisted_line_matches_source(&PersistedLineMatch {
        base,
        custom,
        saved_source_id,
        active_source_id: &active.id,
        active_supports_lines: active.capabilities.lines,
        active_origins: &active_origins,
        inactive_origins: &inactive_origins,
        trusted_mirror: crate::lines::is_trusted_mirror(base),
        boot,
    })
}

pub(crate) fn active_image_decrypt() -> Option<([u8; 16], [u8; 16])> {
    let pkg = store_arc().active_package()?;
    let cfg = pkg.manifest.media?.image_decrypt?;
    super::manifest::parse_image_decrypt_bytes(&cfg).ok()
}

pub(crate) async fn invoke_active(
    method: &str,
    input: Value,
    auth_token: Option<String>,
    base_override: Option<String>,
) -> Result<Value, String> {
    let store = store_arc();
    let pkg = store
        .active_package()
        .ok_or_else(|| "尚未导入视频源，请先在「视频源」中导入口令或链接".to_string())?;
    super::runtime::invoke_source_with_ctx(store, pkg, method, input, auth_token, base_override, None).await
}

fn non_empty_str(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !x.is_null() && x.as_str().is_some_and(|s| !s.trim().is_empty()))
}

/// Shared play-info normalizer used by plugin `playback`.
pub(crate) fn normalize_play_info(info: &mut Value) {
    let Some(obj) = info.as_object_mut() else { return };
    for (field, key) in [("video_url", "main"), ("video_url_hevc", "hevc")] {
        let url = obj
            .get("streams")
            .and_then(|st| st.get(key))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned);
        if let Some(url) = url {
            if non_empty_str(obj.get(field)).is_none() {
                obj.insert(field.into(), json!(url));
            }
        }
    }
    if non_empty_str(obj.get("video_url")).is_none() {
        if let Some(hevc) = non_empty_str(obj.get("video_url_hevc")).cloned() {
            obj.insert("video_url".into(), hevc);
        }
    }
}

#[cfg(test)]
pub(crate) fn has_play_url(info: &Value) -> bool {
    non_empty_str(info.get("video_url")).is_some() || non_empty_str(info.get("video_url_hevc")).is_some()
}

#[cfg(test)]
mod source_directory_tests {
    use super::{validate_source_directory_catalog, SourceDirectoryCatalog, SourceDirectoryEntry};

    fn catalog(package_url: &str) -> SourceDirectoryCatalog {
        SourceDirectoryCatalog {
            schema_version: 1,
            name: "Test Directory".into(),
            description: "Fixture".into(),
            updated_at: None,
            sources: vec![SourceDirectoryEntry {
                id: "com.example.demo".into(),
                name: "Demo Source".into(),
                description: "Test".into(),
                author: "Example".into(),
                version: "1.0.0".into(),
                category: "Public domain".into(),
                language: "en".into(),
                license: "CC0".into(),
                package_url: package_url.into(),
                homepage_url: Some("https://example.com/project".into()),
                publisher_key_fingerprint: None,
            }],
        }
    }

    #[test]
    fn directory_requires_https_and_same_origin_package_urls() {
        let directory = url::Url::parse("https://catalog.example.com/index.json").unwrap();
        assert!(validate_source_directory_catalog(
            catalog("https://catalog.example.com/packages/demo.json"),
            &directory
        ).is_ok());
        assert!(validate_source_directory_catalog(
            catalog("http://catalog.example.com/packages/demo.json"),
            &directory
        ).is_err());
        assert!(validate_source_directory_catalog(
            catalog("https://cdn.example.com/demo.json"),
            &directory
        ).is_err());
        let mut malformed_fingerprint = catalog("https://catalog.example.com/packages/demo.json");
        malformed_fingerprint.sources[0].publisher_key_fingerprint = Some("abcd".into());
        assert!(validate_source_directory_catalog(malformed_fingerprint, &directory).is_err());
        let mut malformed_groups = catalog("https://catalog.example.com/packages/demo.json");
        malformed_groups.sources[0].publisher_key_fingerprint = Some("0:123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into());
        assert!(validate_source_directory_catalog(malformed_groups, &directory).is_err());
        let mut valid_fingerprint = catalog("https://catalog.example.com/packages/demo.json");
        valid_fingerprint.sources[0].publisher_key_fingerprint = Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into());
        assert!(validate_source_directory_catalog(valid_fingerprint, &directory).is_ok());
    }

    #[test]
    fn directory_rejects_duplicate_ids_and_oversized_catalogs() {
        let directory = url::Url::parse("https://catalog.example.com/index.json").unwrap();
        let mut duplicate = catalog("https://catalog.example.com/a.json");
        duplicate.sources.push(duplicate.sources[0].clone());
        assert!(validate_source_directory_catalog(duplicate, &directory).is_err());

        let mut too_many = catalog("https://catalog.example.com/a.json");
        too_many.sources = (0..101).map(|i| SourceDirectoryEntry {
            id: format!("com.example.source-{i}"),
            name: format!("Source {i}"),
            description: String::new(),
            author: String::new(),
            version: String::new(),
            category: String::new(),
            language: String::new(),
            license: String::new(),
            package_url: "https://catalog.example.com/source.json".into(),
            homepage_url: None,
            publisher_key_fingerprint: None,
        }).collect();
        assert!(validate_source_directory_catalog(too_many, &directory).is_err());
    }
}
