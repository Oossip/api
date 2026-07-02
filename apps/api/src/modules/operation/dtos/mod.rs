use std::collections::HashMap;

use appsubs::infrastructure::models::operation::{OperationTask, OperationTaskResult};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOperationRequest {
    // todo add operation lookup key validator here
    pub operation: String,
    pub account_id: Uuid,

    /// Payload will be validated base on the operation
    pub payload: HashMap<String, serde_json::Value>
}

#[derive(Debug, Serialize)]
pub struct CreateOperationResponse {
    pub data: OperationTask
}

#[derive(Debug, Deserialize, Validate)]
pub struct GetOperationResultRequest {
    pub operation_task_id: Uuid,
    pub account_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct GetOperationResultResponse {
    pub data: OperationTaskResult
}