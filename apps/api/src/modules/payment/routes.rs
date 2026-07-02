use appcore::{middlewares::auth::mw_auth_jwt, state::AppState};
use axum::{Router, middleware, routing::post};

use crate::modules::payment::controllers::{
    payments::{handler_cancel_payment, handler_one_time_payment_init, handler_payment_init},
    webhook::handler_payment_webhook,
};

pub fn init(app_state: &AppState) -> Router {
    Router::new()
        .merge(
            Router::new()
                .route(
                    // TODO: add security to allow only localhost and the remote gateway
                    "/payments/webhook",
                    post(handler_payment_webhook),
                )
                .with_state(app_state.clone()),
        )
        .merge(
            Router::new()
                .route("/payments", post(handler_payment_init))
                .route("/payments/credits", post(handler_one_time_payment_init))
                .route("/payments/cancel", post(handler_cancel_payment))
                .layer(middleware::from_fn_with_state(
                    app_state.clone(),
                    mw_auth_jwt,
                ))
                .with_state(app_state.clone()),
        )
}
