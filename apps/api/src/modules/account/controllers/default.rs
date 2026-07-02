use app_auth::domain::{account::AccountService, authentication::AuthenticationService};
use appcore::{
    common::{AppResult, error::app::AppError},
    middlewares::auth::ctx::AuthUserCtx,
    state::AppState,
};
use axum::{Extension, Json, extract::State, http::StatusCode};
use validator::Validate;

use crate::modules::account::dtos::{
    GetAccountsResponse, UpdatePasswordRequest, UpdateUserInfosRequest,
};

/// Update the password
#[tracing::instrument(skip(state, payload))]
#[axum::debug_handler]
pub async fn update_password(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<UpdatePasswordRequest>,
) -> AppResult<(StatusCode, Json<()>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    authentication_service
        .update_password(&user_ctx.email, &payload.old_password, &payload.password)
        .await?;

    Ok((StatusCode::CREATED, Json({})))
}

/// Update user profile
#[tracing::instrument(skip(state, payload))]
#[axum::debug_handler]
pub async fn update_account_user_info(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<UpdateUserInfosRequest>,
) -> AppResult<(StatusCode, Json<()>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let account_service = di_container.resolve::<AccountService>().unwrap();

    account_service
        .update_user_info(
            &user_ctx.id,
            Some(payload.lastname),
            Some(payload.firstname),
        )
        .await?;

    Ok((StatusCode::CREATED, Json({})))
}

#[tracing::instrument(skip(state))]
#[axum::debug_handler]
pub async fn handler_get_accounts(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
) -> AppResult<Json<GetAccountsResponse>> {
    let di_container = state.di.clone();
    let account_service = di_container.resolve::<AccountService>().unwrap();

    Ok(Json(GetAccountsResponse {
        data: account_service.get_accounts(&user_ctx.id).await?,
    }))
}
