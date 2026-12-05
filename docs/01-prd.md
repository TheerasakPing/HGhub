# 01 — Product Requirements Document (PRD)

> Audit snapshot: 2026-12-05 · Repository `TheerasakPing/HGhub` · branch `main` · commit `eb3cf93f346f07f15194e3b00a8587998aa466ad`
> Status: `[DONE]` = implemented; `[WIP]` = implemented with known gaps; `[STUB/TODO]` = scaffold only or not implemented. Code presence does not imply device-level acceptance.

## 1. Overview

HGhubX is a cross-platform video client shell. It does not bundle video sources or site-specific endpoints. Users import third-party source packages or compatible site subscriptions. The React UI calls Tauri IPC; Rust dispatches content methods to the active QuickJS source plugin.

- Standard edition: Windows, macOS, Linux, Android, iOS and HarmonyOS.
- Separate Android TV edition: remote-first UI, local library/catalog and TV-specific navigation.
- Frontend: React + TypeScript; native host: Rust + Tauri 2; source runtime: QuickJS.
- Persistence: WebView localStorage/IndexedDB and native JSON files.
- No first-party HTTP server, SQL database or bundled online content source was found.

Evidence: `README.md`, `src/edition.ts`, `src-tauri/src/api/mod.rs`, `src-tauri/src/source/runtime.rs`, `src-tauri/src/lib.rs`.

## 2. Product Goal & Target Users

README describes the project as a learning/technical-exchange project for personal study/use. It says the app does not provide, store or distribute audiovisual content. The license is PolyForm Noncommercial 1.0.0. Online content requires a user-imported source; an offline demo is available.

Evidence: `README.md`, `LICENSE`, `src/app/startup/SourceOnboarding.tsx`, `src/shared/lib/demoSource.ts`.

- [ASK THE OWNER: กลุ่มผู้ใช้หลักคือใคร และปัญหาหลักที่ผลิตภัณฑ์ต้องแก้คืออะไร?]
- [ASK THE OWNER: ยืนยันเป้าหมาย non-commercial / personal learning ตาม README และ License หรือมีทิศทางผลิตภัณฑ์อื่นในอนาคต?]
- [ASK THE OWNER: แพลตฟอร์มใดเป็น release priority และต้องคง minimum OS/API ตาม config ปัจจุบันหรือไม่?]

## 3. Features Inventory

| Feature | Status | Description | Key Files | Done When / Gaps |
|---|---|---|---|---|
| Startup / usage agreement | [DONE] | Versioned agreement gate; stores accepted version/time locally | `src/main.tsx`, `src/app/startup/LaunchAnimation.tsx`, `src/shared/storage/usageAgreement.ts` | Agreement version change requires re-acceptance |
| Source onboarding | [DONE] | Import package/link/file/share code/subscription; offline demo | `src/app/AcceptedApp.tsx`, `src/app/startup/SourceOnboarding.tsx` | Online content requires an active source |
| Source lifecycle | [DONE] | Import, validate, activate, rollback, remove, export, test and update | `src-tauri/src/source/commands.rs`, `src-tauri/src/source/store.rs` | Preserve package/API compatibility |
| Site subscription import | [DONE] | Parse supported MacCMS/TVBox lists, preview sites, import selected entries | `src-tauri/src/source/subscription.rs`, `src/features/settings/SubscriptionPicker.tsx` | Only documented JSON formats; no TVBox JAR execution |
| Source trust | [DONE] | Ed25519 signature verification, locally pinned trusted publishers, source-directory advisory fingerprints and strict-mode enforcement | `src-tauri/src/source/verify.rs`, `src-tauri/src/source/commands.rs`, `src/features/settings/SourceCenter.tsx` | Official curated built-in key list remains owner-controlled; users must verify fingerprints through an independent channel |
| QuickJS plugin runtime | [DONE] | Dispatch plugin methods through host bridge and declared network origins | `src-tauri/src/source/runtime.rs`, `src-tauri/src/source/manifest.rs` | Actual functions depend on plugin capabilities |
| Home/feed/search | [DONE] | Source-driven feed, original videos, search and hot search | `src/features/feed/`, `src/features/search/`, `src-tauri/src/api/feed.rs` | No content feed without source |
| Catalog/discovery | [DONE] | Categories, channels, rankings, topics, tags, authors and user directory | `src/features/category/`, `src/features/discover/`, `src/features/authors/` | Capability-gated per active source |
| Video detail/playback | [DONE] | Details, episodes, HLS/MP4/HEVC, comments, playback progress and local media routes | `src/features/playback/`, `src-tauri/src/media/`, `src-tauri/src/api/video.rs` | Codec/stream availability depends on source/platform |
| Posts/articles | [DONE] | Post feed/detail/category/comments/like/collect and optional playback | `src/features/posts/`, `src-tauri/src/api/interact.rs` | Requires posts capability |
| Account/interactions | [DONE*] | Login/register/logout/profile, likes, favorites, follows and origin-scoped history sync; saved login credentials now use OS credential storage via Rust-only IPC | `src/features/account/`, `src/shared/model/accountData.ts`, `src-tauri/src/account_api.rs`, `src-tauri/src/session.rs` | macOS/Windows/Linux/Android/iOS adapter; HarmonyOS secure storage remains an exception; source plugin must implement account methods |
| Guest library/preferences | [DONE] | Local favorites/history, tag filters, theme, locale and playback settings | `src/shared/model/store.tsx`, `src/shared/model/contentPreferences.ts` | Local WebView storage; no central cloud sync |
| Network/line/proxy | [DONE] | Fixed/custom/mirror lines, health probes, auto-pick, proxy and strict URL policy | `src-tauri/src/api/lines.rs`, `src-tauri/src/net/`, `src-tauri/src/network_policy.rs` | GNOME PAC is not supported by current manual proxy path |
| Cache/diagnostics | [DONE] | Cache management, network diagnostics, debug/playback logs and export | `src-tauri/src/cache.rs`, `src-tauri/src/net_diag.rs`, `src-tauri/src/playback_log.rs` | Keep secrets and playback URLs redacted |
| Android TV edition | [DONE*] | Separate home/browse/search/library/settings/detail/player, D-pad and PIN gate; arm64 debug APK builds and launches on generic Android phone smoke | `src/tv/TvApp.tsx`, `src/tv/remote.ts`, `src/tv/TvPinGate.tsx` | Actual Android TV hardware/D-pad acceptance still required; PIN is a tamperable convenience lock |
| TV local catalog | [DONE] | Pinyin-initial search index stored in IndexedDB per source | `src/tv/search/index.worker.ts`, `src/tv/search/protocol.ts` | Indexing depends on source data/capabilities |
| Phone-TV LAN sync | [DONE*] | QR/code pairing, peer persistence, source/library/preferences sync | `src-tauri/src/source/lan_push.rs`, `src-tauri/src/source/peer_store.rs` | Implementation exists; fresh pairing/reconnect/interrupted transfer acceptance across actual phone and TV hardware required |
| Localization | [DONE] | zh-CN default, zh-TW, English and Thai dictionaries; 1,488 keys currently kept in parity | `src/shared/i18n/index.ts`, `src/shared/i18n/locales/` | Confirm desired default locale |
| Theme/design system | [DONE] | Standard dark/light tokens and TV dark tokens | `src/styles/ios.css`, `src/index.css`, `src/tv/tv.css` | Official brand guidelines not found |
| Picture enhancement | [DONE] | FSRCNNX/detail and CAS enhancement paths with controls | `src/features/playback/`, `src/shared/model/store.tsx` | GPU/WebView performance varies by platform |
| App updater | [WIP] | GitHub Release checks, Android/TV downloads and desktop updater flow | `src-tauri/src/updater.rs`, `.github/workflows/release.yml`, `.github/workflows/tv-release.yml` | Signing keys/public key and install/rollback acceptance required |
| TV library migration | [DONE] | Local IndexedDB transaction writes migrated rows and completion marker atomically | `src/tv/library.ts` | No native acknowledgement IPC; interrupted transaction can retry without duplicate import |

## 4. Scope Boundaries

No HTTP REST router, server-side database, external queue broker or first-party content provider was found. The native boundary is Tauri IPC; content methods are delegated to the active source plugin. In-process async work uses Tokio.

Evidence: `src-tauri/src/lib.rs`, `src-tauri/src/api/mod.rs`, `src-tauri/src/source/runtime.rs`, `src-tauri/Cargo.toml`.

## 5. Owner Decisions

- [DONE BY IMPLEMENTATION: Source trust uses independently verified locally pinned publisher keys and strict-mode rejection for future unsigned/self-signed imports. Official built-in publisher list remains intentionally empty until an upstream-controlled list is authorized.]
- [DONE BY IMPLEMENTATION: Password/token storage uses the OS credential store on supported platforms; HarmonyOS remains a documented compatibility exception.]
- [DONE BY POLICY: TV PIN is explicitly a convenience lock, not a tamper-resistant security boundary; stronger protection requires a native PIN threat model.]
- [ASK THE OWNER: ต้องการให้ Thai เป็น default locale หรือคง zh-CN ตามโค้ดปัจจุบัน?]
- [ASK THE OWNER: มี roadmap/acceptance criteria หลัง v3.4.1 ที่ต้องจัดลำดับเพิ่มเติมหรือไม่?]
