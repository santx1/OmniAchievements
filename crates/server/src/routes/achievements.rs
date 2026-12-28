use crate::auth::ProfileAuth;
use crate::db::update_game_achievement_stats;
use crate::error::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, patch},
    Json, Router,
};
use chrono::Utc;
use omni_shared::models::Achievement;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/game/{gameId}", get(list_for_game).post(create_achievement))
        .route("/{id}/toggle", patch(toggle_achievement))
        .route("/{id}", delete(delete_achievement))
}

pub fn row_to_achievement(r: &sqlx::sqlite::SqliteRow) -> Achievement {
    Achievement {
        id: r.try_get("id").unwrap_or_default(),
        game_id: r.try_get("game_id").unwrap_or_default(),
        profile_id: r.try_get("profile_id").unwrap_or_default(),
        api_name: r.try_get("api_name").unwrap_or_default(),
        display_name: r.try_get("display_name").unwrap_or_default(),
        description: r.try_get("description").unwrap_or_default(),
        display_name_es: r.try_get("display_name_es").unwrap_or_default(),
        description_es: r.try_get("description_es").unwrap_or_default(),
        icon_unlocked: r.try_get("icon_unlocked").unwrap_or_default(),
        icon_locked: r.try_get("icon_locked").unwrap_or_default(),
        is_unlocked: r.try_get("is_unlocked").unwrap_or(0),
        unlocked_at: r.try_get("unlocked_at").unwrap_or_default(),
        progress_current: r.try_get("progress_current").unwrap_or(0.0),
        progress_max: r.try_get("progress_max").unwrap_or(100.0),
        created_at: r.try_get("created_at").unwrap_or_default(),
        updated_at: r.try_get("updated_at").unwrap_or_default(),
    }
}

const ACH_SELECT_COLS: &str = r#"
    id, game_id, profile_id, api_name, display_name,
    COALESCE(description, '') as description,
    COALESCE(display_name_es, '') as display_name_es,
    COALESCE(description_es, '') as description_es,
    COALESCE(icon_unlocked, '') as icon_unlocked,
    COALESCE(icon_locked, '') as icon_locked,
    COALESCE(is_unlocked, 0) as is_unlocked,
    COALESCE(unlocked_at, '') as unlocked_at,
    COALESCE(progress_current, 0.0) as progress_current,
    COALESCE(progress_max, 100.0) as progress_max,
    created_at, updated_at
"#;

async fn list_for_game(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(game_id): Path<String>,
) -> AppResult<Json<Value>> {
    let rows = sqlx::query(&format!(
        "SELECT {ACH_SELECT_COLS} FROM achievements WHERE game_id = ? AND profile_id = ? ORDER BY is_unlocked DESC, unlocked_at DESC, display_name ASC"
    ))
    .bind(&game_id)
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let achievements: Vec<Achievement> = rows.iter().map(row_to_achievement).collect();
    Ok(Json(json!({ "achievements": achievements })))
}

#[derive(Deserialize)]
struct CreateAchBody {
    display_name: Option<String>,
    description: Option<String>,
    display_name_es: Option<String>,
    description_es: Option<String>,
    icon_unlocked: Option<String>,
    icon_locked: Option<String>,
    is_unlocked: Option<Value>,
}

async fn create_achievement(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(game_id): Path<String>,
    Json(body): Json<CreateAchBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = body.display_name.as_deref().unwrap_or("").trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("Achievement name is required".into()));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let unlocked: i64 = match body.is_unlocked {
        Some(Value::Bool(true)) => 1,
        Some(Value::Number(n)) if n.as_i64().unwrap_or(0) != 0 => 1,
        _ => 0,
    };
    let icon_u = body.icon_unlocked.unwrap_or_default();
    let icon_l = body.icon_locked.filter(|s| !s.is_empty()).unwrap_or_else(|| icon_u.clone());

    sqlx::query(
        r#"INSERT INTO achievements (
            id, game_id, profile_id, api_name, display_name, description,
            display_name_es, description_es, icon_unlocked, icon_locked,
            is_unlocked, unlocked_at, progress_current, progress_max, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 100, ?, ?)"#,
    )
    .bind(&id)
    .bind(&game_id)
    .bind(&auth.profile_id)
    .bind(format!("custom_{}", Utc::now().timestamp_millis()))
    .bind(&name)
    .bind(body.description.as_deref().unwrap_or(""))
    .bind(body.display_name_es.as_deref().unwrap_or(""))
    .bind(body.description_es.as_deref().unwrap_or(""))
    .bind(&icon_u)
    .bind(&icon_l)
    .bind(unlocked)
    .bind(if unlocked == 1 { now.as_str() } else { "" })
    .bind(if unlocked == 1 { 100.0 } else { 0.0 })
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    update_game_achievement_stats(&state.pool, &game_id, &auth.profile_id).await?;

    let created = sqlx::query(&format!("SELECT {ACH_SELECT_COLS} FROM achievements WHERE id = ?"))
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "achievement": row_to_achievement(&created) })),
    ))
}

#[derive(Deserialize, Default)]
struct ToggleBody {
    is_unlocked: Option<Value>,
}

async fn toggle_achievement(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    body: Option<Json<ToggleBody>>,
) -> AppResult<Json<Value>> {
    let row = sqlx::query(&format!(
        "SELECT {ACH_SELECT_COLS} FROM achievements WHERE id = ? AND profile_id = ?"
    ))
    .bind(&id)
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Achievement not found".into()))?;

    let ach = row_to_achievement(&row);
    let next_unlocked: i64 = match body.and_then(|Json(b)| b.is_unlocked) {
        Some(Value::Bool(b)) => if b { 1 } else { 0 },
        Some(Value::Number(n)) => if n.as_i64().unwrap_or(0) != 0 { 1 } else { 0 },
        _ => if ach.is_unlocked == 1 { 0 } else { 1 },
    };

    let now = Utc::now().to_rfc3339();
    let unlocked_at = if next_unlocked == 1 {
        if !ach.unlocked_at.is_empty() { ach.unlocked_at } else { now.clone() }
    } else {
        String::new()
    };

    sqlx::query(
        "UPDATE achievements SET is_unlocked = ?, unlocked_at = ?, progress_current = ?, updated_at = ? WHERE id = ? AND profile_id = ?",
    )
    .bind(next_unlocked)
    .bind(&unlocked_at)
    .bind(if next_unlocked == 1 { 100.0 } else { 0.0 })
    .bind(&now)
    .bind(&id)
    .bind(&auth.profile_id)
    .execute(&state.pool)
    .await?;

    update_game_achievement_stats(&state.pool, &ach.game_id, &auth.profile_id).await?;

    let updated = sqlx::query(&format!("SELECT {ACH_SELECT_COLS} FROM achievements WHERE id = ?"))
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(json!({ "achievement": row_to_achievement(&updated) })))
}

async fn delete_achievement(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT game_id FROM achievements WHERE id = ? AND profile_id = ?")
            .bind(&id)
            .bind(&auth.profile_id)
            .fetch_optional(&state.pool)
            .await?;

    let (game_id,) = row.ok_or_else(|| AppError::NotFound("Achievement not found".into()))?;

    sqlx::query("DELETE FROM achievements WHERE id = ? AND profile_id = ?")
        .bind(&id)
        .bind(&auth.profile_id)
        .execute(&state.pool)
        .await?;

    update_game_achievement_stats(&state.pool, &game_id, &auth.profile_id).await?;

    Ok(Json(json!({
        "success": true,
        "message": "Achievement deleted"
    })))
}
