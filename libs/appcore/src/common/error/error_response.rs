use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use serde::Serialize;

use crate::common::error::app::AppError;

#[derive(Serialize)]
struct AppErrorResponse {
    error: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<()>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match &self {
            AppError::Unknow => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL SERVER ERROR",
                self.to_string(),
            ),

            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZE",
                "You are not authorized to persue this action".to_string(),
            ),
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, "validation_error", msg.clone()),

            AppError::Conflict(msg) => (StatusCode::CONFLICT, "conflict", msg.clone()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "Not Found", msg.clone()),
            AppError::Internal(err) => {
                tracing::error!("{}", err);
                
                // Log internal errors but don't expose details
                tracing::error!(error = ?err, "Internal server error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "An internal error occurred".to_string(),
                )
            }

            // Token malformed
            AppError::Token(token_err) => match token_err {
                crate::jwt::error::TokenError::EncodingFailed(_e) => (
                    // todo: log the rerror
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "TOKEN_MAL_FORMED",
                    "Token Mal formed".to_string(),
                ),
                crate::jwt::error::TokenError::ValidationFailed => (
                    StatusCode::BAD_REQUEST,
                    "TOKEN_INVALID",
                    "Token is invalid".to_string(),
                ),
                crate::jwt::error::TokenError::Expired => (
                    StatusCode::UNAUTHORIZED,
                    "TOKEN_EXPIRED",
                    "Token Expired".to_string(),
                ),
                crate::jwt::error::TokenError::InvalidType => (
                    StatusCode::BAD_REQUEST,
                    "TOKEN_INVALID",
                    "Token type is invalid. PLease check or re-login".to_string(),
                ),
            },

            // Password Hasher
            AppError::Password(password_err) => match password_err {
                crate::password::error::PasswordError::HashingFailed => (
                    StatusCode::BAD_REQUEST,
                    "PASSWORD",
                    "A error has occured. Please try again later".to_string(),
                ),
                crate::password::error::PasswordError::InvalidHash => (
                    StatusCode::UNAUTHORIZED,
                    "PASSWORD",
                    "Password is incorrect".to_string(),
                ),
                crate::password::error::PasswordError::VerificationFailed => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "PASSWORD",
                    "An error occured. Please try again later".to_string(),
                ),
            },

            // Database
            AppError::Database(err) => {
                println!("{}", err);
                tracing::error!("{}", err);

                let o = match err {
                    crate::database::errors::DatabaseError::ReadError(msg) => {
                        println!("Database Error: {}", msg);

                        (
                            StatusCode::UNAUTHORIZED,
                            "INTERNAL_SERVER_ERROR",
                            "An error has occured. Please try again later".to_string(),
                        )
                    }
                };

                o
            }

            // Cache
            AppError::CacheMemcacheError(err) => {
                println!("{}", err);
                tracing::error!("{}", err);

                (
                    StatusCode::UNAUTHORIZED,
                    "INTERNAL_SERVER_ERROR",
                    "An error has occured. Please try again later".to_string(),
                )
            }

            // Mailer
            AppError::MailError(err) => {
                println!("{}", err);
                tracing::error!("{}", err);

                (
                    StatusCode::UNAUTHORIZED,
                    "INTERNAL_SERVER_ERROR",
                    "An error has occured. Please try again later".to_string(),
                )
            }

            // Axum
            AppError::JsonExtractionError(rejection) => match rejection {
                axum::extract::rejection::JsonRejection::JsonDataError(_err) => (
                    StatusCode::BAD_REQUEST,
                    "Invalid JSON format",
                    "".to_string(),
                ),
                axum::extract::rejection::JsonRejection::MissingJsonContentType(_) => (
                    StatusCode::BAD_REQUEST,
                    "Missing Content-Type: application/json",
                    "Missing Content-Type: application/json".to_string(),
                ),
                _ => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An unexpected error occurred",
                    "An unexpected error occurred".to_string(),
                ),
            }
        };

        let body = AppErrorResponse {
            error: error_type.to_string(),
            message,
            details: None,
        };

        (status, Json(body)).into_response()
    }
}
