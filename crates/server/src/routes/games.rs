use crate::auth::ProfileAuth;
use crate::error::{AppError, AppResult};
use crate::routes::achievements::row_to_achievement;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get},
    Json, Router,
};
use chrono::Utc;
use omni_shared::models::{Achievement, BlacklistItem, Game};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_games).post(create_game))
        .route("/blacklist/list", get(list_blacklist))
        .route("/blacklist/{appId}", delete(remove_blacklist))
        .route("/{id}", get(get_game).put(update_game).delete(delete_game))
}

pub fn row_to_game(r: &sqlx::sqlite::SqliteRow) -> Game {
    Game {
        id: r.try_get("id").unwrap_or_default(),
        profile_id: r.try_get("profile_id").unwrap_or_default(),
        title: r.try_get("title").unwrap_or_default(),
        platform: r.try_get("platform").unwrap_or_default(),
        external_id: r.try_get("external_id").unwrap_or_default(),
        cover_image: r.try_get("cover_image").unwrap_or_default(),
        banner_image: r.try_get("banner_image").unwrap_or_default(),
        hero_image: r.try_get("hero_image").unwrap_or_default(),
        icon_image: r.try_get("icon_image").unwrap_or_default(),
        status: r.try_get("status").unwrap_or_else(|_| "unplayed".into()),
        is_custom: r.try_get("is_custom").unwrap_or(0),
        is_family_shared: r.try_get("is_family_shared").unwrap_or(0),
        family_owner: r.try_get("family_owner").unwrap_or_default(),
        playtime_minutes: r.try_get("playtime_minutes").unwrap_or(0),
        total_achievements: r.try_get("total_achievements").unwrap_or(0),
        unlocked_achievements: r.try_get("unlocked_achievements").unwrap_or(0),
        user_rating: r.try_get("user_rating").unwrap_or(0.0),
        notes: r.try_get("notes").unwrap_or_default(),
        last_played_at: r.try_get("last_played_at").unwrap_or_default(),
        created_at: r.try_get("created_at").unwrap_or_default(),
        updated_at: r.try_get("updated_at").unwrap_or_default(),
    }
}

pub const GAME_SELECT_COLS: &str = r#"
    id, profile_id, title, platform,
    COALESCE(external_id, '') as external_id,
    COALESCE(cover_image, '') as cover_image,
    COALESCE(banner_image, '') as banner_image,
    COALESCE(hero_image, '') as hero_image,
    COALESCE(icon_image, '') as icon_image,
    COALESCE(status, 'unplayed') as status,
    COALESCE(is_custom, 0) as is_custom,
    COALESCE(is_family_shared, 0) as is_family_shared,
    COALESCE(family_owner, '') as family_owner,
    COALESCE(playtime_minutes, 0) as playtime_minutes,
    COALESCE(total_achievements, 0) as total_achievements,
    COALESCE(unlocked_achievements, 0) as unlocked_achievements,
    COALESCE(user_rating, 0.0) as user_rating,
    COALESCE(notes, '') as notes,
    COALESCE(last_played_at, '') as last_played_at,
    created_at, updated_at
"#;

#[derive(Deserialize)]
struct ListGamesQuery {
    platform: Option<String>,
    status: Option<String>,
    search: Option<String>,
    sort: Option<String>,
}

async fn list_games(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListGamesQuery>,
) -> AppResult<Json<Value>> {
    let mut sql = format!("SELECT {GAME_SELECT_COLS} FROM games WHERE profile_id = ?");
    let mut binds: Vec<String> = vec![auth.profile_id];

    if let Some(p) = q.platform.filter(|s| !s.is_empty() && s != "all") {
        sql.push_str(" AND platform = ?");
        binds.push(p);
    }
    if let Some(st) = q.status.filter(|s| !s.is_empty() && s != "all") {
        sql.push_str(" AND status = ?");
        binds.push(st);
    }
    if let Some(search) = q.search.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        sql.push_str(" AND title LIKE ?");
        binds.push(format!("%{search}%"));
    }

    let order = match q.sort.as_deref() {
        Some("title_asc") => " ORDER BY title COLLATE NOCASE ASC",
        Some("title_desc") => " ORDER BY title COLLATE NOCASE DESC",
        Some("playtime_desc") => " ORDER BY playtime_minutes DESC",
        Some("completion_desc") => {
            " ORDER BY (CASE WHEN total_achievements > 0 THEN (CAST(unlocked_achievements AS REAL) / total_achievements) ELSE 0 END) DESC, unlocked_achievements DESC"
        }
        Some("rating_desc") => " ORDER BY user_rating DESC, title COLLATE NOCASE ASC",
        Some("last_played") => " ORDER BY last_played_at DESC, updated_at DESC",
        _ => " ORDER BY updated_at DESC",
    };
    sql.push_str(order);

    let mut query = sqlx::query(&sql);
    for b in binds {
        query = query.bind(b);
    }

    let rows = query.fetch_all(&state.pool).await?;
    let games: Vec<Game> = rows.iter().map(row_to_game).collect();
    Ok(Json(json!({ "games": games })))
}

async fn get_game(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let sql = format!("SELECT {GAME_SELECT_COLS} FROM games WHERE id = ? AND profile_id = ?");
    let game_row = sqlx::query(&sql)
        .bind(&id)
        .bind(&auth.profile_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Game not found".into()))?;

    let ach_rows = sqlx::query(
        r#"SELECT id, game_id, profile_id, api_name, display_name,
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
        FROM achievements
        WHERE game_id = ? AND profile_id = ?
        ORDER BY is_unlocked DESC, unlocked_at DESC, display_name ASC"#,
    )
    .bind(&id)
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let achievements: Vec<Achievement> = ach_rows.iter().map(row_to_achievement).collect();
    Ok(Json(json!({
        "game": row_to_game(&game_row),
        "achievements": achievements
    })))
}

#[derive(Deserialize)]
struct InitialAch {
    api_name: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    icon_unlocked: Option<String>,
    icon_locked: Option<String>,
    is_unlocked: Option<Value>,
    unlocked_at: Option<String>,
    progress_current: Option<f64>,
    progress_max: Option<f64>,
}

#[derive(Deserialize)]
struct CreateGameBody {
    title: Option<String>,
    platform: Option<String>,
    external_id: Option<String>,
    cover_image: Option<String>,
    banner_image: Option<String>,
    hero_image: Option<String>,
    icon_image: Option<String>,
    status: Option<String>,
    is_family_shared: Option<Value>,
    family_owner: Option<String>,
    playtime_minutes: Option<i64>,
    user_rating: Option<f64>,
    notes: Option<String>,
    #[serde(rename = "initialAchievements")]
    initial_achievements: Option<Vec<InitialAch>>,
}

fn truthy_flag(v: &Option<Value>) -> i64 {
    match v {
        Some(Value::Bool(true)) => 1,
        Some(Value::Number(n)) if n.as_i64().unwrap_or(0) != 0 => 1,
        _ => 0,
    }
}

fn validate_status(status: Option<&str>) -> String {
    match status {
        Some(s @ ("unplayed" | "playing" | "finished" | "completed_100")) => s.to_string(),
        _ => "unplayed".to_string(),
    }
}

async fn create_game(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateGameBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let title = body.title.as_deref().unwrap_or("").trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Game title is required".into()));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let valid_status = validate_status(body.status.as_deref());
    let is_fam = truthy_flag(&body.is_family_shared);

    sqlx::query(
        r#"INSERT INTO games (
            id, profile_id, title, platform, external_id, cover_image, banner_image, hero_image, icon_image,
            status, is_custom, is_family_shared, family_owner, playtime_minutes,
            total_achievements, unlocked_achievements, user_rating, notes, last_played_at, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?, 0, 0, ?, ?, '', ?, ?)"#,
    )
    .bind(&id)
    .bind(&auth.profile_id)
    .bind(&title)
    .bind(body.platform.as_deref().unwrap_or("custom"))
    .bind(body.external_id.as_deref().unwrap_or(""))
    .bind(body.cover_image.as_deref().unwrap_or(""))
    .bind(body.banner_image.as_deref().unwrap_or(""))
    .bind(body.hero_image.as_deref().unwrap_or(""))
    .bind(body.icon_image.as_deref().unwrap_or(""))
    .bind(&valid_status)
    .bind(is_fam)
    .bind(body.family_owner.as_deref().unwrap_or(""))
    .bind(body.playtime_minutes.unwrap_or(0))
    .bind(body.user_rating.unwrap_or(0.0))
    .bind(body.notes.as_deref().unwrap_or(""))
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    if let Some(achs) = body.initial_achievements {
        if !achs.is_empty() {
            let mut total = 0i64;
            let mut unlocked = 0i64;
            for (idx, a) in achs.into_iter().enumerate() {
                let ach_id = Uuid::new_v4().to_string();
                let u = truthy_flag(&a.is_unlocked);
                if u == 1 {
                    unlocked += 1;
                }
                total += 1;
                let api_name = a
                    .api_name
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("ach_{}_{}", Utc::now().timestamp_millis(), idx));
                let unlocked_at = if u == 1 {
                    a.unlocked_at.unwrap_or_else(|| now.clone())
                } else {
                    String::new()
                };

                sqlx::query(
                    r#"INSERT INTO achievements (
                        id, game_id, profile_id, api_name, display_name, description,
                        icon_unlocked, icon_locked, is_unlocked, unlocked_at,
                        progress_current, progress_max, created_at, updated_at
                    ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                )
                .bind(&ach_id)
                .bind(&id)
                .bind(&auth.profile_id)
                .bind(&api_name)
                .bind(a.display_name.as_deref().unwrap_or("Achievement"))
                .bind(a.description.as_deref().unwrap_or(""))
                .bind(a.icon_unlocked.as_deref().unwrap_or(""))
                .bind(a.icon_locked.as_deref().unwrap_or(""))
                .bind(u)
                .bind(&unlocked_at)
                .bind(a.progress_current.unwrap_or(if u == 1 { 100.0 } else { 0.0 }))
                .bind(a.progress_max.unwrap_or(100.0))
                .bind(&now)
                .bind(&now)
                .execute(&state.pool)
                .await?;
            }

            let final_status = if total > 0 && unlocked == total {
                "completed_100".to_string()
            } else {
                valid_status
            };
            sqlx::query("UPDATE games SET total_achievements = ?, unlocked_achievements = ?, status = ? WHERE id = ?")
                .bind(total)
                .bind(unlocked)
                .bind(&final_status)
                .bind(&id)
                .execute(&state.pool)
                .await?;
        }
    }

    let row = sqlx::query(&format!("SELECT {GAME_SELECT_COLS} FROM games WHERE id = ?"))
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "game": row_to_game(&row) }))))
}

#[derive(Deserialize)]
struct UpdateGameBody {
    title: Option<String>,
    platform: Option<String>,
    external_id: Option<String>,
    cover_image: Option<String>,
    banner_image: Option<String>,
    hero_image: Option<String>,
    icon_image: Option<String>,
    status: Option<String>,
    is_family_shared: Option<Value>,
    family_owner: Option<String>,
    playtime_minutes: Option<i64>,
    user_rating: Option<f64>,
    notes: Option<String>,
}

async fn update_game(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<UpdateGameBody>,
) -> AppResult<Json<Value>> {
    let existing = sqlx::query(&format!(
        "SELECT {GAME_SELECT_COLS} FROM games WHERE id = ? AND profile_id = ?"
    ))
    .bind(&id)
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Game not found".into()))?;

    let cur = row_to_game(&existing);
    let now = Utc::now().to_rfc3339();
    let new_status = match body.status.as_deref() {
        Some(s @ ("unplayed" | "playing" | "finished" | "completed_100")) => s.to_string(),
        _ => cur.status,
    };
    let is_fam = if body.is_family_shared.is_some() {
        truthy_flag(&body.is_family_shared)
    } else {
        cur.is_family_shared
    };

    sqlx::query(
        r#"UPDATE games SET
            title = ?, platform = ?, external_id = ?, cover_image = ?,
            banner_image = ?, hero_image = ?, icon_image = ?, status = ?,
            is_family_shared = ?, family_owner = ?, playtime_minutes = ?,
            user_rating = ?, notes = ?, updated_at = ?
        WHERE id = ? AND profile_id = ?"#,
    )
    .bind(body.title.unwrap_or(cur.title))
    .bind(body.platform.unwrap_or(cur.platform))
    .bind(body.external_id.unwrap_or(cur.external_id))
    .bind(body.cover_image.unwrap_or(cur.cover_image))
    .bind(body.banner_image.unwrap_or(cur.banner_image))
    .bind(body.hero_image.unwrap_or(cur.hero_image))
    .bind(body.icon_image.unwrap_or(cur.icon_image))
    .bind(&new_status)
    .bind(is_fam)
    .bind(body.family_owner.unwrap_or(cur.family_owner))
    .bind(body.playtime_minutes.unwrap_or(cur.playtime_minutes))
    .bind(body.user_rating.unwrap_or(cur.user_rating))
    .bind(body.notes.unwrap_or(cur.notes))
    .bind(&now)
    .bind(&id)
    .bind(&auth.profile_id)
    .execute(&state.pool)
    .await?;

    let updated = sqlx::query(&format!("SELECT {GAME_SELECT_COLS} FROM games WHERE id = ?"))
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(json!({ "game": row_to_game(&updated) })))
}

#[derive(Deserialize, Default)]
struct DeleteGameBody {
    blacklist: Option<bool>,
    reason: Option<String>,
}

async fn delete_game(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    body: Option<Json<DeleteGameBody>>,
) -> AppResult<Json<Value>> {
    let payload = body.map(|Json(b)| b).unwrap_or_default();
    let existing = sqlx::query(&format!(
        "SELECT {GAME_SELECT_COLS} FROM games WHERE id = ? AND profile_id = ?"
    ))
    .bind(&id)
    .bind(&auth.profile_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Game not found".into()))?;

    let game = row_to_game(&existing);
    let blacklisted = payload.blacklist.unwrap_or(false) && game.platform == "steam" && !game.external_id.is_empty();

    if blacklisted {
        let now = Utc::now().to_rfc3339();
        let bl_id = Uuid::new_v4().to_string();
        sqlx::query(
            r#"INSERT INTO steam_blacklist (id, profile_id, steam_app_id, title, reason, created_at)
               VALUES (?, ?, ?, ?, ?, ?)
               ON CONFLICT(profile_id, steam_app_id) DO UPDATE SET
                 title = excluded.title,
                 reason = excluded.reason"#,
        )
        .bind(&bl_id)
        .bind(&auth.profile_id)
        .bind(&game.external_id)
        .bind(&game.title)
        .bind(
            payload
                .reason
                .as_deref()
                .unwrap_or("User deleted game and blacklisted from future syncs"),
        )
        .bind(&now)
        .execute(&state.pool)
        .await?;
    }

    sqlx::query("DELETE FROM games WHERE id = ? AND profile_id = ?")
        .bind(&id)
        .bind(&auth.profile_id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": if blacklisted {
            "Game deleted and blacklisted from future Steam syncs."
        } else {
            "Game deleted successfully."
        }
    })))
}

async fn list_blacklist(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<Value>> {
    let rows = sqlx::query(
        "SELECT id, steam_app_id, title, COALESCE(reason, '') as reason, created_at FROM steam_blacklist WHERE profile_id = ? ORDER BY created_at DESC",
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;

    let blacklist: Vec<BlacklistItem> = rows
        .into_iter()
        .map(|r| BlacklistItem {
            id: r.try_get("id").unwrap_or_default(),
            steam_app_id: r.try_get("steam_app_id").unwrap_or_default(),
            title: r.try_get("title").unwrap_or_default(),
            reason: r.try_get("reason").unwrap_or_default(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    Ok(Json(json!({ "blacklist": blacklist })))
}

async fn remove_blacklist(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
    Path(app_id): Path<String>,
) -> AppResult<Json<Value>> {
    sqlx::query("DELETE FROM steam_blacklist WHERE profile_id = ? AND (steam_app_id = ? OR id = ?)")
        .bind(&auth.profile_id)
        .bind(&app_id)
        .bind(&app_id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Game removed from blacklist. It will sync again next time."
    })))
}
