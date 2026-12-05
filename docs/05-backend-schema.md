# 05 — Backend Schema Document

> HGhubX has no server-side relational database in this repository. This document records native JSON persistence, WebView storage, IndexedDB and TypeScript/Rust contracts found in source.

## 1. Data Model Inventory

### 1.1 WebView localStorage

| Key / Model | Fields / Shape | Constraints / Scope | Evidence |
|---|---|---|---|
| `hghubx_app_v1` | `Persist`: guest data + playback/theme/navigation preferences | JSON; sanitized on load; app-local | `src/shared/model/store.tsx` |
| `hghubx_accounts_v1` | `{version:1, accounts:Record<accountKey,AccountData>}` | Account key scopes origin + user identity; version 1 | `src/shared/model/accountData.ts` |
| `hghubx_source_library_v1` | `{version:1, legacyClaimedBy?, buckets:Record<sourceId,GuestData>}` | Guest data separated by source; version 1 | `src/shared/model/accountData.ts`, `src/shared/storage/storage.ts` |
| `hghubx_credential_v1` (legacy only) | `{username,password,userId,origin}` | One-time migration key only; new credentials are written to hashed per-user + per-origin OS keyring records referenced by a per-user native index. Legacy plaintext is removed after migration attempt. | `src/shared/model/accountData.ts`, `src-tauri/src/session.rs` |
| `hghubx_content_preferences_v1` | `{blockedTags[],pinnedTags[],paused,hideUntagged}` | Tags normalized; pinned list capped | `src/shared/model/contentPreferences.ts` |
| `hghubx_favorite_details_v1` | `{version:2,buckets:{videos,posts}}` | source+guest/user buckets; max 600 entries per kind and 16 buckets | `src/shared/model/favoriteDetailCache.ts` |
| `hghubx_usage_agreement` | `{version,accepted,acceptedAt}` | Acceptance valid only for current agreement version | `src/shared/storage/usageAgreement.ts` |
| `hghubx_locale` | locale id | zh-CN, zh-TW, en, th; default zh-CN | `src/shared/i18n/index.ts` |
| `hghubx_tv_pin_v1` | salted PIN digest + salt record | Optional local TV convenience lock; Web Crypto RNG required; local profile can tamper with it | `src/tv/pinLock.ts` |
| `hghubx_tv_pin_attempts_v1` | `{version:1,failures,blockedUntil}` | Persists five-failure / 15-second cooldown across app reloads; local tampering remains possible | `src/tv/pinLock.ts` |
| `hghubx_theme` / `hghubx_auto_line` | theme / auto-line preference | Legacy migration supported by `readStorage` | `src/shared/storage/storage.ts` |

`GuestData` contains `likes:number[]`, `favs:number[]`, `follows:number[]`, `history:WatchProgress[]`, optional post interactions, episode likes, local history and favorite episode counts.

`WatchProgress` shape: `{id:number, ep:number, t:number, dur:number, at:number}`. Validation requires positive safe-integer id/episode and finite non-negative time/duration/timestamp.

`AccountData` adds `postLikes`, `postFavs`, `dirtyHistory` and `localHistory`. Account cache identity is scoped by origin and user; async responses are guarded by session generation/revision.

Evidence: `src/shared/model/accountData.ts`, `src/shared/model/store.tsx`.

### 1.2 Native app-data JSON

| File | Structure | Constraints / Notes | Evidence |
|---|---|---|---|
| `session.json` | `Session {origin,user}` plus compatibility deserialization for legacy token | On macOS/iOS/Windows/Linux/Android, token is omitted from serialization and stored in OS credential store under an origin+user-scoped key. HarmonyOS currently retains legacy plaintext-token compatibility. | `src-tauri/src/session.rs` |
| `security.json` | `{strict:boolean}` | Strict network policy defaults true unless CLI/env override | `src-tauri/src/network_policy.rs` |
| `sources/registry.json` | `RegistryFile {active_source_id,allow_untrusted,records}` | records map source id to StoredRecord; registry writes atomically | `src-tauri/src/source/store.rs` |
| `sources/<id>/releases/<version>/package.json` | `SourcePackage` | Versioned package; previous version retained for rollback | `src-tauri/src/source/store.rs` |
| `sources/<id>/state.json` | `HashMap<String,String>` | Per-source isolated KV; key max 128 bytes, value max 32 KB, max 64 keys | `src-tauri/src/source/store.rs` |
| `lan_peers.json` | `PeersFile {device_id,peers:PairedPeer[]}` | Maximum 20 peers; pair_key not returned in WebView summaries | `src-tauri/src/source/peer_store.rs` |
| `playback-diagnostics.json` | playback diagnostics snapshot | Native diagnostic export; redaction helpers used for sensitive data | `src-tauri/src/playback_log.rs`, `src-tauri/src/logging.rs` |

`Session` metadata is stored as JSON in the app data directory. On supported OS targets, token is stored by `tauri-plugin-keyring-store` (Login Keychain / Data Protection Keychain, Windows Credential Manager, Linux Secret Service, Android Keystore-backed store); Rust-only commands store/retrieve saved login credentials. A legacy `session.json` token is migrated when the keyring is available; if the store is locked/unavailable, the old file remains intact for retry instead of losing the only durable session. Linux needs an active Secret Service provider. HarmonyOS does not currently have a backend in this adapter and remains a compatibility/security exception. On Unix, JSON metadata file creation requests mode 0600.

`PairedPeer` fields: `pair_id`, `pair_key`, `peer_device_id`, `name`, `last_ip`, `last_port`, `paired_at`, `last_synced_at`. `pair_key` remains inside Rust and is omitted from `PairedPeerSummary`.

### 1.3 Source package contract

`SourcePackage` contains `schemaVersion`, `manifest`, `code`, `updateUrls[]` and optional `signature`.

`SourceManifest` fields include `schemaVersion`, `id`, `name`, `version`, `apiVersion`, `description`, `author`, `runtime`, `network`, `capabilities`, optional `media`, `catalog` and `links`.

- Runtime: `kind` (QuickJS) and `entry`.
- Network: `origins[]`, `mediaOrigins[]`, `publishOrigins[]`; HTTPS URL allowlists.
- Capabilities: home, search, catalog categories/topics/tags/rankings/authors, detail episodes/related/comments, playback HLS/MP4/subtitles, posts, account and lines.
- Package limits in manifest validation: JSON/share code max 512 KB; source code max 256 KB; up to 16 origins per list and 8 update URLs.
- Signature: Ed25519 (`algorithm`, `keyId`, optional `publicKey`, `sig`); classification trusted/self_signed/unsigned.

Evidence: `src-tauri/src/source/manifest.rs`, `src-tauri/src/source/verify.rs`, `docs/rfc/0001-source-contract.md`.

### 1.4 Android TV IndexedDB

**Database: `hghubx-tv-library-v1`, version 1**

- Store `library`, keyPath `key`; row is `TvLibraryEntry {key,content,favorite,progress?}`.
- Store `meta`; stores migration-complete and legacy-source-claim markers.
- `TvContent`: kind (video/post), id, title, cover, coverFallbacks, tags, hot, optional score/description/episodeCount/metadataState.
- `TvProgress`: key, content, part, seconds, duration, updatedAt.
- `metadataOnly()` allowlists fields so temporary playback URLs do not enter library records.

Evidence: `src/tv/library.ts`, `src/tv/model.ts`.

**Database: `hghubx-tv-catalog-v1`, version 1**

- Store `content`, keyPath `[source,key]`, index `source`.
- Indexed row: `{source,key,initials,content:TvContent}`.
- Store `checkpoints`, keyPath `source`.
- `CatalogCheckpoint`: source, channels, count, complete, updatedAt, startedAt, error.
- Worker stores metadata only; article body and playback URLs are excluded.

Evidence: `src/tv/search/index.worker.ts`, `src/tv/search/protocol.ts`.

## 2. ER Diagram — Logical Persistence View

> This is a logical ownership diagram, not a SQL schema. localStorage/IndexedDB/files do not enforce relational foreign keys.

```mermaid
erDiagram
  SOURCE_REGISTRY ||--o{ SOURCE_RECORD : contains
  SOURCE_RECORD ||--o{ SOURCE_PACKAGE : versions
  SOURCE_RECORD ||--o{ SOURCE_KV : owns
  ACCOUNT_CACHE ||--o{ ACCOUNT_DATA : scopes
  SOURCE_GUEST_BUCKET ||--o{ GUEST_DATA : stores
  TV_LIBRARY ||--o{ TV_LIBRARY_ENTRY : contains
  TV_LIBRARY_ENTRY ||--o| TV_PROGRESS : records
  TV_CATALOG ||--o{ INDEXED_CONTENT : indexes
  TV_CATALOG ||--o{ CATALOG_CHECKPOINT : tracks
  PEER_STORE ||--o{ PAIRED_PEER : pairs
  SESSION }o--|| API_ORIGIN : bound_to

  SOURCE_REGISTRY {
    string active_source_id
    boolean allow_untrusted
    map records
  }
  SOURCE_RECORD {
    string id PK
    string name
    string version
    string previous_version
    string api_version
    string runtime_kind
    string origins
    json capabilities
    string signature_status
    uint installed_at
  }
  SOURCE_PACKAGE {
    string source_id
    string version
    uint schema_version
    json manifest
    string code
    json signature
  }
  SOURCE_KV {
    string source_id
    string key
    string value
  }
  API_ORIGIN {
    string origin PK
  }
  SESSION {
    string origin FK
    string token
    json user
    uint revision_runtime_only
  }
  ACCOUNT_CACHE {
    string account_key PK
    uint version
  }
  ACCOUNT_DATA {
    int_array likes
    int_array favs
    int_array follows
    json_array history
    json_array post_interactions
    json dirty_history
  }
  SOURCE_GUEST_BUCKET {
    string source_id PK
  }
  GUEST_DATA {
    int_array likes
    int_array favs
    int_array follows
    json_array history
  }
  TV_LIBRARY {
    string database_name
    uint version
  }
  TV_LIBRARY_ENTRY {
    string key PK
    json content
    boolean favorite
  }
  TV_PROGRESS {
    string key
    string part
    float seconds
    float duration
    uint updated_at
  }
  TV_CATALOG {
    string database_name
    uint version
  }
  INDEXED_CONTENT {
    string source
    string key
    string initials
    json content
  }
  CATALOG_CHECKPOINT {
    string source PK
    json channels
    uint count
    boolean complete
    uint updated_at
    string error
  }
  PEER_STORE {
    string device_id
  }
  PAIRED_PEER {
    string pair_id PK
    string pair_key
    string peer_device_id
    string name
    string last_ip
    uint last_port
    uint paired_at
    uint last_synced_at
  }
```

## 3. Access Control & Authentication

### 3.1 Authentication model

- No central account provider, OAuth/JWT framework or server-side auth middleware was found.
- `api_login` / `api_register` delegate to the active source; native `SessionStore` stores token/user bound to source origin.
- `account_source_call` requires a session snapshot and validates expected user id/origin; it checks that the session is still current after the async source call.
- Content `source_call` passes an optional token where available; source plugin determines whether each method requires login.
- `src-tauri/capabilities/default.json` grants core app/window and clipboard permissions; generic opener commands are not granted.
- No role/permission matrix (admin/editor/member) or remote RBAC endpoints were found. Tauri IPC is the local native boundary, not remote authorization.

Evidence: `src-tauri/src/api/mod.rs`, `src-tauri/src/account_api.rs`, `src-tauri/src/session.rs`, `src-tauri/capabilities/default.json`.

### 3.2 Security observations

- Strict URL policy defaults on; validates HTTP(S), blocks private/loopback/reserved addresses, pins DNS results and checks redirects.
- Source trust uses locally pinned Ed25519 publisher keys and strict-mode enforcement; no upstream-controlled built-in publisher list is bundled until one is authorized. Directory fingerprint fields are advisory and do not establish trust.
- New account credentials are stored through Rust-only commands in hashed per-user + per-origin OS credential entries plus a per-user origin index. `hghubx_credential_v1` is migration-only and removed after migration attempt; silent re-login retrieves secrets only inside Rust. HarmonyOS does not yet have this backend.
- Native session token is stored in OS credential storage on supported targets and excluded from `session.json` serialization; HarmonyOS is the documented exception.
- Peer `pair_key` is kept inside Rust and omitted from UI summaries/logs; the peer JSON file is written under app data directory.
- TV PIN is stored as salt + SHA-256 digest in localStorage; it is a convenience UI gate only, with persistent cooldown and fail-closed cryptographic RNG, not backend authorization or tamper-resistant access control.

Evidence: `src-tauri/src/network_policy.rs`, `src-tauri/src/source/verify.rs`, `src/shared/model/accountData.ts`, `src-tauri/src/session.rs`, `src-tauri/src/source/peer_store.rs`, `src/tv/pinLock.ts`.

## 4. Schema Gaps / Owner Questions

- [ASK THE OWNER: ต้องการ retention/export/backup policy สำหรับ session, credentials, favorites, watch history, source packages และ paired devices อย่างไร?]
- [ASK THE OWNER: ต้องการให้ account/guest data แยกตาม source ตามปัจจุบัน หรือมี data portability ข้าม source?]
- [ACTION: implement and device-test a HarmonyOS secure-storage backend; do not claim P0 secure storage is complete on HarmonyOS until then.]
- [ASK THE OWNER: ต้องการ retention cap หรือ auto-prune policy สำหรับ TV local catalog/library เพิ่มเติมหรือไม่?]
