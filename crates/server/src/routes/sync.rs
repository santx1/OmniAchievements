use crate::auth::ProfileAuth;
use crate::db::update_game_achievement_stats;
use crate::error::AppResult;
use crate::routes::achievements::row_to_achievement;
use crate::routes::games::{row_to_game, GAME_SELECT_COLS};
use crate::routes::profiles::row_to_profile;
use crate::AppState;
use axum::{
    extract::{Query, State},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use omni_shared::models::{Achievement, BlacklistItem, CustomPlatform, Game};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/pull", get(pull))
        .route("/push", post(push))
}

#[derive(Deserialize, Default)]
struct PullQuery {
    since: Option<String>,
}

async fn pull(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<PullQuery>,
) -> AppResult<Json<Value>> {
    let profile_row = sqlx::query(
        r#"SELECT id, name, avatar, COALESCE(theme,'dark') as theme, COALESCE(accent_color,'#6366f1') as accent_color,
           COALESCE(language,'en') as language, COALESCE(steam_id,'') as steam_id,
           COALESCE(retro_username,'') as retro_username, COALESCE(family_steam_ids,'[]') as family_steam_ids,
           created_at, updated_at
        FROM profiles WHERE id = ?"#,
    )
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?;

    let profile = profile_row.as_ref().map(row_to_profile);
    let since = q.since.filter(|s| !s.trim().is_empty());

    let game_rows = if let Some(ref s) = since {
        sqlx::query(&format!(
            "SELECT {GAME_SELECT_COLS} FROM games WHERE profile_id = ? AND updated_at > ?"
        ))
        .bind(&auth.profile_id)
        .bind(s)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query(&format!(
            "SELECT {GAME_SELECT_COLS} FROM games WHERE profile_id = ?"
        ))
        .bind(&auth.profile_id)
        .fetch_all(&state.pool)
        .await?
    };
    let games: Vec<Game> = game_rows.iter().map(row_to_game).collect();

    let ach_sql = r#"SELECT id, game_id, profile_id, api_name, display_name,
           COALESCE(description,'') as description, COALESCE(display_name_es,'') as display_name_es,
           COALESCE(description_es,'') as description_es, COALESCE(icon_unlocked,'') as icon_unlocked,
           COALESCE(icon_locked,'') as icon_locked, COALESCE(is_unlocked,0) as is_unlocked,
           COALESCE(unlocked_at,'') as unlocked_at, COALESCE(progress_current,0.0) as progress_current,
           COALESCE(progress_max,100.0) as progress_max, created_at, updated_at
        FROM achievements WHERE profile_id = ?"#;
    let ach_rows = if let Some(ref s) = since {
        sqlx::query(&format!("{ach_sql} AND updated_at > ?"))
            .bind(&auth.profile_id)
            .bind(s)
            .fetch_all(&state.pool)
            .await?
    } else {
        sqlx::query(ach_sql)
            .bind(&auth.profile_id)
            .fetch_all(&state.pool)
            .await?
    };
    let achievements: Vec<Achievement> = ach_rows.iter().map(row_to_achievement).collect();

    let plat_rows = sqlx::query(
        "SELECT id, name, color, COALESCE(sort_order,0) as sort_order FROM custom_platforms WHERE profile_id = ? ORDER BY sort_order ASC",
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;
    let platforms: Vec<CustomPlatform> = plat_rows
        .into_iter()
        .map(|r| CustomPlatform {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            color: r.try_get("color").unwrap_or_else(|_| "#6366f1".into()),
            sort_order: r.try_get("sort_order").unwrap_or(0),
        })
        .collect();

    let bl_rows = sqlx::query(
        "SELECT id, steam_app_id, title, COALESCE(reason,'') as reason, created_at FROM steam_blacklist WHERE profile_id = ?",
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;
    let blacklist: Vec<BlacklistItem> = bl_rows
        .into_iter()
        .map(|r| BlacklistItem {
            id: r.try_get("id").unwrap_or_default(),
            steam_app_id: r.try_get("steam_app_id").unwrap_or_default(),
            title: r.try_get("title").unwrap_or_default(),
            reason: r.try_get("reason").unwrap_or_default(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    Ok(Json(json!({
        "timestamp": Utc::now().to_rfc3339(),
        "profile": profile,
        "games": games,
        "achievements": achievements,
        "platforms": platforms,
        "blacklist": blacklist
    })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PushBody {
    #[serde(default)]
    games: Vec<Value>,
    #[serde(default)]
    toggles: Vec<Value>,
    #[serde(default)]
    deleted_game_ids: Vec<String>,
}

async fn push(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<PushBody>,
) -> AppResult<Json<Value>> {
    let now = Utc::now().to_rfc3339();
    let mut touched_games = Vec::new();

    for t in &body.toggles {
        let Some(id) = t["id"].as_str() else { continue };
        let unlocked: i64 = match &t["is_unlocked"] {
            Value::Bool(b) => if *b { 1 } else { 0 },
            Value::Number(n) => if n.as_i64().unwrap_or(0) != 0 { 1 } else { 0 },
            _ => 0,
        };
        let unlocked_at = if unlocked == 1 {
            t["unlocked_at"].as_str().unwrap_or(&now)
        } else {
            ""
        };

        sqlx::query(
            "UPDATE achievements SET is_unlocked = ?, unlocked_at = ?, progress_current = ?, updated_at = ? WHERE id = ? AND profile_id = ?",
        )
        .bind(unlocked)
        .bind(unlocked_at)
        .bind(if unlocked == 1 { 100.0 } else { 0.0 })
        .bind(&now)
        .bind(id)
        .bind(&auth.profile_id)
        .execute(&state.pool)
        .await?;

        if let Some((gid,)) =
            sqlx::query_as::<_, (String,)>("SELECT game_id FROM achievements WHERE id = ?")
                .bind(id)
                .fetch_optional(&state.pool)
                .await?
        {
            touched_games.push(gid);
        }
    }

    for gid in touched_games {
        let _ = update_game_achievement_stats(&state.pool, &gid, &auth.profile_id).await;
    }

    for g in &body.games {
        let Some(id) = g["id"].as_str() else { continue };
        sqlx::query(
            r#"INSERT INTO games (
                id, profile_id, title, platform, external_id, cover_image, banner_image,
                hero_image, icon_image, status, is_custom, is_family_shared, family_owner,
                playtime_minutes, total_achievements, unlocked_achievements, user_rating,
                notes, last_played_at, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                platform = excluded.platform,
                cover_image = excluded.cover_image,
                hero_image = excluded.hero_image,
                status = excluded.status,
                playtime_minutes = excluded.playtime_minutes,
                user_rating = excluded.user_rating,
                notes = excluded.notes,
                last_played_at = excluded.last_played_at,
                updated_at = excluded.updated_at
            WHERE games.updated_at < excluded.updated_at"#,
        )
        .bind(id)
        .bind(&auth.profile_id)
        .bind(g["title"].as_str().unwrap_or("Untitled"))
        .bind(g["platform"].as_str().unwrap_or("custom"))
        .bind(g["external_id"].as_str().unwrap_or(""))
        .bind(g["cover_image"].as_str().unwrap_or(""))
        .bind(g["banner_image"].as_str().unwrap_or(""))
        .bind(g["hero_image"].as_str().unwrap_or(""))
        .bind(g["icon_image"].as_str().unwrap_or(""))
        .bind(g["status"].as_str().unwrap_or("unplayed"))
        .bind(g["is_custom"].as_i64().unwrap_or(0))
        .bind(g["is_family_shared"].as_i64().unwrap_or(0))
        .bind(g["family_owner"].as_str().unwrap_or(""))
        .bind(g["playtime_minutes"].as_i64().unwrap_or(0))
        .bind(g["total_achievements"].as_i64().unwrap_or(0))
        .bind(g["unlocked_achievements"].as_i64().unwrap_or(0))
        .bind(g["user_rating"].as_f64().unwrap_or(0.0))
        .bind(g["notes"].as_str().unwrap_or(""))
        .bind(g["last_played_at"].as_str().unwrap_or(""))
        .bind(g["created_at"].as_str().unwrap_or(&now))
        .bind(g["updated_at"].as_str().unwrap_or(&now))
        .execute(&state.pool)
        .await?;
    }

    for del_id in &body.deleted_game_ids {
        sqlx::query("DELETE FROM games WHERE id = ? AND profile_id = ?")
            .bind(del_id)
            .bind(&auth.profile_id)
            .execute(&state.pool)
            .await?;
    }

    Ok(Json(json!({
        "success": true,
        "syncedAt": now,
        "message": "Cloud sync push applied successfully"
    })))
}
