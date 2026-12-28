use chrono::Utc;
use omni_shared::badges::default_avatar_uri;
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    SqlitePool,
};
use std::path::Path;
use std::str::FromStr;

pub async fn init_pool(db_path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let url = format!("sqlite://{}", db_path.display());
    let opts = SqliteConnectOptions::from_str(&url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_secs(10));

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(opts)
        .await?;

    init_schema(&pool).await?;
    Ok(pool)
}

async fn init_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let statements = [
        r#"CREATE TABLE IF NOT EXISTS profiles (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            avatar TEXT NOT NULL,
            pin_hash TEXT NOT NULL,
            theme TEXT DEFAULT 'dark',
            accent_color TEXT DEFAULT '#6366f1',
            language TEXT DEFAULT 'en',
            steam_id TEXT DEFAULT '',
            steam_api_key TEXT DEFAULT '',
            retro_username TEXT DEFAULT '',
            retro_api_key TEXT DEFAULT '',
            family_steam_ids TEXT DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )"#,
        r#"CREATE TABLE IF NOT EXISTS games (
            id TEXT PRIMARY KEY,
            profile_id TEXT NOT NULL,
            title TEXT NOT NULL,
            platform TEXT NOT NULL,
            external_id TEXT DEFAULT '',
            cover_image TEXT DEFAULT '',
            banner_image TEXT DEFAULT '',
            hero_image TEXT DEFAULT '',
            icon_image TEXT DEFAULT '',
            status TEXT DEFAULT 'unplayed',
            is_custom INTEGER DEFAULT 0,
            is_family_shared INTEGER DEFAULT 0,
            family_owner TEXT DEFAULT '',
            playtime_minutes INTEGER DEFAULT 0,
            total_achievements INTEGER DEFAULT 0,
            unlocked_achievements INTEGER DEFAULT 0,
            user_rating REAL DEFAULT 0,
            notes TEXT DEFAULT '',
            last_played_at TEXT DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
        )"#,
        r#"CREATE TABLE IF NOT EXISTS achievements (
            id TEXT PRIMARY KEY,
            game_id TEXT NOT NULL,
            profile_id TEXT NOT NULL,
            api_name TEXT NOT NULL,
            display_name TEXT NOT NULL,
            description TEXT DEFAULT '',
            display_name_es TEXT DEFAULT '',
            description_es TEXT DEFAULT '',
            icon_unlocked TEXT DEFAULT '',
            icon_locked TEXT DEFAULT '',
            is_unlocked INTEGER DEFAULT 0,
            unlocked_at TEXT DEFAULT '',
            progress_current REAL DEFAULT 0,
            progress_max REAL DEFAULT 100,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE,
            FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
        )"#,
        r#"CREATE TABLE IF NOT EXISTS steam_blacklist (
            id TEXT PRIMARY KEY,
            profile_id TEXT NOT NULL,
            steam_app_id TEXT NOT NULL,
            title TEXT NOT NULL,
            reason TEXT DEFAULT 'User removed free/bloat game',
            created_at TEXT NOT NULL,
            FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE,
            UNIQUE(profile_id, steam_app_id)
        )"#,
        r#"CREATE TABLE IF NOT EXISTS decky_links (
            id TEXT PRIMARY KEY,
            profile_id TEXT NOT NULL,
            steam_shortcut_id TEXT NOT NULL,
            game_id TEXT NOT NULL,
            shortcut_name TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE,
            FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
        )"#,
        r#"CREATE TABLE IF NOT EXISTS custom_platforms (
            id TEXT PRIMARY KEY,
            profile_id TEXT NOT NULL,
            name TEXT NOT NULL,
            color TEXT NOT NULL,
            sort_order INTEGER DEFAULT 0,
            created_at TEXT NOT NULL,
            FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
        )"#,
        "CREATE INDEX IF NOT EXISTS idx_games_profile ON games(profile_id)",
        "CREATE INDEX IF NOT EXISTS idx_games_platform ON games(platform)",
        "CREATE INDEX IF NOT EXISTS idx_games_status ON games(status)",
        "CREATE INDEX IF NOT EXISTS idx_achievements_game ON achievements(game_id)",
        "CREATE INDEX IF NOT EXISTS idx_achievements_profile ON achievements(profile_id)",
        "CREATE INDEX IF NOT EXISTS idx_blacklist_profile_app ON steam_blacklist(profile_id, steam_app_id)",
        "CREATE INDEX IF NOT EXISTS idx_decky_links_shortcut ON decky_links(steam_shortcut_id)",
        "CREATE INDEX IF NOT EXISTS idx_custom_platforms_profile ON custom_platforms(profile_id)",
    ];

    for sql in statements {
        sqlx::query(sql).execute(pool).await?;
    }

    // Idempotent migrations for older v0.x SQLite databases
    let migrations = [
        "ALTER TABLE profiles ADD COLUMN retro_username TEXT DEFAULT ''",
        "ALTER TABLE profiles ADD COLUMN retro_api_key TEXT DEFAULT ''",
        "ALTER TABLE profiles ADD COLUMN family_steam_ids TEXT DEFAULT '[]'",
        "ALTER TABLE profiles ADD COLUMN language TEXT DEFAULT 'en'",
        "ALTER TABLE games ADD COLUMN is_family_shared INTEGER DEFAULT 0",
        "ALTER TABLE games ADD COLUMN family_owner TEXT DEFAULT ''",
        "ALTER TABLE achievements ADD COLUMN display_name_es TEXT DEFAULT ''",
        "ALTER TABLE achievements ADD COLUMN description_es TEXT DEFAULT ''",
    ];
    for sql in migrations {
        let _ = sqlx::query(sql).execute(pool).await;
    }

    // Replace legacy Unsplash avatars with neutral minimalist avatar
    let default_avatar = default_avatar_uri();
    let _ = sqlx::query("UPDATE profiles SET avatar = ? WHERE avatar LIKE '%unsplash.com%'")
        .bind(&default_avatar)
        .execute(pool)
        .await;

    // Seed default profile if empty
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM profiles")
        .fetch_one(pool)
        .await?;

    if count == 0 {
        let pin_hash = bcrypt::hash("000000", 10)
            .map_err(|e| sqlx::Error::Protocol(format!("bcrypt failed: {e}")))?;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            r#"INSERT INTO profiles (
                id, name, avatar, pin_hash, theme, accent_color, language,
                steam_id, steam_api_key, retro_username, retro_api_key, family_steam_ids,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, 'dark', '#6366f1', 'en', '', '', '', '', '[]', ?, ?)"#,
        )
        .bind("default-profile")
        .bind("Player One")
        .bind(&default_avatar)
        .bind(&pin_hash)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        tracing::info!("Created default profile \"Player One\" (PIN: 000000)");
    }

    Ok(())
}

/// Recalculate total/unlocked counts and auto-100% status for a game.
pub async fn update_game_achievement_stats(
    pool: &SqlitePool,
    game_id: &str,
    profile_id: &str,
) -> Result<(i64, i64, String), sqlx::Error> {
    let (total, unlocked): (i64, i64) = sqlx::query_as(
        r#"SELECT
            COUNT(*),
            COALESCE(SUM(CASE WHEN is_unlocked = 1 THEN 1 ELSE 0 END), 0)
        FROM achievements
        WHERE game_id = ? AND profile_id = ?"#,
    )
    .bind(game_id)
    .bind(profile_id)
    .fetch_one(pool)
    .await?;

    let current: Option<(String, i64)> = sqlx::query_as(
        "SELECT COALESCE(status, 'unplayed'), COALESCE(playtime_minutes, 0) FROM games WHERE id = ? AND profile_id = ?",
    )
    .bind(game_id)
    .bind(profile_id)
    .fetch_optional(pool)
    .await?;

    let (current_status, playtime) = current.unwrap_or_else(|| ("unplayed".to_string(), 0));
    let new_status = if total > 0 && unlocked == total {
        "completed_100".to_string()
    } else if current_status == "completed_100" && unlocked < total {
        "playing".to_string()
    } else if (unlocked > 0 || playtime > 0) && current_status == "unplayed" {
        "playing".to_string()
    } else {
        current_status
    };

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE games SET total_achievements = ?, unlocked_achievements = ?, status = ?, updated_at = ? WHERE id = ? AND profile_id = ?",
    )
    .bind(total)
    .bind(unlocked)
    .bind(&new_status)
    .bind(&now)
    .bind(game_id)
    .bind(profile_id)
    .execute(pool)
    .await?;

    Ok((total, unlocked, new_status))
}
