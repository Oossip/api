// App base login

use app_auth::domain::authentication::AuthenticationService;
use appcore::{
    common::{AppResult, error::app::AppError},
    state::AppState,
};
use axum::{Json, extract::State, http::StatusCode};
use validator::Validate;

use crate::modules::auth::dtos::{
    AuthResponse, LoginRequest, RecoverPasswordRequest, RecoverPasswordValidateRequest, RefreshRequest, RegisterRequest, RegisterValidateRequest, UserInfo
};

#[tracing::instrument(skip(state, payload), fields(user.email = %payload.email))]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    let (tokens, user) = authentication_service
        .login_user(&payload.email, &payload.password)
        .await?;

    tracing::info!(user.id = %user.id, "User logged in");

    Ok(Json(AuthResponse {
        user: UserInfo {
            id: user.id,
            email: user.email,
            name: "#".to_string(), // TODO: use the user account to return the name
        },
        tokens,
    }))
}

/// Register a new user
#[tracing::instrument(skip(state, payload), fields(user.email = %payload.email))]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<()>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    authentication_service
        .create_user(&payload.email, &payload.password)
        .await?;

    Ok((StatusCode::CREATED, Json({})))
}

#[tracing::instrument(skip(state, payload))]
pub async fn register_validate(
    State(state): State<AppState>,
    Json(payload): Json<RegisterValidateRequest>,
) -> AppResult<(StatusCode, Json<()>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    authentication_service
        .create_user_validate(&payload.email, &payload.token)
        .await?;

    // INFO: User will login next
    Ok((StatusCode::CREATED, Json({})))
}

#[tracing::instrument(skip(state, payload))]
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(payload): Json<RefreshRequest>,
) -> AppResult<Json<AuthResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    let (tokens, user) = authentication_service
        .refresh_token(&payload.refresh_token)
        .await?;

    Ok(Json(AuthResponse {
        user: UserInfo {
            id: user.id,
            email: user.email,
            name: "#".to_string(), // TODO: use the user account to return the name
        },
        tokens,
    }))
}

#[tracing::instrument(skip())]
pub async fn logout(State(_state): State<AppState>) {
    // TODO: implements using the token familly revocation
    // Validate and get claims
    /* if let Ok(claims) = state.token_service.validate_refresh_token(&payload.refresh_token) {
        // Revoke the token family
        // revoke_token_family(&claims.family).await;
        tracing::info!(user.id = %claims.sub, "User logged out");
    }

    // Always return success (don't reveal if token was valid)
    Ok(StatusCode::NO_CONTENT) */
}

// Account recovery
/// Reset password request. Sends email
/// to user with a link
#[tracing::instrument(skip(state, payload))]
pub async fn reset_password_request(
    State(state): State<AppState>,
    Json(payload): Json<RecoverPasswordRequest>,
) -> AppResult<StatusCode> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    authentication_service
        .recover_password_reset(&payload.email)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get the reset token and do validation
/// only on the token
#[tracing::instrument(skip(state, payload))]
pub async fn reset_password_validate_token(
    State(state): State<AppState>,
    Json(payload): Json<RecoverPasswordValidateRequest>,
) -> AppResult<StatusCode> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Start
    let di_container = state.di.clone();
    let authentication_service = di_container.resolve::<AuthenticationService>().unwrap();

    authentication_service
        .recover_password_reset_validate(&payload.token, &payload.password)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
