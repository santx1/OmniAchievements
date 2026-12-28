use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String, Option<&'static str>),
    #[error("{0}")]
    Forbidden(String, Option<&'static str>),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Internal(String),
}

impl AppError {
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into(), None)
    }

    pub fn unauthorized_code(msg: impl Into<String>, code: &'static str) -> Self {
        Self::Unauthorized(msg.into(), Some(code))
    }

    pub fn forbidden_code(msg: impl Into<String>, code: &'static str) -> Self {
        Self::Forbidden(msg.into(), Some(code))
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!("Database error: {e}");
        Self::Internal(format!("Database error: {e}"))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        tracing::warn!("HTTP client error: {e}");
        Self::Internal(format!("Upstream request failed: {e}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::BadRequest(format!("JSON error: {e}"))
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, Json(json!({ "error": msg }))).into_response(),
            AppError::Unauthorized(msg, code) => {
                let body = match code {
                    Some(c) => json!({ "error": msg, "code": c }),
                    None => json!({ "error": msg }),
                };
                (StatusCode::UNAUTHORIZED, Json(body)).into_response()
            }
            AppError::Forbidden(msg, code) => {
                let body = match code {
                    Some(c) => json!({ "error": msg, "code": c }),
                    None => json!({ "error": msg }),
                };
                (StatusCode::FORBIDDEN, Json(body)).into_response()
            }
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, Json(json!({ "error": msg }))).into_response(),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": msg }))).into_response(),
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;
