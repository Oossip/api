use crate::modules::auth::controllers::app::{
    login, logout, refresh_token, register, register_validate, reset_password_request,
    reset_password_validate_token,
};
use appcore::state::AppState;
use axum::{Router, routing::post};

pub fn init(app_state: &AppState) -> Router {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/register", post(register))
        .route("/auth/register/validate", post(register_validate))
        .route("/auth/token/refresh", post(refresh_token))
        .route("/auth/recover_password", post(reset_password_request))
        .route(
            "/auth/recover_password/validate",
            post(reset_password_validate_token),
        )
        .with_state(app_state.clone())
}
