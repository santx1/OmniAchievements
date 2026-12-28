# OmniAchievements — Decky Loader Plugin (v1.0.0 Rust Backend)

Displays custom, retro, and console achievements natively inside SteamOS GamepadUI under the **"Your Stuff"** tab for non-Steam games on Steam Deck & other handhelds (ROG Ally, Legion Go, MSI Claw, OneXPlayer, Ayaneo running SteamOS, Bazzite, or ChimeraOS).

## Architecture
- **`bin/omni-decky-backend`**: Long-lived static Rust worker binary handling HTTP/rustls requests, config loading, `/proc` running-game detection, and binary-capable 1-click self-updating.
- **`main.py`**: Minimal Decky Loader Python shim forwarding RPC methods over stdio JSON-RPC.
- **`dist/index.js`**: SteamOS GamepadUI Quick Access Menu & native **"Your Stuff"** tab injector + modal achievements browser.

## Installation
```bash
sudo mkdir -p ~/homebrew/plugins/OmniAchievements
sudo unzip -o OmniAchievements-Decky.zip -d ~/homebrew/plugins/OmniAchievements
sudo chmod +x ~/homebrew/plugins/OmniAchievements/bin/omni-decky-backend
sudo chown -R deck:deck ~/homebrew/plugins/OmniAchievements
sudo systemctl restart plugin_loader.service
```
