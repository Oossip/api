use appcore::{
    common::{AppResult, error::app::AppError},
    middlewares::auth::ctx::AuthUserCtx,
    state::AppState,
};
use appsubs::domain::payment::PaymentService;
use axum::{Extension, Json, extract::State};
use validator::Validate;

use crate::modules::payment::dtos::{
    CancelSubscriptionPaymentsRequest, PayOneTimeCreditRequest, PayOneTimeCreditResponse, PaySubscriptionRequest, PaySubscriptionResponse
};

/// Handler for subscription payment init
#[tracing::instrument(skip(state, payload))]
pub async fn handler_payment_init(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<PaySubscriptionRequest>,
) -> AppResult<Json<PaySubscriptionResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    if !user_ctx.accounts.contains(&payload.account_id.to_string()) {
        tracing::warn!(
            "User {} has tried to access another account {}",
            user_ctx.email,
            payload.account_id
        );

        return Err(AppError::Unauthorized);
    }

    let di_container = state.di.clone();
    let payment_service = di_container.resolve::<PaymentService>().unwrap();

    let url = payment_service
        .init_subscription_payment(
            &payload.subscription_id,
            &user_ctx.email,
            &payload.account_id,
        )
        .await?;

    Ok(Json(PaySubscriptionResponse { url }))
}

// One time credit purchase
#[tracing::instrument(skip(state, payload))]
pub async fn handler_one_time_payment_init(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<PayOneTimeCreditRequest>,
) -> AppResult<Json<PayOneTimeCreditResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    if !user_ctx.accounts.contains(&payload.account_id.to_string()) {
        tracing::warn!(
            "User {} has tried to access another account {}",
            user_ctx.email,
            payload.account_id
        );

        return Err(AppError::Unauthorized);
    }

    let di_container = state.di.clone();
    let payment_service = di_container.resolve::<PaymentService>().unwrap();

    let url = payment_service
        .init_onetime_payment(&user_ctx.email, &payload.account_id, payload.quantity)
        .await?;

    Ok(Json(PayOneTimeCreditResponse { url }))
}

/// Cancel all pending payments on a subscription
#[tracing::instrument(skip(state, payload))]
pub async fn handler_cancel_payment(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<CancelSubscriptionPaymentsRequest>,
) -> AppResult<Json<()>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    if !user_ctx.accounts.contains(&payload.account_id.to_string()) {
        tracing::warn!(
            "User {} has tried to access another account {}",
            user_ctx.email,
            payload.account_id
        );

        return Err(AppError::Unauthorized);
    }

    let di_container = state.di.clone();
    let payment_service = di_container.resolve::<PaymentService>().unwrap();

    payment_service
        .cancel_payment(&payload.subscription_id, &payload.account_id)
        .await?;

    Ok(Json({}))
}
