use crate::auth::ProfileAuth;
use crate::error::AppResult;
use crate::AppState;
use axum::{extract::State, routing::get, Json, Router};
use omni_shared::models::{HallOfFameGame, PlatformStat, RecentAchievement, StatsData, StatsSummary};
use sqlx::Row;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/", get(get_stats))
}

async fn get_stats(
    auth: ProfileAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<StatsData>> {
    let row = sqlx::query(
        r#"SELECT
            COUNT(*) as total_games,
            COALESCE(SUM(CASE WHEN status = 'unplayed' THEN 1 ELSE 0 END), 0) as unplayed,
            COALESCE(SUM(CASE WHEN status = 'playing' THEN 1 ELSE 0 END), 0) as playing,
            COALESCE(SUM(CASE WHEN status = 'finished' THEN 1 ELSE 0 END), 0) as finished,
            COALESCE(SUM(CASE WHEN status = 'completed_100' THEN 1 ELSE 0 END), 0) as completed_100,
            COALESCE(SUM(playtime_minutes), 0) as total_playtime_minutes,
            COALESCE(SUM(total_achievements), 0) as total_available,
            COALESCE(SUM(unlocked_achievements), 0) as total_unlocked
        FROM games WHERE profile_id = ?"#,
    )
    .bind(&auth.profile_id)
    .fetch_one(&state.pool)
    .await?;

    let total_games: i64 = row.try_get("total_games").unwrap_or(0);
    let unplayed: i64 = row.try_get("unplayed").unwrap_or(0);
    let playing: i64 = row.try_get("playing").unwrap_or(0);
    let finished: i64 = row.try_get("finished").unwrap_or(0);
    let completed_100: i64 = row.try_get("completed_100").unwrap_or(0);
    let playtime_min: i64 = row.try_get("total_playtime_minutes").unwrap_or(0);
    let total_available: i64 = row.try_get("total_available").unwrap_or(0);
    let total_unlocked: i64 = row.try_get("total_unlocked").unwrap_or(0);

    let total_playtime_hours = ((playtime_min as f64 / 60.0) * 10.0).round() / 10.0;
    let completion_percentage = if total_available > 0 {
        ((total_unlocked as f64 / total_available as f64) * 100.0).round() as i64
    } else {
        0
    };

    let plat_rows = sqlx::query(
        "SELECT platform, COUNT(*) as count FROM games WHERE profile_id = ? GROUP BY platform ORDER BY count DESC",
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;
    let platforms = plat_rows
        .into_iter()
        .map(|r| PlatformStat {
            platform: r.try_get("platform").unwrap_or_default(),
            count: r.try_get("count").unwrap_or(0),
        })
        .collect();

    let hof_rows = sqlx::query(
        r#"SELECT id, title, platform, COALESCE(cover_image,'') as cover_image,
           COALESCE(hero_image,'') as hero_image,
           COALESCE(total_achievements,0) as total_achievements,
           COALESCE(unlocked_achievements,0) as unlocked_achievements,
           COALESCE(playtime_minutes,0) as playtime_minutes, updated_at
        FROM games
        WHERE profile_id = ? AND status = 'completed_100'
        ORDER BY updated_at DESC"#,
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;
    let hall_of_fame = hof_rows
        .into_iter()
        .map(|r| HallOfFameGame {
            id: r.try_get("id").unwrap_or_default(),
            title: r.try_get("title").unwrap_or_default(),
            platform: r.try_get("platform").unwrap_or_default(),
            cover_image: r.try_get("cover_image").unwrap_or_default(),
            hero_image: r.try_get("hero_image").unwrap_or_default(),
            total_achievements: r.try_get("total_achievements").unwrap_or(0),
            unlocked_achievements: r.try_get("unlocked_achievements").unwrap_or(0),
            playtime_minutes: r.try_get("playtime_minutes").unwrap_or(0),
            updated_at: r.try_get("updated_at").unwrap_or_default(),
        })
        .collect();

    let rec_rows = sqlx::query(
        r#"SELECT
            a.id, a.display_name, COALESCE(a.display_name_es,'') as display_name_es,
            COALESCE(a.description,'') as description, COALESCE(a.description_es,'') as description_es,
            COALESCE(a.icon_unlocked,'') as icon_unlocked, COALESCE(a.unlocked_at,'') as unlocked_at,
            g.id as game_id, g.title as game_title, g.platform, COALESCE(g.cover_image,'') as cover_image
        FROM achievements a
        JOIN games g ON a.game_id = g.id
        WHERE a.profile_id = ? AND a.is_unlocked = 1 AND COALESCE(a.unlocked_at, '') != ''
        ORDER BY a.unlocked_at DESC
        LIMIT 10"#,
    )
    .bind(&auth.profile_id)
    .fetch_all(&state.pool)
    .await?;
    let recent_achievements = rec_rows
        .into_iter()
        .map(|r| RecentAchievement {
            id: r.try_get("id").unwrap_or_default(),
            display_name: r.try_get("display_name").unwrap_or_default(),
            display_name_es: r.try_get("display_name_es").unwrap_or_default(),
            description: r.try_get("description").unwrap_or_default(),
            description_es: r.try_get("description_es").unwrap_or_default(),
            icon_unlocked: r.try_get("icon_unlocked").unwrap_or_default(),
            unlocked_at: r.try_get("unlocked_at").unwrap_or_default(),
            game_id: r.try_get("game_id").unwrap_or_default(),
            game_title: r.try_get("game_title").unwrap_or_default(),
            platform: r.try_get("platform").unwrap_or_default(),
            cover_image: r.try_get("cover_image").unwrap_or_default(),
        })
        .collect();

    Ok(Json(StatsData {
        summary: StatsSummary {
            total_games,
            unplayed,
            playing,
            finished,
            completed_100,
            total_playtime_hours,
            total_available_achievements: total_available,
            total_unlocked_achievements: total_unlocked,
            completion_percentage,
        },
        platforms,
        hall_of_fame,
        recent_achievements,
    }))
}
