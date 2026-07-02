use std::net::SocketAddr;
use tokio::signal;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use appcore::config::Config;
use appcore::state::AppState;

use axum::Router;
use dotenv;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod core;
mod modules;
mod shares;

#[tokio::main]
async fn main() {
    // Load env variables
    dotenv::from_filename(std::env::var("ENV_FILE").unwrap_or(String::from(".env"))).ok();

    // Initialize tracing for structured logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    // Load configuration
    let config = Config::from_env();

    // Create application state
    let state = AppState::new(&config).await;

    // Libraries (other than appcore)
    app_auth::init(&state).await;
    appsubs::init(&state).await;

    // Build router with all routes and middleware
    let app = build_router(&state);

    // TODO: use the host and port from the config
    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));

    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    tracing::info!("Server shutdown complete");
}

/// Build the application router with all middleware
fn build_router(state: &AppState) -> Router {
    Router::new()
        // Mount route modules
        .merge(modules::auth::routes::init(state))
        .merge(modules::account::routes::init(state))
        .merge(modules::subscription::routes::init(state))
        .merge(modules::payment::routes::init(state))
        .merge(modules::operation::routes::init(state))
        .merge(modules::health::routes::init())
        // Apply middleware layers (order matters - bottom to top execution)
        .layer(CompressionLayer::new())
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &axum::http::Request<_>| {
                let request_id = request
                    .headers()
                    .get("x-request-id")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("unknown");

                tracing::info_span!(
                    "http_request",
                    method = %request.method(),
                    uri = %request.uri(),
                    request_id = %request_id,
                )
            }),
        )
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(TimeoutLayer::new(std::time::Duration::from_secs(30)))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
    // .with_state(state.clone())
}

/// Handle graceful shutdown signals
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C, starting graceful shutdown");
        }
        _ = terminate => {
            tracing::info!("Received SIGTERM, starting graceful shutdown");
        }
    }
}
