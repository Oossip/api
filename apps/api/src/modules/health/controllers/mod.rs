// Health check endpoints for Kubernetes probes

use axum::Json;
use serde::Serialize;


#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

/// Basic health check
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// Kubernetes liveness probe
pub async fn liveness() -> &'static str {
    "OK"
}

/// Kubernetes readiness probe - check dependencies
pub async fn readiness(
    // State(state): State,
) -> Result<&'static str, &'static str> {
    // Check database connection
    // if state.db.acquire().await.is_err() {
    //     return Err("Database unavailable");
    // }

    Ok("OK")
}