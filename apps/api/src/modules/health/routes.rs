use axum::routing::{Router, get};

use crate::modules::health::controllers::{health, liveness, readiness};

pub fn init() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/health/live", get(liveness))
        .route("/health/ready", get(readiness))
}
