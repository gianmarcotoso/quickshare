use axum::{extract::multipart::MultipartError, http::StatusCode};

use crate::core::error_code::ErrorCode;

pub fn upload_error_code(error: &MultipartError) -> ErrorCode {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ErrorCode::FileTooLarge
    } else {
        ErrorCode::UploadInterrupted
    }
}
