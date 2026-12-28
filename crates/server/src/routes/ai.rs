use crate::auth::ProfileAuth;
use crate::db::update_game_achievement_stats;
use crate::error::{AppError, AppResult};
use crate::services::ai::{self, GenerateParams};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::{header, HeaderValue},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use omni_shared::badges::generate_badge_svg;
use omni_shared::models::{AchievementPack, GeneratedAchievement};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/generate", post(generate))
        .route("/apply", post(apply))
        .route("/export/{gameId}", get(export_pack))
        .route("/badge-preview", post(badge_preview))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenerateBody {
    game_title: Option<String>,
    platform: Option<String>,
    genre: Option<String>,
    count: Option<usize>,
    difficulty: Option<String>,
    style: Option<String>,
    api_key: Option<String>,
}

async fn generate(
    _auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<GenerateBody>,
) -> AppResult<Json<Value>> {
    let title = body.game_title.as_deref().unwrap_or("").trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("gameTitle is required".into()));
    }

    let snap = state.config.snapshot();
    let api_key = body
        .api_key
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(snap.gemini_api_key);

    let pack = ai::generate_achievements(
        &state.http,
        GenerateParams {
            game_title: title,
            platform: body.platform.unwrap_or_else(|| "Universal".into()),
            genre: body.genre.unwrap_or_else(|| "Adventure".into()),
            count: body.count.unwrap_or(20),
            difficulty: body.difficulty.unwrap_or_else(|| "balanced".into()),
            style: body.style.unwrap_or_else(|| "canonical".into()),
            api_key,
        },
    )
    .await;

    Ok(Json(json!({ "pack": pack })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplyBody {
    game_id: Option<String>,
    achievements: Option<Vec<GeneratedAchievement>>,
    #[serde(default)]
    replace_existing: bool,
}

async fn apply(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<ApplyBody>,
) -> AppResult<Json<Value>> {
    let game_id = body.game_id.as_deref().unwrap_or("").trim();
    let achs = body
        .achievements
        .ok_or_else(|| AppError::BadRequest("gameId and achievements array are required".into()))?;
    if game_id.is_empty() {
        return Err(AppError::BadRequest("gameId is required".into()));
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

    let now = Utc::now().to_rfc3339();
    if body.replace_existing {
        sqlx::query("DELETE FROM achievements WHERE game_id = ? AND profile_id = ?")
            .bind(game_id)
            .bind(&auth.profile_id)
            .execute(&state.pool)
            .await?;
    }

    let mut added = 0usize;
    for (idx, a) in achs.into_iter().enumerate() {
        let ach_id = Uuid::new_v4().to_string();
        let api_name = if !a.api_name.trim().is_empty() {
            a.api_name.clone()
        } else {
            format!("ai_{}_{}", Utc::now().timestamp_millis(), idx)
        };
        let symbol = if a.icon_symbol.is_empty() { "trophy" } else { &a.icon_symbol };
        let tier = if a.tier.is_empty() { "bronze" } else { &a.tier };
        let color = if a.icon_color.is_empty() { "#6366f1" } else { &a.icon_color };

        let icon_u = a
            .icon_unlocked
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| generate_badge_svg(symbol, tier, color, true));
        let icon_l = a
            .icon_locked
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| generate_badge_svg(symbol, tier, color, false));

        let name_es = a
            .display_name_es
            .filter(|s| !s.is_empty())
            .or_else(|| a.localizations.as_ref().map(|l| l.es.display_name.clone()))
            .unwrap_or_default();
        let desc_es = a
            .description_es
            .filter(|s| !s.is_empty())
            .or_else(|| a.localizations.as_ref().map(|l| l.es.description.clone()))
            .unwrap_or_default();

        if sqlx::query(
            r#"INSERT INTO achievements (
                id, game_id, profile_id, api_name, display_name, description,
                display_name_es, description_es, icon_unlocked, icon_locked,
                is_unlocked, unlocked_at, progress_current, progress_max, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, '', 0, 100, ?, ?)"#,
        )
        .bind(&ach_id)
        .bind(game_id)
        .bind(&auth.profile_id)
        .bind(&api_name)
        .bind(&a.display_name)
        .bind(&a.description)
        .bind(&name_es)
        .bind(&desc_es)
        .bind(&icon_u)
        .bind(&icon_l)
        .bind(&now)
        .bind(&now)
        .execute(&state.pool)
        .await
        .is_ok()
        {
            added += 1;
        }
    }

    let (total, unlocked, _) = update_game_achievement_stats(&state.pool, game_id, &auth.profile_id).await?;
    Ok(Json(json!({
        "success": true,
        "added": added,
        "totalAchievements": total,
        "unlockedAchievements": unlocked
    })))
}

async fn export_pack(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(game_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    let game: Option<(String, String)> =
        sqlx::query_as("SELECT title, platform FROM games WHERE id = ? AND profile_id = ?")
            .bind(&game_id)
            .bind(&auth.profile_id)
            .fetch_optional(&state.pool)
            .await?;

    let (title, platform) = game.ok_or_else(|| AppError::NotFound("Game not found".into()))?;

    let rows = sqlx::query(
        r#"SELECT api_name, display_name, COALESCE(description,'') as description,
           COALESCE(display_name_es,'') as display_name_es, COALESCE(description_es,'') as description_es,
           COALESCE(icon_unlocked,'') as icon_unlocked, COALESCE(icon_locked,'') as icon_locked
        FROM achievements WHERE game_id = ? AND profile_id = ? ORDER BY created_at ASC"#,
    )
    .bind(&game_id)
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let total = rows.len();
    let achievements: Vec<GeneratedAchievement> = rows
        .into_iter()
        .enumerate()
        .map(|(idx, r)| {
            let tier = if total > 0 && idx == total - 1 {
                "platinum"
            } else if idx * 10 >= total * 7 {
                "gold"
            } else if idx * 10 >= total * 4 {
                "silver"
            } else {
                "bronze"
            };
            GeneratedAchievement {
                api_name: r.try_get("api_name").unwrap_or_default(),
                display_name: r.try_get("display_name").unwrap_or_default(),
                description: r.try_get("description").unwrap_or_default(),
                display_name_es: Some(r.try_get("display_name_es").unwrap_or_default()),
                description_es: Some(r.try_get("description_es").unwrap_or_default()),
                localizations: None,
                tier: tier.into(),
                points: 15,
                category: "story".into(),
                icon_symbol: "trophy".into(),
                icon_color: "#6366f1".into(),
                secret: false,
                icon_unlocked: Some(r.try_get("icon_unlocked").unwrap_or_default()),
                icon_locked: Some(r.try_get("icon_locked").unwrap_or_default()),
            }
        })
        .collect();

    let pack = AchievementPack {
        schema: "https://omniachievements.app/schema/v1/achievements.json".into(),
        format_version: "1.0".into(),
        game_title: title.clone(),
        platform,
        genre: None,
        total_achievements: achievements.len(),
        total_points: (achievements.len() as i64) * 15,
        generated_by: "OmniAchievements Hub Export".into(),
        created_at: Utc::now().to_rfc3339(),
        achievements,
    };

    let safe_name: String = title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    let disposition = format!("attachment; filename=\"{safe_name}.omniachievements.json\"");
    let body = serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".into());

    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/json")),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_str(&disposition).unwrap_or_else(|_| HeaderValue::from_static("attachment")),
            ),
        ],
        body,
    ))
}

#[derive(Deserialize)]
struct BadgePreviewBody {
    symbol: Option<String>,
    tier: Option<String>,
    color: Option<String>,
    unlocked: Option<bool>,
}

async fn badge_preview(
    _auth: ProfileAuth,
    Json(body): Json<BadgePreviewBody>,
) -> Json<Value> {
    let uri = generate_badge_svg(
        body.symbol.as_deref().unwrap_or("trophy"),
        body.tier.as_deref().unwrap_or("bronze"),
        body.color.as_deref().unwrap_or("#6366f1"),
        body.unlocked.unwrap_or(true),
    );
    Json(json!({ "dataUri": uri }))
}
