# Upstream i18n adoption plan

## Decision

Use `zxsos/HGhubX` `main` as the source of truth for the language-pack system. Do not maintain a parallel locale engine in this fork.

Upstream snapshot reviewed for this migration:
- Repository: `zxsos/HGhubX`
- Branch: `main`
- Commit: `e450d9ec3da45cc3566dfebe795e81f7aee39eaa`

Fork preservation point:
- Repository: `TheerasakPing/HGhub`
- Branch: `feat/source-center-trust`
- Integration work branch: `integration/upstream-i18n`

## Important compatibility finding

This is an architectural migration, not a safe file copy.

The fork currently uses a legacy source-text-keyed translator:
- `tr("简体中文原文")`
- built-in locales `zh-CN`, `zh-TW`, `en`, and `th`
- static locale dictionaries under `src/shared/i18n/locales/`
- language selection embedded in `src/features/settings/Settings.tsx`

Upstream now uses semantic message keys and a managed language-pack system:
- canonical semantic keys in `i18n/packs/zh-CN.json`
- built-in `zh-CN`, `zh-TW`, and `en` packs
- community packs downloaded, validated, installed, removed, and selected through Tauri commands
- signed registry verification, SHA-256 verification, fallback dictionaries, progress events, and stale-switch protection
- dedicated language settings and optional quick language bar

The upstream `src/shared/i18n/index.ts` depends on new API types and Tauri commands. Copying it alone would break compilation and would leave the UI unable to install or manage packs.

## Required migration sequence

1. **Semantic catalog foundation**
   - Import upstream `i18n/packs/zh-CN.json`, `zh-TW.json`, and `en.json` unchanged.
   - Import upstream `src/shared/i18n/packs.ts`, `index.ts`, and `backendKeys.ts`.
   - Migrate every legacy `tr("source text")` call to a typed semantic key.
   - Preserve the fork's Thai translation by mapping it to the new semantic keys; do not silently drop Thai or make it dependent on network access.

2. **Native language-pack service**
   - Port upstream `src-tauri/src/i18n_packs/` and `i18n_err.rs`.
   - Wire commands and progress events into the fork's existing Tauri builder without replacing fork-only commands.
   - Review dependency and lockfile changes before applying them.
   - Keep downloads HTTPS-only, bounded, digest-verified, and stored under the app's data directory. Registry Ed25519 verification is conditional on a configured trusted public key; the reviewed upstream snapshot has an empty `TRUSTED_KEYS`, so bootstrap mode fetches the registry directly from the canonical GitHub release origin and does not claim a verified registry signature.

3. **Settings and user experience**
   - Port the dedicated upstream language settings and quick-language UI.
   - Integrate them into the fork's Settings layout rather than replacing the entire Settings page.
   - Keep Thai available as a built-in/offline locale until its semantic-key coverage is complete; then decide whether to retain it as a bundled locale or publish it as a signed official pack.
   - Preserve saved locale behavior and provide safe fallback if a selected community pack is missing.

4. **Tooling and release gates**
   - Port the upstream pack validation, registry generation, preview, and CI workflows.
   - Add a Thai migration/coverage gate and placeholder parity checks.
   - Test desktop, Android first-run agreement, mobile Settings, offline startup, corrupted pack, failed download, signature mismatch, and locale switching races.
   - Run frontend tests, Rust tests, typecheck, and platform builds before declaring completion.

## Non-negotiable preservation rules

- Do not overwrite `feat/source-center-trust`.
- Do not remove Source Center, Trusted Publisher, publisher signature pinning, account/session protections, or Keychain integration.
- Do not replace the whole Settings component with upstream's version; integrate the language section into the fork's existing layout.
- Do not use mock registry data in production code.
- Do not claim the migration is complete until all legacy translation call sites are migrated and native + UI tests pass.

## Current status

- [x] Reviewed upstream i18n architecture and current fork implementation.
- [x] Created isolated integration branch from `feat/source-center-trust`.
- [x] Import canonical upstream packs and add the semantic-key compatibility bridge.
- [ ] Migrate legacy translation call sites and Thai dictionary.
- [x] Port native pack manager, IPC commands, and error envelopes; signature trust-anchor configuration remains a release gate.
- [ ] Integrate upstream language settings and quick language bar.
- [ ] Port CI/tooling and complete test gates.

The migration branch is intentionally isolated. The feature branch remains the recovery point.


## Compatibility bridge implementation

- Imported the four upstream v2 packs unchanged into `i18n/packs/`.
- Added `src/shared/i18n/semanticCatalog.ts`: resolves existing source-text calls to upstream semantic keys using the canonical `zh-CN` catalog, then returns the active locale's semantic message.
- Updated the existing i18n runtime to prefer semantic messages while retaining legacy dictionaries as a fallback for strings not yet represented in the upstream catalog.
- Added `scripts/check-i18n-semantic-packs.mjs` and npm script `check:i18n-semantic` to verify schema, exact key parity, non-empty values, and placeholder parity across all four packs.
- The upstream base catalog contains 30 duplicated source-text groups. The bridge resolves a duplicate only when all candidate semantic keys have the same translation in the active locale; context-sensitive duplicates fall back to the legacy dictionary rather than silently choosing the first key. Current locale-level divergent duplicate counts: zh-CN 0, zh-TW 2, en 12, th 7. Explicit call-site key migration remains necessary for those groups.
- Ported the upstream Rust pack manager, strict HTTPS/download validation, bounded pack and registry sizes, SHA-256 verification, atomic app-data storage, and five Tauri IPC commands. Wired the manager into the existing app setup without replacing fork-specific commands.
- Added the matching TypeScript IPC methods and response/progress types. Dependency review found the i18n module's required crates already present in the fork; upstream-only `socket2` / `windows-sys` belong to its separate shared network-pool changes and were not imported.
- The reviewed upstream snapshot has `TRUSTED_KEYS = []`. Its bootstrap path restricts registry retrieval to the canonical GitHub release origin; Ed25519 registry signature verification is not active until a trusted public key is configured. Do not describe the registry as signature-verified before that release gate is completed.
- Validation in this change was static against imported source and JSON contents. The Node checker, TypeScript build, browser regression tests, and native Tauri tests have not yet been executed in a local runtime.


## Frontend runtime and Settings integration

- Ported upstream `src/shared/i18n/packs.ts` and `src/shared/i18n/index.ts` into the Fork.
- Extended the upstream built-in locale catalog with Thai (`th`), including native metadata and a local JSON import. Thai is bundled and is not treated as a downloadable community pack.
- Retained the Fork's existing `src/shared/i18n/locales/{zh-TW,en,th}` dictionaries as a compatibility fallback. The semantic-key upstream pack takes precedence; legacy source-text entries remain available for strings that are not yet safely mappable.
- Kept the public `tr(string)` and generic `N_(string)` contracts so existing Fork call sites continue compiling while migration proceeds. Source-text duplicates with divergent translations do not silently select a semantic key.
- Added the upstream `LanguageSettings` pack manager UI and styles, adapted to the Fork's `useStore().toast` and existing inline confirmation patterns.
- Replaced the old four-button locale selector in the General Settings section with the integrated language manager. The application already invokes `initLocale()` from `src/main.tsx` and the TV bootstrap, so no duplicate startup initialization was introduced.
- Static checks confirm that all translation keys used by the new LanguageSettings component exist in the Thai pack, the expected native IPC methods and Tauri registrations are present, and Thai remains in the built-in locale list.
- The UI now supports bundled language switching, registry refresh, community pack download/progress, switching installed packs, updates, and removal. These flows have not yet been exercised in a running app.
- QuickLanguageBar has not yet been ported or integrated; it is a separate optional surface after the Settings runtime is validated.
- TypeScript/Vite build, semantic-pack checker execution, Rust compilation/tests, and UI/native runtime regression tests remain pending because this work session used GitHub source operations only.


## Semantic bridge checker hardening

- Extended `check:i18n-semantic` to report duplicate source-text groups per locale using the same safety rule as the runtime bridge: a duplicate group is resolvable only when every candidate key has the same localized value.
- Context-ambiguous groups are explicitly reported as requiring the retained legacy dictionary fallback; the checker no longer incorrectly describes the bridge as using upstream first-match mapping.
- The checker change is committed but has not been executed in a local Node runtime in this session.


## Quick Language Bar integration

- Ported the upstream `QuickLanguageBar` component and its dedicated stylesheet into the Fork.
- Mounted it in the pre-source onboarding shell, where users can switch language before selecting/activating a source. It is suppressed while Settings is open.
- Added a dedicated persistent dismissal key (`hghubx_locale_bar_dismissed_v1`) with storage-failure-safe helpers; dismissal is independent of cache clearing.
- The registry remains lazy: opening the language popover triggers refresh only when the registry is idle or previously failed. Agreement already has its own language selector, so the quick bar is not duplicated there.
- Added `npm run test:quick-language-bar` for source-level integration, Thai key coverage, storage and mount checks. This script is committed but has not yet been executed in a local Node environment.
