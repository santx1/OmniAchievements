use crate::auth::MasterAuth;
use crate::error::{AppError, AppResult};
use crate::services::steamgriddb;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/search", get(search))
        .route("/grids/{gameId}", get(grids))
        .route("/heroes/{gameId}", get(heroes))
        .route("/icons/{gameId}", get(icons))
}

#[derive(Deserialize)]
struct SearchQuery {
    query: Option<String>,
}

async fn search(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<SearchQuery>,
) -> AppResult<Json<Value>> {
    let query = q.query.as_deref().unwrap_or("").trim();
    if query.is_empty() {
        return Err(AppError::BadRequest("Search query is required".into()));
    }
    let snap = state.config.snapshot();
    let results = steamgriddb::search_games(&state.http, query, &snap.steam_griddb_api_key).await;
    Ok(Json(json!({ "results": results })))
}

async fn grids(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(game_id): Path<String>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    let grids = steamgriddb::get_grids(&state.http, &game_id, &snap.steam_griddb_api_key).await;
    Ok(Json(json!({ "grids": grids })))
}

async fn heroes(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(game_id): Path<String>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    let heroes = steamgriddb::get_heroes(&state.http, &game_id, &snap.steam_griddb_api_key).await;
    Ok(Json(json!({ "heroes": heroes })))
}

async fn icons(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(game_id): Path<String>,
) -> AppResult<Json<Value>> {
    let snap = state.config.snapshot();
    let icons = steamgriddb::get_icons(&state.http, &game_id, &snap.steam_griddb_api_key).await;
    Ok(Json(json!({ "icons": icons })))
}
