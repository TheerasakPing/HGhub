# HGhubX Fork Maintenance

This repository is maintained independently at `TheerasakPing/HGhub`.
The upstream project remains `zxsos/HGhubX` and is used only as a source
for reviewed updates. Fork CI and releases must run under this repository.

## Branch layout

- `main`: active development and release branch for this fork.
- `feat/thai-language`: retained feature branch for the Thai localization work.
- `archive/legacy-main-20261205`: preserved snapshot of the fork's former
  default branch before it was replaced with the current HGhubX code line.

The former fork `main` had unrelated history and was an older 1.2.16 code
line. It was preserved under the archive branch before `main` was moved to
the current 3.4.1-based development line. Do not merge the archived history
into the active branch.

## GitHub Actions

GitHub Actions must be enabled in the fork. The workflows in
`.github/workflows` are expected to be available on the default branch.

- `CI`: frontend, Rust, browser smoke, and playback checks.
- `TV CI`: TV build and acceptance checks.
- `Release` / `TV Release`: manually dispatched or tag-triggered builds.
- `Test Preview`: preview artifacts; signing/publishing depends on secrets.
- `Sync Test Branch`: manages test-branch metadata.
- Telegram notification is optional and requires Telegram credentials.

CI does not require repository secrets. Run it from Actions with
`mode=ci`; run `TV CI` separately for TV-specific checks.

## Optional repository configuration

Add only the credentials for features that are intentionally enabled:

- Android signing secrets: `ANDROID_KEY_BASE64`, `ANDROID_KEY_ALIAS`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_PASSWORD`. Formal Standard and TV
  Releases intentionally fail their signing step when these are absent; do not
  publish an unsigned APK as a production release. Test Preview may publish
  APKs explicitly suffixed `_unsigned` until a fork-owned keystore is configured.
- Desktop updater: repository variable `TAURI_UPDATER_PUBLIC_KEY` and
  secrets `TAURI_SIGNING_PRIVATE_KEY`,
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- Telegram notifications: `TELEGRAM_BOT_TOKEN` and `TELEGRAM_CHAT_ID`; the
  notification step is skipped when either value is absent.

Never copy signing keys or bot tokens from the upstream repository. Generate
and manage independent credentials for this fork. Until the optional updater
keys are configured, desktop updater signing remains disabled; unsigned preview
artifacts must not be represented as signed or store-ready.

## Upstream synchronization

Fetch upstream changes into a separate review branch. Inspect the diff and
resolve conflicts before merging into `main`. Do not force-push upstream
history over this fork's active branch. Keep fork-specific workflow settings,
release credentials, and localization changes intact.

## Security settings

- GitHub Actions is enabled; the workflow token defaults to read-only and write access is granted only to jobs that publish artifacts or manage the test branch.
- Issues, private vulnerability reporting, Dependabot alerts and Dependabot security updates are enabled.
- Secret scanning and push protection are enabled.
- `main` currently has no branch protection rule; add required CI checks after the workflow set has stabilized and before accepting outside contributions.
- One medium Dependabot advisory remains for `glib 0.18.x` through the current Tauri/GTK/WebKitGTK dependency graph. The patched `glib 0.20.0` is not a drop-in replacement for the `gtk 0.18` stack; do not force an override. Resolve it through a coordinated Tauri/Wry/GTK upgrade with Linux CI coverage.
