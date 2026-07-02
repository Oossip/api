use appcore::{middlewares::auth::mw_auth_jwt, state::AppState};
use axum::{
    Router, middleware,
    routing::{get, post},
};

use crate::modules::account::controllers::default::{
    handler_get_accounts, update_account_user_info, update_password,
};

pub fn init(app_state: &AppState) -> Router {
    Router::new()
        .route("/account/password_update", post(update_password))
        .route("/account/profile", post(update_account_user_info))
        .route("/account/list", get(handler_get_accounts))
        .layer(middleware::from_fn_with_state(
            app_state.clone(),
            mw_auth_jwt,
        ))
        .with_state(app_state.clone())
}
