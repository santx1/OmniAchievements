use crate::auth::MasterAuth;
use crate::error::AppResult;
use crate::services::backup;
use crate::AppState;
use axum::{
    extract::State,
    http::{header, HeaderValue},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde_json::{json, Value};
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/export", get(export_backup))
        .route("/import", post(import_backup))
        .route("/snapshot", post(trigger_snapshot))
}

async fn export_backup(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<impl IntoResponse> {
    let data = backup::export_full_backup(&state.pool).await?;
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let disp = format!("attachment; filename=\"omniachievements-backup-{today}.json\"");
    let body = serde_json::to_string_pretty(&data).unwrap_or_else(|_| "{}".into());

    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/json")),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_str(&disp).unwrap_or_else(|_| HeaderValue::from_static("attachment")),
            ),
        ],
        body,
    ))
}

async fn import_backup(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Json(data): Json<Value>,
) -> AppResult<Json<Value>> {
    backup::import_full_backup(&state.pool, &data).await?;
    Ok(Json(json!({
        "success": true,
        "message": "Library and achievements restored successfully!"
    })))
}

async fn trigger_snapshot(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    backup::create_database_snapshot(&state.pool, &snap.data_dir).await?;
    Ok(Json(json!({
        "success": true,
        "message": "SQLite database snapshot created"
    })))
}
