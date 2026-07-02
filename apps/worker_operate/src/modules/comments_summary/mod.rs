use std::sync::Arc;

use appcore::{
    common::{AppResult, error::app::AppError},
    database::errors::DatabaseError,
    state::AppState,
};
use tokio::sync::watch;

use crate::modules::comments_summary::{config::Config, worker::CommentSummaryWorker};

pub mod config;
pub mod tunnel_result;
pub mod tunnel_ai;
pub mod tunnel_browser;
pub mod worker;

pub async fn init(
    app_state: &AppState,
    shutdown_rx: watch::Receiver<bool>,
) -> AppResult<Vec<tokio::task::JoinHandle<()>>> {
    let comment_summary_worker = CommentSummaryWorker::new(
        Arc::new(app_state.clone()),
        Arc::new(Config::from_env()),
        shutdown_rx,
    );

    println!("Comments Summary Module Constructed...");

    let mut handers = Vec::<tokio::task::JoinHandle<()>>::with_capacity(1);

    handers.push(tokio::spawn(async move {
        if let Err(e) = comment_summary_worker.run().await {
            match e {
                AppError::Database(err) => {
                    println!("{}", err);
                    tracing::error!("{}", err);

                    match err {
                        DatabaseError::ReadError(msg) => {
                            println!("Database Error: {}", msg);
                        }
                    };
                }

                _ => {}
            };
            eprintln!("[COMMENT SUMMARY WORKER] Error occured");
            // TODO: maybe we dealocate ressources here
            return;
        }
    }));

    println!("Comments Summary Module Spawned...");

    Ok(handers)
}
