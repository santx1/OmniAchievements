use crate::auth::ProfileAuth;
use crate::error::{AppError, AppResult};
use crate::services::steam;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/sync", post(sync_library))
        .route("/resolve-vanity", post(resolve_vanity))
        .route("/schema/{appId}", get(get_schema))
        .route("/import-to-game", post(import_to_game))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SyncBody {
    steam_id: Option<String>,
    api_key: Option<String>,
}

async fn sync_library(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    body: Option<Json<SyncBody>>,
) -> AppResult<Json<Value>> {
    let payload = body.map(|Json(b)| b).unwrap_or_default();
    let snap = state.config.snapshot();
    let stats = steam::sync_profile_library(
        &state.pool,
        &state.http,
        &auth.profile_id,
        payload.steam_id.as_deref(),
        payload.api_key.as_deref(),
        &snap.steam_api_key,
    )
    .await?;

    Ok(Json(json!({
        "success": true,
        "message": format!(
            "Sync completed! Found {} games ({} added, {} updated, {} bloat/free games skipped).",
            stats.total_found, stats.added, stats.updated, stats.skipped_blacklisted
        ),
        "stats": stats
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VanityBody {
    vanity_url: Option<String>,
    api_key: Option<String>,
}

async fn resolve_vanity(
    _auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<VanityBody>,
) -> AppResult<Json<Value>> {
    let vanity = body.vanity_url.as_deref().unwrap_or("").trim();
    if vanity.is_empty() {
        return Err(AppError::BadRequest("Vanity URL or username is required".into()));
    }
    let snap = state.config.snapshot();
    let steam_id = steam::resolve_vanity_url(&state.http, vanity, body.api_key.as_deref(), &snap.steam_api_key).await?;
    Ok(Json(json!({ "success": true, "steamId": steam_id })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SchemaQuery {
    api_key: Option<String>,
}

async fn get_schema(
    _auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(app_id): Path<String>,
    Query(q): Query<SchemaQuery>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    let schema = steam::get_game_schema(&state.http, &app_id, q.api_key.as_deref(), &snap.steam_api_key).await;
    let mapped: Vec<Value> = schema
        .iter()
        .map(|s| {
            json!({
                "api_name": s.name,
                "display_name": if s.display_name.is_empty() { &s.name } else { &s.display_name },
                "description": s.description,
                "icon_unlocked": s.icon,
                "icon_locked": if s.icongray.is_empty() { &s.icon } else { &s.icongray },
                "is_unlocked": 0
            })
        })
        .collect();

    Ok(Json(json!({
        "success": true,
        "appId": app_id,
        "totalAchievements": mapped.len(),
        "achievements": mapped
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportToGameBody {
    game_id: Option<String>,
    steam_app_id: Option<Value>,
    api_key: Option<String>,
}

async fn import_to_game(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<ImportToGameBody>,
) -> AppResult<Json<Value>> {
    let game_id = body.game_id.as_deref().unwrap_or("").trim();
    let app_id = match &body.steam_app_id {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };

    if game_id.is_empty() || app_id.is_empty() {
        return Err(AppError::BadRequest("gameId and steamAppId are required".into()));
    }

    let exists: Option<(String,)> =
        sqlx::query_as("SELECT id FROM games WHERE id = ? AND profile_id = ?")
            .bind(game_id)
            .bind(&auth.profile_id)
            .fetch_optional(&state.pool)
            .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Game not found".into()));
    }

    let snap = state.config.snapshot();
    let schema = steam::get_game_schema(&state.http, &app_id, body.api_key.as_deref(), &snap.steam_api_key).await;
    if schema.is_empty() {
        return Err(AppError::NotFound(format!(
            "No achievements found on Steam for AppID {app_id}"
        )));
    }

    let now = Utc::now().to_rfc3339();
    sqlx::query("DELETE FROM achievements WHERE game_id = ? AND profile_id = ?")
        .bind(game_id)
        .bind(&auth.profile_id)
        .execute(&state.pool)
        .await?;

    for s in &schema {
        let ach_id = Uuid::new_v4().to_string();
        let display_name = if s.display_name.is_empty() { &s.name } else { &s.display_name };
        let icon_locked = if s.icongray.is_empty() { &s.icon } else { &s.icongray };

        sqlx::query(
            r#"INSERT INTO achievements (
                id, game_id, profile_id, api_name, display_name, description,
                icon_unlocked, icon_locked, is_unlocked, unlocked_at,
                progress_current, progress_max, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, '', 0, 100, ?, ?)"#,
        )
        .bind(&ach_id)
        .bind(game_id)
        .bind(&auth.profile_id)
        .bind(&s.name)
        .bind(display_name)
        .bind(&s.description)
        .bind(&s.icon)
        .bind(icon_locked)
        .bind(&now)
        .bind(&now)
        .execute(&state.pool)
        .await?;
    }

    sqlx::query(
        r#"UPDATE games SET
            total_achievements = ?,
            unlocked_achievements = 0,
            external_id = COALESCE(NULLIF(external_id, ''), ?),
            updated_at = ?
        WHERE id = ? AND profile_id = ?"#,
    )
    .bind(schema.len() as i64)
    .bind(&app_id)
    .bind(&now)
    .bind(game_id)
    .bind(&auth.profile_id)
    .execute(&state.pool)
    .await?;

    Ok(Json(json!({
        "success": true,
        "message": format!("Imported {} achievements from Steam AppID {}", schema.len(), app_id),
        "totalAchievements": schema.len()
    })))
}
