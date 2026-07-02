use appcore::{middlewares::auth::mw_auth_jwt, state::AppState};
use axum::{Router, middleware, routing::{get, post}};

use crate::modules::operation::controllers::default::{
    handler_create_operation, handler_get_operation_reasult,
};

pub fn init(app_state: &AppState) -> Router {
    Router::new()
        .route("/operations", post(handler_create_operation))
        .route("/operations/result", get(handler_get_operation_reasult))
        .layer(middleware::from_fn_with_state(
            app_state.clone(),
            mw_auth_jwt,
        ))
        .with_state(app_state.clone())
}
