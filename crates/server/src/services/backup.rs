use crate::error::{AppError, AppResult};
use chrono::Utc;
use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Create an atomic, WAL-safe daily SQLite snapshot using `VACUUM INTO`.
pub async fn create_database_snapshot(pool: &SqlitePool, data_dir: &Path) -> AppResult<String> {
    let backup_dir = data_dir.join("backups");
    fs::create_dir_all(&backup_dir)
        .map_err(|e| AppError::Internal(format!("Failed to create backup dir: {e}")))?;

    let today = Utc::now().format("%Y-%m-%d").to_string();
    let final_path = backup_dir.join(format!("omniachievements-{today}.sqlite"));
    let temp_path = backup_dir.join(format!(".omniachievements-{today}.tmp.sqlite"));

    if temp_path.exists() {
        let _ = fs::remove_file(&temp_path);
    }

    let escaped = temp_path.to_string_lossy().replace('\'', "''");
    sqlx::query(&format!("VACUUM INTO '{escaped}'"))
        .execute(pool)
        .await?;

    fs::rename(&temp_path, &final_path)
        .map_err(|e| AppError::Internal(format!("Failed finalizing backup snapshot: {e}")))?;

    tracing::info!("[BackupService] Daily SQLite snapshot saved: {}", final_path.display());
    clean_old_backups(&backup_dir, 30);

    Ok(final_path.to_string_lossy().into_owned())
}

fn clean_old_backups(backup_dir: &Path, max_days: u64) {
    let max_age = Duration::from_secs(max_days * 24 * 60 * 60);
    let now = SystemTime::now();
    let Ok(entries) = fs::read_dir(backup_dir) else { return };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("sqlite") {
            if let Ok(meta) = entry.metadata() {
                if let Ok(modified) = meta.modified() {
                    if let Ok(age) = now.duration_since(modified) {
                        if age > max_age {
                            let _ = fs::remove_file(&path);
                        }
                    }
                }
            }
        }
    }
}

pub async fn export_full_backup(pool: &SqlitePool) -> AppResult<Value> {
    let profiles: Vec<Value> = sqlx::query(
        "SELECT id, name, avatar, theme, accent_color, COALESCE(language,'en') as language, COALESCE(steam_id,'') as steam_id, COALESCE(retro_username,'') as retro_username, COALESCE(family_steam_ids,'[]') as family_steam_ids, created_at, updated_at FROM profiles",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "id": r.get::<String, _>("id"),
            "name": r.get::<String, _>("name"),
            "avatar": r.get::<String, _>("avatar"),
            "theme": r.get::<String, _>("theme"),
            "accent_color": r.get::<String, _>("accent_color"),
            "language": r.get::<String, _>("language"),
            "steam_id": r.get::<String, _>("steam_id"),
            "retro_username": r.get::<String, _>("retro_username"),
            "family_steam_ids": r.get::<String, _>("family_steam_ids"),
            "created_at": r.get::<String, _>("created_at"),
            "updated_at": r.get::<String, _>("updated_at"),
        })
    })
    .collect();

    let games: Vec<Value> = sqlx::query(
        r#"SELECT id, profile_id, title, platform, COALESCE(external_id,'') as external_id,
           COALESCE(cover_image,'') as cover_image, COALESCE(banner_image,'') as banner_image,
           COALESCE(hero_image,'') as hero_image, COALESCE(icon_image,'') as icon_image,
           COALESCE(status,'unplayed') as status, COALESCE(is_custom,0) as is_custom,
           COALESCE(is_family_shared,0) as is_family_shared, COALESCE(family_owner,'') as family_owner,
           COALESCE(playtime_minutes,0) as playtime_minutes, COALESCE(total_achievements,0) as total_achievements,
           COALESCE(unlocked_achievements,0) as unlocked_achievements, COALESCE(user_rating,0.0) as user_rating,
           COALESCE(notes,'') as notes, COALESCE(last_played_at,'') as last_played_at, created_at, updated_at
        FROM games"#,
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "id": r.get::<String, _>("id"),
            "profile_id": r.get::<String, _>("profile_id"),
            "title": r.get::<String, _>("title"),
            "platform": r.get::<String, _>("platform"),
            "external_id": r.get::<String, _>("external_id"),
            "cover_image": r.get::<String, _>("cover_image"),
            "banner_image": r.get::<String, _>("banner_image"),
            "hero_image": r.get::<String, _>("hero_image"),
            "icon_image": r.get::<String, _>("icon_image"),
            "status": r.get::<String, _>("status"),
            "is_custom": r.get::<i64, _>("is_custom"),
            "is_family_shared": r.get::<i64, _>("is_family_shared"),
            "family_owner": r.get::<String, _>("family_owner"),
            "playtime_minutes": r.get::<i64, _>("playtime_minutes"),
            "total_achievements": r.get::<i64, _>("total_achievements"),
            "unlocked_achievements": r.get::<i64, _>("unlocked_achievements"),
            "user_rating": r.get::<f64, _>("user_rating"),
            "notes": r.get::<String, _>("notes"),
            "last_played_at": r.get::<String, _>("last_played_at"),
            "created_at": r.get::<String, _>("created_at"),
            "updated_at": r.get::<String, _>("updated_at"),
        })
    })
    .collect();

    let achievements: Vec<Value> = sqlx::query(
        r#"SELECT id, game_id, profile_id, api_name, display_name, COALESCE(description,'') as description,
           COALESCE(display_name_es,'') as display_name_es, COALESCE(description_es,'') as description_es,
           COALESCE(icon_unlocked,'') as icon_unlocked, COALESCE(icon_locked,'') as icon_locked,
           COALESCE(is_unlocked,0) as is_unlocked, COALESCE(unlocked_at,'') as unlocked_at,
           COALESCE(progress_current,0.0) as progress_current, COALESCE(progress_max,100.0) as progress_max,
           created_at, updated_at
        FROM achievements"#,
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "id": r.get::<String, _>("id"),
            "game_id": r.get::<String, _>("game_id"),
            "profile_id": r.get::<String, _>("profile_id"),
            "api_name": r.get::<String, _>("api_name"),
            "display_name": r.get::<String, _>("display_name"),
            "description": r.get::<String, _>("description"),
            "display_name_es": r.get::<String, _>("display_name_es"),
            "description_es": r.get::<String, _>("description_es"),
            "icon_unlocked": r.get::<String, _>("icon_unlocked"),
            "icon_locked": r.get::<String, _>("icon_locked"),
            "is_unlocked": r.get::<i64, _>("is_unlocked"),
            "unlocked_at": r.get::<String, _>("unlocked_at"),
            "progress_current": r.get::<f64, _>("progress_current"),
            "progress_max": r.get::<f64, _>("progress_max"),
            "created_at": r.get::<String, _>("created_at"),
            "updated_at": r.get::<String, _>("updated_at"),
        })
    })
    .collect();

    let blacklist: Vec<Value> = sqlx::query(
        "SELECT id, profile_id, steam_app_id, title, COALESCE(reason,'') as reason, created_at FROM steam_blacklist",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "id": r.get::<String, _>("id"),
            "profile_id": r.get::<String, _>("profile_id"),
            "steam_app_id": r.get::<String, _>("steam_app_id"),
            "title": r.get::<String, _>("title"),
            "reason": r.get::<String, _>("reason"),
            "created_at": r.get::<String, _>("created_at"),
        })
    })
    .collect();

    let decky_links: Vec<Value> = sqlx::query(
        "SELECT id, profile_id, steam_shortcut_id, game_id, shortcut_name, created_at FROM decky_links",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "id": r.get::<String, _>("id"),
            "profile_id": r.get::<String, _>("profile_id"),
            "steam_shortcut_id": r.get::<String, _>("steam_shortcut_id"),
            "game_id": r.get::<String, _>("game_id"),
            "shortcut_name": r.get::<String, _>("shortcut_name"),
            "created_at": r.get::<String, _>("created_at"),
        })
    })
    .collect();

    Ok(json!({
        "version": omni_shared::APP_VERSION,
        "exportedAt": Utc::now().to_rfc3339(),
        "profiles": profiles,
        "games": games,
        "achievements": achievements,
        "blacklist": blacklist,
        "deckyLinks": decky_links,
    }))
}

pub async fn import_full_backup(pool: &SqlitePool, data: &Value) -> AppResult<()> {
    let profiles = data["profiles"]
        .as_array()
        .ok_or_else(|| AppError::BadRequest("Invalid backup file format: missing profiles array".into()))?;
    let games = data["games"]
        .as_array()
        .ok_or_else(|| AppError::BadRequest("Invalid backup file format: missing games array".into()))?;

    let now = Utc::now().to_rfc3339();
    let default_pin_hash = bcrypt::hash("000000", 10).unwrap_or_default();
    let mut tx = pool.begin().await?;

    for p in profiles {
        let Some(id) = p["id"].as_str() else { continue };
        sqlx::query(
            r#"INSERT INTO profiles (
                id, name, avatar, pin_hash, theme, accent_color, language, steam_id, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                avatar = excluded.avatar,
                theme = excluded.theme,
                accent_color = excluded.accent_color,
                language = excluded.language,
                steam_id = excluded.steam_id,
                updated_at = excluded.updated_at"#,
        )
        .bind(id)
        .bind(p["name"].as_str().unwrap_or("Player"))
        .bind(p["avatar"].as_str().unwrap_or(""))
        .bind(p["pin_hash"].as_str().filter(|s| !s.is_empty()).unwrap_or(&default_pin_hash))
        .bind(p["theme"].as_str().unwrap_or("dark"))
        .bind(p["accent_color"].as_str().unwrap_or("#6366f1"))
        .bind(p["language"].as_str().unwrap_or("en"))
        .bind(p["steam_id"].as_str().unwrap_or(""))
        .bind(p["created_at"].as_str().unwrap_or(&now))
        .bind(p["updated_at"].as_str().unwrap_or(&now))
        .execute(&mut *tx)
        .await?;
    }

    for g in games {
        let (Some(id), Some(pid)) = (g["id"].as_str(), g["profile_id"].as_str()) else { continue };
        sqlx::query(
            r#"INSERT INTO games (
                id, profile_id, title, platform, external_id, cover_image, banner_image, hero_image, icon_image,
                status, is_custom, is_family_shared, family_owner, playtime_minutes,
                total_achievements, unlocked_achievements, user_rating, notes, last_played_at, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                platform = excluded.platform,
                cover_image = excluded.cover_image,
                hero_image = excluded.hero_image,
                status = excluded.status,
                playtime_minutes = excluded.playtime_minutes,
                total_achievements = excluded.total_achievements,
                unlocked_achievements = excluded.unlocked_achievements,
                user_rating = excluded.user_rating,
                notes = excluded.notes,
                updated_at = excluded.updated_at"#,
        )
        .bind(id)
        .bind(pid)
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
        .execute(&mut *tx)
        .await?;
    }

    if let Some(achs) = data["achievements"].as_array() {
        for a in achs {
            let (Some(id), Some(gid), Some(pid)) =
                (a["id"].as_str(), a["game_id"].as_str(), a["profile_id"].as_str())
            else {
                continue;
            };
            sqlx::query(
                r#"INSERT INTO achievements (
                    id, game_id, profile_id, api_name, display_name, description,
                    display_name_es, description_es, icon_unlocked, icon_locked,
                    is_unlocked, unlocked_at, progress_current, progress_max, created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                ON CONFLICT(id) DO UPDATE SET
                    is_unlocked = excluded.is_unlocked,
                    unlocked_at = excluded.unlocked_at,
                    updated_at = excluded.updated_at"#,
            )
            .bind(id)
            .bind(gid)
            .bind(pid)
            .bind(a["api_name"].as_str().unwrap_or("ach"))
            .bind(a["display_name"].as_str().unwrap_or("Achievement"))
            .bind(a["description"].as_str().unwrap_or(""))
            .bind(a["display_name_es"].as_str().unwrap_or(""))
            .bind(a["description_es"].as_str().unwrap_or(""))
            .bind(a["icon_unlocked"].as_str().unwrap_or(""))
            .bind(a["icon_locked"].as_str().unwrap_or(""))
            .bind(a["is_unlocked"].as_i64().unwrap_or(0))
            .bind(a["unlocked_at"].as_str().unwrap_or(""))
            .bind(a["progress_current"].as_f64().unwrap_or(0.0))
            .bind(a["progress_max"].as_f64().unwrap_or(100.0))
            .bind(a["created_at"].as_str().unwrap_or(&now))
            .bind(a["updated_at"].as_str().unwrap_or(&now))
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(bl) = data["blacklist"].as_array() {
        for b in bl {
            let (Some(id), Some(pid), Some(app_id)) =
                (b["id"].as_str(), b["profile_id"].as_str(), b["steam_app_id"].as_str())
            else {
                continue;
            };
            let _ = sqlx::query(
                r#"INSERT OR IGNORE INTO steam_blacklist (id, profile_id, steam_app_id, title, reason, created_at)
                   VALUES (?, ?, ?, ?, ?, ?)"#,
            )
            .bind(id)
            .bind(pid)
            .bind(app_id)
            .bind(b["title"].as_str().unwrap_or(""))
            .bind(b["reason"].as_str().unwrap_or(""))
            .bind(b["created_at"].as_str().unwrap_or(&now))
            .execute(&mut *tx)
            .await;
        }
    }

    tx.commit().await?;
    Ok(())
}
