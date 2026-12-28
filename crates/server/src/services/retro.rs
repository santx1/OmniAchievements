use crate::db::update_game_achievement_stats;
use crate::error::{AppError, AppResult};
use chrono::Utc;
use omni_shared::models::RetroSearchResult;
use reqwest::Client;
use serde::Serialize;
use sqlx::SqlitePool;

const BASE_URL: &str = "https://retroachievements.org/API";

#[derive(Debug, Serialize)]
pub struct RetroSyncResult {
    pub total: i64,
    pub unlocked: i64,
    pub status: String,
}

pub async fn search_games(
    http: &Client,
    title: &str,
    username: &str,
    api_key: &str,
) -> AppResult<Vec<RetroSearchResult>> {
    if username.trim().is_empty() || api_key.trim().is_empty() {
        return Err(AppError::BadRequest(
            "RetroAchievements username and API key are required.".into(),
        ));
    }

    let Ok(resp) = http
        .get("https://retroachievements.org/dorequest.php")
        .query(&[("r", "gamefind"), ("g", title)])
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    else {
        return Ok(Vec::new());
    };

    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Ok(Vec::new());
    };

    let results = json
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|g| {
                    let id = g["ID"].as_i64()?;
                    let title = g["Title"].as_str()?.to_string();
                    let console = g["ConsoleName"].as_str().unwrap_or("").to_string();
                    let icon = g["ImageIcon"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(|s| format!("https://media.retroachievements.org{s}"))
                        .unwrap_or_default();
                    Some(RetroSearchResult { id, title, console, icon })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(results)
}

pub async fn sync_game_achievements(
    pool: &SqlitePool,
    http: &Client,
    profile_id: &str,
    game_id: &str,
    ra_game_id: &str,
    username: &str,
    api_key: &str,
) -> AppResult<RetroSyncResult> {
    if username.trim().is_empty() || api_key.trim().is_empty() {
        return Err(AppError::BadRequest(
            "RetroAchievements username and Web API key are required.".into(),
        ));
    }

    let data: serde_json::Value = http
        .get(format!("{BASE_URL}/API_GetGameInfoAndUserProgress.php"))
        .query(&[
            ("z", username),
            ("y", api_key),
            ("g", ra_game_id),
            ("u", username),
        ])
        .timeout(std::time::Duration::from_secs(12))
        .send()
        .await?
        .json()
        .await?;

    let achs_obj = data["Achievements"]
        .as_object()
        .ok_or_else(|| AppError::NotFound("No achievements found for this RetroAchievements game ID.".into()))?;

    let now = Utc::now().to_rfc3339();

    for a in achs_obj.values() {
        let ra_id = a["ID"]
            .as_i64()
            .map(|n| n.to_string())
            .or_else(|| a["ID"].as_str().map(String::from))
            .unwrap_or_default();
        let date_earned = a["DateEarned"].as_str().unwrap_or("").trim();
        let is_unlocked: i64 = if !date_earned.is_empty() { 1 } else { 0 };
        let unlocked_at = if is_unlocked == 1 {
            date_earned.replace(' ', "T")
        } else {
            String::new()
        };

        let ach_id = format!("{:x}", md5::compute(format!("{game_id}:ra_{ra_id}")));
        let badge = a["BadgeName"].as_str().unwrap_or("");
        let icon_unlocked = if !badge.is_empty() {
            format!("https://media.retroachievements.org/Badge/{badge}.png")
        } else {
            String::new()
        };
        let icon_locked = if !badge.is_empty() {
            format!("https://media.retroachievements.org/Badge/{badge}_lock.png")
        } else {
            String::new()
        };

        let title = a["Title"].as_str().unwrap_or("Achievement");
        let desc = a["Description"].as_str().unwrap_or("");

        sqlx::query(
            r#"INSERT INTO achievements (
                id, game_id, profile_id, api_name, display_name, description,
                icon_unlocked, icon_locked, is_unlocked, unlocked_at,
                progress_current, progress_max, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 100, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                display_name = excluded.display_name,
                description = excluded.description,
                icon_unlocked = excluded.icon_unlocked,
                icon_locked = excluded.icon_locked,
                is_unlocked = excluded.is_unlocked,
                unlocked_at = excluded.unlocked_at,
                updated_at = excluded.updated_at"#,
        )
        .bind(&ach_id)
        .bind(game_id)
        .bind(profile_id)
        .bind(format!("ra_{ra_id}"))
        .bind(title)
        .bind(desc)
        .bind(&icon_unlocked)
        .bind(&icon_locked)
        .bind(is_unlocked)
        .bind(&unlocked_at)
        .bind(if is_unlocked == 1 { 100.0 } else { 0.0 })
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;
    }

    let (total, unlocked, status) = update_game_achievement_stats(pool, game_id, profile_id).await?;
    Ok(RetroSyncResult { total, unlocked, status })
}
