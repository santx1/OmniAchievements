Disclaimer: This app has been 100% AI made, including documentation and all the code. If you want a human-made app, this is not for you.

<div align="center">

# 🎮 OmniAchievements v1.0.0
### The Definitive Self-Hosted Cross-Platform Game & Achievement Hub — Rebuilt in Rust & Native SwiftUI

[![Docker](https://img.shields.io/badge/Docker-Multi--Arch%20(amd64%20%7C%20arm64)-2496ED?style=for-the-badge&logo=docker&logoColor=white)](docker-compose.yml)
[![GHCR](https://img.shields.io/badge/GHCR-ghcr.io%2Fsantx1%2Fomniachievements-blue?style=for-the-badge&logo=github)](https://github.com/santx1/OmniAchievements/pkgs/container/omniachievements)
[![Rust](https://img.shields.io/badge/Rust-Axum_%2B_Leptos_WASM-orange?style=for-the-badge&logo=rust&logoColor=white)](crates/)
[![SwiftUI](https://img.shields.io/badge/iOS_16%2B-Pure_SwiftUI_IPA-000000?style=for-the-badge&logo=swift&logoColor=white)](ios/)
[![SteamOS / Decky](https://img.shields.io/badge/SteamOS-Rust_Decky_Plugin-1a9fff?style=for-the-badge&logo=steam&logoColor=white)](decky-plugin/)

<p align="center">
  A self-hosted, multi-user ecosystem built in <strong>Rust (Axum + SQLx SQLite + Leptos WebAssembly)</strong> and <strong>Native SwiftUI</strong> that synchronizes all your games, playtimes, and achievements across <strong>Steam, PlayStation, Xbox, Nintendo Switch, RetroArch/Emulators, Epic Games, and GOG</strong> across <strong>Web, iOS/iPadOS, and SteamOS (Steam Deck &amp; other handhelds)</strong>.
</p>

</div>

---

## 📱 Supported Platforms & Clients

| Platform | Client Stack | Key Capabilities |
|---|---|---|
| **Home Servers & NAS** *(Ubuntu, Debian, TrueNAS SCALE, Unraid, Synology, Raspberry Pi 4/5)* | **Rust Server** (`omni-server` via Docker `amd64`/`arm64`) | Single compiled Axum + SQLx binary, drop-in compatible with existing `omniachievements.sqlite` & `config.json`, WAL-safe daily snapshots, ~40 MB container image. |
| **Web Browser (PC, Mac, Linux)** | **Leptos WebAssembly SPA** (`omni-web`) | 100% Rust WASM + Pure Modern CSS (zero Node.js), OLED dark & crisp light glassmorphic UI, 7 accent colors, EN/ES bilingual i18n, real-time server sync. |
| **iPhone & iPad (iOS 16.0+)** | **Pure Native SwiftUI IPA** (`OmniAchievements.ipa`) | Zero WebView/Capacitor, native `NavigationSplitView` on iPad, haptic 6-digit PIN pad, full offline-first cache & `NWPathMonitor` atomic sync queue. Compatible with **TrollStore, SideStore, AltStore & Sideloadly**. |
| **Steam Deck & Other Handhelds** *(Steam Deck LCD/OLED, ROG Ally, Legion Go, MSI Claw, OneXPlayer, Ayaneo running SteamOS, Bazzite, ChimeraOS)* | **Rust Decky Plugin** (`OmniAchievements-Decky.zip`) | Static Rust `omni-decky-backend` worker over stdio JSON-RPC, native **"Your Stuff"** Steam achievements display & full gamepad modal browser, `/proc` auto-detection, 1-click self-updater. |

---

## ✨ Key Features

- **100% Drop-In Upgrade from v0.x**: Directly compatible with existing `./data/omniachievements.sqlite`, `./data/config.json`, bcrypt 6-digit profile PINs, and TrueNAS SCALE Docker Compose setups.
- **Steam Web API & Family Sharing**: Automatic owned library sync, multi-account Steam Family Sharing tracking, persistent free-game bloat blacklist, official achievement schema importer for non-Steam titles, and automatic 100% Gold Crown classification.
- **RetroAchievements & SteamGridDB**: Built-in RetroAchievements search & progress sync, plus visual SteamGridDB vertical cover (`600x900`) and wide hero banner (`1920x620`) artwork chooser.
- **AI Achievement Architect & Vector SVG Badges**: Generate bilingual (EN/ES) achievement packs with Google Gemini 2.5 Flash or the built-in offline curated engine, complete with procedural metallic SVG emblems and portable `.omniachievements.json` import/export.
- **Native SteamOS "Your Stuff" Achievements**: Non-Steam games display achievements directly inside the native **"Your Stuff"** tab with Steam's glowing blue controller focus ring and full D-pad navigable modal.
- **Multi-User Household Profiles**: Separate libraries, themes, 7 accent presets, neutral SVG/URL avatars, and 6-digit PIN security.

---

## 🚀 Quickstart: Server Deployment (Docker)

### Method 1: Instant 1-Line Run
```bash
docker run -d \
  --name omniachievements \
  --restart unless-stopped \
  -p 3001:3001 \
  -v $(pwd)/data:/app/data \
  -e MASTER_PASSWORD=MySecretPassword123! \
  ghcr.io/santx1/omniachievements:latest
```

### Method 2: Docker Compose (Recommended)
```yaml
services:
  omniachievements:
    container_name: omniachievements
    image: ghcr.io/santx1/omniachievements:latest
    pull_policy: always
    restart: unless-stopped
    ports:
      - "3001:3001"
    environment:
      - RUST_ENV=production
      - PORT=3001
      - DATA_DIR=/app/data
      - MASTER_PASSWORD=MySecretPassword123!
      - STEAM_API_KEY=
      - STEAMGRIDDB_API_KEY=
      - GEMINI_API_KEY=
      - JWT_SECRET=change_to_a_random_string
    volumes:
      - ./data:/app/data
```
```bash
docker compose up -d
```
Open **`http://localhost:3001`** (default Player One PIN: **`000000`**).

### Method 3: TrueNAS SCALE Updates
Because `pull_policy: always` is set in `docker-compose.yml`, simply click **Edit -> Save** on your Custom App in the TrueNAS SCALE Web UI to pull the latest v1.0.0 Rust image automatically without SSH or touching your dataset!

---

## 🕹️ Steam Deck & Other Handhelds (Decky Plugin)

### Installation (uses `sudo` for `homebrew` permissions)
```bash
sudo mkdir -p ~/homebrew/plugins/OmniAchievements
sudo unzip -o OmniAchievements-Decky.zip -d ~/homebrew/plugins/OmniAchievements
sudo chmod +x ~/homebrew/plugins/OmniAchievements/bin/omni-decky-backend
sudo chown -R deck:deck ~/homebrew/plugins/OmniAchievements
sudo systemctl restart plugin_loader.service
```

### 1-Line Quick Pairing
In OmniAchievements (**Settings > Steam Deck & Handhelds**), generate a pairing token and run the copied 1-line command in Konsole or SSH:
```bash
sudo mkdir -p ~/homebrew/settings/OmniAchievements ~/.config && echo '{"server_url":"http://<YOUR_SERVER_IP>:3001","token":"<YOUR_TOKEN>"}' | sudo tee ~/homebrew/settings/OmniAchievements/config.json ~/.config/omni_achievements_decky.json >/dev/null && sudo systemctl restart plugin_loader.service
```

### Fixing Self-Updater Permissions (if needed)
```bash
sudo chown -R deck:deck ~/homebrew/plugins/OmniAchievements && sudo chmod -R 755 ~/homebrew/plugins/OmniAchievements
```

---

## 🛠️ Local Development (Rust Workspace)

Prerequisites: `rustup` (`wasm32-unknown-unknown` target), `trunk` (`cargo install trunk`), and for iOS builds on macOS: Xcode 15+ & `xcodegen`.

```bash
# 1. Build Leptos WASM web frontend (pure CSS, zero Node)
cd crates/web && trunk build --release && cd ../..

# 2. Run the Axum + SQLx Rust server (serves API + built WASM UI on :3001)
cargo run --release -p omni-server

# 3. Build the Rust Decky backend binary
cargo build --release -p omni-decky-backend
```

### Workspace Layout
```
├── crates/
│   ├── shared/         # Shared models, EN/ES i18n, SVG badge & avatar generator
│   ├── server/         # Axum + Tokio + SQLx SQLite + rustls server
│   ├── web/            # Leptos 0.7 CSR WebAssembly SPA + Pure Modern CSS
│   └── decky-backend/  # Static Rust JSON-RPC stdio backend for SteamOS Decky
├── decky-plugin/       # Thin main.py shim + Steam GamepadUI "Your Stuff" bridge
├── ios/                # Pure Native SwiftUI iOS 16.0+ / iPadOS app (XcodeGen)
└── docker/             # Multi-arch zero-Node Rust Dockerfile
```
