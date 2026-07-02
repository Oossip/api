use memcache::MemcacheError;
use thiserror::Error;

use crate::{database::errors::DatabaseError, jwt::error::TokenError, password::error::PasswordError};

#[derive(Debug, Error)]
pub enum  AppError {
    #[error("An error has occured")]
    Unknow,

    #[error("An error has occured")]
    Unauthorized,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("")]
    Token(TokenError),

    #[error("")]
    Password(PasswordError),

    #[error("")]
    Database(DatabaseError),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Internal server error")]
    Internal(#[from] anyhow::Error),

    // Axum
    #[error("")]
    JsonExtractionError(axum::extract::rejection::JsonRejection),
    #[error("Not Found: {0}")]
    NotFound(String),

    // Cache
    #[error("Internal server error")]
    CacheMemcacheError(MemcacheError),

    // Mailer
    #[error("Internal server error")]
    MailError(lettre::transport::smtp::Error)
}