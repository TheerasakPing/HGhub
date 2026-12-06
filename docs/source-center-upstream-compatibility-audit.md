# Source Center / Account API — Upstream Compatibility Audit

Date: 2026-12-06  
Audited fork branch: `feat/source-center-trust`  
Upstream: `zxsos/HGhub:main`

## Scope and safety

This is a read-only compatibility audit. No merge, rebase, force-push, or production code change was performed. The existing feature branch remains intact.

## Branch relationship

The GitHub compare endpoint reports:

- Fork branch is **31 commits ahead** of upstream `main`.
- Fork branch is **41 commits behind** upstream `main`.
- Compare status: `diverged`.
- Merge base: `979df002e436e10b94b914a316514a1af4c91a61`.
- Upstream base observed during audit: `6ea354d337ff485c30570114455b5cae1e28ffac`.

This is not a safe fast-forward. Do not merge the branch wholesale or force-update either branch.

## Confirmed upstream changes already merged

The following upstream PRs are closed and merged:

- [#450 Thai language pack v2](https://github.com/zxsos/HGhubX/pull/450)
- [#465 remove hardcoded Chinese runtime/backend strings](https://github.com/zxsos/HGhubX/pull/465)
- [#469 English fallback for missing non-Chinese translations](https://github.com/zxsos/HGhubX/pull/469)
- [#470 restore fat LTO and compact release profile](https://github.com/zxsos/HGhubX/pull/470)

These are upstream facts; they do not establish that the fork branch has incorporated the commits.

## Component findings

### 1. Account API and credential storage — HIGH integration risk

Fork branch:
- Has a dedicated `src-tauri/src/account_api.rs`.
- Uses `SavedLoginCredential` and the session store for origin-scoped saved credentials.
- Verifies the saved origin against the active origin before automatic relogin.
- Checks session identity/revision and active origin around asynchronous login work.
- Refuses to continue when secure session persistence is unavailable on supported non-OHOS targets.
- The fork's `src-tauri/src/session.rs` includes KeyringStore-backed credential storage and per-user/per-origin credential indexing.

Upstream:
- The corresponding account implementation is still at `src-tauri/src/api/account.rs` in the audited `main` tree.
- The audited upstream `src-tauri/src/session.rs` is substantially smaller and does not contain the fork's KeyringStore-backed credential implementation.

Decision:
- Do **not** replace the fork's account/session files with upstream versions.
- Port upstream account behavior only by reviewing individual functions against the fork's credential ownership, origin binding, revision checks, and secure persistence guarantees.
- Keep secrets out of localStorage, frontend logs, and test fixtures.

### 2. Source Center / trusted publishers — HIGH integration risk

Fork branch:
- Adds `src/features/settings/SourceCenter.tsx`.
- Adds native Source Directory fetch and validation in `src-tauri/src/source/commands.rs`.
- Requires HTTPS; bounds catalog size and item count; rejects duplicate/unsafe IDs; validates metadata lengths; pins package downloads to the directory's origin; and restricts package URLs to HTTPS on that same origin.
- Publisher enrollment requires an Ed25519 public key and a separately supplied SHA-256 fingerprint that is recomputed and compared before the key is pinned.
- Package verification uses the locally pinned trusted publisher keys.
- Directory URL/cache metadata is stored locally for browsing and offline fallback; it is not credential storage.

Upstream:
- The audited `main` tree did not expose the fork's `SourceCenter.tsx`, `source_directory_fetch`, or `TrustedPublisherSummary` symbols through the repository content/code search used in this audit.
- This indicates the Source Center feature is fork-specific at the audited refs; it does not prove that upstream has no related feature under another name.

Decision:
- Keep Source Center as a fork-owned feature.
- Do not import upstream source subsystem files wholesale: the fork's trusted-publisher policy is integrated into commands, verification, and store types.
- Review any upstream changes to the source manifest/runtime/store as separate compatibility patches.

### 3. Source subsystem — MEDIUM/HIGH integration risk

Both trees contain source modules, but the audited files differ materially:

| File | Fork branch | Upstream main | Initial assessment |
|---|---:|---:|---|
| `source/commands.rs` | 37,031 bytes | 25,678 bytes | Fork adds directory and publisher-trust workflows |
| `source/manifest.rs` | 27,556 bytes | 45,197 bytes | Upstream has substantial additional manifest functionality |
| `source/runtime.rs` | 35,744 bytes | 51,422 bytes | Upstream has substantial runtime changes |
| `source/store.rs` | 20,181 bytes | 32,552 bytes | Upstream has additional account/catalog/store structures |

File size is only a review signal, not a quality or correctness metric. The upstream store includes structures such as `SourceAccountConfig`, catalog records, and SHA-256 code digests that are not visible in the fork file header. The fork command/verification path includes trusted-publisher handling that must not be lost.

Decision:
- Perform symbol-level and behavior-level porting, not file replacement.
- Preserve fork-only publisher trust and account credential safeguards.
- Review upstream manifest/runtime/store additions for compatibility with the fork's schema, capability model, and persisted state before adopting them.

### 4. Source Center browser test — NOT sufficient for native security acceptance

`scripts/test-source-center.mjs` exercises the UI using a browser fixture. It intercepts Tauri commands such as `source_directory_fetch`, `source_trust_publisher`, and `source_resolve_import` and returns fixture data.

It does cover useful UI behavior:
- rejects an HTTP directory URL before invoking the native fetch;
- displays a directory and source entry;
- exercises publisher enrollment UI;
- retains cached metadata when the fixture reports offline;
- hands off an import action;
- toggles the untrusted-source policy in the fixture.

It does **not** independently prove:
- native HTTPS/redirect/origin pinning;
- real Ed25519 verification against persisted trusted keys;
- native storage corruption/recovery behavior;
- real Keychain access or credential isolation;
- end-to-end import behavior against a real package server.

Decision:
- Treat this as a UI regression test only.
- Add native Rust tests for directory URL/redirect policy, catalog validation, publisher fingerprint mismatch, trusted/untrusted signature decisions, credential origin mismatch, and Keychain persistence failure.
- Add an integration test that exercises the actual Tauri command boundary without replacing the security-sensitive commands with fixture responses.

## Integration order

1. Preserve `feat/source-center-trust` unchanged as the recovery point.
2. Create a new integration branch from the latest upstream `main`.
3. Port and test independent upstream changes in small groups: i18n/runtime error handling, build/release configuration, then source manifest/runtime/store.
4. Port account/session changes only after a dedicated credential and Keychain review.
5. Reapply Source Center and trusted-publisher functionality as a separate, isolated patch set.
6. Run frontend, Rust unit, source security, account/Keychain, and release checks before opening a PR.

## Current gate

**Compatibility audit: PARTIAL — high-risk components identified.**  
**Merge/rebase: BLOCKED — no integration branch has been created and no automated regression suite has been run against the complete combined tree.**  
**Production readiness: NOT ASSERTED.**

The next required engineering task is a function/symbol-level review of upstream `source/manifest.rs`, `source/runtime.rs`, and `source/store.rs`, followed by a minimal testable integration branch. No destructive Git operation is authorized by this audit.


## Follow-up symbol-level review (2026-12-06)

A public-symbol/function inventory was compared for `manifest.rs`, `runtime.rs`, and `store.rs`. This confirms that the upstream delta is not merely refactoring:

### Upstream manifest additions

- Declarative account-form schema: `AuthFieldType`, `SourceAuthField`, `SourceAuthFormConfig`, `SourceAccountFeatures`, and `SourceAccountConfig`.
- Validation helpers for reserved/valid auth field names, safe UI text, autocomplete values, and account configuration.
- `CachedCodeSha256` / `code_sha256()` to cache package code digests.

**Port implication:** account forms must be reviewed together with `src-tauri/src/account_api.rs`, frontend account/login UI, and source capability checks. Do not port the manifest schema alone; otherwise the UI and native account behavior can disagree about which fields/actions are permitted.

### Upstream runtime additions

- Bounded HTML document cache (`MAX_CACHED_HTML_DOCS`, `MAX_CACHED_HTML_TOTAL_BYTES`).
- Bounded bytecode cache (`BYTECODE_CACHE_MAX_ITEMS`, `BYTECODE_CACHE_MAX_BYTES`) and package-keyed compilation helpers.
- QuickJS concurrency limit (`QUICKJS_MAX_CONCURRENT`).
- More structured HTTP response handling and raw-binary response decoding.
- Source invocation fallback method support (`invoke_source_with_fallback` / `__CALL_FALLBACK_METHOD__`).

**Port implication:** these are potential performance, compatibility, and correctness improvements. Port with targeted tests for cache invalidation by package code hash, memory bounds, concurrency saturation/timeouts, binary payload integrity, redirect/origin policy, and fallback-method behavior. Preserve the fork's existing host capability and origin restrictions.

### Upstream store additions

- Lazy package/KV loading from disk using `Arc<SourcePackage>`.
- Debounced KV persistence (`KV_FLUSH_DEBOUNCE`) and explicit `flush_kv()`.
- Catalog records with code SHA-256 and demo-source identification.
- A test covering hydration of missing account config from the on-disk package.

**Port implication:** this can reduce memory/startup costs and support account-config migration, but it changes ownership and persistence behavior. Validate upgrade compatibility, crash/restart durability, flush-on-shutdown, rollback, remove, and package-cache invalidation before adoption. Reconcile the upstream account-config hydration test with the fork's publisher-trust registry so neither registry is accidentally overwritten during migration.

### Revised priority

1. **P0 — schema/account compatibility:** port declarative account schema and validation as a coherent vertical slice, retaining Keychain-backed credentials and origin-bound session checks.
2. **P1 — runtime correctness:** port binary response decoding and fallback invocation first; then bounded caches/concurrency with stress and invalidation tests.
3. **P1 — store durability:** port lazy loading and debounced KV writes only after explicit flush/restart/rollback tests.
4. **P2 — performance:** benchmark cache and concurrency changes against the current fork before accepting them.

The review remains static: no Rust build, test suite, or live Keychain/native command execution was available through this GitHub-only audit. The gate therefore remains **PARTIAL / NOT MERGE-READY**.
