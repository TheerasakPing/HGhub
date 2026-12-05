# 03 — App Flow Document

> Snapshot: 2026-12-05 · Standard + Android TV editions · Source: route state, render branches and Tauri handler registry.

## 1. Route / Screen Inventory

### 1.1 Standard edition

Standard edition uses tab state and an in-memory page stack; no React Router or HTTP route table was found.

| Screen / State | Kind / Entry | Component / Evidence | Notes |
|---|---|---|---|
| Home | root tab `home` | `src/features/feed/Home.tsx` | Source-driven feed |
| Search | root tab `search` | `src/features/search/Search.tsx` | Search/hot search/author search |
| Category | root tab `category` | `src/features/category/Category.tsx` | Categories and channels |
| Profile | root tab `profile` | `src/features/account/Profile.tsx` | Profile, account and local library |
| Feed player | stack `feed` | `src/features/feed/Feed.tsx` | Contextual feed playback |
| Channel | stack `channel` | `src/features/category/Category.tsx` | Category channel |
| Rankings | stack `ranks` | `src/features/search/Search.tsx` | Requires rankings capability |
| Settings | stack `settings` | `src/features/settings/Settings.tsx` | Source/network/preferences/update |
| Posts list | stack `posts` | `src/features/posts/Posts.tsx` | Requires posts capability |
| Post detail | stack `post` | `src/features/posts/Posts.tsx` | Article/comments/actions |
| Topics list/detail | `topics` / `topic` | `src/features/discover/` | Capability-gated |
| Tags list/detail | `tags` / `tag` | `src/features/discover/` | Capability-gated |
| Authors | stack `authors` | `src/features/authors/AuthorsPage.tsx` | Requires authors capability |
| Following | stack `following` | `src/features/account/User.tsx` | Requires account capability |
| User detail | stack `user` | `src/features/account/User.tsx` | Requires authors or account capability |
| Source onboarding | startup/source gate | `src/app/startup/SourceOnboarding.tsx` | When no active source is ready |
| Usage agreement | startup gate | `src/app/startup/LaunchAnimation.tsx`, `src/shared/storage/usageAgreement.ts` | Versioned acceptance |
| Deep-link/file import | overlay | `src/app/AcceptedApp.tsx`, `src/shared/lib/deepLink.ts`, `src/shared/lib/sourceFileImport.ts` | Source package/subscription import |
| Error/loading | wrappers | `src/shared/ui/ErrorBoundary.tsx` | Root and page-level isolation |

Route state source: `src/shared/model/store.tsx` (`Page`, `PageInput`, `Tab`). Render switch: `src/app/App.tsx`.

### 1.2 Android TV edition

TV is a separate edition with its own tab state and overlay stack.

| Screen | Entry | Component | Notes |
|---|---|---|---|
| PIN gate | startup | `src/tv/TvPinGate.tsx` | Optional local lock |
| Home | tab `home` | `src/tv/HomePage.tsx` | Source home content |
| Browse | tab `browse` | `src/tv/BrowsePage.tsx` | Catalog browse |
| Search | tab `search` | `src/tv/SearchPage.tsx` | Remote keyboard + local index |
| Library | tab `library` | `src/tv/LibraryPage.tsx` | Favorites/history |
| Settings | tab `settings` | `src/tv/SettingsPage.tsx` | Source/display/playback/update/sync |
| Detail | overlay `detail` | `src/tv/DetailPage.tsx` | Content detail |
| Player | overlay `player` | `src/tv/PlayerPage.tsx` | Remote playback |
| Source onboarding | empty-source state | `src/tv/TvApp.tsx` | LAN push or offline demo |
| Source switcher | overlay | `src/tv/TvSourceSwitcher.tsx` | Active source selection |
| LAN pairing | settings/panel | `src/tv/TvLanPushPanel.tsx` | Phone ↔ TV |

Evidence: `src/tv/TvApp.tsx`, `src/tv/bootstrap.tsx`, `src/tv/remote.ts`.

## 2. API / IPC Endpoint Inventory

No HTTP REST router is defined. The native boundary is Tauri IPC. `src-tauri/src/lib.rs` registers 117 commands in `tauri::generate_handler!`; typed frontend wrappers live in `src/shared/api/api.ts`.

| Group | Registered command names |
|---|---|
| Boot / platform / diagnostics | `app_boot`, `media_http_origin`, `media_rx_bytes`, `set_back_intercept`, `trigger_haptic`, `set_orientation`, `set_immersive`, `sync_ios_layout`, `set_text_interaction`, `debug_log`, `net_diag`, `security_set` |
| Playback diagnostics | `playback_log_status`, `playback_log_set`, `playback_log_set_limit`, `playback_log_clear`, `playback_log_write`, `playback_log_read`, `playback_log_export_full`, `playback_log_reveal_export` |
| Network / line / proxy | `line_state`, `line_set`, `line_custom_set`, `line_reset`, `line_cancel`, `line_mirrors`, `line_probe`, `line_auto`, `line_try_main`, `line_health`, `proxy_state`, `proxy_set`, `proxy_test` |
| Updates / links | `check_update`, `download_tv_update`, `cancel_tv_update`, `download_android_update`, `cancel_android_update`, `desktop_update_capability`, `reserve_desktop_update`, `install_desktop_update`, `cancel_desktop_update`, `open_url` |
| Account | `api_login`, `api_account_credential_save`, `api_account_credential_clear`, `api_account_relogin`, `api_register`, `api_logout`, `api_me`, `api_account_history`, `api_account_history_record`, `api_account_history_delete` |
| Feed / catalog / post reads | `api_feed`, `api_original_videos`, `api_topics`, `api_topic`, `api_tags`, `api_hot_tags`, `api_tag_videos`, `api_post_tag`, `api_category`, `api_rank`, `api_search`, `api_search_hot`, `api_posts`, `api_post`, `api_post_playback`, `api_post_categories`, `api_post_category`, `api_related`, `api_following`, `api_user`, `api_user_stats`, `api_user_videos`, `api_popular_authors` |
| Video / interactions | `api_video`, `api_play`, `api_comments`, `api_comment_send`, `api_like`, `api_collect`, `api_follow`, `api_post_like`, `api_post_collect`, `api_post_comments` |
| Cache | `cache_stats`, `cache_clear`, `cache_set_limit` |
| Source package | `source_state`, `source_import`, `source_resolve_import`, `source_import_subscription`, `source_probe_subscription`, `source_activate`, `source_rollback`, `source_remove`, `source_remove_many`, `source_set_allow_untrusted`, `source_export_share_code`, `source_check_update`, `source_test`, `source_take_deep_link` |
| File import | `source_peek_file_import`, `source_ack_file_import` |
| LAN / TV peers | `source_lan_push_start`, `source_lan_push_stop`, `source_lan_push_status`, `source_lan_push_to_tv`, `tv_peer_start`, `tv_peer_update_snapshot`, `tv_peer_discover`, `tv_peer_list`, `tv_peer_remove`, `tv_peer_pair_qr`, `tv_peer_pair_code`, `tv_peer_sync` |

Credential save/clear/re-login commands remain Rust-only accessors for OS credential storage; password material is not returned to the WebView.

Implementation: `src-tauri/src/api/`, `src-tauri/src/source/commands.rs`, `src-tauri/src/source/lan_push.rs`, `src-tauri/src/updater.rs`, `src-tauri/src/lib.rs`.

## 3. Key User Journeys

### 3.1 First launch — Standard

1. `src/main.tsx` mounts startup gate and initializes locale/diagnostics.
2. `LaunchAnimation` checks versioned usage agreement.
3. After agreement, `AcceptedApp` loads provider and source state.
4. If no active source is ready, show `SourceOnboarding`.
5. User imports package/link/file/share code/subscription; offline demo is optional.
6. Successful import/activation dispatches source/line change events and opens the main app.

### 3.2 Browse and play — Standard

1. User opens Home, Search or Category.
2. UI calls typed wrappers in `src/shared/api/api.ts`.
3. Tauri command delegates to active plugin via `Api::source_call` and `source::invoke_active`.
4. User opens detail/feed and selects an episode.
5. `api_play` resolves stream metadata; media is fetched through local `hg` protocol and Rust media pipeline.
6. Player records local watch progress; account sync is attempted only when signed in and supported by source.

### 3.3 Account journey

1. User opens Profile and chooses login/register.
2. `api_login` / `api_register` delegates auth to active source.
3. Native `SessionStore` stores token/user bound to source origin.
4. Account data is cached by account identity and origin; account actions validate expected user/origin/revision.
5. Logout clears session and account-scoped favorite snapshots.

### 3.4 Android TV journey

1. `src/tv/bootstrap.tsx` installs remote controller, display support, locale and diagnostics.
2. Optional `TvPinGate` unlocks local session.
3. `TvProvider` loads source/library state.
4. If no source exists, import via LAN push or try offline demo.
5. Home/Browse/Search/Library/Settings use remote focus navigation.
6. Detail → Player opens content; progress/favorites persist in IndexedDB.
7. Phone and TV can pair by QR/code and sync supported source/library/preferences over LAN.

## 4. App Flow Diagrams

### Standard edition

```mermaid
flowchart TD
  A["Launch: src/main.tsx"] --> B["Startup gate"]
  B --> C{"Usage agreement accepted?"}
  C -->|No| D["Agreement screen"]
  D -->|Accept| E["AcceptedApp / AppProvider"]
  C -->|Yes| E
  E --> F{"Active source ready?"}
  F -->|No| G["Source onboarding"]
  G --> H["Import package / subscription / demo"]
  H --> F
  F -->|Yes| I["Main tabs"]
  I --> J["Home"]
  I --> K["Search"]
  I --> L["Category"]
  I --> M["Profile"]
  M --> N["Login / Register"]
  I --> O["Page stack"]
  O --> P["Channel / Rank / Topic / Tag / Author / User"]
  O --> Q["Feed / Video detail / Post"]
  Q --> R["Player / Comments / Interactions"]
  I --> S["Settings"]
  S --> T["Source / Network / Proxy / Preferences / Update"]
  E --> U["Deep link / file import overlay"]
  U --> H
```

### Android TV edition

```mermaid
flowchart TD
  A["TV bootstrap"] --> B["Startup gate"]
  B --> C["Optional PIN gate"]
  C --> D["TvProvider"]
  D --> E{"Active source?"}
  E -->|No| F["Source onboarding / LAN push / demo"]
  F --> E
  E -->|Yes| G["TV tabs"]
  G --> H["Home"]
  G --> I["Browse"]
  G --> J["Search index"]
  G --> K["Library"]
  G --> L["Settings"]
  H --> M["Detail"]
  I --> M
  J --> M
  M --> N["Player"]
  L --> O["Source / Display / Playback / Updates"]
  L --> P["Phone pairing / bidirectional sync"]
```

## 5. Flow Gaps / Owner Questions

- [ASK THE OWNER: ต้องการกำหนด first-run default tab เป็น Home เสมอ หรือใช้ค่าหน้าเริ่มต้นที่ผู้ใช้ตั้งไว้?]
- [ASK THE OWNER: Phone-TV pairing จะจำกัดเฉพาะ LAN ตาม implementation ปัจจุบัน หรือมีแผน remote pairing ผ่าน internet?]
