use appcore::{middlewares::auth::mw_auth_jwt, state::AppState};
use axum::{Router, middleware, routing::{get, post, put}};

use crate::modules::subscription::controllers::subscription::{handle_get_active_subscription, handler_cancel_subscription, handler_create_subscription};

pub fn init(app_state: &AppState) -> Router {
    Router::new()
        .route("/subs", post(handler_create_subscription))
        .route("/subs", get(handle_get_active_subscription))
        .route("/subs/cancel", put(handler_cancel_subscription))
        .layer(middleware::from_fn_with_state(app_state.clone(), mw_auth_jwt))
        .with_state(app_state.clone())
}