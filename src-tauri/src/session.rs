//! 会话资料存到应用数据目录；在支持的平台，token 只存到系统安全凭据存储。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[cfg(not(target_env = "ohos"))]
use std::sync::Arc;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
#[cfg(not(target_env = "ohos"))]
use tauri_plugin_keyring_store::KeyringStore;

/// Credential trust for session rebase: fixed line or a mirror confirmed by a
/// trusted publish page in this process. Custom lines are deliberately NOT
/// trusted here — an explicitly saved custom origin may carry its own login,
/// but a token must never follow a switch to or from it.
pub fn rebase_trust(origin: &str) -> bool {
    crate::lines::is_fixed(origin) || crate::lines::is_trusted_mirror(origin)
}

/// Verify cross-line trust for automatic re-login, refreshing published mirror
/// trust on demand when a saved or current mirror origin is not yet cached.
pub async fn verify_relogin_origins(saved: &str, expected: &str) -> Result<(), String> {
    if saved == expected {
        return Ok(());
    }
    if !rebase_trust(saved) {
        let _ = crate::lines::verify_published_origin(saved).await;
    }
    if !rebase_trust(expected) {
        let _ = crate::lines::verify_published_origin(expected).await;
    }
    if rebase_trust(saved) && rebase_trust(expected) {
        Ok(())
    } else {
        Err("登录信息不适用于当前线路，请手动重新登录".into())
    }
}

/// Boot-time session visibility: a session already bound to the current line
/// stays visible even when this process could not refresh publisher trust
/// (flaky publish pages at boot). Sending credentials to an unverified mirror
/// remains fail-closed in `net::edge`; only the local login state is kept.
pub fn boot_credentials_visible(strict: bool, trusted: bool, bound_to_current: bool) -> bool {
    !strict || trusted || bound_to_current
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Session {
    // 旧版本没有 origin：不能推断其 token 属于哪个镜像，升级后必须重新登录。
    #[serde(default)]
    pub origin: String,
    // Old files still deserialize. On secure-store platforms, tokens are never serialized.
    #[serde(default)]
    #[cfg_attr(not(target_env = "ohos"), serde(skip_serializing))]
    pub token: String,
    #[serde(default)]
    pub user: serde_json::Value,
    /// Process-local identity epoch, so even logout/login with a reused token invalidates old work.
    #[serde(skip)]
    pub revision: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedLoginCredential {
    pub username: String,
    pub password: String,
    pub user_id: i64,
    pub origin: String,
}

const LEGACY_SESSION_TOKEN_ACCOUNT: &str = "hghubx.session.token.v1";
const LEGACY_LOGIN_CREDENTIAL_ACCOUNT: &str = "hghubx.account.login-credential.v1";
const LOGIN_CREDENTIAL_INDEX_PREFIX: &str = "hghubx.account.login-credential-index.v1";
const LOGIN_CREDENTIAL_PREFIX: &str = "hghubx.account.login-credential.v1";
const LOGIN_CREDENTIAL_ORIGIN_LIMIT: usize = 32;

#[derive(Serialize, Deserialize)]
struct LoginCredentialIndex {
    version: u32,
    origins: Vec<String>,
}

pub struct SessionStore {
    pub file: Mutex<Option<PathBuf>>,
    pub current: Mutex<Session>,
    #[cfg(not(target_env = "ohos"))]
    keyring: Mutex<Option<Arc<dyn SessionCredentialStore>>>,
    #[cfg(not(target_env = "ohos"))]
    token_account: Mutex<Option<String>>,
    credential_index_lock: Mutex<()>,
    secure_session_persisted: AtomicBool,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(not(target_env = "ohos"))]
trait SessionCredentialStore: Send + Sync {
    fn get_password(&self, account: &str) -> Result<Option<String>, String>;
    fn set_password(&self, account: &str, password: &str) -> Result<(), String>;
    fn delete(&self, account: &str) -> Result<(), String>;
}

#[cfg(not(target_env = "ohos"))]
struct NativeKeyringStore(Arc<KeyringStore>);

#[cfg(not(target_env = "ohos"))]
impl SessionCredentialStore for NativeKeyringStore {
    fn get_password(&self, account: &str) -> Result<Option<String>, String> {
        self.0
            .get_password(account)
            .map_err(|error| error.to_string())
    }
    fn set_password(&self, account: &str, password: &str) -> Result<(), String> {
        self.0
            .set_password(account, password)
            .map_err(|error| error.to_string())
    }
    fn delete(&self, account: &str) -> Result<(), String> {
        self.0.delete(account).map_err(|error| error.to_string())
    }
}

#[cfg(not(target_env = "ohos"))]
fn scoped_login_credential_account(user_id: i64, origin: &str) -> Option<String> {
    use sha2::{Digest, Sha256};
    if user_id <= 0 || origin.trim().is_empty() || origin.len() > 2048 {
        return None;
    }
    let digest = Sha256::digest(format!("{user_id}:{origin}").as_bytes());
    Some(format!(
        "{LOGIN_CREDENTIAL_PREFIX}.{}",
        hex::encode(&digest[..16])
    ))
}

#[cfg(not(target_env = "ohos"))]
fn scoped_login_credential_index_account(user_id: i64) -> Option<String> {
    use sha2::{Digest, Sha256};
    if user_id <= 0 {
        return None;
    }
    let digest = Sha256::digest(user_id.to_be_bytes());
    Some(format!(
        "{LOGIN_CREDENTIAL_INDEX_PREFIX}.{}",
        hex::encode(&digest[..16])
    ))
}

#[cfg(not(target_env = "ohos"))]
fn scoped_session_token_account(session: &Session) -> Option<String> {
    use sha2::{Digest, Sha256};
    let user_id = session.user.get("id")?.as_i64()?;
    if user_id <= 0 || session.origin.is_empty() {
        return None;
    }
    let digest = Sha256::digest(format!("{}:{user_id}", session.origin).as_bytes());
    Some(format!(
        "hghubx.session.token.v1.{}",
        hex::encode(&digest[..16])
    ))
}

impl SessionStore {
    pub fn new() -> Self {
        Self {
            file: Mutex::new(None),
            current: Mutex::new(Session::default()),
            #[cfg(not(target_env = "ohos"))]
            keyring: Mutex::new(None),
            #[cfg(not(target_env = "ohos"))]
            token_account: Mutex::new(None),
            credential_index_lock: Mutex::new(()),
            secure_session_persisted: AtomicBool::new(false),
        }
    }

    #[cfg(not(target_env = "ohos"))]
    pub fn attach_keyring_store(&self, store: Arc<KeyringStore>) {
        self.attach_credential_store(Arc::new(NativeKeyringStore(store)));
    }

    #[cfg(not(target_env = "ohos"))]
    fn attach_credential_store(&self, store: Arc<dyn SessionCredentialStore>) {
        *lock(&self.keyring) = Some(store);
    }

    pub fn bind(&self, dir: PathBuf) {
        let mut path = dir;
        path.push("session.json");
        let mut loaded = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Session>(&text).ok())
            .unwrap_or_default();
        #[cfg(not(target_env = "ohos"))]
        if let Some(store) = lock(&self.keyring).clone() {
            let account = scoped_session_token_account(&loaded);
            if let Some(account) = account.as_deref() {
                match store.get_password(account) {
                    Ok(Some(token)) => loaded.token = token,
                    Ok(None) if !loaded.token.is_empty() => {
                        // One-time migration from legacy plaintext session.json.
                        // Keep the original file intact until the keyring write succeeds.
                        if store.set_password(account, &loaded.token).is_ok() {
                            let _ = store.delete(LEGACY_SESSION_TOKEN_ACCOUNT);
                        }
                    }
                    Ok(None) => {}
                    Err(_) => {}
                }
            } else {
                loaded.token.clear();
            }
            *lock(&self.token_account) = account;
        }
        *lock(&self.current) = loaded;
        *lock(&self.file) = Some(path);
        self.persist();
    }

    pub fn secure_session_persisted(&self) -> bool {
        self.secure_session_persisted.load(Ordering::Acquire)
    }

    pub fn save_login_credential(&self, credential: &SavedLoginCredential) -> Result<(), String> {
        if credential.username.trim().is_empty()
            || credential.username.len() > 256
            || credential.password.is_empty()
            || credential.password.len() > 1024
            || credential.user_id <= 0
            || credential.origin.trim().is_empty()
            || credential.origin.len() > 2048
        {
            return Err("登录凭据格式无效".into());
        }
        let raw = serde_json::to_string(credential).map_err(|_| "无法编码登录凭据".to_string())?;
        #[cfg(not(target_env = "ohos"))]
        {
            let _index_guard = lock(&self.credential_index_lock);
            let store = lock(&self.keyring)
                .clone()
                .ok_or_else(|| "系统安全凭据存储不可用；请重新登录".to_string())?;
            let record_account =
                scoped_login_credential_account(credential.user_id, &credential.origin)
                    .ok_or_else(|| "登录账号或线路无效".to_string())?;
            let index_account = scoped_login_credential_index_account(credential.user_id)
                .ok_or_else(|| "登录账号无效".to_string())?;
            let mut index = match store
                .get_password(&index_account)
                .map_err(|_| "无法读取系统凭据索引；请解锁设备或重新登录".to_string())?
            {
                Some(raw) => {
                    let parsed: LoginCredentialIndex = serde_json::from_str(&raw)
                        .map_err(|_| "系统保存的凭据索引损坏，请重新登录".to_string())?;
                    if parsed.version != 1
                        || parsed.origins.len() > LOGIN_CREDENTIAL_ORIGIN_LIMIT
                        || parsed
                            .origins
                            .iter()
                            .any(|origin| origin.trim().is_empty() || origin.len() > 2048)
                    {
                        return Err("系统保存的凭据索引格式无效，请重新登录".into());
                    }
                    parsed
                }
                None => LoginCredentialIndex {
                    version: 1,
                    origins: Vec::new(),
                },
            };
            let is_new_origin = !index
                .origins
                .iter()
                .any(|origin| origin == &credential.origin);
            if is_new_origin && index.origins.len() >= LOGIN_CREDENTIAL_ORIGIN_LIMIT {
                return Err("此设备保存的账号来源数量已达上限，请先从旧来源退出登录".into());
            }
            store
                .set_password(&record_account, &raw)
                .map_err(|_| "无法写入系统安全凭据存储；请检查设备 Keychain 状态".to_string())?;
            if is_new_origin {
                index.origins.push(credential.origin.clone());
                index.origins.sort();
                let index_raw =
                    serde_json::to_string(&index).map_err(|_| "无法编码凭据索引".to_string())?;
                if store.set_password(&index_account, &index_raw).is_err() {
                    let _ = store.delete(&record_account);
                    return Err("无法更新系统凭据索引；请检查设备 Keychain 状态".into());
                }
            }
            // Remove the former global record only after the origin-scoped record and index are durable.
            let _ = store.delete(LEGACY_LOGIN_CREDENTIAL_ACCOUNT);
            return Ok(());
        }
        #[cfg(target_env = "ohos")]
        {
            let _ = raw;
            Err("当前平台尚未提供系统安全凭据存储".into())
        }
    }

    /// Returns credentials for this numeric user ID across all stored origins.
    /// Native API code must verify the stored origin against the active origin before replay.
    pub fn login_credential_candidates(
        &self,
        expected_user_id: i64,
    ) -> Result<Vec<SavedLoginCredential>, String> {
        #[cfg(not(target_env = "ohos"))]
        {
            let _index_guard = lock(&self.credential_index_lock);
            let store = lock(&self.keyring)
                .clone()
                .ok_or_else(|| "系统安全凭据存储不可用；请重新登录".to_string())?;
            let index_account = scoped_login_credential_index_account(expected_user_id)
                .ok_or_else(|| "登录账号无效".to_string())?;
            let index_raw = store
                .get_password(&index_account)
                .map_err(|_| "无法读取系统凭据索引；请解锁设备或重新登录".to_string())?;
            let origins = match index_raw {
                Some(raw) => {
                    let index: LoginCredentialIndex = serde_json::from_str(&raw)
                        .map_err(|_| "系统保存的凭据索引损坏，请重新登录".to_string())?;
                    if index.version != 1
                        || index.origins.len() > LOGIN_CREDENTIAL_ORIGIN_LIMIT
                        || index
                            .origins
                            .iter()
                            .any(|origin| origin.trim().is_empty() || origin.len() > 2048)
                    {
                        return Err("系统保存的凭据索引格式无效，请重新登录".into());
                    }
                    index.origins
                }
                None => {
                    // Migrate the previous single global record only for its owner.
                    let legacy = store
                        .get_password(LEGACY_LOGIN_CREDENTIAL_ACCOUNT)
                        .map_err(|_| "无法读取旧版系统凭据；请解锁设备或重新登录".to_string())?;
                    let Some(legacy) = legacy else {
                        return Ok(Vec::new());
                    };
                    let credential: SavedLoginCredential = serde_json::from_str(&legacy)
                        .map_err(|_| "系统保存的登录凭据格式无效，请重新登录".to_string())?;
                    if credential.user_id != expected_user_id {
                        return Ok(Vec::new());
                    }
                    // Drop the read guard before the normal save path takes the index lock.
                    drop(_index_guard);
                    self.save_login_credential(&credential)?;
                    return Ok(vec![credential]);
                }
            };
            let mut candidates = Vec::with_capacity(origins.len());
            for origin in origins {
                let account = scoped_login_credential_account(expected_user_id, &origin)
                    .ok_or_else(|| "系统保存的凭据来源无效".to_string())?;
                let raw = store
                    .get_password(&account)
                    .map_err(|_| "无法读取系统安全凭据；请解锁设备或重新登录".to_string())?
                    .ok_or_else(|| "系统凭据索引指向缺失的记录，请重新登录".to_string())?;
                let credential: SavedLoginCredential = serde_json::from_str(&raw)
                    .map_err(|_| "系统保存的登录凭据格式无效，请重新登录".to_string())?;
                if credential.user_id != expected_user_id || credential.origin != origin {
                    return Err("系统保存的登录凭据与索引不匹配，请重新登录".into());
                }
                candidates.push(credential);
            }
            return Ok(candidates);
        }
        #[cfg(target_env = "ohos")]
        {
            let _ = expected_user_id;
            Err("当前平台尚未提供系统安全凭据存储".into())
        }
    }

    pub fn clear_login_credential(
        &self,
        expected_user_id: i64,
        credential_origin: &str,
    ) -> Result<(), String> {
        #[cfg(not(target_env = "ohos"))]
        {
            let _index_guard = lock(&self.credential_index_lock);
            let store = lock(&self.keyring)
                .clone()
                .ok_or_else(|| "系统安全凭据存储不可用".to_string())?;
            let record_account =
                scoped_login_credential_account(expected_user_id, credential_origin)
                    .ok_or_else(|| "登录账号或线路无效".to_string())?;
            let index_account = scoped_login_credential_index_account(expected_user_id)
                .ok_or_else(|| "登录账号无效".to_string())?;
            let raw = store
                .get_password(&index_account)
                .map_err(|_| "无法读取系统凭据索引".to_string())?;
            if let Some(raw) = raw {
                let mut index: LoginCredentialIndex =
                    serde_json::from_str(&raw).map_err(|_| "系统保存的凭据索引损坏".to_string())?;
                if index.version != 1 {
                    return Err("系统保存的凭据索引版本不受支持".into());
                }
                index.origins.retain(|origin| origin != credential_origin);
                if index.origins.is_empty() {
                    store
                        .delete(&index_account)
                        .map_err(|_| "无法删除系统凭据索引".to_string())?;
                } else {
                    let next = serde_json::to_string(&index)
                        .map_err(|_| "无法编码凭据索引".to_string())?;
                    store
                        .set_password(&index_account, &next)
                        .map_err(|_| "无法更新系统凭据索引".to_string())?;
                }
            }
            store
                .delete(&record_account)
                .map_err(|_| "无法删除登录凭据的系统安全存储".to_string())?;
            if let Ok(Some(raw)) = store.get_password(LEGACY_LOGIN_CREDENTIAL_ACCOUNT) {
                if serde_json::from_str::<SavedLoginCredential>(&raw).is_ok_and(|credential| {
                    credential.user_id == expected_user_id && credential.origin == credential_origin
                }) {
                    let _ = store.delete(LEGACY_LOGIN_CREDENTIAL_ACCOUNT);
                }
            }
            return Ok(());
        }
        #[cfg(target_env = "ohos")]
        {
            let _ = (expected_user_id, credential_origin);
            Ok(())
        }
    }

    pub fn token(&self, origin: &str) -> Option<String> {
        let cur = lock(&self.current);
        (cur.origin == origin && !cur.token.is_empty()).then(|| cur.token.clone())
    }

    pub fn user(&self, origin: &str) -> serde_json::Value {
        let cur = lock(&self.current);
        if cur.origin == origin && !cur.token.is_empty() {
            cur.user.clone()
        } else {
            serde_json::Value::Null
        }
    }

    pub fn snapshot(&self, origin: &str) -> Option<Session> {
        let cur = lock(&self.current);
        (cur.origin == origin && !cur.token.is_empty()).then(|| cur.clone())
    }

    /// Origin of the stored session (if any), regardless of the current line.
    /// Boot uses this to decide whether a trusted rebase is worth attempting;
    /// it never exposes the token itself.
    pub fn stored_origin(&self) -> Option<String> {
        let cur = lock(&self.current);
        (!cur.token.is_empty() && !cur.origin.is_empty()).then(|| cur.origin.clone())
    }

    /// Trusted-line switch: the upstream lines share one account system, so a
    /// login may follow a switch when BOTH the old and the new origin are
    /// credential-trusted (fixed line, or a mirror confirmed by a trusted
    /// publish page in this process). The trust predicate is injected by the
    /// caller so this module stays independent of `crate::lines`.
    ///
    /// Returns true when the session is usable on `new_origin` afterwards
    /// (rebased, or already bound there); false means "not moved" and manual
    /// callers must fall back to `clear()`. A successful rebase bumps the
    /// revision with `set_if_revision` semantics so old in-flight work cannot
    /// write back, and persists the new origin.
    pub fn rebase_if_trusted(&self, new_origin: &str, trusted: impl Fn(&str) -> bool) -> bool {
        {
            let mut cur = lock(&self.current);
            if cur.token.is_empty() || cur.origin.is_empty() {
                return false;
            }
            if !trusted(&cur.origin) || !trusted(new_origin) {
                return false;
            }
            if cur.origin == new_origin {
                return true;
            }
            cur.origin = new_origin.to_string();
            cur.revision = cur.revision.wrapping_add(1);
        }
        self.persist();
        true
    }

    /// Line-switch policy in one place: keep the login only when the trusted
    /// rebase succeeds, otherwise drop it (custom/untrusted endpoints never
    /// receive the old token). Callers pass the credential-trust predicate.
    pub fn rebase_or_clear(&self, new_origin: &str, trusted: impl Fn(&str) -> bool) {
        if !self.rebase_if_trusted(new_origin, trusted) {
            self.clear();
        }
    }

    /// Boot-time reconciliation under strict security: a session persisted on
    /// a previous line may follow a trusted switch recorded in line.json before
    /// this process started. Verify the CURRENT origin first (publisher refresh
    /// fills the trusted-mirror set), then rebase only when both ends are
    /// credential-trusted; otherwise the session stays on its old origin and
    /// boot reports logged-out for the current line (fail closed). A session
    /// already bound to an unverified current origin only gets the original
    /// publisher refresh, never a move.
    pub async fn reconcile_on_boot(&self, origin: &str) {
        self.reconcile_with(
            origin,
            crate::net::base,
            rebase_trust,
            |target| async move {
                let _ = crate::lines::verify_published_origin(&target).await;
            },
        )
        .await;
    }

    async fn reconcile_with<Cur, Trust, Verify, Fut>(
        &self,
        origin: &str,
        current_base: Cur,
        trusted: Trust,
        mut verify: Verify,
    ) where
        Cur: Fn() -> String,
        Trust: Fn(&str) -> bool,
        Verify: FnMut(String) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        let rev = self.revision();
        let stored = self.stored_origin();
        if self.token(origin).is_none() {
            if let Some(old) = stored.as_deref().filter(|old| *old != origin) {
                verify(old.to_owned()).await;
                verify(origin.to_owned()).await;
                if current_base() == origin && self.revision() == rev {
                    let _ = self.rebase_if_trusted(origin, trusted);
                }
            }
        } else if !crate::net::trusted_auth_origin(origin) {
            verify(origin.to_owned()).await;
        }
    }

    pub fn revision(&self) -> u64 {
        lock(&self.current).revision
    }

    /// Commit a normalized login response. Manual login may replace the user;
    /// recovery of an existing session may only replace that user's token.
    pub fn commit_login(
        &self,
        revision: u64,
        origin: &str,
        expected_user_id: Option<i64>,
        token: String,
        user: serde_json::Value,
    ) -> Result<(), String> {
        if expected_user_id
            .is_some_and(|id| user.get("id").and_then(serde_json::Value::as_i64) != Some(id))
        {
            return Err("当前线路返回的账号与本地登录不一致，请手动重新登录".into());
        }
        if !self.set_if_revision(revision, origin, token, user) {
            return Err("登录期间账号状态已变化，请重试".into());
        }
        Ok(())
    }

    pub fn set_if_revision(
        &self,
        expected_revision: u64,
        origin: &str,
        token: String,
        user: serde_json::Value,
    ) -> bool {
        {
            let mut cur = lock(&self.current);
            if cur.revision != expected_revision {
                return false;
            }
            cur.origin = origin.to_string();
            cur.token = token;
            cur.user = user;
            cur.revision = cur.revision.wrapping_add(1);
        }
        self.persist();
        true
    }

    fn same_identity(current: &Session, expected: &Session) -> bool {
        current.revision == expected.revision
            && current.origin == expected.origin
            && current.token == expected.token
            && current.user.get("id") == expected.user.get("id")
    }

    pub fn is_current(&self, expected: &Session) -> bool {
        Self::same_identity(&lock(&self.current), expected)
    }

    pub fn update_user_if_current(&self, expected: &Session, user: serde_json::Value) -> bool {
        {
            let mut cur = lock(&self.current);
            if !Self::same_identity(&cur, expected) || user.get("id") != expected.user.get("id") {
                return false;
            }
            cur.user = user;
        }
        self.persist();
        true
    }

    pub fn clear_if_current(&self, expected: &Session) -> bool {
        {
            let mut cur = lock(&self.current);
            if !Self::same_identity(&cur, expected) {
                return false;
            }
            cur.token.clear();
            cur.origin.clear();
            cur.user = serde_json::Value::Null;
            cur.revision = cur.revision.wrapping_add(1);
        }
        self.persist();
        true
    }

    #[cfg(test)]
    pub fn set(&self, origin: &str, token: String, user: serde_json::Value) {
        {
            let mut cur = lock(&self.current);
            cur.origin = origin.to_string();
            cur.token = token;
            cur.user = user;
            cur.revision = cur.revision.wrapping_add(1);
        }
        self.persist();
    }

    pub fn clear(&self) {
        {
            let mut cur = lock(&self.current);
            cur.token.clear();
            cur.origin.clear();
            cur.user = serde_json::Value::Null;
            cur.revision = cur.revision.wrapping_add(1);
        }
        self.persist();
    }

    fn persist(&self) {
        // Keep state locked through both writes so a slower earlier writer cannot
        // persist over a newer login. session.json contains metadata only.
        let snapshot = lock(&self.current);
        let mut secret_ok = false;
        #[cfg(not(target_env = "ohos"))]
        if let Some(store) = lock(&self.keyring).clone() {
            let next_account = if snapshot.token.is_empty() {
                None
            } else {
                scoped_session_token_account(&snapshot)
            };
            let previous_account = lock(&self.token_account).clone();
            secret_ok = match (next_account.as_deref(), snapshot.token.is_empty()) {
                (Some(account), false) => {
                    if store.set_password(account, &snapshot.token).is_ok() {
                        if previous_account
                            .as_deref()
                            .is_some_and(|old| old != account)
                        {
                            if let Some(old) = previous_account.as_deref() {
                                let _ = store.delete(old);
                            }
                        }
                        true
                    } else {
                        false
                    }
                }
                (None, true) => previous_account
                    .as_deref()
                    .is_none_or(|old| store.delete(old).is_ok()),
                _ => false,
            };
            if secret_ok {
                *lock(&self.token_account) = next_account;
            }
            // Keep the only durable credential copy intact when the OS store is
            // locked/unavailable. Migration retries on the next persistence call.
            if !snapshot.token.is_empty() && !secret_ok {
                self.secure_session_persisted
                    .store(false, Ordering::Release);
                return;
            }
        }
        #[cfg(not(target_env = "ohos"))]
        if !snapshot.token.is_empty() && lock(&self.keyring).is_none() {
            // The keyring has not been attached or is unavailable at startup.
            // Keep the original file untouched so the migration can retry later.
            self.secure_session_persisted
                .store(false, Ordering::Release);
            return;
        }
        let mut metadata_ok = false;
        if let Some(path) = lock(&self.file).as_ref() {
            if let Ok(text) = serde_json::to_string_pretty(&*snapshot) {
                let temp = path.with_extension("json.tmp");
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create(true).truncate(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                if let Ok(mut file) = options.open(&temp) {
                    use std::io::Write;
                    if file.write_all(text.as_bytes()).is_ok()
                        && file.sync_all().is_ok()
                        && std::fs::rename(&temp, path).is_ok()
                    {
                        metadata_ok = true;
                    }
                }
            }
        }
        self.secure_session_persisted
            .store(secret_ok && metadata_ok, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[cfg(not(target_env = "ohos"))]
    use std::collections::HashMap;

    #[cfg(not(target_env = "ohos"))]
    #[derive(Default)]
    struct MemoryCredentialStore(Mutex<HashMap<String, String>>);

    #[cfg(not(target_env = "ohos"))]
    impl SessionCredentialStore for MemoryCredentialStore {
        fn get_password(&self, account: &str) -> Result<Option<String>, String> {
            Ok(lock(&self.0).get(account).cloned())
        }
        fn set_password(&self, account: &str, password: &str) -> Result<(), String> {
            lock(&self.0).insert(account.to_owned(), password.to_owned());
            Ok(())
        }
        fn delete(&self, account: &str) -> Result<(), String> {
            lock(&self.0).remove(account);
            Ok(())
        }
    }

    #[cfg(not(target_env = "ohos"))]
    fn attach_test_keyring(store: &SessionStore) {
        store.attach_credential_store(Arc::new(MemoryCredentialStore::default()));
    }

    #[test]
    fn credentials_are_bound_to_origin() {
        let store = SessionStore::new();
        store.set(
            "https://primary.example",
            "secret-token".into(),
            json!({"id": 1}),
        );
        assert_eq!(
            store.token("https://primary.example").as_deref(),
            Some("secret-token")
        );
        assert_eq!(store.token("https://landing.example"), None);
        assert_eq!(store.token("https://evil.example"), None);
        assert!(store.user("https://evil.example").is_null());
        store.clear();
        assert_eq!(store.token("https://primary.example"), None);
    }

    #[test]
    fn silent_login_preserves_existing_session_on_user_mismatch() {
        let store = SessionStore::new();
        let origin = "https://fixture.invalid";
        store.set(origin, "original-token".into(), json!({ "id": 9 }));
        let original = store.snapshot(origin).unwrap();

        let result = store.commit_login(
            original.revision,
            origin,
            Some(9),
            "replacement-token".into(),
            json!({ "id": 10 }),
        );
        assert_eq!(
            result.unwrap_err(),
            "当前线路返回的账号与本地登录不一致，请手动重新登录"
        );
        assert!(
            store.is_current(&original),
            "a mismatched identity must not replace or advance the existing session"
        );
    }

    #[test]
    fn legacy_sessions_are_not_assigned_to_current_line() {
        let store = SessionStore::new();
        *store.current.lock().unwrap() =
            serde_json::from_str(r#"{"token":"legacy","user":{"id":1}}"#).unwrap();
        assert_eq!(store.token("https://primary.example"), None);
        assert!(store.user("https://primary.example").is_null());
    }

    #[test]
    fn late_profile_and_logout_cannot_replace_a_new_session() {
        let store = SessionStore::new();
        let origin = "https://example.com";
        store.set(origin, "first".into(), json!({"id": 1}));
        let first = store.snapshot(origin).unwrap();
        store.set(origin, "second".into(), json!({"id": 2}));
        assert!(!store.update_user_if_current(&first, json!({"id": 1, "nickname": "late"})));
        assert!(!store.clear_if_current(&first));
        assert_eq!(store.user(origin)["id"], 2);
        let second = store.snapshot(origin).unwrap();
        assert!(!store.update_user_if_current(&second, json!({"id": 1})));
        assert!(store.update_user_if_current(&second, json!({"id": 2, "nickname": "fresh"})));
    }

    #[test]
    fn relogin_with_same_token_still_invalidates_old_requests() {
        let store = SessionStore::new();
        let origin = "https://example.com";
        store.set(origin, "same".into(), json!({"id": 1}));
        let old = store.snapshot(origin).unwrap();
        store.clear();
        store.set(origin, "same".into(), json!({"id": 1}));
        assert!(!store.is_current(&old));
        assert!(!store.clear_if_current(&old));
        assert!(serde_json::to_value(store.snapshot(origin).unwrap())
            .unwrap()
            .get("revision")
            .is_none());
    }

    #[test]
    fn late_login_cannot_replace_a_newer_account() {
        let store = SessionStore::new();
        let origin = "https://example.com";
        let revision = store.revision();
        assert!(store.set_if_revision(revision, origin, "new".into(), json!({"id": 2})));
        assert!(!store.set_if_revision(revision, origin, "late".into(), json!({"id": 1})));
        assert_eq!(store.user(origin)["id"], 2);
    }

    // Trusted rebase tests parameterize the trust predicate (like the real
    // callers inject `lines::is_fixed || lines::is_trusted_mirror`), so they do
    // not depend on which fixed lines exist or on the process-global mirror set.
    fn trusted_pair(origin: &str) -> bool {
        matches!(
            origin,
            "https://primary.example" | "https://mirror-a.example"
        )
    }

    #[test]
    fn trusted_rebase_moves_session_and_bumps_revision() {
        let store = SessionStore::new();
        let old_origin = "https://primary.example";
        let new_origin = "https://mirror-a.example";
        store.set(old_origin, "secret-token".into(), json!({"id": 1}));
        let before = store.snapshot(old_origin).unwrap();
        assert!(store.rebase_if_trusted(new_origin, trusted_pair));
        assert_eq!(store.token(new_origin).as_deref(), Some("secret-token"));
        assert_eq!(store.user(new_origin)["id"], 1);
        // The old origin no longer resolves credentials.
        assert_eq!(store.token(old_origin), None);
        assert!(store.user(old_origin).is_null());
        // Same set_if_revision semantics: pre-switch snapshots are stale.
        assert_eq!(store.revision(), before.revision.wrapping_add(1));
        assert!(!store.is_current(&before));
        assert!(!store.update_user_if_current(&before, json!({"id": 1, "nickname": "late"})));
        assert!(!store.clear_if_current(&before));
        assert_eq!(store.stored_origin().as_deref(), Some(new_origin));
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires an unlocked macOS login Keychain"]
    fn macos_keychain_roundtrip_keeps_tokens_out_of_session_json() {
        use super::{KeyringStore, SavedLoginCredential};
        use std::sync::Arc;
        let service = format!("com.hghubx.test.session.{}", std::process::id());
        let dir =
            std::env::temp_dir().join(format!("hghubx-keyring-session-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Arc::new(KeyringStore::new(&service));
        let first = SessionStore::new();
        first.attach_keyring_store(store.clone());
        first.bind(dir.clone());
        first.set(
            "https://account.example",
            "keychain-session-token".into(),
            json!({"id": 71}),
        );
        assert!(first.secure_session_persisted());
        let raw = std::fs::read_to_string(dir.join("session.json")).unwrap();
        assert!(!raw.contains("keychain-session-token"));

        let second = SessionStore::new();
        second.attach_keyring_store(store.clone());
        second.bind(dir.clone());
        assert_eq!(
            second.token("https://account.example").as_deref(),
            Some("keychain-session-token")
        );
        let credential = SavedLoginCredential {
            username: "fixture".into(),
            password: "secret-fixture".into(),
            user_id: 71,
            origin: "https://account.example".into(),
        };
        second.save_login_credential(&credential).unwrap();
        let other = SavedLoginCredential {
            username: "other".into(),
            password: "other-provider-secret".into(),
            user_id: 71,
            origin: "https://other-provider.example".into(),
        };
        second.save_login_credential(&other).unwrap();
        let candidates = second.login_credential_candidates(71).unwrap();
        assert_eq!(
            candidates.len(),
            2,
            "same numeric IDs across sources must be kept separately"
        );
        assert!(candidates
            .iter()
            .any(|item| item.origin == "https://account.example"
                && item.password == "secret-fixture"));
        assert!(candidates
            .iter()
            .any(|item| item.origin == "https://other-provider.example"
                && item.password == "other-provider-secret"));
        assert!(
            second.login_credential_candidates(72).unwrap().is_empty(),
            "another user must not read these credentials"
        );
        second
            .clear_login_credential(71, "https://account.example")
            .unwrap();
        let remaining = second.login_credential_candidates(71).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].origin, "https://other-provider.example");
        second
            .clear_login_credential(71, "https://other-provider.example")
            .unwrap();
        second.clear();
        assert!(second.secure_session_persisted());
        let _ = store.delete("hghubx.session.token.v1");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(not(target_env = "ohos"))]
    #[test]
    fn login_credentials_are_scoped_by_user_and_origin() {
        let store = SessionStore::new();
        attach_test_keyring(&store);
        let first = SavedLoginCredential {
            username: "same-id-provider-a".into(),
            password: "secret-a".into(),
            user_id: 71,
            origin: "https://provider-a.example".into(),
        };
        let second = SavedLoginCredential {
            username: "same-id-provider-b".into(),
            password: "secret-b".into(),
            user_id: 71,
            origin: "https://provider-b.example".into(),
        };
        store.save_login_credential(&first).unwrap();
        store.save_login_credential(&second).unwrap();
        let candidates = store.login_credential_candidates(71).unwrap();
        assert_eq!(candidates.len(), 2);
        assert!(candidates
            .iter()
            .any(|item| item.origin == first.origin && item.password == first.password));
        assert!(candidates
            .iter()
            .any(|item| item.origin == second.origin && item.password == second.password));
        assert!(store.login_credential_candidates(72).unwrap().is_empty());
        store.clear_login_credential(71, &first.origin).unwrap();
        let remaining = store.login_credential_candidates(71).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].origin, second.origin);
        store.clear_login_credential(71, &second.origin).unwrap();
        assert!(store.login_credential_candidates(71).unwrap().is_empty());
    }

    #[cfg(not(target_env = "ohos"))]
    #[test]
    fn session_json_never_serializes_the_access_token() {
        let session = Session {
            origin: "https://account.example".into(),
            token: "must-not-leak-to-json".into(),
            user: json!({"id": 8}),
            revision: 4,
        };
        let serialized = serde_json::to_string(&session).unwrap();
        assert!(!serialized.contains("must-not-leak-to-json"));
        assert!(serialized.contains("account.example"));
    }

    #[cfg(not(target_env = "ohos"))]
    #[test]
    fn unavailable_keyring_keeps_legacy_session_file_for_retry() {
        let dir = std::env::temp_dir().join(format!(
            "hghubx-legacy-session-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("session.json");
        let legacy = json!({
            "origin": "https://legacy.example",
            "token": "legacy-token-kept-until-keyring-migration",
            "user": {"id": 8}
        });
        std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
        let store = SessionStore::new();
        store.bind(dir.clone());
        assert_eq!(
            store.token("https://legacy.example").as_deref(),
            Some("legacy-token-kept-until-keyring-migration")
        );
        let after = std::fs::read_to_string(&path).unwrap();
        assert!(
            after.contains("legacy-token-kept-until-keyring-migration"),
            "failed migration must not destroy the only durable credential copy"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn trusted_rebase_keeps_metadata_unmodified_when_keyring_is_unavailable() {
        let dir = std::env::temp_dir().join(format!(
            "hghubx-session-rebase-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = SessionStore::new();
        store.bind(dir.clone());
        store.set(
            "https://primary.example",
            "secret-token".into(),
            json!({"id": 1}),
        );
        assert!(store.rebase_if_trusted("https://mirror-a.example", trusted_pair));
        let on_disk: Session =
            serde_json::from_str(&std::fs::read_to_string(dir.join("session.json")).unwrap())
                .unwrap();
        assert!(
            on_disk.origin.is_empty(),
            "metadata must not be advanced when secure token persistence is unavailable"
        );
        assert!(
            on_disk.token.is_empty(),
            "session.json must never persist the access token"
        );
        assert_eq!(
            store.stored_origin().as_deref(),
            Some("https://mirror-a.example")
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rebase_refuses_untrusted_endpoints_in_both_directions() {
        for (old_origin, new_origin) in [
            // Trusted -> custom/untrusted must not hand the token over.
            ("https://primary.example", "https://custom.example"),
            // Custom/untrusted -> trusted must not smuggle credentials in either.
            ("https://custom.example", "https://primary.example"),
            // Unknown mirror -> trusted mirror.
            ("https://unpublished.example", "https://mirror-a.example"),
        ] {
            let store = SessionStore::new();
            store.set(old_origin, "secret-token".into(), json!({"id": 1}));
            let before = store.snapshot(old_origin).unwrap();
            assert!(
                !store.rebase_if_trusted(new_origin, trusted_pair),
                "{old_origin} -> {new_origin}"
            );
            // Session untouched: same origin, token, identity epoch.
            assert_eq!(store.token(old_origin).as_deref(), Some("secret-token"));
            assert_eq!(store.token(new_origin), None);
            assert!(store.is_current(&before));
            assert_eq!(store.revision(), before.revision);
        }
    }

    #[test]
    fn rebase_on_empty_session_is_a_noop() {
        let store = SessionStore::new();
        assert_eq!(store.stored_origin(), None);
        let revision = store.revision();
        assert!(!store.rebase_if_trusted("https://mirror-a.example", trusted_pair));
        assert_eq!(store.revision(), revision);
        // Legacy sessions without origin stay unassigned and cannot be rebased.
        *store.current.lock().unwrap() =
            serde_json::from_str(r#"{"token":"legacy","user":{"id":1}}"#).unwrap();
        assert_eq!(store.stored_origin(), None);
        assert!(!store.rebase_if_trusted("https://primary.example", trusted_pair));
        assert_eq!(store.token("https://primary.example"), None);
    }

    #[test]
    fn rebase_to_the_same_origin_keeps_the_revision() {
        let store = SessionStore::new();
        let origin = "https://primary.example";
        store.set(origin, "secret-token".into(), json!({"id": 1}));
        let before = store.snapshot(origin).unwrap();
        assert!(store.rebase_if_trusted(origin, trusted_pair));
        assert!(store.is_current(&before));
        assert_eq!(store.revision(), before.revision);
    }

    #[test]
    fn rebase_or_clear_keeps_trusted_and_drops_untrusted() {
        let store = SessionStore::new();
        store.set(
            "https://primary.example",
            "secret-token".into(),
            json!({"id": 1}),
        );
        store.rebase_or_clear("https://mirror-a.example", trusted_pair);
        assert_eq!(
            store.token("https://mirror-a.example").as_deref(),
            Some("secret-token")
        );
        // Untrusted target: the session is dropped, never handed over.
        store.rebase_or_clear("https://custom.example", trusted_pair);
        assert_eq!(store.token("https://mirror-a.example"), None);
        assert_eq!(store.token("https://custom.example"), None);
        assert!(store.stored_origin().is_none());
    }

    #[tokio::test]
    async fn boot_reconcile_verifies_stored_mirror_even_when_current_line_is_fixed() {
        let store = SessionStore::new();
        store.set(
            "https://mirror-a.example",
            "secret-token".into(),
            json!({"id": 1}),
        );
        let published = std::sync::Mutex::new(Vec::<String>::new());
        store
            .reconcile_with(
                "https://primary.example",
                || "https://primary.example".to_string(),
                |origin| {
                    origin == "https://primary.example"
                        || published.lock().unwrap().iter().any(|item| item == origin)
                },
                |origin| {
                    if origin != "https://primary.example" {
                        published
                            .lock()
                            .unwrap()
                            .push("https://mirror-a.example".into());
                    }
                    std::future::ready(())
                },
            )
            .await;
        assert_eq!(
            store.token("https://primary.example").as_deref(),
            Some("secret-token")
        );
    }

    #[test]
    fn boot_keeps_a_session_bound_to_the_current_line_when_publisher_refresh_fails() {
        // 2.2.0 反馈：启动时发布页验证失败不得把绑在当前线路的会话报成登出；
        // edge 的「未验证镜像不发 token」仍然 fail closed。
        assert!(boot_credentials_visible(true, false, true));
        assert!(!boot_credentials_visible(true, false, false));
        assert!(boot_credentials_visible(true, true, false));
        assert!(boot_credentials_visible(false, false, false));
    }
}
