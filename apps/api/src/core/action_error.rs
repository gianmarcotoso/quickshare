use std::fmt;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::core::error_code::{ErrorCode, ErrorDto};

#[derive(Debug)]
pub enum ActionError {
    NotFound(ErrorCode),
    LogicViolation(ErrorDto),
    Internal(ErrorDto),
}

impl ActionError {
    pub fn internal(cause: impl fmt::Display) -> Self {
        tracing::error!(%cause, "internal error");
        ActionError::Internal(ErrorDto::new(ErrorCode::Internal))
    }

    pub fn logic(code: ErrorCode) -> Self {
        ActionError::LogicViolation(ErrorDto::new(code))
    }
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ActionError::NotFound(code) => write!(f, "{}", code.as_str()),
            ActionError::LogicViolation(error) | ActionError::Internal(error) => {
                write!(f, "{}", error.code.as_str())
            }
        }
    }
}

impl std::error::Error for ActionError {}

impl IntoResponse for ActionError {
    fn into_response(self) -> Response {
        match self {
            ActionError::NotFound(code) => {
                (StatusCode::NOT_FOUND, Json(ErrorDto::new(code))).into_response()
            }
            ActionError::LogicViolation(error) => {
                (StatusCode::BAD_REQUEST, Json(error)).into_response()
            }
            ActionError::Internal(error) => {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(error)).into_response()
            }
        }
    }
}
