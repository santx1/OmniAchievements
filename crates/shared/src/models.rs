use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccentPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
    pub hover: &'static str,
}

pub const ACCENT_PRESETS: &[AccentPreset] = &[
    AccentPreset { id: "indigo", name: "Indigo", color: "#6366f1", hover: "#4f46e5" },
    AccentPreset { id: "cyan", name: "Cyan", color: "#06b6d4", hover: "#0891b2" },
    AccentPreset { id: "emerald", name: "Emerald", color: "#10b981", hover: "#059669" },
    AccentPreset { id: "amber", name: "Amber", color: "#f59e0b", hover: "#d97706" },
    AccentPreset { id: "crimson", name: "Crimson", color: "#ef4444", hover: "#dc2626" },
    AccentPreset { id: "violet", name: "Violet", color: "#8b5cf6", hover: "#7c3aed" },
    AccentPreset { id: "rose", name: "Rose", color: "#f43f5e", hover: "#e11d48" },
];

pub fn accent_hover_for(color: &str) -> &'static str {
    ACCENT_PRESETS
        .iter()
        .find(|p| p.color.eq_ignore_ascii_case(color))
        .map(|p| p.hover)
        .unwrap_or("#4f46e5")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FamilyAccount {
    pub name: String,
    #[serde(rename = "steamId")]
    pub steam_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub avatar: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default)]
    pub steam_id: String,
    #[serde(default)]
    pub retro_username: String,
    #[serde(default)]
    pub family_steam_ids: String,
    #[serde(rename = "hasCustomApiKey", default)]
    pub has_custom_api_key: Option<bool>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

fn default_theme() -> String {
    "dark".to_string()
}
fn default_accent() -> String {
    "#6366f1".to_string()
}
fn default_lang() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Game {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub platform: String,
    #[serde(default)]
    pub external_id: String,
    #[serde(default)]
    pub cover_image: String,
    #[serde(default)]
    pub banner_image: String,
    #[serde(default)]
    pub hero_image: String,
    #[serde(default)]
    pub icon_image: String,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub is_custom: i64,
    #[serde(default)]
    pub is_family_shared: i64,
    #[serde(default)]
    pub family_owner: String,
    #[serde(default)]
    pub playtime_minutes: i64,
    #[serde(default)]
    pub total_achievements: i64,
    #[serde(default)]
    pub unlocked_achievements: i64,
    #[serde(default)]
    pub user_rating: f64,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub last_played_at: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

fn default_status() -> String {
    "unplayed".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Achievement {
    pub id: String,
    pub game_id: String,
    pub profile_id: String,
    pub api_name: String,
    pub display_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub display_name_es: String,
    #[serde(default)]
    pub description_es: String,
    #[serde(default)]
    pub icon_unlocked: String,
    #[serde(default)]
    pub icon_locked: String,
    #[serde(default)]
    pub is_unlocked: i64,
    #[serde(default)]
    pub unlocked_at: String,
    #[serde(default)]
    pub progress_current: f64,
    #[serde(default = "default_progress_max")]
    pub progress_max: f64,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

fn default_progress_max() -> f64 {
    100.0
}

impl Achievement {
    pub fn localized_name(&self, lang: &str) -> &str {
        if lang == "es" && !self.display_name_es.trim().is_empty() {
            &self.display_name_es
        } else {
            &self.display_name
        }
    }

    pub fn localized_description(&self, lang: &str) -> &str {
        if lang == "es" && !self.description_es.trim().is_empty() {
            &self.description_es
        } else {
            &self.description
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CustomPlatform {
    pub id: String,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BlacklistItem {
    pub id: String,
    pub steam_app_id: String,
    pub title: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct StatsSummary {
    #[serde(rename = "totalGames")]
    pub total_games: i64,
    pub unplayed: i64,
    pub playing: i64,
    pub finished: i64,
    #[serde(rename = "completed100")]
    pub completed_100: i64,
    #[serde(rename = "totalPlaytimeHours")]
    pub total_playtime_hours: f64,
    #[serde(rename = "totalAvailableAchievements")]
    pub total_available_achievements: i64,
    #[serde(rename = "totalUnlockedAchievements")]
    pub total_unlocked_achievements: i64,
    #[serde(rename = "completionPercentage")]
    pub completion_percentage: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PlatformStat {
    pub platform: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct HallOfFameGame {
    pub id: String,
    pub title: String,
    pub platform: String,
    #[serde(default)]
    pub cover_image: String,
    #[serde(default)]
    pub hero_image: String,
    #[serde(default)]
    pub total_achievements: i64,
    #[serde(default)]
    pub unlocked_achievements: i64,
    #[serde(default)]
    pub playtime_minutes: i64,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct RecentAchievement {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub display_name_es: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub description_es: String,
    #[serde(default)]
    pub icon_unlocked: String,
    #[serde(default)]
    pub unlocked_at: String,
    pub game_id: String,
    pub game_title: String,
    pub platform: String,
    #[serde(default)]
    pub cover_image: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct StatsData {
    pub summary: StatsSummary,
    pub platforms: Vec<PlatformStat>,
    #[serde(rename = "hallOfFame")]
    pub hall_of_fame: Vec<HallOfFameGame>,
    #[serde(rename = "recentAchievements")]
    pub recent_achievements: Vec<RecentAchievement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SystemSettings {
    #[serde(rename = "hasSteamApiKey")]
    pub has_steam_api_key: bool,
    #[serde(rename = "steamApiKeyMasked")]
    pub steam_api_key_masked: String,
    #[serde(rename = "hasSteamGridDbApiKey")]
    pub has_steam_griddb_api_key: bool,
    #[serde(rename = "steamGridDbApiKeyMasked")]
    pub steam_griddb_api_key_masked: String,
    #[serde(rename = "hasGeminiApiKey")]
    pub has_gemini_api_key: bool,
    #[serde(rename = "geminiApiKeyMasked")]
    pub gemini_api_key_masked: String,
    pub port: u16,
    #[serde(rename = "isProduction")]
    pub is_production: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct LocalizationEntry {
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AchievementLocalizations {
    pub en: LocalizationEntry,
    pub es: LocalizationEntry,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct GeneratedAchievement {
    #[serde(rename = "apiName", default)]
    pub api_name: String,
    #[serde(rename = "displayName", default)]
    pub display_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "displayName_es", default)]
    pub display_name_es: Option<String>,
    #[serde(rename = "description_es", default)]
    pub description_es: Option<String>,
    #[serde(default)]
    pub localizations: Option<AchievementLocalizations>,
    #[serde(default = "default_tier")]
    pub tier: String,
    #[serde(default = "default_points")]
    pub points: i64,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(rename = "iconSymbol", default = "default_symbol")]
    pub icon_symbol: String,
    #[serde(rename = "iconColor", default = "default_accent")]
    pub icon_color: String,
    #[serde(default)]
    pub secret: bool,
    #[serde(rename = "iconUnlocked", default)]
    pub icon_unlocked: Option<String>,
    #[serde(rename = "iconLocked", default)]
    pub icon_locked: Option<String>,
}

fn default_tier() -> String {
    "bronze".to_string()
}
fn default_points() -> i64 {
    15
}
fn default_category() -> String {
    "story".to_string()
}
fn default_symbol() -> String {
    "trophy".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AchievementPack {
    #[serde(rename = "$schema")]
    pub schema: String,
    #[serde(rename = "formatVersion")]
    pub format_version: String,
    #[serde(rename = "gameTitle")]
    pub game_title: String,
    pub platform: String,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(rename = "totalAchievements")]
    pub total_achievements: usize,
    #[serde(rename = "totalPoints")]
    pub total_points: i64,
    #[serde(rename = "generatedBy")]
    pub generated_by: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    pub achievements: Vec<GeneratedAchievement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SteamGridDbGame {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SteamGridAuthor {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub steam64: String,
    #[serde(default)]
    pub avatar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SteamGridItem {
    pub id: i64,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub style: String,
    #[serde(default)]
    pub width: i64,
    #[serde(default)]
    pub height: i64,
    #[serde(default)]
    pub nsfw: bool,
    #[serde(default)]
    pub humor: bool,
    pub url: String,
    #[serde(default)]
    pub thumb: String,
    #[serde(default)]
    pub author: SteamGridAuthor,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct RetroSearchResult {
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub console: String,
    #[serde(default)]
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SteamSyncStats {
    #[serde(rename = "totalFound")]
    pub total_found: usize,
    pub added: usize,
    pub updated: usize,
    #[serde(rename = "skippedBlacklisted")]
    pub skipped_blacklisted: usize,
    #[serde(rename = "familyShared")]
    pub family_shared: usize,
}
