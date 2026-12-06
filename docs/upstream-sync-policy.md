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

## Required checks

At minimum, select checks based on the changed paths:

- Frontend: typecheck/lint, semantic i18n checks, and relevant UI regression tests
- Rust/Tauri: formatting, tests, and compilation for supported targets
- Source Center: source manifest, signature verification, publisher pinning, install/update/remove, and failure-path tests
- Account/session: login/session lifecycle, local persistence, and migration regression tests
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
