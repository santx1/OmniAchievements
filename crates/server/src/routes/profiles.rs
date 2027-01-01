use crate::auth::{sign_profile_token, MasterAuth};
use crate::error::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use omni_shared::badges::default_avatar_uri;
use omni_shared::models::Profile;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_profiles).post(create_profile))
        .route("/{id}", get(get_profile).put(update_profile).delete(delete_profile))
        .route("/{id}/verify-pin", post(verify_pin))
}

pub fn row_to_profile(r: &sqlx::sqlite::SqliteRow) -> Profile {
    Profile {
        id: r.try_get("id").unwrap_or_default(),
        name: r.try_get("name").unwrap_or_default(),
        avatar: r.try_get("avatar").unwrap_or_else(|_| default_avatar_uri()),
        theme: r.try_get("theme").unwrap_or_else(|_| "dark".into()),
        accent_color: r.try_get("accent_color").unwrap_or_else(|_| "#6366f1".into()),
        language: r.try_get("language").unwrap_or_else(|_| "en".into()),
        steam_id: r.try_get("steam_id").unwrap_or_default(),
        retro_username: r.try_get("retro_username").unwrap_or_default(),
        family_steam_ids: r.try_get("family_steam_ids").unwrap_or_else(|_| "[]".into()),
        has_custom_api_key: None,
        created_at: r.try_get("created_at").unwrap_or_default(),
        updated_at: r.try_get("updated_at").unwrap_or_default(),
    }
}

async fn list_profiles(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<Value>> {
    let rows = sqlx::query(
        r#"SELECT id, name, avatar,
           COALESCE(theme, 'dark') as theme,
           COALESCE(accent_color, '#6366f1') as accent_color,
           COALESCE(language, 'en') as language,
           COALESCE(steam_id, '') as steam_id,
           COALESCE(retro_username, '') as retro_username,
           COALESCE(family_steam_ids, '[]') as family_steam_ids,
           created_at, updated_at
        FROM profiles ORDER BY created_at ASC"#,
    )
    .fetch_all(&state.pool)
    .await?;

    let profiles: Vec<Profile> = rows.iter().map(row_to_profile).collect();
    Ok(Json(json!({ "profiles": profiles })))
}

#[derive(Deserialize)]
struct CreateProfileBody {
    name: Option<String>,
    avatar: Option<String>,
    pin: Option<Value>,
    theme: Option<String>,
    accent_color: Option<String>,
    language: Option<String>,
    steam_id: Option<String>,
}

fn value_to_pin(v: &Option<Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

async fn create_profile(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateProfileBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = body.name.as_deref().unwrap_or("").trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("Profile name is required".into()));
    }

    let clean_pin = value_to_pin(&body.pin);
    if clean_pin.len() != 6 || !clean_pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::BadRequest(
            "PIN must be exactly 6 digits (0-9)".into(),
        ));
    }

    let id = Uuid::new_v4().to_string();
    let pin_hash = bcrypt::hash(&clean_pin, 10)
        .map_err(|e| AppError::Internal(format!("bcrypt error: {e}")))?;
    let now = Utc::now().to_rfc3339();
    let avatar = body
        .avatar
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(default_avatar_uri);
    let theme = body.theme.unwrap_or_else(|| "system".into());
    let accent = body.accent_color.unwrap_or_else(|| "#6366f1".into());
    let lang = body.language.unwrap_or_else(|| "en".into());
    let steam_id = body.steam_id.unwrap_or_default().trim().to_string();

    sqlx::query(
        r#"INSERT INTO profiles (
            id, name, avatar, pin_hash, theme, accent_color, language, steam_id,
            steam_api_key, retro_username, retro_api_key, family_steam_ids, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, '', '', '', '[]', ?, ?)"#,
    )
    .bind(&id)
    .bind(&name)
    .bind(&avatar)
    .bind(&pin_hash)
    .bind(&theme)
    .bind(&accent)
    .bind(&lang)
    .bind(&steam_id)
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let row = sqlx::query(
        r#"SELECT id, name, avatar, COALESCE(theme,'dark') as theme, COALESCE(accent_color,'#6366f1') as accent_color,
           COALESCE(language,'en') as language, COALESCE(steam_id,'') as steam_id,
           COALESCE(retro_username,'') as retro_username, COALESCE(family_steam_ids,'[]') as family_steam_ids,
           created_at, updated_at FROM profiles WHERE id = ?"#,
    )
    .bind(&id)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "profile": row_to_profile(&row) }))))
}

#[derive(Deserialize)]
struct VerifyPinBody {
    pin: Option<Value>,
}

async fn verify_pin(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<VerifyPinBody>,
) -> AppResult<Json<Value>> {
    let row = sqlx::query(
        r#"SELECT id, name, avatar, pin_hash,
           COALESCE(theme,'dark') as theme,
           COALESCE(accent_color,'#6366f1') as accent_color,
           COALESCE(language,'en') as language,
           COALESCE(steam_id,'') as steam_id,
           COALESCE(steam_api_key,'') as steam_api_key,
           COALESCE(retro_username,'') as retro_username,
           COALESCE(family_steam_ids,'[]') as family_steam_ids,
           created_at, updated_at
        FROM profiles WHERE id = ?"#,
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Profile not found".into()))?;

    let pin_hash: String = row.try_get("pin_hash").unwrap_or_default();
    let clean_pin = value_to_pin(&body.pin);
    let is_match = bcrypt::verify(&clean_pin, &pin_hash).unwrap_or(false);
    if !is_match {
        return Err(AppError::unauthorized_code("Incorrect 6-digit PIN", "INVALID_PIN"));
    }

    let mut profile = row_to_profile(&row);
    let custom_key: String = row.try_get("steam_api_key").unwrap_or_default();
    profile.has_custom_api_key = Some(!custom_key.is_empty());

    let snap = state.config.snapshot();
    let profile_token = sign_profile_token(&snap.jwt_secret, &profile.id, &profile.name)?;

    Ok(Json(json!({
        "success": true,
        "profileToken": profile_token,
        "profile": profile
    })))
}

async fn get_profile(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let row = sqlx::query(
        r#"SELECT id, name, avatar, COALESCE(theme,'dark') as theme, COALESCE(accent_color,'#6366f1') as accent_color,
           COALESCE(language,'en') as language, COALESCE(steam_id,'') as steam_id,
           COALESCE(retro_username,'') as retro_username, COALESCE(family_steam_ids,'[]') as family_steam_ids,
           created_at, updated_at
        FROM profiles WHERE id = ?"#,
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Profile not found".into()))?;

    Ok(Json(json!({ "profile": row_to_profile(&row) })))
}

#[derive(Deserialize)]
struct UpdateProfileBody {
    name: Option<String>,
    avatar: Option<String>,
    pin: Option<Value>,
    #[serde(rename = "currentPin")]
    current_pin: Option<Value>,
    theme: Option<String>,
    accent_color: Option<String>,
    language: Option<String>,
    steam_id: Option<String>,
    steam_api_key: Option<String>,
    retro_username: Option<String>,
    retro_api_key: Option<String>,
    family_steam_ids: Option<Value>,
}

async fn update_profile(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<UpdateProfileBody>,
) -> AppResult<Json<Value>> {
    let existing = sqlx::query(
        r#"SELECT id, name, avatar, pin_hash, COALESCE(theme,'dark') as theme,
           COALESCE(accent_color,'#6366f1') as accent_color, COALESCE(language,'en') as language,
           COALESCE(steam_id,'') as steam_id, COALESCE(steam_api_key,'') as steam_api_key,
           COALESCE(retro_username,'') as retro_username, COALESCE(retro_api_key,'') as retro_api_key,
           COALESCE(family_steam_ids,'[]') as family_steam_ids
        FROM profiles WHERE id = ?"#,
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Profile not found".into()))?;

    let mut new_pin_hash: String = existing.try_get("pin_hash").unwrap_or_default();
    let pin_str = value_to_pin(&body.pin);
    if !pin_str.is_empty() {
        if pin_str.len() != 6 || !pin_str.chars().all(|c| c.is_ascii_digit()) {
            return Err(AppError::BadRequest(
                "New PIN must be exactly 6 digits".into(),
            ));
        }
        let cur_pin = value_to_pin(&body.current_pin);
        if !cur_pin.is_empty() && !bcrypt::verify(&cur_pin, &new_pin_hash).unwrap_or(false) {
            return Err(AppError::unauthorized("Current PIN is incorrect"));
        }
        new_pin_hash = bcrypt::hash(&pin_str, 10)
            .map_err(|e| AppError::Internal(format!("bcrypt error: {e}")))?;
    }

    let updated_name = body
        .name
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| existing.try_get("name").unwrap_or_default());
    let updated_avatar = body
        .avatar
        .unwrap_or_else(|| existing.try_get("avatar").unwrap_or_default());
    let updated_theme = body
        .theme
        .unwrap_or_else(|| existing.try_get("theme").unwrap_or_else(|_| "dark".into()));
    let updated_accent = body
        .accent_color
        .unwrap_or_else(|| existing.try_get("accent_color").unwrap_or_else(|_| "#6366f1".into()));
    let updated_lang = body
        .language
        .unwrap_or_else(|| existing.try_get("language").unwrap_or_else(|_| "en".into()));
    let updated_steam_id = body
        .steam_id
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| existing.try_get("steam_id").unwrap_or_default());
    let updated_steam_key = body
        .steam_api_key
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| existing.try_get("steam_api_key").unwrap_or_default());
    let updated_retro_user = body
        .retro_username
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| existing.try_get("retro_username").unwrap_or_default());
    let updated_retro_key = body
        .retro_api_key
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| existing.try_get("retro_api_key").unwrap_or_default());
    let updated_family = match body.family_steam_ids {
        Some(Value::String(s)) => s,
        Some(other) => other.to_string(),
        None => existing.try_get("family_steam_ids").unwrap_or_else(|_| "[]".into()),
    };

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"UPDATE profiles SET
            name = ?, avatar = ?, pin_hash = ?, theme = ?, accent_color = ?,
            language = ?, steam_id = ?, steam_api_key = ?, retro_username = ?,
            retro_api_key = ?, family_steam_ids = ?, updated_at = ?
        WHERE id = ?"#,
    )
    .bind(&updated_name)
    .bind(&updated_avatar)
    .bind(&new_pin_hash)
    .bind(&updated_theme)
    .bind(&updated_accent)
    .bind(&updated_lang)
    .bind(&updated_steam_id)
    .bind(&updated_steam_key)
    .bind(&updated_retro_user)
    .bind(&updated_retro_key)
    .bind(&updated_family)
    .bind(&now)
    .bind(&id)
    .execute(&state.pool)
    .await?;

    let updated = sqlx::query(
        r#"SELECT id, name, avatar, COALESCE(theme,'dark') as theme, COALESCE(accent_color,'#6366f1') as accent_color,
           COALESCE(language,'en') as language, COALESCE(steam_id,'') as steam_id,
           COALESCE(retro_username,'') as retro_username, COALESCE(family_steam_ids,'[]') as family_steam_ids,
           created_at, updated_at
        FROM profiles WHERE id = ?"#,
    )
    .bind(&id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "profile": row_to_profile(&updated) })))
}

async fn delete_profile(
    _auth: MasterAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM profiles")
        .fetch_one(&state.pool)
        .await?;

    if count <= 1 {
        return Err(AppError::BadRequest(
            "Cannot delete the only existing profile".into(),
        ));
    }

    sqlx::query("DELETE FROM profiles WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Profile deleted successfully"
    })))
}
