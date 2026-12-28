use crate::config::AppConfig;
use crate::error::AppError;
use crate::AppState;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TokenClaims {
    #[serde(default)]
    pub role: Option<String>,
    #[serde(rename = "type", default)]
    pub token_type: Option<String>,
    #[serde(rename = "profileId", default)]
    pub profile_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(rename = "createdAt", default)]
    pub created_at: Option<i64>,
    pub exp: usize,
}

pub fn sign_master_token(secret: &str) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = (now + chrono::Duration::days(30)).timestamp() as usize;
    let claims = TokenClaims {
        role: Some("master".to_string()),
        token_type: Some("master_access".to_string()),
        created_at: Some(now.timestamp_millis()),
        exp,
        ..Default::default()
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT sign failed: {e}")))
}

pub fn sign_profile_token(secret: &str, profile_id: &str, name: &str) -> Result<String, AppError> {
    let exp = (Utc::now() + chrono::Duration::days(30)).timestamp() as usize;
    let claims = TokenClaims {
        role: Some("profile_user".to_string()),
        profile_id: Some(profile_id.to_string()),
        name: Some(name.to_string()),
        exp,
        ..Default::default()
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT sign failed: {e}")))
}

pub fn sign_decky_token(secret: &str, profile_id: &str) -> Result<String, AppError> {
    let exp = (Utc::now() + chrono::Duration::days(365)).timestamp() as usize;
    let claims = TokenClaims {
        role: Some("decky_client".to_string()),
        profile_id: Some(profile_id.to_string()),
        device: Some("SteamOS Handheld".to_string()),
        exp,
        ..Default::default()
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT sign failed: {e}")))
}

pub fn verify_token(token: &str, secret: &str) -> Result<TokenClaims, jsonwebtoken::errors::Error> {
    let validation = Validation::default();
    decode::<TokenClaims>(token, &DecodingKey::from_secret(secret.as_bytes()), &validation)
        .map(|data| data.claims)
}

pub fn is_valid_master_claims(claims: &TokenClaims) -> bool {
    claims.role.as_deref() == Some("master") || claims.token_type.as_deref() == Some("master_access")
}

pub fn verify_master_from_headers(parts: &Parts, config: &AppConfig) -> Result<(), AppError> {
    let snap = config.snapshot();

    if let Some(master_hdr) = parts.headers.get("x-master-password").and_then(|v| v.to_str().ok()) {
        if master_hdr == snap.master_password {
            return Ok(());
        }
    }

    let auth_header = parts
        .headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if let Some(token) = auth_header.strip_prefix("Bearer ") {
        match verify_token(token.trim(), &snap.jwt_secret) {
            Ok(claims) if is_valid_master_claims(&claims) => return Ok(()),
            Ok(_) => {
                return Err(AppError::forbidden_code(
                    "Invalid master token",
                    "INVALID_TOKEN",
                ))
            }
            Err(_) => {
                return Err(AppError::unauthorized_code(
                    "Session expired or invalid master token",
                    "TOKEN_EXPIRED",
                ))
            }
        }
    }

    Err(AppError::unauthorized_code(
        "Master authentication required",
        "MASTER_AUTH_REQUIRED",
    ))
}

/// Axum extractor verifying Master authentication.
pub struct MasterAuth;

impl FromRequestParts<Arc<AppState>> for MasterAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        verify_master_from_headers(parts, &state.config)?;
        Ok(MasterAuth)
    }
}

/// Axum extractor verifying both Master authentication and Profile context.
pub struct ProfileAuth {
    pub profile_id: String,
}

impl FromRequestParts<Arc<AppState>> for ProfileAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        verify_master_from_headers(parts, &state.config)?;
        let snap = state.config.snapshot();

        // 1. Check X-Profile-Token JWT
        if let Some(tok) = parts.headers.get("x-profile-token").and_then(|v| v.to_str().ok()) {
            if let Ok(claims) = verify_token(tok.trim(), &snap.jwt_secret) {
                if let Some(pid) = claims.profile_id.filter(|s| !s.is_empty()) {
                    return Ok(ProfileAuth { profile_id: pid });
                }
            }
        }

        // 2. Check X-Profile-Id header
        if let Some(pid) = parts
            .headers
            .get("x-profile-id")
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.trim().is_empty())
        {
            return Ok(ProfileAuth {
                profile_id: pid.trim().to_string(),
            });
        }

        // 3. Check ?profileId= query parameter
        if let Some(query) = parts.uri.query() {
            for pair in query.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    if k == "profileId" && !v.is_empty() {
                        let decoded = urlencoding::decode(v)
                            .map(|c| c.into_owned())
                            .unwrap_or_else(|_| v.to_string());
                        return Ok(ProfileAuth {
                            profile_id: decoded,
                        });
                    }
                }
            }
        }

        Err(AppError::unauthorized_code(
            "Profile authorization required",
            "PROFILE_AUTH_REQUIRED",
        ))
    }
}

/// Axum extractor authenticating Decky Loader requests.
pub struct DeckyAuth {
    pub profile_id: String,
}

impl FromRequestParts<Arc<AppState>> for DeckyAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let snap = state.config.snapshot();

        if let Some(master_hdr) = parts.headers.get("x-master-password").and_then(|v| v.to_str().ok()) {
            if master_hdr == snap.master_password {
                if let Some(pid) = parts
                    .headers
                    .get("x-profile-id")
                    .and_then(|v| v.to_str().ok())
                    .filter(|s| !s.trim().is_empty())
                {
                    return Ok(DeckyAuth {
                        profile_id: pid.trim().to_string(),
                    });
                }
            }
        }

        let token = parts
            .headers
            .get("x-decky-token")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::unauthorized("Decky authentication token required"))?;

        let claims = verify_token(token, &snap.jwt_secret)
            .map_err(|_| AppError::unauthorized("Invalid or expired Decky pairing token"))?;

        if claims.role.as_deref() == Some("decky_client") {
            if let Some(pid) = claims.profile_id.filter(|s| !s.is_empty()) {
                return Ok(DeckyAuth { profile_id: pid });
            }
        }

        Err(AppError::unauthorized("Unauthorized Decky request"))
    }
}
