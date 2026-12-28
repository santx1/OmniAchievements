use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StoredConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub master_password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steam_api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steam_grid_db_api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jwt_secret: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub port: u16,
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub config_file: PathBuf,
    pub master_password: String,
    pub steam_api_key: String,
    pub steam_griddb_api_key: String,
    pub gemini_api_key: String,
    pub jwt_secret: String,
    pub is_production: bool,
    stored: StoredConfig,
}

pub struct AppConfig {
    inner: RwLock<RuntimeConfig>,
}

impl AppConfig {
    pub fn load() -> Self {
        let _ = dotenvy::dotenv();
        if Path::new("../.env").exists() {
            let _ = dotenvy::from_path("../.env");
        }

        let data_dir = std::env::var("DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join("data"));

        if let Err(e) = fs::create_dir_all(&data_dir) {
            tracing::warn!("Could not create data dir {}: {e}", data_dir.display());
        }

        let config_file = data_dir.join("config.json");
        let mut stored = if config_file.exists() {
            fs::read_to_string(&config_file)
                .ok()
                .and_then(|raw| serde_json::from_str::<StoredConfig>(&raw).ok())
                .unwrap_or_default()
        } else {
            StoredConfig::default()
        };

        let env_master = std::env::var("MASTER_PASSWORD").ok().filter(|s| !s.is_empty());
        if let Some(ref mp) = env_master {
            stored.master_password = Some(mp.clone());
            let _ = write_config_file(&config_file, &stored);
        } else if stored.master_password.as_deref().unwrap_or("").is_empty() {
            stored.master_password = Some("changeme123".to_string());
            let _ = write_config_file(&config_file, &stored);
        }

        let port = std::env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(3001);

        let master_password = env_master
            .or_else(|| stored.master_password.clone())
            .unwrap_or_else(|| "changeme123".to_string());

        let steam_api_key = std::env::var("STEAM_API_KEY")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| stored.steam_api_key.clone())
            .unwrap_or_default();

        let steam_griddb_api_key = std::env::var("STEAMGRIDDB_API_KEY")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| stored.steam_grid_db_api_key.clone())
            .unwrap_or_default();

        let gemini_api_key = std::env::var("GEMINI_API_KEY")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| stored.gemini_api_key.clone())
            .unwrap_or_default();

        let jwt_secret = std::env::var("JWT_SECRET")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| stored.jwt_secret.clone())
            .unwrap_or_else(|| "omni_achievements_secure_jwt_secret_9948271".to_string());

        let is_production = std::env::var("NODE_ENV").as_deref() == Ok("production")
            || std::env::var("RUST_ENV").as_deref() == Ok("production");

        let db_path = data_dir.join("omniachievements.sqlite");

        Self {
            inner: RwLock::new(RuntimeConfig {
                port,
                data_dir,
                db_path,
                config_file,
                master_password,
                steam_api_key,
                steam_griddb_api_key,
                gemini_api_key,
                jwt_secret,
                is_production,
                stored,
            }),
        }
    }

    pub fn snapshot(&self) -> RuntimeConfig {
        self.inner.read().expect("config lock poisoned").clone()
    }

    pub fn update(
        &self,
        master_password: Option<String>,
        steam_api_key: Option<String>,
        steam_griddb_api_key: Option<String>,
        gemini_api_key: Option<String>,
    ) -> Result<(), String> {
        let mut cfg = self.inner.write().expect("config lock poisoned");

        if let Some(mp) = master_password {
            cfg.master_password = mp.clone();
            cfg.stored.master_password = Some(mp);
        }
        if let Some(k) = steam_api_key {
            cfg.steam_api_key = k.clone();
            cfg.stored.steam_api_key = Some(k);
        }
        if let Some(k) = steam_griddb_api_key {
            cfg.steam_griddb_api_key = k.clone();
            cfg.stored.steam_grid_db_api_key = Some(k);
        }
        if let Some(k) = gemini_api_key {
            cfg.gemini_api_key = k.clone();
            cfg.stored.gemini_api_key = Some(k);
        }

        write_config_file(&cfg.config_file, &cfg.stored).map_err(|e| e.to_string())
    }
}

fn write_config_file(path: &Path, stored: &StoredConfig) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(stored).unwrap_or_else(|_| "{}".to_string());
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn mask_key(key: &str) -> String {
    if key.len() <= 8 {
        if key.is_empty() {
            String::new()
        } else {
            "****".to_string()
        }
    } else {
        format!("{}...{}", &key[..4], &key[key.len() - 4..])
    }
}
