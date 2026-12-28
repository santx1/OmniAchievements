use crate::auth::ProfileAuth;
use crate::error::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
    Json, Router,
};
use chrono::Utc;
use omni_shared::models::CustomPlatform;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_platforms).post(create_platform))
        .route("/{id}", put(update_platform).delete(delete_platform))
}

const DEFAULT_PLATFORMS: &[(&str, &str, &str, i64)] = &[
    ("steam", "Steam", "#06b6d4", 1),
    ("playstation", "PlayStation", "#3b82f6", 2),
    ("switch", "Nintendo Switch", "#ef4444", 3),
    ("xbox", "Xbox", "#10b981", 4),
    ("retro", "Retro / Emulators", "#8b5cf6", 5),
    ("epic", "Epic Games", "#f59e0b", 6),
    ("gog", "GOG", "#d946ef", 7),
    ("custom", "Custom", "#64748b", 8),
];

fn row_to_platform(r: &sqlx::sqlite::SqliteRow) -> CustomPlatform {
    CustomPlatform {
        id: r.try_get("id").unwrap_or_default(),
        name: r.try_get("name").unwrap_or_default(),
        color: r.try_get("color").unwrap_or_else(|_| "#6366f1".into()),
        sort_order: r.try_get("sort_order").unwrap_or(0),
    }
}

async fn list_platforms(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<Value>> {
    let mut rows = sqlx::query(
        "SELECT id, name, color, COALESCE(sort_order, 0) as sort_order FROM custom_platforms WHERE profile_id = ? ORDER BY sort_order ASC, name ASC",
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    if rows.is_empty() {
        let now = Utc::now().to_rfc3339();
        for (id, name, color, order) in DEFAULT_PLATFORMS {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO custom_platforms (id, profile_id, name, color, sort_order, created_at) VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(id)
            .bind(&auth.profile_id)
            .bind(name)
            .bind(color)
            .bind(order)
            .bind(&now)
            .execute(&state.pool)
            .await;
        }
        rows = sqlx::query(
            "SELECT id, name, color, COALESCE(sort_order, 0) as sort_order FROM custom_platforms WHERE profile_id = ? ORDER BY sort_order ASC, name ASC",
        )
        .bind(&auth.profile_id)
        .fetch_all(&state.pool)
        .await?;
    }

    let platforms: Vec<CustomPlatform> = rows.iter().map(row_to_platform).collect();
    Ok(Json(json!({ "platforms": platforms })))
}

#[derive(Deserialize)]
struct CreatePlatformBody {
    name: Option<String>,
    color: Option<String>,
    id: Option<String>,
}

fn slugify_platform(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect()
}

async fn create_platform(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreatePlatformBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = body.name.as_deref().unwrap_or("").trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("Platform name is required".into()));
    }

    let slug = body
        .id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(slugify_platform)
        .unwrap_or_else(|| slugify_platform(&name));

    let color = body.color.filter(|s| !s.is_empty()).unwrap_or_else(|| "#6366f1".into());
    let now = Utc::now().to_rfc3339();
    let (max_order,): (Option<i64>,) =
        sqlx::query_as("SELECT MAX(sort_order) FROM custom_platforms WHERE profile_id = ?")
            .bind(&auth.profile_id)
            .fetch_one(&state.pool)
            .await?;
    let next_order = max_order.unwrap_or(0) + 1;

    sqlx::query(
        r#"INSERT INTO custom_platforms (id, profile_id, name, color, sort_order, created_at)
           VALUES (?, ?, ?, ?, ?, ?)
           ON CONFLICT(id) DO UPDATE SET name = excluded.name, color = excluded.color"#,
    )
    .bind(&slug)
    .bind(&auth.profile_id)
    .bind(&name)
    .bind(&color)
    .bind(next_order)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let row = sqlx::query(
        "SELECT id, name, color, COALESCE(sort_order, 0) as sort_order FROM custom_platforms WHERE id = ? AND profile_id = ?",
    )
    .bind(&slug)
    .bind(&auth.profile_id)
    .fetch_one(&state.pool)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "platform": row_to_platform(&row) })),
    ))
}

#[derive(Deserialize)]
struct UpdatePlatformBody {
    name: Option<String>,
    color: Option<String>,
    sort_order: Option<i64>,
}

async fn update_platform(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<UpdatePlatformBody>,
) -> AppResult<Json<Value>> {
    let existing = sqlx::query(
        "SELECT id, name, color, COALESCE(sort_order, 0) as sort_order FROM custom_platforms WHERE id = ? AND profile_id = ?",
    )
    .bind(&id)
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Platform not found".into()))?;

    let cur = row_to_platform(&existing);
    sqlx::query(
        "UPDATE custom_platforms SET name = ?, color = ?, sort_order = ? WHERE id = ? AND profile_id = ?",
    )
    .bind(body.name.map(|s| s.trim().to_string()).unwrap_or(cur.name))
    .bind(body.color.unwrap_or(cur.color))
    .bind(body.sort_order.unwrap_or(cur.sort_order))
    .bind(&id)
    .bind(&auth.profile_id)
    .execute(&state.pool)
    .await?;

    let updated = sqlx::query(
        "SELECT id, name, color, COALESCE(sort_order, 0) as sort_order FROM custom_platforms WHERE id = ? AND profile_id = ?",
    )
    .bind(&id)
    .bind(&auth.profile_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "platform": row_to_platform(&updated) })))
}

async fn delete_platform(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    sqlx::query("UPDATE games SET platform = 'custom' WHERE profile_id = ? AND platform = ?")
        .bind(&auth.profile_id)
        .bind(&id)
        .execute(&state.pool)
        .await?;

    sqlx::query("DELETE FROM custom_platforms WHERE id = ? AND profile_id = ?")
        .bind(&id)
        .bind(&auth.profile_id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Platform deleted"
    })))
}
