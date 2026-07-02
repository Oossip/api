use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{Type, prelude::FromRow};
use uuid::Uuid;

/// Available operation that a user can perform
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Operation {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub lookup_key: String,
    pub cost: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}


#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Type)]
#[sqlx(type_name = "operation_task_status", rename_all = "snake_case")]
pub enum OperationTaskStatus {
    Pending,
    Processing,
    Succeeded,
    Failed,
}

/// An operation ordered by user for execution
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct OperationTask {
    pub id: Uuid,
    pub account_id: Uuid,
    pub operation_id: Uuid,
    pub result_id: Option<Uuid>,
    pub cost: i32,
    pub payload: sqlx::types::Json<HashMap<String, serde_json::Value>>,
    pub status: OperationTaskStatus,
    pub claimed_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Type)]
#[sqlx(type_name = "operation_task_run_status", rename_all = "snake_case")]
pub enum OperationTaskRunStatus {
    Pending,
    Succeeded,
    Failed,
}

/// An attempt to run the task created for the operation
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct OperationTaskRun {
    pub id: Uuid,
    pub account_id: Uuid,
    pub operation_id: Uuid,
    pub task_id: Uuid,
    pub payload: sqlx::types::Json<HashMap<String, serde_json::Value>>,
    pub status: OperationTaskRunStatus,
    pub message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct OperationTaskResult {
    pub id: Uuid,
    pub account_id: Uuid,
    pub task_id: Uuid,
    pub task_run_id: Uuid,
    pub data: sqlx::types::Json<HashMap<String, serde_json::Value>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}