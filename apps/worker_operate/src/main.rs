use tokio::{signal, sync::watch};

use appcore::state::AppState;
use appcore::{common::AppResult, config::Config};

use dotenv;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod core;
mod modules;
mod shares;

#[tokio::main(flavor = "multi_thread", worker_threads = 10)]
async fn main() -> AppResult<()> {
    // Load env variables
    dotenv::from_filename(std::env::var("ENV_FILE").unwrap_or(String::from(".env.worker_operate")))
        .ok();

    // Initialize tracing for structured logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "worker_operate=debug,tokio=debug".into()),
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
    println!("Libraries initialized..");

    // Shutdown tunnel
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // Init Workers here
    let module_comments_summary_bg_task =
        modules::comments_summary::init(&state, shutdown_rx.clone()).await?;

    println!("Background task initialized, Waiting for signal..");
    // Gracefull Shutdown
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
            let _ = shutdown_tx.send(true);

            // Join handler
            let results = futures::future::join_all(module_comments_summary_bg_task).await;

            for result in results {
                if let Err(e) = result {
                    tracing::error!("Worker panicked: {:?}", e);
                }
            }
        }
        _ = terminate => {
            tracing::info!("Received SIGTERM, starting graceful shutdown");
            let _ = shutdown_tx.send(true);

            // TODO: We know it is a duplicated code

            // Join Handler
            let results = futures::future::join_all(module_comments_summary_bg_task).await;

            for result in results {
                if let Err(e) = result {
                    tracing::error!("Worker panicked: {:?}", e);
                }
            }
        }
    }

    tracing::info!("Server shutdown complete");

    Ok(())
}
