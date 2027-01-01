# Changelog

All notable changes to the **OmniAchievements** project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to the **`a.b.c`** versioning scheme:
- **`a`**: Main architecture version (current: `1` — Rust + Leptos + Pure SwiftUI).
- **`b`**: Major feature updates and milestones.
- **`c`**: Minor improvements, bug fixes, and configuration updates.

---

## [1.0.1] - 2027-01-01

### Fixed
- **SwiftUI iOS Build (`MainTabView.swift`)**: Fixed `List(selection:)` binding on iPadOS `NavigationSplitView` to use `Binding<MainSection?>` as required by iOS SwiftUI SDK.

---

## [1.0.0] - 2026-12-28

### Architecture Remake (100% Rust Server/Web/Decky Backend + Native SwiftUI iOS)
- **Rust Backend (`crates/server` — Axum + Tokio + SQLx + rustls)**:
  - Complete from-scratch backend rewrite compiled to a single high-performance static Rust binary.
  - **100% Drop-In Data Compatibility**: Directly reads and updates existing `data/omniachievements.sqlite` databases, `data/config.json`, bcrypt 6-digit profile PIN hashes, and JWT tokens with zero migration needed on Docker / TrueNAS SCALE upgrades.
  - Full feature parity across all 13 API groups: Master Password Gateway, Multi-User PIN Profiles, Games CRUD & Blacklist, Achievements & Auto-100%, Custom Platforms, Steam Web API + Family Sharing + Schema Importer, SteamGridDB Artwork, RetroAchievements Search & Sync, Gemini 2.5 Flash AI Achievement Architect + Procedural SVG Vector Badges + `.omniachievements.json`, Daily WAL-Safe `VACUUM INTO` SQLite Backups & JSON Export/Import, Offline Sync Endpoints (`/api/sync/pull` & `/push`), and Decky Integration.
  - Fixed legacy auto-link column name (`created_at`) in `/api/decky/achievements/:shortcutId` and added `/api/decky/plugin-zip` for binary-capable 1-click self-updates.
- **Rust WebAssembly Frontend (`crates/web` — Leptos 0.7 CSR + Pure Modern CSS)**:
  - Compiled to WebAssembly via Trunk with zero Node.js or external CSS build tools.
  - Refreshed OLED dark & crisp light glassmorphic design system with CSS custom properties and 7 live accent presets, bilingual EN/ES i18n, and full feature parity.
- **Pure Native SwiftUI iOS 16.0+ / iPadOS App (`ios/`)**:
  - Replaced Capacitor WebView with a true native SwiftUI application (zero CocoaPods, zero external dependencies).
  - Supports **iOS 16.0+** (compatible with TrollStore, SideStore, AltStore, Sideloadly, iPhone & iPad adaptive `NavigationSplitView`).
  - Full offline-first architecture (`OfflineStore` + `NWPathMonitor` `SyncEngine` + atomic mutation queue + optimistic achievement unlocking + haptic feedback).
- **SteamOS Decky Plugin Rust Backend (`crates/decky-backend` + `decky-plugin/`)**:
  - Replaced heavy Python backend logic with a persistent compiled Rust worker binary (`bin/omni-decky-backend`) communicating over JSON-RPC stdio via a ~95-line `main.py` shim.
  - Handles dynamic SteamOS config paths, pooled rustls HTTP requests, native Linux `/proc` running-game detection, and binary-aware 1-click self-updating (with `sudo -n` fallback).
  - Preserves native Steam **"Your Stuff"** tab injection and full gamepad Achievements Browser Modal.
- **Multi-Arch Zero-Node Docker Image & GitHub Actions**:
  - Rebuilt `docker/Dockerfile` as a 4-stage pure Rust build producing an ultra-slim multi-arch (`linux/amd64`, `linux/arm64`) image with bundled `x86_64` Decky backend binary.
  - Updated `.github/workflows/build-ios.yml` to build the static musl Decky binary + pure SwiftUI XcodeGen `.ipa` with automatic release changelogs.

---

## [0.3.0] - 2026-11-08

### Added
- **Native Steam "Your Stuff" Achievements Display**: Integrated an advanced GamepadUI injection engine into the Decky plugin that places an official-styled Achievements card directly into the non-Steam game's **"Your Stuff"** tab in SteamOS.
- **Full Achievements Browser Modal**: Selecting the Achievements card opens a full-screen, controller-navigable achievements browser modal (`showModal`).
- **Fuzzy Auto-Linking & Title Resolution**: Automatically resolves achievements by game title and links shortcuts for future instant loads.

---

## [0.2.5] - 2026-11-08

### Added
- **Automated GitHub Release Changelogs**, root `CHANGELOG.md`, TrueNAS SCALE `pull_policy: always` updates, and universal "Steam Deck & Handhelds" phrasing.

---

## [0.2.4] - 2026-11-08

### Fixed
- **Decky Pairing Authentication**, `sudo` / `sudo tee` SteamOS permissions, and dynamic config loading.
