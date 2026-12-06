# Upstream Sync Policy

This fork tracks `zxsos/HGhubX` as its upstream source.

## Direction: inbound only

**Synchronization is strictly one-way: `zxsos/HGhubX:main` → `TheerasakPing/HGhub`.**

- Upstream is a source of updates only. The fork may import upstream fixes, features, and security updates after review.
- Never push commits, branches, tags, or fork-owned code from this repository to `zxsos/HGhubX`.
- Never open, propose, or maintain pull requests from this fork to the upstream repository.
- There is no upstream contribution workflow. Fork-only improvements remain in `TheerasakPing/HGhub`.
- All sync pull requests are internal pull requests targeting this fork.

## Branch roles

| Branch | Purpose | Rule |
|---|---|---|
| `upstream-sync` | Mirror of `zxsos/HGhubX:main` | Keep identical to the upstream default branch; never add fork-only commits here |
| `main` | Fork's stable integration line | Receive inbound upstream sync PRs; update only through review |
| `feat/source-center-trust` | Fork-owned Source Center and trust features | Preserve; do not reset, rebase destructively, or overwrite from upstream |
| `integration/upstream-i18n` | Ongoing integration work | Resolve upstream changes surgically and run the required checks before promotion |
| `chore/upstream-sync-policy` | Sync policy and automation changes | Documentation/automation work only |

## Sync procedure

1. Fetch the latest `zxsos/HGhubX:main` commit.
2. Move `upstream-sync` to that exact upstream commit using a normal fast-forward update. Do not force-update it.
3. Compare `upstream-sync` with the fork's `main` and produce a changed-file/commit report.
4. Open an inbound sync pull request from `upstream-sync` into `TheerasakPing/HGhub:main`. Never target the upstream repository.
5. Review conflicts and behavior-sensitive changes manually.
6. Run frontend checks, Rust checks, platform builds, and regression tests required by the changed areas.
7. Merge only after review and required checks pass. Then forward-port the updated `main` into `feat/source-center-trust` and `integration/upstream-i18n` through separate reviewed PRs within this fork.

## Protected fork-owned areas

These areas require explicit review before any upstream sync can change or remove them:

- Source Center and source-provider/plugin management
- Trusted Publisher verification and Ed25519 publisher pinning
- Account/session protections and local session handling
- Keychain integration and credential storage
- Fork-specific settings, API commands, and Tauri registration in shared files such as `src-tauri/src/lib.rs`
- Fork-specific storage/preferences behavior

The protected list is a review policy, not a claim that every path is isolated. Shared files must be merged surgically. Never replace an entire shared file with its upstream version without reviewing and preserving fork-owned behavior.

## Known compatibility gates

The following are concrete differences found during source inspection of `feat/source-center-trust` against the current upstream `main`. They are mandatory manual-review gates for every sync that touches these areas:

| Area | Fork-owned behavior to preserve | Upstream compatibility risk |
|---|---|---|
| Trusted Publisher | `source/store.rs` persists trusted publisher records and pinned public keys; `source/verify.rs` exposes `verify_package_with_trusted_keys`; `source/commands.rs` exposes trust/untrust commands and applies pinned keys during verification | Current upstream `source/store.rs` and `source/commands.rs` do not contain the trusted-publisher persistence/command flow, and upstream `source/verify.rs` does not expose the fork's pinned-key verification entry point |
| Keychain | `session.rs` uses `tauri-plugin-keyring-store`, keeps session tokens out of serialized session data on supported platforms, and scopes saved credentials by account and origin | Current upstream `session.rs` serializes the session token in its persisted model, and upstream `src-tauri/Cargo.toml` does not include the fork's keyring-store dependency |
| Source Center | `src/features/settings/SourceCenter.tsx`, source directory metadata, publisher management, and associated Tauri commands | Upstream source changes must not remove or bypass the fork's directory and publisher workflows |
| LAN / trust boundary | Review the fork's source transfer and trust checks together with upstream's new `source/lan/*` crypto, pairing, and sync modules | Upstream replaces/removes parts of the previous LAN transfer path; protocol and trust behavior must be reviewed as a migration, not copied file-by-file |
| Shared application wiring | `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src/shared/api/api.ts`, and Settings registration | Upstream changes can silently drop fork-only commands, dependencies, API bindings, or UI entry points |

**Blocking rule:** Do not merge an upstream sync that removes or bypasses Trusted Publisher pinning or Keychain-backed credential storage. First port the upstream changes surgically while retaining the fork-owned behavior, then add regression tests proving both features still work. A green generic CI run is not sufficient evidence for these feature-specific guarantees.

## Required checks

At minimum, select checks based on the changed paths:

- Frontend: typecheck/lint, semantic i18n checks, and relevant UI regression tests
- Rust/Tauri: formatting, tests, and compilation for supported targets
- Source Center: source manifest, signature verification, publisher pinning, install/update/remove, and failure-path tests
- Account/session: login/session lifecycle, local persistence, and migration regression tests
- LAN: pairing authentication, key derivation, encrypted framing, replay rejection, peer trust, and sync regression tests
- Packaging: platform-specific build and install/upgrade checks where applicable

A check is not considered passed unless its actual CI or local execution result is available. Static inspection alone must be reported as review, not as a test pass.

## Internal pull request rules

- The only sync PRs permitted are inbound PRs from the `upstream-sync` mirror branch into this fork.
- Forward-port PRs between branches of `TheerasakPing/HGhub` are allowed when separately reviewed.
- PRs from `TheerasakPing/HGhub` to `zxsos/HGhubX` are prohibited.
- Do not push any fork branch or commit to the upstream repository.
- Do not create upstream contribution branches, contribution PRs, or outbound automation.

## Safety rules

- Never force-push shared branches.
- Never use destructive reset/rebase to make branches appear synchronized.
- Never merge upstream changes directly into the fork's stable branch without review.
- Never auto-merge a sync PR while conflicts or required checks remain.
- Preserve user data, local databases, sessions, and credentials across updates.
- Record the upstream commit SHA and internal sync PR URL for every sync cycle.
