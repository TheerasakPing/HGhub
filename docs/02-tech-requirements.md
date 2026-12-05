# 02 — Technical Requirements Document

> Audit snapshot: 2026-12-05 · Commit `eb3cf93f346f07f15194e3b00a8587998aa466ad` · config values inspected; secret values are intentionally excluded.

## 1. Technology Stack

| Layer | Technology / Version | Evidence |
|---|---|---|
| Language | TypeScript 5.9.3; Rust edition 2021, rust-version 1.90 | `package.json`, `src-tauri/Cargo.toml` |
| Runtime | Node.js 22, pnpm 10 for development; Rust/Tokio native runtime | `CONTRIBUTING.md`, `src-tauri/Cargo.toml` |
| Frontend | React 19.2.6, React DOM 19.2.6 | `package.json` |
| App shell | Tauri 2; CLI 2.10.1; API ^2.12.4 | `package.json`, `src-tauri/Cargo.toml` |
| Bundler | Vite 7.3.7, @vitejs/plugin-react 5.1.1 | `package.json`, `vite.config.ts` |
| Styling | Tailwind CSS 4.1.17, @tailwindcss/vite 4.1.17, custom CSS variables | `package.json`, `src/index.css`, `src/styles/ios.css` |
| Media | hls.js 1.6.19; native Rust/platform media paths | `package.json`, `src-tauri/src/media/` |
| Sanitization | DOMPurify 3.5.0 | `package.json` |
| Utilities | jsqr ^1.4.0, pinyin-pro 3.29.5 | `package.json` |
| Rust core | serde/serde_json, reqwest 0.12, Tokio 1, rquickjs 0.14, ring 0.17, url 2, sha2/hex | `src-tauri/Cargo.toml` |
| Secure credentials | `tauri-plugin-keyring-store` 0.3.2; OS credential store on macOS/iOS/Windows/Android and Linux Secret Service | `src-tauri/Cargo.toml`, `src-tauri/src/session.rs` |
| Database / ORM | No SQL DB or ORM detected; localStorage, IndexedDB and native JSON files | `src/shared/storage/storage.ts`, `src/tv/library.ts`, `src-tauri/src/source/store.rs` |
| Auth | No OAuth/JWT framework; source-delegated login and origin-bound SessionStore | `src-tauri/src/account_api.rs`, `src-tauri/src/session.rs` |
| Queue / broker | No external broker; in-process Tokio tasks, Semaphore and JoinSet | `src-tauri/src/source/commands.rs` |
| Build / deploy | GitHub Actions, Tauri bundling, GitHub Releases, Telegram release notification | `.github/workflows/` |
| Container | No Dockerfile/docker-compose, pyproject.toml or go.mod found | Root config scan |

### Platform/build configuration

- Standard version: `3.4.1`; app id `com.hghubx.app`; Android minSdk 24.
- Android TV version: `3.4.0`; app id `com.hghubx.tv`; separate build/release flow.
- iOS minimum: 15.0.
- Node 22, pnpm 10 and Rust 1.90 are documented development requirements.
- Vite compatibility targets include Chrome 66 and Safari 14.1; CSS targets Chrome 66 and Safari 13.

Evidence: `package.json`, `CONTRIBUTING.md`, `vite.config.ts`, `src-tauri/tauri.conf.json`, `src-tauri/tauri.tv.conf.json`, `src-tauri/tauri.ios.conf.json`.

## 2. Environment Variables

> รายการต่อไปนี้เป็นชื่อ key และหน้าที่เท่านั้น ไม่มีการอ่านหรือใส่ค่า secret จริง

| Variable | Scope | Purpose / Evidence |
|---|---|---|
| `HGHUBX_PROXY` | Runtime | Explicit HTTP/SOCKS proxy override; `src-tauri/src/net/proxy_env.rs` |
| `HGHUBX_STRICT` | Runtime | Strict network policy override; default is enabled; `src-tauri/src/network_policy.rs` |
| `HGHUBX_TEST_COVER_URL` | Test | Optional cover-image test URL; `src-tauri/src/media/image.rs` |
| `HGHUBX_TEST_MEDIA_URL` | Test | Optional media test URL; `src-tauri/src/net/tests.rs` |
| `HGHUBX_TEST_HLS_URL` | Test | Optional HLS test URL; `src-tauri/src/media/mod.rs` |
| `HGHUBX_TEST_MEDIA_OUTPUT` | Test | Test output configuration read through environment-prefix helper; `src-tauri/src/env.rs` |
| `HGHUB_*` | Legacy compatibility | Legacy prefix fallback for supported suffixes; new `HGHUBX_*` takes precedence; `src-tauri/src/env.rs` |
| `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY` and lowercase forms | Runtime | Proxy environment detected/consumed by reqwest; `src-tauri/src/net/proxy_env.rs` |
| `TAURI_DEV_HOST` | Development | Vite HMR host / allowed development origin; `vite.config.ts`, `src-tauri/src/lib.rs` |
| `VITE_APP_EDITION` | Build | Selects Standard or TV edition; `src/edition.ts`, `vite.config.ts` |
| `HGHUBX_APP_VERSION` | Build/runtime | App version override; fallback uses Cargo package version; `src-tauri/src/updater.rs` |
| `TAURI_UPDATER_PUBLIC_KEY` | Release | Public key for signed desktop updater metadata; `scripts/desktop-updater-release.mjs` |
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `TAURI_SIGNING_PRIVATE_KEY_PATH` | Release secret/runtime | Desktop updater signing inputs; `scripts/desktop-updater-release.mjs` |
| `ANDROID_KEY_BASE64`, `ANDROID_KEY_ALIAS`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_PASSWORD` | Release secret | Android/TV APK signing inputs; `.github/workflows/release.yml`, `.github/workflows/tv-release.yml` |
| `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` | Release secret | Telegram release notification; `.github/workflows/telegram-release.yml` |
| `GITHUB_TOKEN` | CI secret | GitHub API/workflow actions; `.github/workflows/` |
| `BROWSER_EXECUTABLE` | Test | Optional Playwright browser binary override; `scripts/test-*.mjs` |
| `FFMPEG_PATH` | Test | Optional FFmpeg binary for generated playback fixtures; `scripts/test-playback.mjs`, `scripts/test-tv-remote.mjs` |
| `NETWORK_SETTINGS_ROOT` | Test | Optional repository root override for network settings tests; `scripts/test-network-settings.mjs` |
| `COMMIT_SHA`, `SHORT_SHA`, `SHOULD_BUILD` | CI | Test-branch build decision and commit metadata; `.github/workflows/sync-test-branch.yml` |
| `TAG_SHA`, `CUR_BODY`, `SELECTED_PLATFORMS`, `PATCHED_NOTES` | CI | Test Preview release/tag metadata and generated notes; `.github/workflows/test-preview.yml` |
| `PATH` | Runtime/CI | Executable lookup and test harness environment |
| `CARGO_CFG_TARGET_OS`, `CARGO_MANIFEST_DIR`, `CARGO_PKG_VERSION` | Cargo build | Target OS, manifest root and package version injected by Cargo; `src-tauri/build.rs`, `src-tauri/src/updater.rs` |
| `ANDROID_HOME`, `NDK_HOME`, `LIBCLANG_PATH`, `BINDGEN_EXTRA_CLANG_ARGS_*`, `HARMONY_TOOLS_DIR` | CI build | SDK/NDK/Clang/Harmony toolchain paths and bindgen target arguments created by setup actions/workflows |
| `TEST_NOTES_PATH` | CI script | Test release notes output path; `scripts/sync-test-branch.mjs` |
| `AUTO_LABELED_PR`, `REVOKED_AUTHOR` | CI script | Test-branch policy state; `scripts/sync-test-branch.mjs` |
| `GITHUB_API_URL`, `GITHUB_EVENT_NAME`, `GITHUB_EVENT_PATH`, `GITHUB_OUTPUT`, `GITHUB_ENV`, `GITHUB_PATH`, `GITHUB_REF`, `GITHUB_REF_NAME`, `GITHUB_REPOSITORY`, `GITHUB_REPOSITORY_OWNER`, `GITHUB_RUN_ID`, `GITHUB_SHA`, `GITHUB_STEP_SUMMARY` | GitHub Actions | Standard workflow metadata/output paths read by scripts and workflows |
| `GST_PLUGIN_FEATURE_RANK` | Linux runtime | Decoder feature ranking for Intel-display + NVIDIA hybrid GPU; `src-tauri/src/main.rs` |

No `.env` or `.env.example` was found in the root/config scan. The environment contract is currently distributed across Rust helpers, Vite config, scripts and workflow YAML.

## 3. Architecture & Dependencies

```mermaid
flowchart TD
  UI["React + TypeScript UI"] --> IPC["Tauri IPC invoke"]
  IPC --> HOST["Rust host / 117 registered commands"]
  HOST --> API["API command facade"]
  API --> SRC["Active source plugin"]
  SRC --> QJS["QuickJS runtime"]
  QJS --> EXT["Declared HTTPS origins / upstream APIs"]
  HOST --> NET["reqwest + proxy + DNS + strict URL policy"]
  HOST --> MEDIA["Local media protocol: img / hls / seg"]
  MEDIA --> CDN["Upstream media/CDN"]
  HOST --> LOCAL["Native app-data JSON files"]
  HOST --> KEYRING["OS credential store: session token + saved login"]
  UI --> WEB["localStorage / IndexedDB"]
  HOST --> LAN["LAN phone-TV pairing and sync"]
  HOST --> RELEASE["GitHub Releases updater"]
  CI["GitHub Actions"] --> ART["Platform build artifacts"]
```

### Request path

1. UI wrappers in `src/shared/api/api.ts` invoke named Tauri IPC commands.
2. Rust command handlers in `src-tauri/src/api/` validate session/context and dispatch via `Api::source_call` or `Api::account_source_call`.
3. `src-tauri/src/source/runtime.rs` invokes methods in the active QuickJS source plugin. Manifest capabilities and network origin lists define the declared contract.
4. Media uses the local `hg` protocol and Rust media handlers; iOS/Linux have platform-specific native bridges.
5. Preferences/library data use WebView storage; source packages, security, diagnostics and paired peers use app-data files. On supported OS targets, session tokens and saved login credentials are accessed from the OS credential store through Rust-only APIs; `session.json` retains session metadata. HarmonyOS remains a secure-storage exception.

There is no application HTTP REST server/router. Remote content endpoints are defined by user-imported plugins and their upstream services.

## 4.2 Dependency advisory snapshot (2026-12-05)

`pnpm audit --audit-level=moderate` reported no known vulnerabilities. `cargo audit` reported six allowed advisories in transitive dependencies: one unsoundness notice for Linux GTK's `glib 0.18.5` (`RUSTSEC-2024-0429`) and five unmaintained crates (`chrono`, `proc-macro-error`, `zbus_names`, `zvariant`, `zvariant_derive`). The yanked `pin-project-lite 0.2.17` entry was updated to `0.2.19` and no longer appears. See `docs/06-implementation-plan.md` for the parent dependency paths and upstream compatibility limitation.

## 4. Technical Debt & Risks

- Local acceptance evidence (2026-12-05): Standard Android arm64 Debug APK and Android TV arm64 Debug APK both built using the Android NDK and Rustup toolchain. Both launched on the connected Xiaomi Mi 8 Lite; TV package smoke is generic Android only, not Android TV hardware acceptance.
- The keyring adapter has compiled on macOS and Android, with a live macOS Keychain round-trip. Windows/Linux/iOS/HarmonyOS secure-storage acceptance is not yet complete.

| Priority | Finding | Evidence | Impact / Recommendation |
|---|---|---|---|
| P0 | Official bundled publisher key list is intentionally empty; user-pinned Ed25519 keys and strict-mode enforcement are implemented | `src-tauri/src/source/verify.rs`, `src-tauri/src/source/commands.rs` | Keep official key onboarding tied to an upstream-controlled independently verifiable fingerprint; do not trust directory metadata alone |
| P0* | Saved passwords are stored in hashed per-user + per-origin OS credential entries and a native origin index; WebView retains only a legacy migration key | `src-tauri/src/session.rs`, `src-tauri/src/account_api.rs`, `src/shared/model/accountData.ts` | macOS Keychain tested live; Android compiled and app launch-tested; Windows/Linux/iOS security acceptance and HarmonyOS backend remain |
| P0* | Session token is omitted from `session.json` serialization and stored in the OS credential store on supported platforms; legacy token migration preserves the old file if the OS store is unavailable | `src-tauri/src/session.rs` | macOS live Keychain round-trip; Android build/launch accepted; HarmonyOS remains an explicit compatibility exception |
| P1* | TV PIN is a 4-digit convenience lock with Web Crypto salt and persistent five-attempt/15-second cooldown; local storage is still tamperable | `src/tv/pinLock.ts`, `src/tv/TvPinGate.tsx` | 13 deterministic regression checks pass; device/D-pad acceptance and stronger native tamper resistance remain open |
| DONE | TV library migration marker commits atomically with migrated rows in IndexedDB; obsolete unregistered acknowledgement IPC was removed | `src/tv/library.ts` | Keep IndexedDB transaction and idempotent retry regression coverage |
| P1 | No complete versioned local-data backup/export/restore bundle exists across localStorage, IndexedDB and native files | Storage inventory in this document and `docs/05-backend-schema.md` | Design a versioned export/import bundle; exclude tokens/passwords and require explicit confirmation for destructive restore |
| P1 | Phone↔TV LAN pairing and sync have code paths but no two-device end-to-end acceptance in this environment | `src-tauri/src/source/lan_push.rs`, `src-tauri/src/source/peer_store.rs` | Test fresh pairing, reconnect, source changes, duplicate sync and interrupted transfer on actual hardware |
| P1 | Production release signing and updater key custody are not verified; workflows now preflight key presence and alias before packaging | `.github/workflows/release.yml`, `.github/workflows/tv-release.yml` | Validate production secrets, signed artifact verification, update and rollback; debug signing is not production signing |
| P2 | Native behavior remains platform-specific; Android phone smoke does not establish Android TV/iOS/macOS/Windows/Linux/HarmonyOS acceptance | `src-tauri/src/lib.rs`, `src-tauri/src/ios_layout.rs`, `src-tauri/src/linux_http.rs` | Maintain a build + install + playback + update matrix per actual target device |

### Test infrastructure

- `make check` includes Rust check/clippy/tests, frontend typecheck/build, i18n, doc links, size budgets, version sync, shell purity and Apple workflow checks.
- `pnpm test:smoke` and `make test-tv` are separate acceptance paths.
- 78 test/fixture files were inventoried under `scripts/` and `tests/`; this is a file count, not a test-case count.
- Search for TODO/FIXME/XXX/todo!/unimplemented! found no actual markers in source/scripts/workflows at this snapshot.

Evidence: `Makefile`, `package.json`, `.github/workflows/ci.yml`, `.github/workflows/tv.yml`.

## 5. Owner Decisions

- [ASK THE OWNER: ยืนยันว่าไม่ต้องมี first-party backend/server และให้ source plugin เป็นผู้ให้บริการข้อมูลทั้งหมดหรือไม่?]
- [DONE BY IMPLEMENTATION: OS credential storage is used for session token and saved password on supported targets; HarmonyOS is the explicit exception requiring its own backend.]
- [DONE BY IMPLEMENTATION: Publisher keys are pinned only after independent fingerprint verification; no official bundled publisher keys are invented.]
- [DONE BY POLICY: TV PIN is a local convenience lock; LAN pairing remains device-acceptance work.]
