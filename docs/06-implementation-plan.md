# 06 — Implementation Plan & Current Status

> Audit baseline: 2026-12-05 · `main` commit `eb3cf93f346f07f15194e3b00a8587998aa466ad` · live implementation updates are recorded below. Standard v3.4.1 · TV config v3.4.0

## 1. Current Progress Summary

The repository is a feature-bearing application, not an empty scaffold. Core areas include React/Tauri app shell, source plugin runtime, browsing/playback, account integration, local persistence, network policy, separate Android TV edition, LAN sync, localization and release workflows.

- 114 Tauri IPC commands are registered in `src-tauri/src/lib.rs`.
- 395 source-like files were counted under `src/`, `src-tauri/`, `scripts/` and `tests/` (excluding `node_modules`, `.git`, `dist`, build outputs and lockfiles).
- 78 test/fixture files were found under `scripts/` and `tests/`; this is a file count, not a test-case count.
- No actual TODO/FIXME/XXX/todo!/unimplemented! markers were found in source/scripts/workflows at this snapshot; a missing-command fallback exists in TV library migration.
- Working tree was clean at audit start; HEAD matched `origin/main`.

File counts and static inspection are not equivalent to passing device acceptance on every platform.

## 2. Completed Areas — [DONE]

1. **Application shell & startup** — Standard startup gate, usage agreement, source gate, root provider and error boundaries.
   - Evidence: `src/main.tsx`, `src/app/AcceptedApp.tsx`, `src/app/App.tsx`.
2. **Source plugin lifecycle** — Manifest validation, QuickJS runtime, import/activate/remove/rollback/update/test/share code.
   - Evidence: `src-tauri/src/source/`, `docs/source-plugins/`, `sdk/source-plugin/v1/`.
3. **Content browsing & playback** — Feed, search, categories, topics/tags, author/user, details, posts, HLS/MP4/HEVC and local media transport.
   - Evidence: `src/features/`, `src-tauri/src/api/`, `src-tauri/src/media/`.
4. **Account integration & local library** — Login/register/logout, origin-bound sessions, guest/account data, history/favorites/interactions.
   - Evidence: `src/shared/model/accountData.ts`, `src-tauri/src/session.rs`.
5. **Network and diagnostics** — Strict URL policy, proxy, line selection, cache, debug/playback diagnostics.
   - Evidence: `src-tauri/src/network_policy.rs`, `src-tauri/src/net/`, `src-tauri/src/cache.rs`.
6. **TV edition & LAN sync** — Remote focus, TV library/catalog IndexedDB, QR/code pairing, peer store and sync commands.
   - Evidence: `src/tv/`, `src-tauri/src/source/lan_push.rs`, `src-tauri/src/source/peer_store.rs`.
7. **Localization and visual system** — zh-CN, zh-TW, English, Thai; Standard dark/light; TV dark.
   - Evidence: `src/shared/i18n/`, `src/styles/ios.css`, `src/tv/tv.css`.
8. **Build/release automation** — CI, TV CI, Test Preview, Standard Release, TV Release and Telegram notification workflows.
   - Evidence: `.github/workflows/`, `Makefile`.

## 3. In Progress / Remaining Work

### P0 — Security and trust decisions

> Native session tokens and saved account credentials now use an OS credential store on macOS, iOS, Windows, Linux and Android. HarmonyOS has no backend in the selected keyring adapter and remains a documented compatibility exception; it requires a dedicated HarmonyOS secure-storage integration before that platform can pass the production security gate. Linux requires an active Secret Service (GNOME Keyring/KWallet); no plaintext fallback is used when it is unavailable.

| Status | Work | Why / Evidence | Acceptance criteria |
|---|---|---|---|
| [DONE] | Enforce source trust policy | Built-in keys remain empty until an upstream-controlled list is authorized. User-pinned Ed25519 public keys are stored locally and verified independently; directory fingerprints are advisory only; strict mode rejects unsigned/self-signed packages for future imports/updates. | Trusted key enrollment, signature verification and strict-mode cases are covered by source regression tests; official curated keys remain an owner-controlled data decision |
| [DONE*] | Protect saved credentials | New credentials are saved to a hashed per-user-and-origin OS credential entry through Rust-only commands; legacy localStorage values are migrated during session restoration only after secure write, preserving their original origin and removing the plaintext entry. Native re-login never returns password material to WebView. | macOS/iOS/Windows/Linux/Android implementation; HarmonyOS remains a documented exception; run platform security acceptance before release |
| [DONE*] | Protect native session token | Session token is scoped by origin + user ID and stored in the OS credential store. `session.json` only persists non-secret metadata on supported platforms; old tokens are migrated where possible. | macOS/iOS/Windows/Linux/Android implementation; HarmonyOS remains a documented exception; OS-store unavailable is fail-closed for new logins |
| [WIP] | HarmonyOS secure-storage backend | The selected keyring adapter has no OpenHarmony backend; HarmonyOS currently retains legacy session-file compatibility and cannot save silent-login passwords. | Implement an OS-native backend, migrate legacy session/password state safely, and test on an actual HarmonyOS device before enabling the same production gate |
| [DONE*] | Define TV PIN security level | Explicitly scoped as a convenience lock, not a security boundary: local digest remains user-tamperable. Replaced weak Math.random salt fallback with fail-closed Web Crypto RNG; failed-attempt counter and 15-second lockout now persist across app reloads. | Manual/device acceptance still required; stronger threat model needs native PIN verification and OS-protected attempt state before claiming tamper resistance |

### P1 — Functional contract closure

| Status | Work | Why / Evidence | Acceptance criteria |
|---|---|---|---|
| [DONE] | Close TV migration acknowledgement | TV library migration is owned by one IndexedDB read-write transaction; the library rows and completion marker commit atomically. Removed the obsolete, unregistered native acknowledgement call from `src/tv/library.ts`. | No phantom IPC; interrupted transactions remain retryable and the local marker prevents duplicate import |
| [DONE] | Validate source capability matrix | `SourceCapabilities::supports_method` binds optional methods to manifest capability flags and runtime rejects undeclared methods before QuickJS execution. Regression tests cover enabled/disabled and legacy topics behavior. | Optional methods follow the v1 manifest contract; core methods and line probes remain callable |
| [DONE] | Confirm account sync contract | Documented in `docs/subsystems/storage-and-preferences.md`: account cache is scoped by origin + user; dirty history is queued and retried; remote history is merged by timestamp while local in-flight edits win; delete calls are chunked and never send an empty delete-all request; unsupported source methods disable repeated background sync without deleting local cache. | Offline/error states preserve local data and surface sync status; conflicts and unsupported methods have explicit behavior |
| [WIP] | Verify TV ↔ phone sync on devices | Pairing/storage/merge code exists; device/network interoperability remains a runtime concern | Test fresh pairing, reconnect, source changes, duplicate sync and interrupted transfer |

### Security audit snapshot — 2026-12-05

- `pnpm audit --audit-level=moderate`: no known advisories reported by the configured package registry.
- `cargo audit --file src-tauri/Cargo.lock`: no vulnerability with a fixed upgrade was reported, but six RustSec warnings remain: `glib 0.18.5` (`RUSTSEC-2024-0429`, unsound iterator implementation); unmaintained `chrono 0.4.45` (`RUSTSEC-2026-0543`), `proc-macro-error 1.0.4` (`RUSTSEC-2024-0370`), `zbus_names 4.3.5` (`RUSTSEC-2026-0371`), `zvariant 5.15.1` (`RUSTSEC-2026-0370`) and `zvariant_derive 5.15.1` (`RUSTSEC-2026-0372`). The advisory database currently lists no fixed version for the five unmaintained crates.
- `glib` is pulled by the GTK 0.18 / WebKitGTK stack selected by Tauri/Wry for Linux; upgrading just `glib` to 0.20 is outside the parent crates' `0.18` semver range and would risk an incompatible GTK binding mix. This needs a coordinated upstream Tauri/Wry GTK dependency update and Linux CI/device validation. The `proc-macro-error` warning is also in that GTK macro chain.
- `zbus_names`/`zvariant` are transitive through `zbus` used by Tauri opener/single-instance integration. `chrono` is transitive through `serde_with` in `tauri-utils`. These are upstream dependency maintenance items, not direct first-party dependencies.
- The yanked `pin-project-lite 0.2.17` lock entry was safely updated to `0.2.19`; a repeat audit no longer reports it.
- This is an advisory snapshot, not a penetration test. Keep Linux production acceptance open until the upstream GTK unsoundness is resolved or an explicitly reviewed mitigation/exception is accepted.

### P2 — Release / operations / product definition

| Status | Work | Why / Evidence | Acceptance criteria |
|---|---|---|---|
| [WIP] | Release signing and updater operations | Preflight now checks Android keystore presence/alias and blocks stable formal releases without the desktop updater public/private key before packaging. Real repository secret values/certificate custody and signed update/rollback are still unverified. | Configure and protect the production keys; run signed artifact install/update/rollback; verify key rotation/recovery |
| [WIP] | Resolve/accept upstream Linux GTK advisory | `cargo audit` reports `glib 0.18.5` RUSTSEC-2024-0429 through Tauri/Wry GTK 0.18; upgrading glib alone is incompatible with the locked GTK binding family. | Track coordinated upstream Tauri/Wry upgrade or document an explicit, reviewed Linux exception; re-audit and test Linux playback/window lifecycle |
| [WIP] | Platform hardware acceptance | Standard Android arm64 Debug APK and TV arm64 Debug APK both built; both package IDs verified and launched on connected Xiaomi Mi 8 Lite without app FATAL EXCEPTION. TV generic-phone smoke is not Android TV acceptance. | Still need actual Android TV remote/D-pad test, LAN phone↔TV transfer, iOS, macOS, Windows, Linux and HarmonyOS install/playback/update matrix |
| [WIP] | Document local data lifecycle | Several JSON/localStorage/IndexedDB stores and migrations; no complete backup/export/restore bundle exists | Define backup/export/reset/retention policy and implement versioned backup/restore contract without exporting session tokens or passwords |
| [WIP] | Finalize design/locale defaults | Current design is iOS-inspired; default locale is zh-CN | Owner confirms brand direction, default language and accessibility requirements |
| [DONE] | TODO/FIXME inventory scan | No explicit TODO/FIXME/XXX/todo!/unimplemented! markers found in source/scripts/workflows | Re-run this scan during each audit and add new work items to this plan or owning subsystem docs |

## 4. Recommended Execution Order

1. **Owner decisions** — confirm default locale/design direction and final production platform matrix.
2. **Security remediation** — Source Trust, secure credential/session storage on supported OS targets, and TV PIN convenience-lock policy implemented with regression tests; HarmonyOS backend remains.
3. **TV migration contract** — obsolete acknowledgement IPC removed; IndexedDB transaction owns atomic migration marker.
4. **Plugin/API contract acceptance** — capability matrix, account sync semantics and unsupported-method behavior closed and regression tested.
5. **Device acceptance** — Standard and TV Android arm64 APK builds/launch smoke done on a phone; still require Android TV hardware and phone↔TV LAN transfer acceptance.
6. **Release readiness** — signing secret/key custody, signed artifact verification, updater install/rollback and dependency audit remain.
7. **Documentation closure** — keep all six audit docs and subsystem docs synchronized with tested implementation.

## 5. Phase / Roadmap Status

No formal phase numbering or approved future milestone schedule was found in current code or checked-in project docs. The priority sequence above is derived from concrete code gaps and release/security dependencies, not an owner-approved business roadmap.

- [ASK THE OWNER: มี phase/milestone names, release dates หรือ version targets ที่ต้องใช้แทน priority P0/P1/P2 หรือไม่?]
- [ASK THE OWNER: ต้องการให้ Production Release gate บังคับผ่าน platform/device matrix ใดบ้าง?]
- [ASK THE OWNER: ใครเป็นผู้ดูแล signing key custody, recovery และ release approval?]

## 6. Audit Limitations

- Scope: tracked/source files and configuration under repository root, excluding `node_modules`, `.git`, `dist`, build outputs, lockfiles and binary assets.
- Inspected configs include `package.json`, `pnpm-workspace.yaml`, `vite.config.ts`, TypeScript config, Rust Cargo/Tauri configs, capabilities, Makefile, workflows and README.
- Inspected app navigation/state, Tauri command registry, source manifest/runtime/store/verifier, account/session, local storage, TV IndexedDB and style tokens.
- Environment inventory records key names only; no secret values were included.
- This is a codebase audit, not a penetration test or physical-device acceptance report.
