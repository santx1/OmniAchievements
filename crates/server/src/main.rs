mod auth;
mod config;
mod db;
mod error;
mod routes;
mod services;

use axum::{
    extract::DefaultBodyLimit,
    http::{HeaderName, Method},
    routing::get,
    Json, Router,
};
use chrono::Utc;
use config::AppConfig;
use reqwest::Client;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

pub struct AppState {
    pub pool: SqlitePool,
    pub config: AppConfig,
    pub http: Client,
}

fn find_static_web_dir() -> Option<PathBuf> {
    if let Ok(env_dir) = std::env::var("WEB_DIST_DIR") {
        let p = PathBuf::from(env_dir);
        if p.join("index.html").exists() {
            return Some(p);
        }
    }

    let candidates = [
        PathBuf::from("web-dist"),
        PathBuf::from("crates/web/dist"),
        PathBuf::from("/app/web-dist"),
    ];
    candidates
        .into_iter()
        .find(|d| d.join("index.html").exists())
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "app": "OmniAchievements",
        "version": omni_shared::APP_VERSION,
        "engine": "rust-axum",
        "timestamp": Utc::now().to_rfc3339()
    }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "omni_server=info,tower_http=warn".into()),
        )
        .init();

    let app_config = AppConfig::load();
    let snap = app_config.snapshot();

    let pool = db::init_pool(&snap.db_path)
        .await
        .expect("Failed to initialize SQLite database");

    let http = Client::builder()
        .user_agent(format!("OmniAchievements/{}", omni_shared::APP_VERSION))
        .timeout(Duration::from_secs(20))
        .build()
        .expect("Failed to build HTTP client");

    // Spawn automated daily SQLite backup task (runs on boot + every 24h)
    {
        let backup_pool = pool.clone();
        let backup_dir = snap.data_dir.clone();
        tokio::spawn(async move {
            loop {
                if let Err(e) = services::backup::create_database_snapshot(&backup_pool, &backup_dir).await {
                    tracing::warn!("[BackupService] Snapshot failed: {e}");
                }
                tokio::time::sleep(Duration::from_secs(24 * 60 * 60)).await;
            }
        });
    }

    let state = Arc::new(AppState {
        pool,
        config: app_config,
        http,
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
            HeaderName::from_static("x-profile-id"),
            HeaderName::from_static("x-profile-token"),
            HeaderName::from_static("x-master-password"),
            HeaderName::from_static("x-decky-token"),
        ]);

    let mut app = Router::new()
        .route("/api/health", get(health))
        .nest("/api/auth", routes::auth::router())
        .nest("/api/profiles", routes::profiles::router())
        .nest("/api/games", routes::games::router())
        .nest("/api/achievements", routes::achievements::router())
        .nest("/api/platforms", routes::platforms::router())
        .nest("/api/stats", routes::stats::router())
        .nest("/api/steam", routes::steam::router())
        .nest("/api/steamgriddb", routes::steamgriddb::router())
        .nest("/api/retro", routes::retro::router())
        .nest("/api/ai", routes::ai::router())
        .nest("/api/backup", routes::backup::router())
        .nest("/api/sync", routes::sync::router())
        .nest("/api/decky", routes::decky::router())
        .layer(DefaultBodyLimit::max(20 * 1024 * 1024))
        .layer(cors)
        .with_state(state);

    if let Some(static_dir) = find_static_web_dir() {
        tracing::info!("Serving Leptos WASM web app from {}", static_dir.display());
        let index_file = static_dir.join("index.html");
        let serve = ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_file));
        app = app.fallback_service(serve);
    } else {
        tracing::warn!("No web-dist/ or crates/web/dist/ found; running API-only mode.");
    }

    let addr = SocketAddr::from(([0, 0, 0, 0], snap.port));
    tracing::info!("====================================================");
    tracing::info!("OmniAchievements v{} (Rust/Axum) listening on http://{addr}", omni_shared::APP_VERSION);
    tracing::info!("Master Password config: {}", snap.config_file.display());
    tracing::info!("Persistent Data Directory: {}", snap.data_dir.display());
    tracing::info!("====================================================");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app).await.expect("Server error");
}
