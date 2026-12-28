use gloo_net::http::{Request, RequestBuilder};
use gloo_storage::{LocalStorage, Storage};
use omni_shared::models::{
    Achievement, AchievementPack, BlacklistItem, CustomPlatform, Game, GeneratedAchievement,
    Profile, RetroSearchResult, StatsData, SteamGridDbGame, SteamGridItem, SteamSyncStats,
    SystemSettings,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const KEY_MASTER_TOKEN: &str = "omni_master_token";
const KEY_PROFILE_TOKEN: &str = "omni_profile_token";
const KEY_PROFILE_ID: &str = "omni_profile_id";
const KEY_SERVER_URL: &str = "omni_server_url";

pub fn get_server_url() -> String {
    LocalStorage::get::<String>(KEY_SERVER_URL)
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_string()
}

pub fn set_server_url(url: &str) {
    let clean = url.trim().trim_end_matches('/');
    if clean.is_empty() {
        LocalStorage::delete(KEY_SERVER_URL);
    } else {
        let _ = LocalStorage::set(KEY_SERVER_URL, clean.to_string());
    }
}

pub fn get_master_token() -> Option<String> {
    LocalStorage::get::<String>(KEY_MASTER_TOKEN).ok().filter(|s| !s.is_empty())
}

pub fn set_master_token(token: Option<&str>) {
    match token {
        Some(t) => { let _ = LocalStorage::set(KEY_MASTER_TOKEN, t.to_string()); }
        None => LocalStorage::delete(KEY_MASTER_TOKEN),
    }
}

pub fn get_profile_token() -> Option<String> {
    LocalStorage::get::<String>(KEY_PROFILE_TOKEN).ok().filter(|s| !s.is_empty())
}

pub fn get_profile_id() -> Option<String> {
    LocalStorage::get::<String>(KEY_PROFILE_ID).ok().filter(|s| !s.is_empty())
}

pub fn set_active_profile_session(id: Option<&str>, token: Option<&str>) {
    match id {
        Some(v) => { let _ = LocalStorage::set(KEY_PROFILE_ID, v.to_string()); }
        None => LocalStorage::delete(KEY_PROFILE_ID),
    }
    match token {
        Some(v) => { let _ = LocalStorage::set(KEY_PROFILE_TOKEN, v.to_string()); }
        None => LocalStorage::delete(KEY_PROFILE_TOKEN),
    }
}

pub fn full_url(path: &str) -> String {
    let base = get_server_url();
    if base.is_empty() {
        format!("/api{path}")
    } else {
        format!("{base}/api{path}")
    }
}

fn attach_headers(mut req: RequestBuilder) -> RequestBuilder {
    req = req.header("Content-Type", "application/json");
    if let Some(mt) = get_master_token() {
        req = req.header("Authorization", &format!("Bearer {mt}"));
    }
    if let Some(pt) = get_profile_token() {
        req = req.header("X-Profile-Token", &pt);
    }
    if let Some(pid) = get_profile_id() {
        req = req.header("X-Profile-Id", &pid);
    }
    req
}

async fn parse_response<T: DeserializeOwned>(resp: gloo_net::http::Response) -> Result<T, String> {
    let status = resp.status();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if let Some(msg) = v["error"].as_str() {
                return Err(msg.to_string());
            }
        }
        return Err(format!("HTTP {status}: {text}"));
    }
    serde_json::from_str::<T>(&text).map_err(|e| format!("Decode error: {e}"))
}

pub async fn api_get<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let resp = attach_headers(Request::get(&full_url(path)))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

pub async fn api_post<T: DeserializeOwned>(path: &str, body: &Value) -> Result<T, String> {
    let resp = attach_headers(Request::post(&full_url(path)))
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

pub async fn api_put<T: DeserializeOwned>(path: &str, body: &Value) -> Result<T, String> {
    let resp = attach_headers(Request::put(&full_url(path)))
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

pub async fn api_patch<T: DeserializeOwned>(path: &str, body: &Value) -> Result<T, String> {
    let resp = attach_headers(Request::patch(&full_url(path)))
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

pub async fn api_delete<T: DeserializeOwned>(path: &str, body: Option<&Value>) -> Result<T, String> {
    let req = attach_headers(Request::delete(&full_url(path)));
    let resp = if let Some(b) = body {
        req.body(b.to_string())
            .map_err(|e| e.to_string())?
            .send()
            .await
    } else {
        req.send().await
    }
    .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

// --- High-level API helpers ---

pub async fn check_health() -> Result<Value, String> {
    api_get("/health").await
}

pub async fn check_auth_status() -> bool {
    api_get::<Value>("/auth/status")
        .await
        .ok()
        .and_then(|v| v["authenticated"].as_bool())
        .unwrap_or(false)
}

pub async fn master_login(password: &str) -> Result<String, String> {
    let v: Value = api_post("/auth/master-login", &json!({ "masterPassword": password })).await?;
    let tok = v["token"]
        .as_str()
        .ok_or_else(|| "Missing token".to_string())?
        .to_string();
    set_master_token(Some(&tok));
    Ok(tok)
}

pub async fn get_system_settings() -> Result<SystemSettings, String> {
    api_get("/auth/settings").await
}

pub async fn update_system_settings(body: &Value) -> Result<Value, String> {
    api_post("/auth/settings", body).await
}

pub async fn list_profiles() -> Result<Vec<Profile>, String> {
    let v: Value = api_get("/profiles").await?;
    serde_json::from_value(v["profiles"].clone()).map_err(|e| e.to_string())
}

pub async fn create_profile(body: &Value) -> Result<Profile, String> {
    let v: Value = api_post("/profiles", body).await?;
    serde_json::from_value(v["profile"].clone()).map_err(|e| e.to_string())
}

pub async fn verify_profile_pin(id: &str, pin: &str) -> Result<(String, Profile), String> {
    let v: Value = api_post(&format!("/profiles/{id}/verify-pin"), &json!({ "pin": pin })).await?;
    let token = v["profileToken"].as_str().unwrap_or_default().to_string();
    let profile: Profile = serde_json::from_value(v["profile"].clone()).map_err(|e| e.to_string())?;
    Ok((token, profile))
}

pub async fn update_profile(id: &str, body: &Value) -> Result<Profile, String> {
    let v: Value = api_put(&format!("/profiles/{id}"), body).await?;
    serde_json::from_value(v["profile"].clone()).map_err(|e| e.to_string())
}

pub async fn delete_profile(id: &str) -> Result<(), String> {
    let _: Value = api_delete(&format!("/profiles/{id}"), None).await?;
    Ok(())
}

pub async fn list_platforms() -> Result<Vec<CustomPlatform>, String> {
    let v: Value = api_get("/platforms").await?;
    serde_json::from_value(v["platforms"].clone()).map_err(|e| e.to_string())
}

pub async fn create_platform(name: &str, color: &str) -> Result<CustomPlatform, String> {
    let v: Value = api_post("/platforms", &json!({ "name": name, "color": color })).await?;
    serde_json::from_value(v["platform"].clone()).map_err(|e| e.to_string())
}

#[allow(dead_code)]
pub async fn update_platform(id: &str, name: &str, color: &str) -> Result<CustomPlatform, String> {
    let v: Value = api_put(&format!("/platforms/{id}"), &json!({ "name": name, "color": color })).await?;
    serde_json::from_value(v["platform"].clone()).map_err(|e| e.to_string())
}

pub async fn delete_platform(id: &str) -> Result<(), String> {
    let _: Value = api_delete(&format!("/platforms/{id}"), None).await?;
    Ok(())
}

pub async fn list_games(platform: &str, status: &str, search: &str, sort: &str) -> Result<Vec<Game>, String> {
    let path = format!(
        "/games?platform={}&status={}&search={}&sort={}",
        urlencoding::encode(platform),
        urlencoding::encode(status),
        urlencoding::encode(search),
        urlencoding::encode(sort),
    );
    let v: Value = api_get(&path).await?;
    serde_json::from_value(v["games"].clone()).map_err(|e| e.to_string())
}

pub async fn get_game_detail(id: &str) -> Result<(Game, Vec<Achievement>), String> {
    let v: Value = api_get(&format!("/games/{id}")).await?;
    let game: Game = serde_json::from_value(v["game"].clone()).map_err(|e| e.to_string())?;
    let achs: Vec<Achievement> = serde_json::from_value(v["achievements"].clone()).map_err(|e| e.to_string())?;
    Ok((game, achs))
}

pub async fn create_game(body: &Value) -> Result<Game, String> {
    let v: Value = api_post("/games", body).await?;
    serde_json::from_value(v["game"].clone()).map_err(|e| e.to_string())
}

pub async fn update_game(id: &str, body: &Value) -> Result<Game, String> {
    let v: Value = api_put(&format!("/games/{id}"), body).await?;
    serde_json::from_value(v["game"].clone()).map_err(|e| e.to_string())
}

pub async fn delete_game(id: &str, blacklist: bool) -> Result<(), String> {
    let _: Value = api_delete(&format!("/games/{id}"), Some(&json!({ "blacklist": blacklist }))).await?;
    Ok(())
}

pub async fn create_achievement(game_id: &str, body: &Value) -> Result<Achievement, String> {
    let v: Value = api_post(&format!("/achievements/game/{game_id}"), body).await?;
    serde_json::from_value(v["achievement"].clone()).map_err(|e| e.to_string())
}

pub async fn toggle_achievement(id: &str, is_unlocked: bool) -> Result<Achievement, String> {
    let v: Value = api_patch(&format!("/achievements/{id}/toggle"), &json!({ "is_unlocked": is_unlocked })).await?;
    serde_json::from_value(v["achievement"].clone()).map_err(|e| e.to_string())
}

pub async fn delete_achievement(id: &str) -> Result<(), String> {
    let _: Value = api_delete(&format!("/achievements/{id}"), None).await?;
    Ok(())
}

pub async fn get_stats() -> Result<StatsData, String> {
    api_get("/stats").await
}

pub async fn sync_steam(steam_id: Option<&str>, api_key: Option<&str>) -> Result<(String, SteamSyncStats), String> {
    let v: Value = api_post("/steam/sync", &json!({ "steamId": steam_id, "apiKey": api_key })).await?;
    let msg = v["message"].as_str().unwrap_or("Sync complete!").to_string();
    let stats: SteamSyncStats = serde_json::from_value(v["stats"].clone()).unwrap_or_default();
    Ok((msg, stats))
}

pub async fn resolve_steam_vanity(vanity: &str) -> Result<String, String> {
    let v: Value = api_post("/steam/resolve-vanity", &json!({ "vanityUrl": vanity })).await?;
    v["steamId"].as_str().map(String::from).ok_or_else(|| "Could not resolve".into())
}

pub async fn get_steam_schema(app_id: &str) -> Result<Vec<Value>, String> {
    let v: Value = api_get(&format!("/steam/schema/{}", urlencoding::encode(app_id))).await?;
    serde_json::from_value(v["achievements"].clone()).map_err(|e| e.to_string())
}

pub async fn import_steam_to_game(game_id: &str, app_id: &str) -> Result<String, String> {
    let v: Value = api_post("/steam/import-to-game", &json!({ "gameId": game_id, "steamAppId": app_id })).await?;
    Ok(v["message"].as_str().unwrap_or("Imported!").to_string())
}

pub async fn list_blacklist() -> Result<Vec<BlacklistItem>, String> {
    let v: Value = api_get("/games/blacklist/list").await?;
    serde_json::from_value(v["blacklist"].clone()).map_err(|e| e.to_string())
}

pub async fn remove_blacklist(app_id: &str) -> Result<(), String> {
    let _: Value = api_delete(&format!("/games/blacklist/{}", urlencoding::encode(app_id)), None).await?;
    Ok(())
}

pub async fn search_sgdb(query: &str) -> Result<Vec<SteamGridDbGame>, String> {
    let v: Value = api_get(&format!("/steamgriddb/search?query={}", urlencoding::encode(query))).await?;
    serde_json::from_value(v["results"].clone()).map_err(|e| e.to_string())
}

pub async fn get_sgdb_grids(game_id: i64) -> Result<Vec<SteamGridItem>, String> {
    let v: Value = api_get(&format!("/steamgriddb/grids/{game_id}")).await?;
    serde_json::from_value(v["grids"].clone()).map_err(|e| e.to_string())
}

pub async fn get_sgdb_heroes(game_id: i64) -> Result<Vec<SteamGridItem>, String> {
    let v: Value = api_get(&format!("/steamgriddb/heroes/{game_id}")).await?;
    serde_json::from_value(v["heroes"].clone()).map_err(|e| e.to_string())
}

pub async fn search_retro(title: &str) -> Result<Vec<RetroSearchResult>, String> {
    let v: Value = api_get(&format!("/retro/search?title={}", urlencoding::encode(title))).await?;
    serde_json::from_value(v["results"].clone()).map_err(|e| e.to_string())
}

pub async fn sync_retro(game_id: &str, retro_game_id: &str) -> Result<String, String> {
    let v: Value = api_post("/retro/sync", &json!({ "gameId": game_id, "retroGameId": retro_game_id })).await?;
    Ok(v["message"].as_str().unwrap_or("Synced!").to_string())
}

pub async fn generate_ai_pack(body: &Value) -> Result<AchievementPack, String> {
    let v: Value = api_post("/ai/generate", body).await?;
    serde_json::from_value(v["pack"].clone()).map_err(|e| e.to_string())
}

pub async fn apply_ai_pack(game_id: &str, achs: &[GeneratedAchievement], replace: bool) -> Result<Value, String> {
    api_post(
        "/ai/apply",
        &json!({ "gameId": game_id, "achievements": achs, "replaceExisting": replace }),
    )
    .await
}

pub async fn export_ai_pack_json(game_id: &str) -> Result<String, String> {
    let resp = attach_headers(Request::get(&full_url(&format!("/ai/export/{game_id}"))))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    resp.text().await.map_err(|e| e.to_string())
}

pub async fn generate_decky_token(profile_id: &str) -> Result<String, String> {
    let v: Value = api_post("/decky/pair", &json!({ "profileId": profile_id })).await?;
    v["token"].as_str().map(String::from).ok_or_else(|| "Token missing".into())
}

pub async fn trigger_backup_snapshot() -> Result<String, String> {
    let v: Value = api_post("/backup/snapshot", &json!({})).await?;
    Ok(v["message"].as_str().unwrap_or("Snapshot created").to_string())
}

pub async fn export_backup_json() -> Result<String, String> {
    let resp = attach_headers(Request::get(&full_url("/backup/export")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    resp.text().await.map_err(|e| e.to_string())
}

pub async fn import_backup_json(data: &Value) -> Result<String, String> {
    let v: Value = api_post("/backup/import", data).await?;
    Ok(v["message"].as_str().unwrap_or("Restored!").to_string())
}

pub fn trigger_json_download(filename: &str, content: &str) {
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let props = web_sys::BlobPropertyBag::new();
    props.set_type("application/json");
    if let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &props) {
        if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
            if let Ok(el) = document.create_element("a") {
                if let Ok(a) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlAnchorElement>(el) {
                    a.set_href(&url);
                    a.set_download(filename);
                    a.click();
                    let _ = web_sys::Url::revoke_object_url(&url);
                }
            }
        }
    }
}

pub fn copy_to_clipboard(text: &str) {
    if let Some(window) = web_sys::window() {
        let clipboard = window.navigator().clipboard();
        let _ = clipboard.write_text(text);
    }
}
