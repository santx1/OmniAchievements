use crate::db::update_game_achievement_stats;
use crate::error::{AppError, AppResult};
use chrono::{DateTime, Utc};
use omni_shared::models::{FamilyAccount, SteamSyncStats};
use reqwest::Client;
use serde::Deserialize;
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SteamGameInfo {
    pub appid: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub playtime_forever: i64,
    #[serde(default)]
    pub img_icon_url: String,
    #[serde(default)]
    pub rtime_last_played: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct SteamAchievementSchema {
    pub name: String,
    #[serde(rename = "displayName", default)]
    pub display_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub icongray: String,
}

#[derive(Debug, Deserialize)]
pub struct SteamPlayerAchievement {
    pub apiname: String,
    #[serde(default)]
    pub achieved: i64,
    #[serde(default)]
    pub unlocktime: i64,
}

fn effective_key<'a>(profile_key: Option<&'a str>, global_key: &'a str) -> &'a str {
    profile_key
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(global_key)
}

pub async fn resolve_vanity_url(
    http: &Client,
    vanity_url: &str,
    profile_key: Option<&str>,
    global_key: &str,
) -> AppResult<String> {
    let key = effective_key(profile_key, global_key);
    if key.is_empty() {
        return Err(AppError::BadRequest("Steam API Key is required".into()));
    }

    let mut clean = vanity_url.trim().to_string();
    if let Some((_, rest)) = clean.split_once("steamcommunity.com/id/") {
        clean = rest.trim_matches('/').to_string();
    } else if let Some((_, rest)) = clean.split_once("steamcommunity.com/profiles/") {
        return Ok(rest.trim_matches('/').to_string());
    }

    if clean.len() == 17 && clean.chars().all(|c| c.is_ascii_digit()) {
        return Ok(clean);
    }

    let res: serde_json::Value = http
        .get("https://api.steampowered.com/ISteamUser/ResolveVanityURL/v0001/")
        .query(&[("key", key), ("vanityurl", clean.as_str())])
        .send()
        .await?
        .json()
        .await?;

    if res["response"]["success"].as_i64() == Some(1) {
        if let Some(steam_id) = res["response"]["steamid"].as_str() {
            return Ok(steam_id.to_string());
        }
    }

    Err(AppError::BadRequest(
        "Could not resolve Steam vanity URL. Please enter your 17-digit SteamID64.".into(),
    ))
}

pub async fn get_owned_games(
    http: &Client,
    steam_id: &str,
    profile_key: Option<&str>,
    global_key: &str,
) -> AppResult<Vec<SteamGameInfo>> {
    let key = effective_key(profile_key, global_key);
    if key.is_empty() {
        return Err(AppError::BadRequest(
            "Steam Web API Key is not configured. Set it in Settings or .env file.".into(),
        ));
    }

    let res: serde_json::Value = http
        .get("https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/")
        .query(&[
            ("key", key),
            ("steamid", steam_id),
            ("include_appinfo", "1"),
            ("include_played_free_games", "1"),
            ("format", "json"),
        ])
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await?
        .json()
        .await?;

    let games_val = res["response"]["games"].clone();
    if games_val.is_array() {
        let games: Vec<SteamGameInfo> = serde_json::from_value(games_val).unwrap_or_default();
        Ok(games)
    } else {
        Ok(Vec::new())
    }
}

pub async fn get_game_schema(
    http: &Client,
    app_id: &str,
    profile_key: Option<&str>,
    global_key: &str,
) -> Vec<SteamAchievementSchema> {
    let key = effective_key(profile_key, global_key);
    if key.is_empty() {
        return Vec::new();
    }

    let Ok(resp) = http
        .get("https://api.steampowered.com/ISteamUserStats/GetSchemaForGame/v2/")
        .query(&[("key", key), ("appid", app_id)])
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    else {
        return Vec::new();
    };

    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };

    let arr = json["game"]["availableGameStats"]["achievements"].clone();
    serde_json::from_value(arr).unwrap_or_default()
}

pub async fn get_player_achievements(
    http: &Client,
    steam_id: &str,
    app_id: &str,
    profile_key: Option<&str>,
    global_key: &str,
) -> Vec<SteamPlayerAchievement> {
    let key = effective_key(profile_key, global_key);
    if key.is_empty() {
        return Vec::new();
    }

    let Ok(resp) = http
        .get("https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v0001/")
        .query(&[("key", key), ("steamid", steam_id), ("appid", app_id)])
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    else {
        return Vec::new();
    };

    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };

    let arr = json["playerstats"]["achievements"].clone();
    serde_json::from_value(arr).unwrap_or_default()
}

pub async fn sync_profile_library(
    pool: &SqlitePool,
    http: &Client,
    profile_id: &str,
    custom_steam_id: Option<&str>,
    custom_api_key: Option<&str>,
    global_api_key: &str,
) -> AppResult<SteamSyncStats> {
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT COALESCE(steam_id, ''), COALESCE(steam_api_key, ''), COALESCE(family_steam_ids, '[]') FROM profiles WHERE id = ?",
    )
    .bind(profile_id)
    .fetch_optional(pool)
    .await?;

    let (prof_steam_id, prof_api_key, family_json) =
        row.ok_or_else(|| AppError::NotFound("Profile not found".into()))?;

    let steam_id = custom_steam_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(prof_steam_id.trim())
        .to_string();

    let api_key = custom_api_key
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| Some(prof_api_key.trim()).filter(|s| !s.is_empty()))
        .unwrap_or(global_api_key)
        .to_string();

    if steam_id.is_empty() {
        return Err(AppError::BadRequest(
            "Steam ID is not set for this profile. Please enter your SteamID in Settings.".into(),
        ));
    }
    if api_key.is_empty() {
        return Err(AppError::BadRequest(
            "Steam API Key is missing. Please set it in Settings or server configuration.".into(),
        ));
    }

    if let Some(csid) = custom_steam_id.map(str::trim).filter(|s| !s.is_empty()) {
        if csid != prof_steam_id {
            let now = Utc::now().to_rfc3339();
            let _ = sqlx::query("UPDATE profiles SET steam_id = ?, updated_at = ? WHERE id = ?")
                .bind(csid)
                .bind(&now)
                .bind(profile_id)
                .execute(pool)
                .await;
        }
    }

    let blacklisted_rows: Vec<(String,)> =
        sqlx::query_as("SELECT steam_app_id FROM steam_blacklist WHERE profile_id = ?")
            .bind(profile_id)
            .fetch_all(pool)
            .await?;
    let blacklisted_ids: HashSet<String> = blacklisted_rows.into_iter().map(|(s,)| s).collect();

    let games = get_owned_games(http, &steam_id, Some(&api_key), global_api_key).await?;
    tracing::info!("[SteamSync] Found {} games for Steam ID {}", games.len(), steam_id);

    let mut added = 0usize;
    let mut updated = 0usize;
    let mut skipped_blacklisted = 0usize;
    let mut family_shared = 0usize;
    let now = Utc::now().to_rfc3339();

    for g in &games {
        let app_id_str = g.appid.to_string();
        if blacklisted_ids.contains(&app_id_str) {
            skipped_blacklisted += 1;
            continue;
        }

        let cover_image = format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/library_600x900.jpg", g.appid);
        let banner_image = format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/header.jpg", g.appid);
        let hero_image = format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/library_hero.jpg", g.appid);
        let icon_image = if !g.img_icon_url.is_empty() {
            format!("https://media.steampowered.com/steamcommunity/public/images/apps/{}/{}.jpg", g.appid, g.img_icon_url)
        } else {
            format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/logo.png", g.appid)
        };

        let last_played = g
            .rtime_last_played
            .filter(|&t| t > 0)
            .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default();

        let existing: Option<(String,)> = sqlx::query_as(
            "SELECT id FROM games WHERE profile_id = ? AND external_id = ?",
        )
        .bind(profile_id)
        .bind(&app_id_str)
        .fetch_optional(pool)
        .await?;

        let game_id = if let Some((eid,)) = existing {
            sqlx::query(
                r#"UPDATE games SET
                    title = ?,
                    playtime_minutes = ?,
                    is_family_shared = 0,
                    family_owner = '',
                    last_played_at = COALESCE(NULLIF(?, ''), last_played_at),
                    cover_image = COALESCE(NULLIF(cover_image, ''), ?),
                    banner_image = COALESCE(NULLIF(banner_image, ''), ?),
                    hero_image = COALESCE(NULLIF(hero_image, ''), ?),
                    icon_image = COALESCE(NULLIF(icon_image, ''), ?),
                    updated_at = ?
                WHERE id = ?"#,
            )
            .bind(&g.name)
            .bind(g.playtime_forever)
            .bind(&last_played)
            .bind(&cover_image)
            .bind(&banner_image)
            .bind(&hero_image)
            .bind(&icon_image)
            .bind(&now)
            .bind(&eid)
            .execute(pool)
            .await?;
            updated += 1;
            eid
        } else {
            let new_id = Uuid::new_v4().to_string();
            sqlx::query(
                r#"INSERT INTO games (
                    id, profile_id, title, platform, external_id, cover_image, banner_image, hero_image, icon_image,
                    status, is_custom, is_family_shared, family_owner, playtime_minutes,
                    total_achievements, unlocked_achievements, last_played_at, created_at, updated_at
                ) VALUES (?, ?, ?, 'steam', ?, ?, ?, ?, ?, 'unplayed', 0, 0, '', ?, 0, 0, ?, ?, ?)"#,
            )
            .bind(&new_id)
            .bind(profile_id)
            .bind(&g.name)
            .bind(&app_id_str)
            .bind(&cover_image)
            .bind(&banner_image)
            .bind(&hero_image)
            .bind(&icon_image)
            .bind(g.playtime_forever)
            .bind(&last_played)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await?;
            added += 1;
            new_id
        };

        let _ = sync_achievements_for_game(pool, http, profile_id, &game_id, &steam_id, &app_id_str, &api_key).await;
    }

    // Sync Steam Family Shared accounts
    let family_accounts: Vec<FamilyAccount> = serde_json::from_str(&family_json).unwrap_or_default();
    for fam in family_accounts {
        if fam.steam_id.trim().is_empty() || fam.steam_id.trim() == steam_id {
            continue;
        }
        let Ok(fam_games) = get_owned_games(http, fam.steam_id.trim(), Some(&api_key), global_api_key).await else {
            continue;
        };
        let owner_name = if fam.name.trim().is_empty() {
            "Family Member".to_string()
        } else {
            fam.name.trim().to_string()
        };

        for fg in fam_games {
            let app_id_str = fg.appid.to_string();
            if blacklisted_ids.contains(&app_id_str) {
                continue;
            }

            let existing: Option<(String, i64)> = sqlx::query_as(
                "SELECT id, COALESCE(is_family_shared, 0) FROM games WHERE profile_id = ? AND external_id = ?",
            )
            .bind(profile_id)
            .bind(&app_id_str)
            .fetch_optional(pool)
            .await?;

            if let Some((_, 0)) = existing {
                continue; // directly owned by user
            }

            let f_cover = format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/library_600x900.jpg", fg.appid);
            let f_banner = format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/header.jpg", fg.appid);
            let f_hero = format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/library_hero.jpg", fg.appid);
            let f_icon = if !fg.img_icon_url.is_empty() {
                format!("https://media.steampowered.com/steamcommunity/public/images/apps/{}/{}.jpg", fg.appid, fg.img_icon_url)
            } else {
                format!("https://cdn.akamai.steamstatic.com/steam/apps/{}/logo.png", fg.appid)
            };

            let f_game_id = if let Some((eid, _)) = existing {
                let _ = sqlx::query(
                    "UPDATE games SET title = ?, is_family_shared = 1, family_owner = ?, updated_at = ? WHERE id = ?",
                )
                .bind(&fg.name)
                .bind(&owner_name)
                .bind(&now)
                .bind(&eid)
                .execute(pool)
                .await;
                eid
            } else {
                let new_id = Uuid::new_v4().to_string();
                let _ = sqlx::query(
                    r#"INSERT INTO games (
                        id, profile_id, title, platform, external_id, cover_image, banner_image, hero_image, icon_image,
                        status, is_custom, is_family_shared, family_owner, playtime_minutes,
                        total_achievements, unlocked_achievements, created_at, updated_at
                    ) VALUES (?, ?, ?, 'steam', ?, ?, ?, ?, ?, 'unplayed', 0, 1, ?, 0, 0, 0, ?, ?)"#,
                )
                .bind(&new_id)
                .bind(profile_id)
                .bind(&fg.name)
                .bind(&app_id_str)
                .bind(&f_cover)
                .bind(&f_banner)
                .bind(&f_hero)
                .bind(&f_icon)
                .bind(&owner_name)
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await;
                added += 1;
                family_shared += 1;
                new_id
            };

            let _ = sync_achievements_for_game(pool, http, profile_id, &f_game_id, &steam_id, &app_id_str, &api_key).await;
        }
    }

    Ok(SteamSyncStats {
        total_found: games.len(),
        added,
        updated,
        skipped_blacklisted,
        family_shared,
    })
}

pub async fn sync_achievements_for_game(
    pool: &SqlitePool,
    http: &Client,
    profile_id: &str,
    game_id: &str,
    steam_id: &str,
    app_id: &str,
    api_key: &str,
) -> AppResult<()> {
    let (schema_list, player_achs) = tokio::join!(
        get_game_schema(http, app_id, Some(api_key), api_key),
        get_player_achievements(http, steam_id, app_id, Some(api_key), api_key)
    );

    if schema_list.is_empty() {
        return Ok(());
    }

    let player_map: HashMap<String, SteamPlayerAchievement> = player_achs
        .into_iter()
        .map(|pa| (pa.apiname.clone(), pa))
        .collect();

    let now = Utc::now().to_rfc3339();
    for s in &schema_list {
        let pa = player_map.get(&s.name);
        let is_unlocked: i64 = if pa.map(|p| p.achieved == 1).unwrap_or(false) { 1 } else { 0 };
        let unlocked_at = pa
            .filter(|p| p.unlocktime > 0)
            .and_then(|p| DateTime::<Utc>::from_timestamp(p.unlocktime, 0))
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default();

        // Deterministic MD5 ID identical to v0.x Node server
        let ach_id = format!("{:x}", md5::compute(format!("{game_id}:{}", s.name)));
        let display_name = if s.display_name.is_empty() { &s.name } else { &s.display_name };
        let icon_locked = if s.icongray.is_empty() { &s.icon } else { &s.icongray };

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
        .bind(&s.name)
        .bind(display_name)
        .bind(&s.description)
        .bind(&s.icon)
        .bind(icon_locked)
        .bind(is_unlocked)
        .bind(&unlocked_at)
        .bind(if is_unlocked == 1 { 100.0 } else { 0.0 })
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;
    }

    update_game_achievement_stats(pool, game_id, profile_id).await?;
    Ok(())
}
