# Upstream Compatibility Port Plan

> Status: audit specification only. No upstream code has been imported by this document.
> Direction: `zxsos/HGhubX:main` → `TheerasakPing/HGhub` only.
> Upstream contributions, pushes, branches, tags, and pull requests are prohibited.

## 1. Baseline and scope

- Fork base branch: `main`
- Fork base commit inspected: `2b7f05324b6b4815adc69150b4d0d48f1c788abb`
- Compatibility source branch: `feat/source-center-trust`
- Upstream source branch: `zxsos/HGhubX:main`
- Upstream LAN implementation inspected at:
  - `source/lan/crypto.rs`: `064bf2d5f1260e6b3e6dc1c798744a6d15d0c9ca`
  - `source/lan/http.rs`: `93f79aa5064e178d210ba1354611d58bb9aae2f8`
  - `source/lan/mod.rs`: `0d516ff70f6befc86d7754971b29e6511866a5e6`
  - `source/peer_store.rs`: `962ff3c58d0c1a3aec70df30fedb0190ef7d5289`
  - `source/lan/legacy.rs`: `d09c4a832af6d0c7877f286e5656da44f4e4a1d7`
- Fork files inspected:
  - `source/mod.rs`: `8774bf6c9579115691d2d2fed670e049e15c648b`
  - `source/peer_store.rs`: `10bbe85a102bcacafb55d4c259c03cda67c40724`
  - `source/commands.rs`: `9de49bf06edcb57c7f0abe8cefa7d23c518c3de8`
  - `lib.rs`: `092b200b5a520fa935e27b818d4f37711dc05f21`
  - `Cargo.toml`: `135b8ccd9277e69d6c5c959f6b0368d9c9ef79c5`
  - `Settings.tsx`: `fec82d7ed131ac8822a0b02a89873510425a416e`
  - `SourceCenter.tsx`: `d29d96cbdb59b7063dd187066582cf8615c280e9`

This is a static source audit using GitHub file reads. No local checkout, compilation, Rust tests, frontend tests, LAN runtime tests, Keychain tests, or migration tests have been performed.

## 2. Non-negotiable fork invariants

The port must preserve all of the following:

1. Source Center UI, directory management, and import flows.
2. Trusted Publisher records and management commands.
3. Ed25519 public-key pinning, fingerprint verification, and trusted-key package verification.
4. Keychain-backed session credentials using `tauri-plugin-keyring-store = 0.3.2`.
5. Session token serialization protections, legacy session migration, account/origin scoping, and session revision/invalidation protections.
6. Existing user data, source registry, paired peers, and session data.
7. Existing frontend command/event contracts until an explicit compatibility adapter is in place.
8. Fork-only changes must not be overwritten by wholesale upstream file replacement.

## 3. File-by-file compatibility matrix

| Area | Upstream change | Fork baseline | Port strategy | Risk / acceptance |
|---|---|---|---|---|
| LAN cryptography | New `lan/crypto.rs`: ECDH P-256, HKDF-SHA256, AES-256-GCM, HMAC, directional nonce, replay window, bounded decompression | Fork has legacy `source/lan_push.rs`; no equivalent v2 crypto module | Add as new isolated module; do not replace legacy implementation | High. Verify transcript binding, proof checks, nonce uniqueness, replay rejection, payload bounds, secret redaction |
| LAN HTTP | Direct TCP HTTP v2 routes and encrypted RPC; private IPv4 checks; rate limits; legacy route dispatch | Fork has v1 routes in `lan_push.rs` | Import v2 transport as new subsystem and keep legacy v1 adapter | High. Verify all request routes and inbound/outbound address policy |
| LAN legacy | Upstream `lan/legacy.rs` explicitly retains old Tauri commands and wire routes | Fork legacy API lives in `source/lan_push.rs` | Map upstream legacy functions to fork command names; keep frontend stable | High. Existing TV clients and old paired peers must continue to work |
| Peer store | Adds defaulted peer protocol/kind/edition metadata, device name, background sync; Unix 0600 atomic writes | Fork stores base peer fields and writes temp file + rename without explicit Unix mode | Extend schema additively; migrate old records in place; adopt permission hardening | High. Preserve every pair key, pair ID, device ID, timestamps, and device ID |
| LAN runtime | Discovery, pairing, sessions, background mode, sync, handoff, unpair APIs | Fork runtime only has legacy push/sync | Add `source/lan/` module; share the existing `PeerStore` and `SourceStore` via adapters | High. Test multi-peer concurrency, cancellation, expiry, unpair and restart |
| Tauri registration | Adds `lan_session_*`, `lan_connect_*`, `lan_push_sources`, `lan_pull_sources`, `lan_sync_state`, `lan_send_handoff`, `lan_list_peers`, `lan_unpair_peer` | Fork registers legacy `source::lan_push::*` commands | Register new commands alongside old ones; never remove legacy commands until UI migration is complete | High. Assert command inventory and frontend invoke names |
| Tauri setup | Adds LAN runtime startup and event sink wiring | Fork has Keychain plugin initialization and session.attach_keyring_store | Merge setup blocks manually; Keychain plugin must remain initialized and attached | Critical. Build and startup test on macOS + Android |
| Source commands | Upstream adds manifest/account and source improvements | Fork commands include publisher trust and pinned-key verification | Cherry-pick individual compatible functions; preserve trust checks at every import/update path | Critical. Never call upstream untrusted-key verifier in place of pinned-key verifier |
| Source store | Upstream hydration and source-store behavior changes | Fork store persists trusted publishers alongside installed sources | Merge data model and behavior surgically; retain publisher persistence | Critical. Round-trip tests for old and new store schemas |
| Runtime/cache | Upstream bounded cache, lazy loading, concurrency and KV flush improvements | Fork runtime has existing QuickJS invocation and fallback behavior | Compare functions and limits individually; port only with behavior tests | Medium-high. Verify cache invalidation, flush durability and source invocation compatibility |
| Manifest/account API | Upstream adds OTP/CAPTCHA/Turnstile and stricter account manifest validation | Fork has existing manifest and session protections | Port validation additively; keep account/session auth and origin boundaries | High. Manifest fixtures and login/session regression tests |
| Frontend LAN | Upstream adds `LanInterconnect.tsx` and `useLanInterconnect` | Fork Settings uses `TvQrSyncModal`; no `LanInterconnect.tsx` in inspected settings directory | Port UI as a new view only after Rust API and event adapter stabilize | High. Test every invoke/event against registered Tauri command |
| Frontend Source Center | Upstream has Source Manager; Fork has dedicated `SourceCenter.tsx` and publisher controls | Fork-only Source Center and trusted-publisher workflow | Preserve Fork Source Center; selectively adopt compatible upstream source-management improvements | Critical. UI must still list, pin, trust, untrust, import and update sources |

## 4. LAN v2 security review findings

### Confirmed by static inspection

- Ephemeral ECDH uses P-256 and validates uncompressed public-key length/prefix before agreement.
- HKDF-SHA256 derives separate SAS, session key, and pair key labels.
- AES-256-GCM uses directional nonce prefixes and monotonic sequence numbers.
- Request AAD binds session ID, method/path scope, and compression flags.
- Receive replay window is updated only after AEAD authentication succeeds.
- Gzip decompression is bounded to 2 MiB.
- Paired handshake proofs use HMAC-SHA256 and constant-time comparison.
- Paired handshake checks timestamp skew (±60 seconds), rate limiting, and replay cache.
- Legacy routes are dispatched separately from `/v2/*`.
- Inbound and outbound transport comments specify private-LAN address restrictions and direct TCP transport.
- Pair keys are redacted from `Debug` and excluded from peer summaries.

### Must be verified before production use

1. Review complete client-side handshake and ensure the client validates `proofB` / `acceptProof` before accepting a session.
2. Confirm QR/token/code pairing secrets expire, are cleared on cancellation, and cannot be reused.
3. Test 4-digit code rate limiting across repeated attempts, multiple connections, and multiple source IPs.
4. Verify replay-cache eviction behavior under load and after cache saturation.
5. Verify that session IDs are bound to the authenticated peer and cannot be used cross-peer.
6. Verify session expiry, disconnect cleanup, unpair invalidation, and background-mode restrictions.
7. Verify protocol downgrade is explicit and cannot silently downgrade a v2 paired peer to v1.
8. Verify all non-loopback connections reject public, link-local, multicast, unspecified, and IPv6 addresses unless explicitly supported.
9. Test decompression bombs, oversized HTTP headers/bodies, malformed frames, duplicate sequence numbers, and out-of-order frames.
10. Confirm no secrets are written to logs, events, frontend payloads, crash reports, or diagnostics.

## 5. Peer-store migration requirements

The old Fork schema contains:
- `deviceId`
- `peers[]` with `pairId`, `pairKey`, `peerDeviceId`, `name`, `lastIp`, `lastPort`, `pairedAt`, `lastSyncedAt`

The upstream schema retains those fields and adds defaulted:
- `protocolVersion` (default 1)
- `peerKind` (default `tv`)
- `peerEdition` (default `tv`)
- `deviceName`
- `allowBackgroundSync`

Migration must be additive and idempotent:
- Read old file without changing its values.
- Fill only new fields with defaults.
- Preserve the same device ID and all peer secrets/timestamps.
- Write to a temporary file, sync, atomically rename, and apply Unix mode 0600.
- Never silently replace an unreadable existing file with an empty peer list.
- Keep a recoverable backup until the migration is validated.
- Verify deserialize → serialize → deserialize equality for all legacy fields.

## 6. Tauri and frontend API bridge

Add the upstream LAN v2 command family without removing the Fork's existing command family.

Expected v2 commands to register:
- `lan_session_start`
- `lan_session_stop`
- `lan_session_update_config`
- `lan_get_config`
- `lan_discover_refresh`
- `lan_connect`
- `lan_connect_cancel`
- `lan_respond_request`
- `lan_disconnect`
- `lan_fetch_peer_catalog`
- `lan_push_sources`
- `lan_pull_sources`
- `lan_sync_state`
- `lan_update_local_snapshot`
- `lan_send_handoff`
- `lan_list_peers`
- `lan_unpair_peer`

Retain all 12 legacy command names until the replacement UI and existing TV-client compatibility are verified. Keep the Keychain plugin initialization and `session.attach_keyring_store` setup unchanged.

## 7. Implementation order

### P0 — Security and persistence
1. Add additive peer-store schema and migration tests.
2. Add LAN v2 crypto module and unit tests.
3. Add LAN v2 HTTP transport and handshake tests.
4. Add runtime/session lifecycle and unpair invalidation tests.
5. Wire Tauri commands while preserving Keychain and legacy commands.
6. Add compatibility tests for Source Center and Trusted Publisher verification.

### P1 — Runtime and account compatibility
1. Compare and selectively port bounded cache/lazy loading.
2. Port QuickJS concurrency limits and KV flush behavior with durability tests.
3. Port source registry hydration improvements.
4. Port manifest/account API validation without weakening session protections.

### P2 — Frontend and release integration
1. Add frontend API/event adapter.
2. Port LAN Interconnect UI after backend contracts stabilize.
3. Preserve Source Center and Trusted Publisher UX.
4. Run frontend typecheck, lint, Rust tests, and platform builds.
5. Run macOS and Android LAN E2E tests with a second real device.
6. Verify old TV-client interoperability and migration from existing peer data.

## 8. Required acceptance tests

- Legacy peer-store fixture loads and preserves exact pair IDs, pair keys, device IDs, and timestamps.
- New peer-store file is atomic and mode 0600 on Unix.
- Corrupt peer-store file is preserved for recovery; no silent destructive reset.
- ECDH/HKDF agreement and SAS agreement across two peers.
- AEAD round-trip; wrong scope, wrong session ID, tampered ciphertext, and replay all fail.
- Replay window cannot be advanced by unauthenticated frames.
- Handshake rejects invalid timestamps, invalid proofs, replayed requests, expired pairing secrets, and rate-limit abuse.
- Client rejects invalid server proof and invalid accept proof.
- Paired background mode accepts only previously paired peers.
- Unpaired peers cannot use background-only mode.
- Disconnect and unpair invalidate the corresponding active session.
- LAN sync sanitizes payloads and does not transfer prohibited KV/session secrets.
- Legacy v1 commands and wire routes continue to function.
- Trusted Publisher pins survive import, update, restart, and migration.
- Keychain credentials remain non-serializable and scoped to account/origin.
- Source Center commands and publisher UI remain operational.
- macOS and Android builds pass; LAN E2E is run on real devices.

## 9. Implementation progress (Fork branch: `chore/upstream-compatibility-port`)

The following compatibility work has been committed on the dedicated Fork branch:

- Added `source/lan/{crypto,discovery,http,sync,legacy,mod}.rs` as an additive LAN v2 subsystem.
- Kept the original `source/lan_push.rs` file as an inactive historical reference (not compiled) and preserved its legacy Tauri invoke contract through the extracted v1 compatibility commands in `source/lan/legacy.rs`.
- Added Fork-compatible `SourceStore::catalog_records`, `get_package_raw`, and `code_sha256_hex` adapters without replacing the Fork's Trusted Publisher registry.
- LAN package import now uses `verify_package_with_trusted_keys` and the persisted user-pinned publisher keys; it does not use the test-only empty-key verifier.
- Added native LAN dependencies (`socket2`, Unix `libc`, Windows `windows-sys`) to the manifest and lockfile.
- Registered all 17 LAN v2 commands alongside the 12 legacy v1 commands.
- Added typed LAN v2 frontend API wrappers while retaining the existing v1 wrappers.
- Added `.github/workflows/lan-v2-compatibility.yml` for frontend build, Cargo check, clippy, and Rust tests on the compatibility branch / internal PRs. No run has been reported for the current branch head yet.
- Added replay rejection for QR/PIN pairing requests and extended replay retention to the full pairing-window lifetime.
- Bound paired handshakes to the stored peer device ID and validate an expected discovered device ID on connect.
- Unpairing now closes active sessions associated with that pair ID.
- Peer-store migration, corrupt-file preservation, key redaction, and Unix permission hardening remain part of the same branch. Existing peer data is not loaded if Unix permissions cannot be changed to `0600`; persistence is disabled rather than risking secret exposure or overwriting an unreadable store.
- Both the v2 unpair command and the legacy `tv_peer_remove` command close active sessions for the removed peer.

**Verification status:** static source checks only. No Cargo check/test, TypeScript build, platform build, migration execution, or real-device LAN E2E has been run. This branch is not production-ready until those gates pass.

## 10. Current decision

**Do not merge or wholesale-copy upstream files.** The safe path is an additive compatibility port with a dedicated LAN v2 subsystem, a peer-store migration, a Tauri adapter, and selective source/runtime changes.

No upstream repository changes are permitted. Internal Fork pull requests may be opened only when explicitly requested. Do not auto-merge or merge protected branches without explicit approval.
