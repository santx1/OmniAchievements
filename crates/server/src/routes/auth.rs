use crate::auth::{is_valid_master_claims, sign_master_token, verify_token, MasterAuth};
use crate::config::mask_key;
use crate::error::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::State,
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use omni_shared::models::SystemSettings;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/status", get(status))
        .route("/master-login", post(master_login))
        .route("/settings", get(get_settings).post(update_settings))
}

async fn status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Json<Value> {
    let snap = state.config.snapshot();
    if let Some(auth) = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            if let Ok(claims) = verify_token(token.trim(), &snap.jwt_secret) {
                if is_valid_master_claims(&claims) {
                    return Json(json!({ "authenticated": true }));
                }
            }
        }
    }
    Json(json!({ "authenticated": false }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MasterLoginBody {
    master_password: Option<String>,
}

async fn master_login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<MasterLoginBody>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    let pw = body.master_password.as_deref().unwrap_or("");
    if pw.is_empty() || pw != snap.master_password {
        return Err(AppError::unauthorized_code(
            "Invalid master password",
            "INVALID_MASTER_PASSWORD",
        ));
    }

    let token = sign_master_token(&snap.jwt_secret)?;
    Ok(Json(json!({
        "success": true,
        "token": token,
        "expiresIn": "30d"
    })))
}

async fn get_settings(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
) -> Json<SystemSettings> {
    let snap = state.config.snapshot();
    Json(SystemSettings {
        has_steam_api_key: !snap.steam_api_key.is_empty(),
        steam_api_key_masked: mask_key(&snap.steam_api_key),
        has_steam_griddb_api_key: !snap.steam_griddb_api_key.is_empty(),
        steam_griddb_api_key_masked: mask_key(&snap.steam_griddb_api_key),
        has_gemini_api_key: !snap.gemini_api_key.is_empty(),
        gemini_api_key_masked: mask_key(&snap.gemini_api_key),
        port: snap.port,
        is_production: snap.is_production,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateSettingsBody {
    master_password: Option<String>,
    steam_api_key: Option<String>,
    steam_grid_db_api_key: Option<String>,
    gemini_api_key: Option<String>,
}

async fn update_settings(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<UpdateSettingsBody>,
) -> AppResult<Json<Value>> {
    let mp = body
        .master_password
        .map(|s| s.trim().to_string())
        .filter(|s| s.len() >= 6);
    let steam = body.steam_api_key.map(|s| s.trim().to_string());
    let sgdb = body.steam_grid_db_api_key.map(|s| s.trim().to_string());
    let gemini = body.gemini_api_key.map(|s| s.trim().to_string());

    state
        .config
        .update(mp, steam, sgdb, gemini)
        .map_err(AppError::Internal)?;

    Ok(Json(json!({
        "success": true,
        "message": "Settings updated successfully"
    })))
}
