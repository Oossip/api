use thiserror::Error;

use crate::common::error::app::AppError;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Failed to execute read query")]
    ReadError(String), // TODO: Logging the query to debug
}

impl From<DatabaseError> for AppError {
    fn from(err: DatabaseError) -> Self {
        AppError::Database(err)
    }
}