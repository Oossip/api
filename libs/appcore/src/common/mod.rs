use crate::common::error::app::AppError;

pub mod error;

/// Result type for handlers
/// Will be commonly used insided services
/// before consumed by controllers
pub type AppResult<T> = core::result::Result<T, AppError>;