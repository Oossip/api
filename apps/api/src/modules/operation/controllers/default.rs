use appcore::{
    common::{AppResult, error::app::AppError},
    middlewares::auth::ctx::AuthUserCtx,
    state::AppState,
};
use appsubs::domain::operation::OperationService;
use axum::{Extension, Json, extract::{Query, State}};
use validator::Validate;

use crate::modules::operation::dtos::{
    CreateOperationRequest, CreateOperationResponse, GetOperationResultRequest,
    GetOperationResultResponse,
};

#[tracing::instrument(skip(state, payload))]
pub async fn handler_create_operation(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<CreateOperationRequest>,
) -> AppResult<Json<CreateOperationResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let di_container = state.di.clone();
    let operation_service = di_container.resolve::<OperationService>().unwrap();

    if !user_ctx.accounts.contains(&payload.account_id.to_string()) {
        tracing::warn!(
            "User {} has tried to access another account to create operation {}",
            user_ctx.email,
            payload.account_id
        );

        return Err(AppError::Unauthorized);
    }

    let task = operation_service
        .create_operation_task(&payload.account_id, &payload.operation, payload.payload)
        .await?;

    Ok(Json(CreateOperationResponse { data: task }))
}

pub async fn handler_get_operation_reasult(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Query(payload): Query<GetOperationResultRequest>,
) -> AppResult<Json<GetOperationResultResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let di_container = state.di.clone();
    let operation_service = di_container.resolve::<OperationService>().unwrap();

    if !user_ctx.accounts.contains(&payload.account_id.to_string()) {
        tracing::warn!(
            "User {} has tried to access another account to create operation {}",
            user_ctx.email,
            payload.account_id
        );

        return Err(AppError::Unauthorized);
    }

    let result = operation_service
        .get_result_for_task(&payload.account_id, &payload.operation_task_id)
        .await?;

    match result {
        Some(task_result) => Ok(Json(GetOperationResultResponse { data: task_result })),
        None => Err(AppError::NotFound(String::from("Result not found yet"))),
    }
}
