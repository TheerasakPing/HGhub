# Upstream 3.7.1 integration status

## Integration branch

- Repository: `TheerasakPing/HGhub`
- Upstream: `zxsos/HGhubX`
- Integration branch: `integration/upstream-3.7.1`
- Base commit: `fece7bc40b623dabb43b3edc8ac63f1fe63ad851`
- Base commit message: `chore(release): prepare 3.7.1 and tv-3.7.1`
- Fork `main` is intentionally unchanged.
- No changes are pushed to the upstream repository.

## Ported in this branch

### Thai semantic language pack

- Path: `i18n/packs/th.json`
- Version: `1.0.1`
- Author: `@TheerasakPing`
- Source catalog: 2,359 keys
- Thai translations: 2,218 keys
- Coverage: 93% (the runtime fallback for missing non-Chinese translations is English)
- Missing keys: 147
- Historical extra keys: 6 (within the upstream compatibility allowance)
- Placeholder mismatches: 0
- Invalid semantic keys: 0
- Empty values: 0
- CJK characters in Thai values: 0

The upstream Thai pack was already present at version 1.0.0. This port preserves the fork's seven custom safety-limit translations rather than overwriting them with upstream wording. The seven retained limits cover source-file size, LAN body size, LAN sync data size, LAN transfer size, source-code size, source size and subscription size.

Preflight checks above were run against the upstream 3.7.1 base catalog. The repository's full `pnpm i18n:check th` command and UI runtime preview have not yet been run in this integration environment.

## Not yet ported — requires compatibility work

### Keychain / secure credential storage

The old fork branch `feat/source-center-trust` contains a Keychain implementation, but its session store is based on an older layout. Upstream 3.7.1 has since changed session persistence and source-origin trust logic. Do not replace `src-tauri/src/session.rs` wholesale.

Required port:
1. Add the pinned `tauri-plugin-keyring-store` dependency and compatible lockfile entry.
2. Add a credential-store abstraction to the current session store.
3. Keep `session.json` schema v2 readable; migrate tokens only after a successful secure-store write.
4. Keep per-source and per-origin credential scoping.
5. Preserve upstream origin-trust checks and fail-closed behavior.
6. Add platform-specific fallback behavior and migration tests.
7. Wire plugin initialization and graceful shutdown without removing current Tauri setup.

### Source Center / Trusted Publisher

The old fork implementation predates the upstream 3.7.1 source subsystem. Its `source/store.rs`, `source/commands.rs`, `source/manifest.rs` and `SourceManager.tsx` must not be copied over the newer implementation.

Required port:
1. Map trusted-publisher records onto the current source registry/store schema.
2. Port Ed25519 verification as an additive verifier, preserving current package validation and source lifecycle.
3. Add trusted-publisher commands to the current command registry.
4. Integrate the Source Center UI into the current settings/source manager layout.
5. Add tests for trust, revocation, key rotation, unsigned packages and invalid signatures.
6. Keep the default policy fail-closed; no empty trusted-key list may be described as signature verification being enabled.

### Android / updater

- Keep the fork repository as the update source.
- Keep package identifier `com.hghubx.app` unless a deliberate migration is approved.
- Do not replace the signing identity with an ephemeral key for upgrade releases.
- Review Android versionCode/versionName and release workflows together.
- Validate APK signature, package ID, ABI and install/upgrade behavior separately.

## Merge gates

- [ ] Install dependencies with frozen lockfile
- [ ] Frontend typecheck and build
- [ ] Rust format, clippy and tests
- [ ] `pnpm i18n:check th`
- [ ] Thai UI preview and manual terminology review
- [ ] Source plugin regression tests
- [ ] Keychain migration tests, including interrupted migration
- [ ] Android ARM64 build and signature verification
- [ ] Existing user data/session preservation test
- [ ] Draft PR review in this fork only

Do not merge this branch into `main` or publish a release until all applicable gates pass.


## Selective fork ports (2026-12-09)

### Trusted Publisher backend — implemented, not yet runtime-validated

- Extended the current source registry with a trustedPublishers collection using serde(default); older registry files load with an empty trust list.
- Added validation for publisher IDs, display names, URL-safe base64 Ed25519 public keys (exactly 32 bytes), derived fingerprints, and duplicate IDs/fingerprints.
- Added local add/list/remove Tauri commands and registered them in the invoke handler.
- Routed all eight source-package verification call sites through the current verifier with the built-in key set plus explicitly approved local publisher keys.
- Added tests for legacy registry compatibility, invalid key material, duplicate IDs/keys, persistence, and removal.
- The UI has not yet been connected to these commands. Do not describe this feature as user-accessible until the Source Center UI is implemented.
- Rust formatting, compilation, and tests have not been run in this connector-only pass; CI currently reports no workflow runs for this branch.

### Keychain migration — not yet ported

The old feat/source-center-trust session implementation is not compatible with the current multi-source session.json v2 model and its ordered persistence queue. Do not replace session.rs wholesale. The next port must add a credential backend keyed by (source_id, normalized_origin), migrate plaintext tokens only after successful secure-store writes, preserve fail-closed origin isolation, and test keychain-unavailable/interrupted migration behavior. Cargo.lock generation and platform support must be validated before enabling the plugin.


### Validation execution blocker

- CI workflow push trigger now includes `integration/**` in this branch.
- GitHub Actions did not create a run for the integration branch push or the temporary validation pull requests. No check run or commit status was returned for the validation head SHA.
- The local Desktop Commander workspace is currently denied by the workspace trusted-root policy, so local Cargo/Node commands cannot be executed from this session.
- Consequently, no Rust compile/test, frontend build, or smoke test is claimed as passing. Re-enable the repository workspace under Projects or restore an Actions trigger before treating this integration as validated.

### Trust-root note

- Upstream 3.7.1 currently declares `TRUSTED_KEYS` as an empty slice. The new local Trusted Publisher keys therefore provide the only configured trusted publisher keys until upstream ships built-in keys; the verifier still checks package signatures and integrity using the current upstream implementation.
