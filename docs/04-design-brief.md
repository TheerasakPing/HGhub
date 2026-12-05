# 04 — Design Brief Document

> Audit snapshot: 2026-12-05 · Extracted from CSS/theme tokens and component styles. This is not an owner-approved brand book.

## 1. Design System & Styling Approach

- Tailwind CSS v4 is loaded through `@tailwindcss/vite`; `src/index.css` imports Tailwind and custom styles.
- Standard semantic tokens are CSS custom properties in `src/styles/ios.css`, mainly `--p-*`, `--ios-*` and radius/shadow/motion variables.
- `@theme inline` in `src/index.css` maps Tailwind semantic utility names to CSS variables.
- Shared components are internal app components in `src/shared/ui/` and `src/shared/ui/ios/`; no external UI component library is the primary design system.
- Android TV has separate styles and tokens in `src/tv/tv.css`.
- Vite uses a legacy CSS transform and older WebView compatibility targets; style ordering is deliberate.
- Standard UI uses controlled glass/translucent materials for navigation/controls while keeping content surfaces more opaque.
- TV UI is dark and focus-first for D-pad navigation.

Evidence: `package.json`, `vite.config.ts`, `src/index.css`, `src/styles/ios.css`, `src/tv/tv.css`.

## 2. Color Palette

### 2.1 Standard edition — dark theme

| Token | Value | Use |
|---|---|---|
| `--p-canvas` | `#101012` | App canvas |
| `--p-bg` | `#151517` | Main background |
| `--p-s1` | `#232325` | Surface 1 |
| `--p-s2` | `#2b2b2e` | Surface 2 |
| `--p-s3` | `#343437` | Surface 3 |
| `--p-s4` | `#48484d` | Surface 4 |
| `--p-on` | `#f5f5f7` | Primary text |
| `--p-mut` | `#b6b6bd` | Muted text |
| `--p-dim` | `#a0a0a9` | Dim text |
| `--p-primary` | `#74b7ff` | Primary action |
| `--p-on-primary` | `#082749` | Text on primary |
| `--p-pc` | `#193c60` | Primary container |
| `--p-on-pc` | `#d4e8ff` | Text on primary container |
| `--p-sec` | `#343b45` | Secondary container |
| `--p-on-sec` | `#dcecff` | Text on secondary container |
| `--p-like` | `#ff819a` | Like accent |
| `--p-star` | `#f5cc66` | Rating/star |
| `--p-success` | `#69d98b` | Success |
| `--p-danger` | `#ff8e95` | Danger |
| `--p-on-danger` | `#47090f` | Text on danger |

### 2.2 Standard edition — light theme

| Token | Value |
|---|---|
| `--p-canvas` | `#e8e6e0` |
| `--p-bg` | `#eeece7` |
| `--p-s1` | `#f8f7f3` |
| `--p-s2` | `#f4f2ed` |
| `--p-s3` | `#e7e5df` |
| `--p-s4` | `#d2d0c9` |
| `--p-on` | `#25241f` |
| `--p-mut` | `#625f58` |
| `--p-dim` | `#706d65` |
| `--p-primary` | `#0065d5` |
| `--p-on-primary` | `#ffffff` |
| `--p-pc` | `#e0edff` |
| `--p-on-pc` | `#0052af` |
| `--p-danger` | `#c52b35` |
| `--p-on-danger` | `#ffffff` |
| `--p-sec` | `#e3edfb` |
| `--p-on-sec` | `#0054ad` |
| `--p-like` | `#bd2851` |
| `--p-star` | `#886200` |
| `--p-success` | `#247542` |

### 2.3 Android TV theme

| Token | Value |
|---|---|
| `--tv-bg` | `#0b0d10` |
| `--tv-surface-solid` | `#171a1f` |
| `--tv-elevated` | `#1d2127` |
| `--tv-muted` | `#9aa3ad` |
| `--tv-text` | `#f2f4f6` |
| `--tv-accent` | `#60cdff` |
| `--tv-focus-bg` | `#f5f7fa` |
| `--tv-focus-fg` | `#0b0d10` |

Evidence: `src/styles/ios.css` (root and `html.theme-light`), `src/tv/tv.css`.

## 3. Typography

- Font stack: `system-ui, -apple-system, BlinkMacSystemFont, sans-serif, "Apple Color Emoji", "Segoe UI Emoji", "Noto Color Emoji"`.
- No custom font file or `@font-face` declaration was found in inspected style entry points.
- Standard UI examples: 11px navigation labels/badges; 13px secondary labels and metadata; 16px inputs; 22px dialog heading/rank number; 34px page title.
- TV root scales with `clamp(12px, 1.875vw, 72px)`; controls use relative rem sizing for viewing distance.
- Font weights commonly range from 500 to 750 depending on hierarchy.

Evidence: `src/index.css`, `src/styles/ios.css`, `src/tv/tv.css`.

## 4. Layout / Motion / Components

- Standard radius tokens: xs 8px, sm 12px, md 20px, lg 28px, controls 999px.
- Standard mobile navigation height token: 76px.
- Glass tokens include edge/highlight/glass/selected/scrim; content is not globally translucent.
- Focus-visible buttons use a 3px primary outline; reduced-motion media queries disable selected animations.
- TV focus changes background/foreground, scale and shadow to support D-pad navigation.
- Player UI uses explicit high-contrast text/shadows over video instead of inheriting theme text colors.

Evidence: `src/styles/ios.css`, `src/styles/ios-duo.css`, `src/tv/tv.css`.

## 5. Brand Identity / Mood & Tone

**Observed in code**

- Product name and logo asset: HGhubX / `hghubx.svg`.
- Standard design is iOS-inspired, compact, rounded and surface-layered, with restrained glass effects.
- TV design is dark, high-contrast and remote-focus oriented.
- No approved brand book, logo usage rules, voice/tone guide or design rationale was found.

- [ASK THE OWNER: ยืนยัน iOS-inspired visual direction เป็น design language หลัก หรือเป็นเพียง implementation ปัจจุบัน?]
- [ASK THE OWNER: มี brand colors, logo variants, typography หรือ spacing rules ที่ต้องยึดเป็นมาตรฐานหรือไม่?]
- [ASK THE OWNER: TV theme ควรคง dark-only หรือรองรับ light/high-contrast mode เพิ่มเติม?]
- [ASK THE OWNER: ภาษาเริ่มต้นสำหรับผู้ใช้ใหม่ควรเป็น Thai, English หรือ zh-CN ตาม default ปัจจุบัน?]
