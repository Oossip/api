use crate::common::error::app::AppError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TokenError {
    #[error("Token encoding failed")]
    EncodingFailed(#[from] jsonwebtoken::errors::Error),

    #[error("Token validation failed")]
    ValidationFailed,

    #[error("Token expired")]
    Expired,

    #[error("Invalid token type")]
    InvalidType,
}

impl From<TokenError> for AppError {
    fn from(err: TokenError) -> Self {
        AppError::Token(err)
    }
}