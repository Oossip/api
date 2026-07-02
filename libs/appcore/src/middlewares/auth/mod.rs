use axum::{body::Body, extract::State, http::Request, middleware::Next, response::Response};

use crate::{
    common::{AppResult, error::app::AppError},
    middlewares::auth::ctx::AuthUserCtx,
    state::AppState,
};

pub mod ctx;

pub async fn mw_auth_jwt(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> AppResult<Response> {
    let bearer_token = req.headers()
        .get("api-token")
        .ok_or(AppError::Unauthorized)? // TODO: add custom error for best informative message
        .to_str()
        .map_err(|_e| AppError::Unauthorized)?; // TODO: add custom error for best informative

    // Validate token
    let claims = state
        .jwt_service
        .validate_access_token(bearer_token)
        .map_err(|_| AppError::Unauthorized)?;

    req.extensions_mut().insert(AuthUserCtx::from(claims));

    Ok(next.run(req).await)
}
