use crate::auth::ProfileAuth;
use crate::error::{AppError, AppResult};
use crate::services::retro;
use crate::AppState;
use axum::{
    extract::{Query, State},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/search", get(search))
        .route("/sync", post(sync))
}

#[derive(Deserialize)]
struct SearchQuery {
    title: Option<String>,
}

async fn search(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<SearchQuery>,
) -> AppResult<Json<Value>> {
    let title = q.title.as_deref().unwrap_or("").trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("Search title is required".into()));
    }

    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT COALESCE(retro_username, ''), COALESCE(retro_api_key, '') FROM profiles WHERE id = ?",
    )
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?;

    let (username, api_key) = row.unwrap_or_default();
    let results = retro::search_games(&state.http, title, &username, &api_key).await?;
    Ok(Json(json!({ "results": results })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RetroSyncBody {
    game_id: Option<String>,
    retro_game_id: Option<Value>,
}

async fn sync(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<RetroSyncBody>,
) -> AppResult<Json<Value>> {
    let game_id = body.game_id.as_deref().unwrap_or("").trim();
    let ra_id = match &body.retro_game_id {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };

    if game_id.is_empty() || ra_id.is_empty() {
        return Err(AppError::BadRequest("gameId and retroGameId are required".into()));
    }

    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT COALESCE(retro_username, ''), COALESCE(retro_api_key, '') FROM profiles WHERE id = ?",
    )
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?;

    let (username, api_key) = row.unwrap_or_default();
    if username.is_empty() || api_key.is_empty() {
        return Err(AppError::BadRequest(
            "Please configure your RetroAchievements username and Web API Key in Profile Settings first.".into(),
        ));
    }

    let result = retro::sync_game_achievements(
        &state.pool,
        &state.http,
        &auth.profile_id,
        game_id,
        &ra_id,
        &username,
        &api_key,
    )
    .await?;

    Ok(Json(json!({
        "success": true,
        "message": format!("Synchronized {} achievements ({} unlocked)", result.total, result.unlocked),
        "result": result
    })))
}
