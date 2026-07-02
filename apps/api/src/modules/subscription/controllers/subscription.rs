use app_auth::infrastructure::repositories::account_repository::AccountRepository;
use appcore::{
    common::{AppResult, error::app::AppError},
    middlewares::auth::ctx::AuthUserCtx,
    state::AppState,
};
use appsubs::domain::subscription::SubscriptionService;
use axum::{
    Extension, Json,
    extract::{Query, State},
};
use uuid::Uuid;
use validator::Validate;

use crate::modules::subscription::dtos::{
    CancelSubscriptionRequest, CreateSubscriptionRequest, CreateSubscriptionResponse,
    GetSubscriptionRequest, GetSubscriptionResponse,
};

#[tracing::instrument(skip(state, payload))]
pub async fn handler_create_subscription(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<CreateSubscriptionRequest>,
) -> AppResult<Json<CreateSubscriptionResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let di_container = state.di.clone();
    let subscription_service = di_container.resolve::<SubscriptionService>().unwrap();
    let account_repository = di_container.resolve::<AccountRepository>().unwrap();

    // Validate account ownership
    let account = account_repository
        .find_account_by_id(&payload.account_id)
        .await?
        .ok_or_else(|| AppError::Validation("Account does not exists".to_string()))?;

    if account.user_id != user_ctx.id {
        tracing::warn!(
            "User {} is trying to access not owned account {}",
            user_ctx.email,
            &payload.account_id
        );
        return Err(AppError::Unauthorized);
    }

    let sub = subscription_service
        .subscribe_user_account(&payload.account_id, &payload.plan_id, false)
        .await?;

    Ok(Json(CreateSubscriptionResponse {
        id: sub.id.to_string(),
    }))
}

/// Cancel a valid and ongoinf subscription
#[tracing::instrument(skip(state))]
pub async fn handler_cancel_subscription(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Json(payload): Json<CancelSubscriptionRequest>,
) -> AppResult<Json<()>> {
    let di_container = state.di.clone();
    let subscription_service = di_container.resolve::<SubscriptionService>().unwrap();

    subscription_service
        .cancel_subscription(&payload.subscription_id, &payload.account_id)
        .await?;

    Ok(Json({}))
}

#[tracing::instrument(skip(state))]
pub async fn handle_get_active_subscription(
    State(state): State<AppState>,
    Extension(user_ctx): Extension<AuthUserCtx>,
    Query(params): Query<GetSubscriptionRequest>,
) -> AppResult<Json<GetSubscriptionResponse>> {
    params
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    if !user_ctx.accounts.contains(&params.account_id.to_string()) {
        tracing::warn!(
            "User {} has tried to access another account {}",
            user_ctx.email,
            &params.account_id
        );

        return Err(AppError::Unauthorized);
    }

    let di_container = state.di.clone();
    let subscription_service = di_container.resolve::<SubscriptionService>().unwrap();

    let active_subscription = subscription_service
        .get_account_active_subscription(&params.account_id)
        .await?;

    match active_subscription {
        Some(subs) => Ok(Json(GetSubscriptionResponse { data: vec![subs] })),
        None => Ok(Json(GetSubscriptionResponse { data: vec![] })),
    }
}
