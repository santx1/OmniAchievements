use base64::Engine;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::io::{self, BufRead, Cursor, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Deserialize)]
struct RpcRequest {
    method: String,
    #[serde(default)]
    args: Value,
}

#[derive(Serialize, Deserialize, Default)]
struct DeckyConfig {
    server_url: String,
    token: String,
}

struct Backend {
    plugin_dir: PathBuf,
    server_url: String,
    token: String,
    http: Client,
}

impl Backend {
    fn new(plugin_dir: PathBuf) -> Self {
        let http = Client::builder()
            .user_agent(format!("OmniAchievements-Decky/{}", env!("CARGO_PKG_VERSION")))
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        let mut b = Self {
            plugin_dir,
            server_url: "http://192.168.1.100:3001".to_string(),
            token: String::new(),
            http,
        };
        b.load_config();
        b
    }

    fn user_home() -> PathBuf {
        let deck = PathBuf::from("/home/deck");
        if deck.is_dir() {
            return deck;
        }
        for key in ["DECKY_USER_HOME", "HOME"] {
            if let Ok(v) = env::var(key) {
                if !v.is_empty() {
                    return PathBuf::from(v);
                }
            }
        }
        PathBuf::from("/root")
    }

    fn candidate_config_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Ok(settings_dir) = env::var("DECKY_PLUGIN_SETTINGS_DIR") {
            if !settings_dir.is_empty() {
                paths.push(PathBuf::from(settings_dir).join("config.json"));
            }
        }
        let home = Self::user_home();
        paths.push(home.join("homebrew/settings/OmniAchievements/config.json"));
        paths.push(home.join(".config/omni_achievements_decky.json"));
        paths.push(home.join(".config/omni_achievements/config.json"));
        if let Ok(h) = env::var("HOME") {
            let p = PathBuf::from(h).join(".config/omni_achievements_decky.json");
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
        paths
    }

    fn primary_config_path(&self) -> PathBuf {
        if let Ok(settings_dir) = env::var("DECKY_PLUGIN_SETTINGS_DIR") {
            if !settings_dir.is_empty() {
                let d = PathBuf::from(settings_dir);
                let _ = fs::create_dir_all(&d);
                return d.join("config.json");
            }
        }
        for p in self.candidate_config_paths() {
            if p.exists() {
                return p;
            }
        }
        let fallback = Self::user_home().join(".config/omni_achievements_decky.json");
        if let Some(parent) = fallback.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fallback
    }

    fn load_config(&mut self) {
        for p in self.candidate_config_paths() {
            if !p.exists() {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                    if let Some(u) = val["server_url"].as_str().filter(|s| !s.trim().is_empty()) {
                        self.server_url = u.trim().to_string();
                    }
                    if let Some(t) = val["token"].as_str().filter(|s| !s.trim().is_empty()) {
                        self.token = t.trim().to_string();
                        break;
                    }
                }
            }
        }
    }

    fn save_config(&self) {
        let path = self.primary_config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let cfg = DeckyConfig {
            server_url: self.server_url.clone(),
            token: self.token.clone(),
        };
        if let Ok(pretty) = serde_json::to_string_pretty(&cfg) {
            let _ = fs::write(&path, pretty);
        }
    }

    fn api_request(&self, endpoint: &str, method: &str, body: Option<Value>) -> Value {
        let base = self.server_url.trim_end_matches('/');
        let url = format!("{base}/api/decky{endpoint}");

        let mut req = match method {
            "POST" => self.http.post(&url),
            "DELETE" => self.http.delete(&url),
            "PUT" => self.http.put(&url),
            _ => self.http.get(&url),
        };

        req = req
            .header("Content-Type", "application/json")
            .header("X-Decky-Token", &self.token);

        if let Some(b) = body {
            req = req.json(&b);
        }

        match req.send() {
            Ok(resp) => {
                let status = resp.status();
                let text = resp.text().unwrap_or_default();
                if let Ok(parsed) = serde_json::from_str::<Value>(&text) {
                    parsed
                } else if status.is_success() {
                    json!({ "ok": true })
                } else {
                    json!({ "error": format!("HTTP {}", status.as_u16()) })
                }
            }
            Err(e) => json!({ "error": format!("Connection failed: {e}") }),
        }
    }

    fn local_version(&self) -> String {
        let p = self.plugin_dir.join("plugin.json");
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                if let Some(ver) = v["version"].as_str() {
                    return ver.to_string();
                }
            }
        }
        env!("CARGO_PKG_VERSION").to_string()
    }

    fn compare_versions(v1: &str, v2: &str) -> i32 {
        let parse = |s: &str| -> Vec<u64> {
            s.chars()
                .filter(|c| c.is_ascii_digit() || *c == '.')
                .collect::<String>()
                .split('.')
                .filter_map(|p| p.parse::<u64>().ok())
                .collect()
        };
        let mut a = parse(v1);
        let mut b = parse(v2);
        let len = a.len().max(b.len());
        a.resize(len, 0);
        b.resize(len, 0);
        match a.cmp(&b) {
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
        }
    }

    fn safe_write(&self, target: &Path, bytes: &[u8], executable: bool) -> Result<(), String> {
        if let Some(parent) = target.parent() {
            if fs::create_dir_all(parent).is_err() {
                let _ = Command::new("sudo")
                    .args(["-n", "mkdir", "-p", &parent.to_string_lossy()])
                    .output();
                let _ = Command::new("sudo")
                    .args(["-n", "chmod", "777", &parent.to_string_lossy()])
                    .output();
            }
        }

        let tmp = PathBuf::from(format!("{}.new", target.display()));
        let mode = if executable { 0o755 } else { 0o644 };

        // 1. Direct atomic write + rename
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(mode));
            if fs::rename(&tmp, target).is_ok() {
                return Ok(());
            }
            let _ = fs::remove_file(&tmp);
        }

        // 2. Fix ownership/permissions via sudo -n and retry
        let dir_str = self.plugin_dir.to_string_lossy().to_string();
        let _ = Command::new("sudo")
            .args(["-n", "chmod", "-R", "777", &dir_str])
            .output();
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(mode));
            if fs::rename(&tmp, target).is_ok() {
                return Ok(());
            }
            let _ = fs::remove_file(&tmp);
        }

        // 3. Fallback: sudo -n tee
        if let Ok(mut child) = Command::new("sudo")
            .args(["-n", "tee", &target.to_string_lossy()])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(bytes);
            }
            if let Ok(status) = child.wait() {
                if status.success() {
                    let mode_str = if executable { "755" } else { "666" };
                    let _ = Command::new("sudo")
                        .args(["-n", "chmod", mode_str, &target.to_string_lossy()])
                        .output();
                    return Ok(());
                }
            }
        }

        Err(format!(
            "Permission denied writing to '{}'. Run: sudo chown -R $(whoami) '{}'",
            target.display(),
            self.plugin_dir.display()
        ))
    }

    fn handle(&mut self, method: &str, args: &Value) -> Value {
        match method {
            "configure" => {
                if let Some(raw_url) = args["server_url"].as_str().filter(|s| !s.trim().is_empty()) {
                    let mut u = raw_url.trim().to_string();
                    if !u.starts_with("http://") && !u.starts_with("https://") {
                        u = format!("http://{u}");
                    }
                    self.server_url = u;
                }
                if let Some(tok) = args["token"].as_str().filter(|s| !s.trim().is_empty()) {
                    self.token = tok.trim().to_string();
                }
                self.save_config();
                self.check_connection()
            }
            "get_config" => {
                self.load_config();
                json!({
                    "server_url": self.server_url,
                    "token": self.token,
                    "has_token": !self.token.is_empty()
                })
            }
            "check_connection" => self.check_connection(),
            "get_games" => self.api_request("/games", "GET", None),
            "get_links" => self.api_request("/links", "GET", None),
            "link_shortcut" => {
                let sc = str_arg(args, &["steam_shortcut_id", "steamShortcutId"]);
                let gid = str_arg(args, &["game_id", "gameId"]);
                let name = str_arg(args, &["shortcut_name", "shortcutName"]);
                self.api_request(
                    "/link",
                    "POST",
                    Some(json!({
                        "steamShortcutId": sc,
                        "gameId": gid,
                        "shortcutName": name
                    })),
                )
            }
            "unlink_shortcut" => {
                let id = str_arg(args, &["link_id", "linkId"]);
                self.api_request(&format!("/link/{id}"), "DELETE", None)
            }
            "get_achievements" => {
                let sc = str_arg(args, &["shortcut_id", "shortcutId"]);
                let title = str_arg(args, &["title", "name"]);
                let mut ep = format!("/achievements/{sc}");
                if !title.is_empty() {
                    ep.push_str(&format!("?name={}", urlencoding::encode(&title)));
                }
                self.api_request(&ep, "GET", None)
            }
            "toggle_achievement" => {
                let ach_id = str_arg(args, &["achievement_id", "achievementId"]);
                let unlocked = args
                    .get("is_unlocked")
                    .or_else(|| args.get("isUnlocked"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                self.api_request(
                    "/toggle-achievement",
                    "POST",
                    Some(json!({
                        "achievementId": ach_id,
                        "isUnlocked": unlocked
                    })),
                )
            }
            "match_game" => {
                let name = str_arg(args, &["shortcut_name", "name"]);
                self.api_request(
                    &format!("/match?name={}", urlencoding::encode(&name)),
                    "GET",
                    None,
                )
            }
            "log_playtime" => {
                let sc = str_arg(args, &["shortcut_id", "shortcutId"]);
                let gid = str_arg(args, &["game_id", "gameId"]);
                let mins = args["minutes"].as_i64().unwrap_or(5);
                self.api_request(
                    "/log-playtime",
                    "POST",
                    Some(json!({
                        "shortcutId": sc,
                        "gameId": if gid.is_empty() { Value::Null } else { json!(gid) },
                        "minutes": mins
                    })),
                )
            }
            "detect_running_game" => self.detect_running_game(),
            "get_plugin_version" => json!({
                "version": self.local_version(),
                "plugin_dir": self.plugin_dir.to_string_lossy(),
                "engine": "rust"
            }),
            "check_for_updates" => {
                let source = args["source"].as_str().unwrap_or("auto");
                self.check_for_updates(source)
            }
            "apply_update" => {
                let source = args["source"].as_str().unwrap_or("auto");
                self.apply_update(source)
            }
            other => json!({ "error": format!("Unknown method: {other}") }),
        }
    }

    fn check_connection(&mut self) -> Value {
        self.load_config();
        if self.server_url.is_empty() {
            return json!({
                "online": false,
                "authenticated": false,
                "error": "Server URL is not set"
            });
        }

        let ping = self.api_request("/ping", "GET", None);
        if let Some(err) = ping["error"].as_str() {
            return json!({
                "online": false,
                "authenticated": false,
                "server_url": self.server_url,
                "error": format!("Cannot reach server ({err}). Check IP, port, and Wi-Fi.")
            });
        }
        if ping["status"].as_str() != Some("online") {
            return json!({
                "online": false,
                "authenticated": false,
                "server_url": self.server_url,
                "error": "Unexpected server response (status is not online)"
            });
        }

        let server_ver = ping["version"].as_str().unwrap_or("unknown");
        if self.token.is_empty() {
            return json!({
                "online": true,
                "authenticated": false,
                "server_url": self.server_url,
                "server_version": server_ver,
                "warning": format!("Server online (v{server_ver})! Pairing Token is missing. Configure it from Settings > Steam Deck & Handhelds.")
            });
        }

        let games_res = self.api_request("/games", "GET", None);
        if let Some(err) = games_res["error"].as_str() {
            return json!({
                "online": true,
                "authenticated": false,
                "server_url": self.server_url,
                "server_version": server_ver,
                "error": format!("Server online, but Pairing Token rejected: {err}")
            });
        }

        let count = games_res["games"].as_array().map(|a| a.len()).unwrap_or(0);
        json!({
            "online": true,
            "authenticated": true,
            "server_url": self.server_url,
            "server_version": server_ver,
            "game_count": count,
            "message": format!("Connected! Server v{server_ver} • {count} games synced")
        })
    }

    fn detect_running_game(&self) -> Value {
        let Ok(entries) = fs::read_dir("/proc") else {
            return json!({ "app_id": null });
        };

        for entry in entries.flatten() {
            let fname = entry.file_name();
            let pid_str = fname.to_string_lossy();
            if !pid_str.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let pid_dir = entry.path();
            let Ok(bytes) = fs::read(pid_dir.join("environ")) else {
                continue;
            };

            let mut app_id: Option<String> = None;
            let mut install_path = String::new();

            for chunk in bytes.split(|&b| b == 0) {
                if let Some(eq) = chunk.iter().position(|&b| b == b'=') {
                    let k = &chunk[..eq];
                    let v = &chunk[eq + 1..];
                    if k == b"SteamAppId" || k == b"SteamGameId" {
                        let s = String::from_utf8_lossy(v).trim().to_string();
                        if !s.is_empty() && s != "0" && s != "769" {
                            app_id = Some(s);
                        }
                    } else if k == b"STEAM_COMPAT_INSTALL_PATH" {
                        install_path = String::from_utf8_lossy(v).trim().to_string();
                    }
                }
            }

            if let Some(aid) = app_id {
                let title_from_path = Path::new(&install_path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let proc_name = fs::read_to_string(pid_dir.join("comm"))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let title = if !title_from_path.is_empty() {
                    title_from_path
                } else {
                    proc_name.clone()
                };

                return json!({
                    "app_id": aid,
                    "app_title": title,
                    "process_name": proc_name
                });
            }
        }

        json!({ "app_id": null })
    }

    fn check_for_updates(&self, source: &str) -> Value {
        let current = self.local_version();

        if source == "server" || source == "auto" {
            let info = self.api_request("/plugin-info", "GET", None);
            if let Some(latest) = info["version"].as_str() {
                return json!({
                    "current_version": current,
                    "latest_version": latest,
                    "update_available": Self::compare_versions(latest, &current) > 0,
                    "source": "server",
                    "changelog": info["changelog"].as_str().unwrap_or("Update from local Rust server"),
                    "updated_at": info["updatedAt"].as_str().unwrap_or(""),
                    "error": null
                });
            }
            if source == "server" {
                return json!({
                    "current_version": current,
                    "latest_version": current,
                    "update_available": false,
                    "source": "server",
                    "error": info["error"].as_str().unwrap_or("Server update check failed")
                });
            }
        }

        if source == "github" || source == "auto" {
            let url = "https://raw.githubusercontent.com/santx1/OmniAchievements/main/decky-plugin/plugin.json";
            if let Ok(resp) = self.http.get(url).send() {
                if let Ok(val) = resp.json::<Value>() {
                    if let Some(latest) = val["version"].as_str() {
                        return json!({
                            "current_version": current,
                            "latest_version": latest,
                            "update_available": Self::compare_versions(latest, &current) > 0,
                            "source": "github",
                            "changelog": "Latest release from GitHub",
                            "error": null
                        });
                    }
                }
            }
        }

        json!({
            "current_version": current,
            "latest_version": current,
            "update_available": false,
            "source": source,
            "error": "Could not reach update source"
        })
    }

    fn apply_update(&self, source: &str) -> Value {
        let old_ver = self.local_version();
        let mut updated_files: Vec<String> = Vec::new();

        let use_source = if source == "auto" {
            let check = self.check_for_updates("server");
            if check["error"].is_null() { "server" } else { "github" }
        } else {
            source
        };

        let result: Result<(), String> = (|| {
            if use_source == "server" {
                // Prefer full zip from server (includes Rust binary + JS + main.py)
                let zip_url = format!("{}/api/decky/plugin-zip", self.server_url.trim_end_matches('/'));
                if let Ok(resp) = self.http.get(&zip_url).timeout(Duration::from_secs(20)).send() {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes() {
                            let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
                                .map_err(|e| format!("Invalid plugin zip: {e}"))?;
                            for i in 0..archive.len() {
                                let mut f = archive.by_index(i).map_err(|e| e.to_string())?;
                                if f.is_dir() {
                                    continue;
                                }
                                let rel = f.name().to_string();
                                if rel.contains("..") || rel.starts_with('/') {
                                    continue;
                                }
                                let mut content = Vec::new();
                                io::Read::read_to_end(&mut f, &mut content).map_err(|e| e.to_string())?;
                                let is_exec = rel.starts_with("bin/");
                                self.safe_write(&self.plugin_dir.join(&rel), &content, is_exec)?;
                                updated_files.push(rel);
                            }
                            return Ok(());
                        }
                    }
                }

                // Fallback to JSON plugin-bundle
                let bundle = self.api_request("/plugin-bundle", "GET", None);
                if let Some(files) = bundle["files"].as_object() {
                    for (rel, content) in files {
                        if let Some(txt) = content.as_str() {
                            self.safe_write(&self.plugin_dir.join(rel), txt.as_bytes(), false)?;
                            updated_files.push(rel.clone());
                        }
                    }
                }
                if let Some(bin_files) = bundle["binaryFiles"].as_object() {
                    for (rel, b64) in bin_files {
                        if let Some(s) = b64.as_str() {
                            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(s) {
                                self.safe_write(&self.plugin_dir.join(rel), &bytes, true)?;
                                updated_files.push(rel.clone());
                            }
                        }
                    }
                }
                if updated_files.is_empty() {
                    return Err("Server update bundle contained no files".into());
                }
                Ok(())
            } else {
                // Download latest release OmniAchievements-Decky.zip from GitHub Releases
                let release_zip_url = "https://github.com/santx1/OmniAchievements/releases/latest/download/OmniAchievements-Decky.zip";
                let resp = self
                    .http
                    .get(release_zip_url)
                    .timeout(Duration::from_secs(30))
                    .send()
                    .map_err(|e| format!("GitHub download failed: {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("GitHub release download HTTP {}", resp.status()));
                }
                let bytes = resp.bytes().map_err(|e| e.to_string())?;
                let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
                    .map_err(|e| format!("Invalid GitHub release zip: {e}"))?;
                for i in 0..archive.len() {
                    let mut f = archive.by_index(i).map_err(|e| e.to_string())?;
                    if f.is_dir() {
                        continue;
                    }
                    let rel = f.name().to_string();
                    if rel.contains("..") || rel.starts_with('/') {
                        continue;
                    }
                    let mut content = Vec::new();
                    io::Read::read_to_end(&mut f, &mut content).map_err(|e| e.to_string())?;
                    let is_exec = rel.starts_with("bin/");
                    self.safe_write(&self.plugin_dir.join(&rel), &content, is_exec)?;
                    updated_files.push(rel);
                }
                Ok(())
            }
        })();

        match result {
            Ok(()) => {
                let new_ver = self.local_version();
                json!({
                    "success": true,
                    "old_version": old_ver,
                    "new_version": new_ver,
                    "source": use_source,
                    "files_updated": updated_files,
                    "message": format!("Successfully updated to v{new_ver}!")
                })
            }
            Err(e) => json!({
                "success": false,
                "error": format!("Update failed: {e}")
            }),
        }
    }
}

fn str_arg(args: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(v) = args.get(*k) {
            if let Some(s) = v.as_str() {
                return s.to_string();
            }
            if let Some(n) = v.as_i64() {
                return n.to_string();
            }
            if let Some(n) = v.as_u64() {
                return n.to_string();
            }
        }
    }
    String::new()
}

fn main() {
    let plugin_dir = env::args()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| {
            env::current_exe()
                .ok()
                .and_then(|p| p.parent().and_then(|b| b.parent()).map(Path::to_path_buf))
        })
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let mut backend = Backend::new(plugin_dir);
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let Ok(raw) = line else { break };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<RpcRequest>(trimmed) {
            Ok(req) => backend.handle(&req.method, &req.args),
            Err(e) => json!({ "error": format!("Invalid RPC JSON: {e}") }),
        };

        let _ = writeln!(stdout, "{response}");
        let _ = stdout.flush();
    }
}
