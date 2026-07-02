use std::sync::Arc;

use anyhow::anyhow;
use appcore::common::{AppResult, error::app::AppError};
use tokio::sync::{
    mpsc::{self, Sender},
    watch,
};

use crate::{
    btype::{BrowserTask, BrowserTaskResult},
    config::Config,
    scheduler::Scheduler,
    supervisor::BrowserSupervisor,
};

pub mod browser;
pub mod btype;
pub mod config;
pub mod jobs;
pub mod scheduler;
pub mod supervisor;

pub struct BrowserCluster {
    task_tx: Sender<BrowserTask>,
    shutdown_tx: watch::Sender<bool>,
    handlers: Vec<tokio::task::JoinHandle<()>>,
}

impl BrowserCluster {
    pub fn new(
        browsers: Vec<(String, String)>,
        config: Arc<Config>,
        callback_tx: Sender<BrowserTaskResult>,
    ) -> Self {
        let (task_tx, task_rx) = mpsc::channel(100);
        let (finished_tx, finished_rx) = mpsc::channel(100);
        let (crashed_tx, crashed_rx) = mpsc::channel(10);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let mut browser_senders = Vec::new();
        let mut free_browsers = Vec::new();
        let mut handlers = Vec::<tokio::task::JoinHandle<()>>::new();

        for (id, (port, webui_addr)) in browsers.iter().enumerate() {
            let (tx, rx) = mpsc::channel(1);
            browser_senders.push(tx);
            free_browsers.push(id);

            let supervisor = BrowserSupervisor {
                browser_id: id,
                port: port.clone(),
                webui_addr: webui_addr.clone(),
                config: config.clone(),
            };

            let f = finished_tx.clone();
            let c = crashed_tx.clone();
            let s = shutdown_rx.clone();

            handlers.push(tokio::spawn(async move {
                match supervisor.run(rx, f, c).await {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Error Browser Supervisor {} | {}", id, e);
                    }
                };
            }));
        }

        handlers.push(tokio::spawn(async move {
            let sch = Scheduler {
                free_browsers,
                browser_senders,
                task_rx,
                finished_rx,
                callback_tx: callback_tx,
                crashed_rx,
                shutdown_rx,
            };

            match sch.run().await {
                Ok(_) => {}
                Err(e) => {
                    eprintln!("Error Browser Scheduler {} |", e);
                }
            }
        }));
        println!("[Browser Cluster] Spawned Scheduler and Supervisor for browsers...");

        Self {
            task_tx,
            shutdown_tx,
            handlers,
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn send(&self, task: BrowserTask) -> AppResult<()> {
        self.task_tx.send(task).await.map_err(|e| {
            tracing::error!("Error Browser Scheduler {} |", e);

            AppError::Internal(anyhow!("Error Sending message to channel"))
        })?;

        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn shutdown(&mut self) {
        let _ = self.shutdown_tx.send(true).map_err(|e| {
            eprintln!("Error Browser Scheduler {} |", e);

            AppError::Internal(anyhow!("Error Sending message to channel"))
        });

        // Take ownership of the handlers vector
        let handlers = std::mem::take(&mut self.handlers);

        let results = futures::future::join_all(handlers).await;

        for result in results {
            if let Err(e) = result {
                tracing::error!("Worker panicked: {:?}", e);
            }
        }
    }
}
