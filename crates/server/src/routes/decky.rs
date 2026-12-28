use crate::auth::{is_valid_master_claims, sign_decky_token, verify_token, DeckyAuth};
use crate::db::update_game_achievement_stats;
use crate::error::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use base64::Engine;
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;
use zip::write::SimpleFileOptions;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/ping", get(ping))
        .route("/plugin-info", get(plugin_info))
        .route("/plugin-bundle", get(plugin_bundle))
        .route("/plugin-zip", get(plugin_zip))
        .route("/pair", post(pair))
        .route("/games", get(list_games))
        .route("/links", get(list_links))
        .route("/link", post(create_link))
        .route("/link/{linkId}", delete(delete_link))
        .route("/achievements/{shortcutId}", get(get_achievements))
        .route("/match", get(match_game))
        .route("/log-playtime", post(log_playtime))
        .route("/toggle-achievement", post(toggle_achievement))
}

fn find_decky_plugin_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("decky-plugin"),
        PathBuf::from("../decky-plugin"),
        PathBuf::from("../../decky-plugin"),
        PathBuf::from("/app/decky-plugin"),
    ];
    candidates
        .into_iter()
        .find(|d| d.join("plugin.json").exists())
}

async fn ping() -> Json<Value> {
    Json(json!({
        "status": "online",
        "appName": "OmniAchievements",
        "version": omni_shared::APP_VERSION,
        "time": Utc::now().to_rfc3339()
    }))
}

async fn plugin_info() -> AppResult<Json<Value>> {
    let dir = find_decky_plugin_dir()
        .ok_or_else(|| AppError::NotFound("Decky plugin directory not found on server".into()))?;

    let raw = fs::read_to_string(dir.join("plugin.json"))
        .map_err(|e| AppError::Internal(format!("Failed reading plugin.json: {e}")))?;
    let pjson: Value = serde_json::from_str(&raw)?;

    let updated_at = fs::metadata(dir.join("dist").join("index.js"))
        .and_then(|m| m.modified())
        .ok()
        .map(|t| chrono::DateTime::<Utc>::from(t).to_rfc3339())
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    Ok(Json(json!({
        "name": pjson["name"].as_str().unwrap_or("OmniAchievements"),
        "version": pjson["version"].as_str().unwrap_or(omni_shared::APP_VERSION),
        "description": pjson["description"].as_str().unwrap_or("Synchronize and display custom achievements on non-Steam games in SteamOS"),
        "author": pjson["author"].as_str().unwrap_or("OmniSync"),
        "changelog": "Latest release build from your OmniAchievements Rust server",
        "hasRustBinary": dir.join("bin").join("omni-decky-backend").exists(),
        "updatedAt": updated_at
    })))
}

async fn plugin_bundle() -> AppResult<Json<Value>> {
    let dir = find_decky_plugin_dir()
        .ok_or_else(|| AppError::NotFound("Decky plugin directory not found on server".into()))?;

    let raw = fs::read_to_string(dir.join("plugin.json"))
        .map_err(|e| AppError::Internal(format!("Failed reading plugin.json: {e}")))?;
    let pjson: Value = serde_json::from_str(&raw)?;

    let text_files = ["plugin.json", "package.json", "main.py", "index.js", "dist/index.js"];
    let mut files: HashMap<String, String> = HashMap::new();
    for rel in text_files {
        let full = dir.join(rel);
        if full.exists() {
            if let Ok(content) = fs::read_to_string(&full) {
                files.insert(rel.to_string(), content);
            }
        }
    }

    let mut binary_files: HashMap<String, String> = HashMap::new();
    let bin_rel = "bin/omni-decky-backend";
    let bin_full = dir.join(bin_rel);
    if bin_full.exists() {
        if let Ok(bytes) = fs::read(&bin_full) {
            binary_files.insert(
                bin_rel.to_string(),
                base64::engine::general_purpose::STANDARD.encode(bytes),
            );
        }
    }

    Ok(Json(json!({
        "name": pjson["name"].as_str().unwrap_or("OmniAchievements"),
        "version": pjson["version"].as_str().unwrap_or(omni_shared::APP_VERSION),
        "files": files,
        "binaryFiles": binary_files
    })))
}

async fn plugin_zip() -> AppResult<impl IntoResponse> {
    let dir = find_decky_plugin_dir()
        .ok_or_else(|| AppError::NotFound("Decky plugin directory not found on server".into()))?;

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buf);
        let entries = [
            ("plugin.json", 0o644u32),
            ("package.json", 0o644u32),
            ("main.py", 0o644u32),
            ("index.js", 0o644u32),
            ("dist/index.js", 0o644u32),
            ("README.md", 0o644u32),
            ("bin/omni-decky-backend", 0o755u32),
        ];

        for (rel, mode) in entries {
            let full = dir.join(rel);
            if full.exists() {
                if let Ok(bytes) = fs::read(&full) {
                    let opts = SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated)
                        .unix_permissions(mode);
                    zip.start_file(rel, opts)
                        .map_err(|e| AppError::Internal(format!("zip error: {e}")))?;
                    zip.write_all(&bytes)
                        .map_err(|e| AppError::Internal(format!("zip write error: {e}")))?;
                }
            }
        }
        zip.finish()
            .map_err(|e| AppError::Internal(format!("zip finish error: {e}")))?;
    }

    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/zip")),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"OmniAchievements-Decky.zip\""),
            ),
        ],
        buf.into_inner(),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PairBody {
    master_password: Option<String>,
    profile_id: Option<String>,
    pin: Option<Value>,
}

async fn pair(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<PairBody>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    let mut is_authed = false;

    if let Some(auth) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(tok) = auth.strip_prefix("Bearer ") {
            if let Ok(claims) = verify_token(tok.trim(), &snap.jwt_secret) {
                if is_valid_master_claims(&claims) {
                    is_authed = true;
                }
            }
        }
    }

    if !is_authed {
        if let Some(hdr) = headers.get("x-master-password").and_then(|v| v.to_str().ok()) {
            if hdr == snap.master_password {
                is_authed = true;
            }
        }
    }

    if !is_authed {
        if let Some(mp) = body.master_password.as_deref() {
            if mp == snap.master_password {
                is_authed = true;
            } else if let Ok(claims) = verify_token(mp, &snap.jwt_secret) {
                if is_valid_master_claims(&claims) {
                    is_authed = true;
                }
            }
        }
    }

    if !is_authed {
        return Err(AppError::unauthorized(
            "Master authentication required to generate Decky pairing token",
        ));
    }

    let profile_id = body.profile_id.as_deref().unwrap_or("").trim();
    let row = sqlx::query("SELECT id, name, avatar, pin_hash FROM profiles WHERE id = ?")
        .bind(profile_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Profile not found".into()))?;

    let pin_hash: String = row.try_get("pin_hash").unwrap_or_default();
    if let Some(pin_val) = &body.pin {
        let pin_str = match pin_val {
            Value::String(s) => s.trim().to_string(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        if !pin_str.is_empty() && !pin_hash.is_empty() && !bcrypt::verify(&pin_str, &pin_hash).unwrap_or(false) {
            return Err(AppError::unauthorized("Invalid profile PIN"));
        }
    }

    let pid: String = row.try_get("id").unwrap_or_default();
    let name: String = row.try_get("name").unwrap_or_default();
    let avatar: String = row.try_get("avatar").unwrap_or_default();
    let token = sign_decky_token(&snap.jwt_secret, &pid)?;

    Ok(Json(json!({
        "success": true,
        "token": token,
        "profile": { "id": pid, "name": name, "avatar": avatar }
    })))
}

async fn list_games(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<Value>> {
    let rows = sqlx::query(
        r#"SELECT id, title, platform, COALESCE(cover_image,'') as cover_image,
           COALESCE(status,'unplayed') as status,
           COALESCE(total_achievements,0) as total_achievements,
           COALESCE(unlocked_achievements,0) as unlocked_achievements
        FROM games WHERE profile_id = ? ORDER BY title ASC"#,
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let games: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "title": r.get::<String, _>("title"),
                "platform": r.get::<String, _>("platform"),
                "cover_image": r.get::<String, _>("cover_image"),
                "status": r.get::<String, _>("status"),
                "total_achievements": r.get::<i64, _>("total_achievements"),
                "unlocked_achievements": r.get::<i64, _>("unlocked_achievements"),
            })
        })
        .collect();

    Ok(Json(json!({ "games": games })))
}

async fn list_links(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<Value>> {
    let rows = sqlx::query(
        r#"SELECT dl.id, dl.steam_shortcut_id, dl.shortcut_name, dl.created_at,
           g.id as game_id, g.title as game_title, COALESCE(g.cover_image,'') as cover_image,
           COALESCE(g.total_achievements,0) as total_achievements,
           COALESCE(g.unlocked_achievements,0) as unlocked_achievements
        FROM decky_links dl
        JOIN games g ON dl.game_id = g.id
        WHERE dl.profile_id = ?"#,
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let links: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "steam_shortcut_id": r.get::<String, _>("steam_shortcut_id"),
                "shortcut_name": r.get::<String, _>("shortcut_name"),
                "created_at": r.get::<String, _>("created_at"),
                "game_id": r.get::<String, _>("game_id"),
                "game_title": r.get::<String, _>("game_title"),
                "cover_image": r.get::<String, _>("cover_image"),
                "total_achievements": r.get::<i64, _>("total_achievements"),
                "unlocked_achievements": r.get::<i64, _>("unlocked_achievements"),
            })
        })
        .collect();

    Ok(Json(json!({ "links": links })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LinkBody {
    steam_shortcut_id: Option<Value>,
    game_id: Option<String>,
    shortcut_name: Option<String>,
}

async fn create_link(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<LinkBody>,
) -> AppResult<Json<Value>> {
    let sc_id = match &body.steam_shortcut_id {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let game_id = body.game_id.as_deref().unwrap_or("").trim();
    if sc_id.is_empty() || game_id.is_empty() {
        return Err(AppError::BadRequest("steamShortcutId and gameId are required".into()));
    }

    sqlx::query("DELETE FROM decky_links WHERE profile_id = ? AND steam_shortcut_id = ?")
        .bind(&auth.profile_id)
        .bind(&sc_id)
        .execute(&state.pool)
        .await?;

    let link_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO decky_links (id, profile_id, steam_shortcut_id, game_id, shortcut_name, created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&link_id)
    .bind(&auth.profile_id)
    .bind(&sc_id)
    .bind(game_id)
    .bind(body.shortcut_name.as_deref().unwrap_or("Non-Steam Game"))
    .bind(&now)
    .execute(&state.pool)
    .await?;

    Ok(Json(json!({
        "success": true,
        "linkId": link_id,
        "message": "Game linked successfully"
    })))
}

async fn delete_link(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
    Path(link_id): Path<String>,
) -> AppResult<Json<Value>> {
    sqlx::query("DELETE FROM decky_links WHERE profile_id = ? AND (id = ? OR steam_shortcut_id = ?)")
        .bind(&auth.profile_id)
        .bind(&link_id)
        .bind(&link_id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({ "success": true })))
}

#[derive(Deserialize, Default)]
struct AchQuery {
    name: Option<String>,
    title: Option<String>,
}

fn clean_shortcut_name(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for suffix in [".exe", ".EXE", ".sh", ".SH"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.to_string();
        }
    }
    // Strip parenthesized suffixes like "(Proton)"
    while let (Some(start), Some(end)) = (s.find('('), s.find(')')) {
        if end > start {
            s.replace_range(start..=end, " ");
        } else {
            break;
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

async fn get_achievements(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
    Path(shortcut_id): Path<String>,
    Query(q): Query<AchQuery>,
) -> AppResult<Json<Value>> {
    // Tier 1: exact decky_links lookup
    let mut linked: Option<(String, String, String, i64, i64)> = sqlx::query_as(
        r#"SELECT dl.game_id, g.title, COALESCE(g.cover_image,''), COALESCE(g.total_achievements,0), COALESCE(g.unlocked_achievements,0)
           FROM decky_links dl
           JOIN games g ON dl.game_id = g.id
           WHERE dl.profile_id = ? AND dl.steam_shortcut_id = ?"#,
    )
    .bind(&auth.profile_id)
    .bind(&shortcut_id)
    .fetch_optional(&state.pool)
    .await?;

    // Tier 2: external_id or direct game id
    if linked.is_none() {
        linked = sqlx::query_as(
            r#"SELECT id, title, COALESCE(cover_image,''), COALESCE(total_achievements,0), COALESCE(unlocked_achievements,0)
               FROM games WHERE profile_id = ? AND (external_id = ? OR id = ?)"#,
        )
        .bind(&auth.profile_id)
        .bind(&shortcut_id)
        .bind(&shortcut_id)
        .fetch_optional(&state.pool)
        .await?;
    }

    // Tier 3: fuzzy title match + auto-link (using proper `created_at` column!)
    if linked.is_none() {
        if let Some(raw_name) = q.name.or(q.title).filter(|s| !s.trim().is_empty()) {
            let clean = clean_shortcut_name(&raw_name);
            if !clean.is_empty() {
                let like = format!("%{clean}%");
                linked = sqlx::query_as(
                    r#"SELECT id, title, COALESCE(cover_image,''), COALESCE(total_achievements,0), COALESCE(unlocked_achievements,0)
                       FROM games
                       WHERE profile_id = ? AND (
                         LOWER(title) = LOWER(?) OR
                         LOWER(title) LIKE LOWER(?) OR
                         LOWER(?) LIKE ('%' || LOWER(title) || '%')
                       )
                       LIMIT 1"#,
                )
                .bind(&auth.profile_id)
                .bind(&clean)
                .bind(&like)
                .bind(&clean)
                .fetch_optional(&state.pool)
                .await?;

                if let Some((ref gid, _, _, _, _)) = linked {
                    let now = Utc::now().to_rfc3339();
                    let _ = sqlx::query(
                        "INSERT OR REPLACE INTO decky_links (id, profile_id, steam_shortcut_id, game_id, shortcut_name, created_at) VALUES (?, ?, ?, ?, ?, ?)",
                    )
                    .bind(format!("auto_{}", Uuid::new_v4()))
                    .bind(&auth.profile_id)
                    .bind(&shortcut_id)
                    .bind(gid)
                    .bind(raw_name.trim())
                    .bind(&now)
                    .execute(&state.pool)
                    .await;
                }
            }
        }
    }

    let Some((game_id, title, cover_image, total_achievements, unlocked_achievements)) = linked else {
        return Err(AppError::NotFound(
            "No game linked to this Steam shortcut ID. Use the Decky menu to link it.".into(),
        ));
    };

    let rows = sqlx::query(
        r#"SELECT id, api_name, display_name, COALESCE(description,'') as description,
           COALESCE(display_name_es,'') as display_name_es, COALESCE(description_es,'') as description_es,
           COALESCE(icon_unlocked,'') as icon_unlocked, COALESCE(icon_locked,'') as icon_locked,
           COALESCE(is_unlocked,0) as is_unlocked, COALESCE(unlocked_at,'') as unlocked_at,
           COALESCE(progress_current,0.0) as progress_current, COALESCE(progress_max,100.0) as progress_max
        FROM achievements
        WHERE game_id = ? AND profile_id = ?
        ORDER BY is_unlocked DESC, unlocked_at DESC, display_name ASC"#,
    )
    .bind(&game_id)
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let achievements: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "api_name": r.get::<String, _>("api_name"),
                "display_name": r.get::<String, _>("display_name"),
                "description": r.get::<String, _>("description"),
                "display_name_es": r.get::<String, _>("display_name_es"),
                "description_es": r.get::<String, _>("description_es"),
                "icon_unlocked": r.get::<String, _>("icon_unlocked"),
                "icon_locked": r.get::<String, _>("icon_locked"),
                "is_unlocked": r.get::<i64, _>("is_unlocked"),
                "unlocked_at": r.get::<String, _>("unlocked_at"),
                "progress_current": r.get::<f64, _>("progress_current"),
                "progress_max": r.get::<f64, _>("progress_max"),
            })
        })
        .collect();

    Ok(Json(json!({
        "linked": true,
        "game": {
            "id": game_id,
            "title": title,
            "cover_image": cover_image,
            "total_achievements": total_achievements,
            "unlocked_achievements": unlocked_achievements
        },
        "achievements": achievements
    })))
}

#[derive(Deserialize, Default)]
struct MatchQuery {
    name: Option<String>,
}

async fn match_game(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<MatchQuery>,
) -> AppResult<Json<Value>> {
    let raw = q.name.as_deref().unwrap_or("").trim();
    if raw.is_empty() {
        return Ok(Json(json!({ "matches": [] })));
    }

    let clean = clean_shortcut_name(raw);
    let rows = sqlx::query(
        r#"SELECT id, title, platform, COALESCE(cover_image,'') as cover_image,
           COALESCE(status,'unplayed') as status,
           COALESCE(total_achievements,0) as total_achievements,
           COALESCE(unlocked_achievements,0) as unlocked_achievements
        FROM games
        WHERE profile_id = ? AND (title LIKE ? OR title LIKE ? OR ? LIKE ('%' || title || '%'))
        ORDER BY (CASE WHEN LOWER(title) = LOWER(?) THEN 1 WHEN LOWER(title) LIKE LOWER(?) THEN 2 ELSE 3 END)
        LIMIT 5"#,
    )
    .bind(&auth.profile_id)
    .bind(format!("%{clean}%"))
    .bind(format!("%{raw}%"))
    .bind(&clean)
    .bind(&clean)
    .bind(format!("{clean}%"))
    .fetch_all(&state.pool)
    .await?;

    let matches: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "title": r.get::<String, _>("title"),
                "platform": r.get::<String, _>("platform"),
                "cover_image": r.get::<String, _>("cover_image"),
                "status": r.get::<String, _>("status"),
                "total_achievements": r.get::<i64, _>("total_achievements"),
                "unlocked_achievements": r.get::<i64, _>("unlocked_achievements"),
            })
        })
        .collect();

    Ok(Json(json!({ "matches": matches })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogPlaytimeBody {
    shortcut_id: Option<Value>,
    game_id: Option<String>,
    minutes: Option<i64>,
}

async fn log_playtime(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<LogPlaytimeBody>,
) -> AppResult<Json<Value>> {
    let mut target_id = body.game_id.filter(|s| !s.trim().is_empty());

    if target_id.is_none() {
        if let Some(sc) = body.shortcut_id {
            let sc_str = match sc {
                Value::String(s) => s,
                Value::Number(n) => n.to_string(),
                _ => String::new(),
            };
            if !sc_str.is_empty() {
                if let Some((gid,)) = sqlx::query_as::<_, (String,)>(
                    "SELECT game_id FROM decky_links WHERE profile_id = ? AND steam_shortcut_id = ?",
                )
                .bind(&auth.profile_id)
                .bind(&sc_str)
                .fetch_optional(&state.pool)
                .await?
                {
                    target_id = Some(gid);
                }
            }
        }
    }

    let game_id = target_id.ok_or_else(|| AppError::NotFound("Game not found for playtime logging".into()))?;
    let add_min = body.minutes.unwrap_or(1).max(1);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE games SET playtime_minutes = playtime_minutes + ?, last_played_at = ?, updated_at = ? WHERE id = ? AND profile_id = ?",
    )
    .bind(add_min)
    .bind(&now)
    .bind(&now)
    .bind(&game_id)
    .bind(&auth.profile_id)
    .execute(&state.pool)
    .await?;

    let row = sqlx::query("SELECT id, title, playtime_minutes FROM games WHERE id = ?")
        .bind(&game_id)
        .fetch_optional(&state.pool)
        .await?;

    let game = row.map(|r| {
        json!({
            "id": r.get::<String, _>("id"),
            "title": r.get::<String, _>("title"),
            "playtime_minutes": r.get::<i64, _>("playtime_minutes"),
        })
    });

    Ok(Json(json!({ "success": true, "game": game })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToggleDeckyBody {
    achievement_id: Option<String>,
    is_unlocked: Option<Value>,
}

async fn toggle_achievement(
    auth: DeckyAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<ToggleDeckyBody>,
) -> AppResult<Json<Value>> {
    let ach_id = body.achievement_id.as_deref().unwrap_or("").trim();
    let row: Option<(String, i64, String)> = sqlx::query_as(
        "SELECT game_id, COALESCE(is_unlocked,0), COALESCE(unlocked_at,'') FROM achievements WHERE id = ? AND profile_id = ?",
    )
    .bind(ach_id)
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?;

    let (game_id, cur_unlocked, cur_at) =
        row.ok_or_else(|| AppError::NotFound("Achievement not found".into()))?;

    let next: i64 = match &body.is_unlocked {
        Some(Value::Bool(b)) => if *b { 1 } else { 0 },
        Some(Value::Number(n)) => if n.as_i64().unwrap_or(0) != 0 { 1 } else { 0 },
        _ => if cur_unlocked == 1 { 0 } else { 1 },
    };

    let now = Utc::now().to_rfc3339();
    let unlocked_at = if next == 1 {
        if !cur_at.is_empty() { cur_at } else { now.clone() }
    } else {
        String::new()
    };

    sqlx::query(
        "UPDATE achievements SET is_unlocked = ?, unlocked_at = ?, progress_current = ?, updated_at = ? WHERE id = ? AND profile_id = ?",
    )
    .bind(next)
    .bind(&unlocked_at)
    .bind(if next == 1 { 100.0 } else { 0.0 })
    .bind(&now)
    .bind(ach_id)
    .bind(&auth.profile_id)
    .execute(&state.pool)
    .await?;

    let (total, unlocked, status) =
        update_game_achievement_stats(&state.pool, &game_id, &auth.profile_id).await?;

    Ok(Json(json!({
        "success": true,
        "isUnlocked": next == 1,
        "unlockedAt": unlocked_at,
        "gameStats": { "total": total, "unlocked": unlocked, "status": status }
    })))
}
