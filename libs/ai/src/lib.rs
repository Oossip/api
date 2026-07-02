use std::sync::{Arc};
use anyhow::anyhow;
use appcore::common::{AppResult, error::app::AppError};
use tokio::sync::{mpsc, watch};

use crate::{aitype::{AiNodeTask, AiNodeTaskResult}, config::Config, scheduler::AiNodeScheduler, supervisor::AiNodeSupervisor};

pub mod aitype;
pub mod ai_node;
pub mod config;
pub mod scheduler;
pub mod supervisor;
pub mod jobs;

pub struct AiCluster {
    task_tx: mpsc::Sender<AiNodeTask>,
    shutdown_tx: watch::Sender<bool>,
    handlers: Vec<tokio::task::JoinHandle<()>>,
}


impl  AiCluster {
    pub fn new(
        instance_count: usize,
        config: Arc<Config>,
        callback_tx: mpsc::Sender<AiNodeTaskResult>,
    ) -> Self {
        let (task_tx, task_rx) = mpsc::channel(100);
        let (finished_tx, finished_rx) = mpsc::channel(100);
        let (crashed_tx, crashed_rx) = mpsc::channel(10);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let mut ai_node_senders = Vec::new();
        let mut free_ai_nodes = Vec::new();
        let mut handlers = Vec::<tokio::task::JoinHandle<()>>::new();

        for id in 0..instance_count {
            let (tx, rx) = mpsc::channel(1);
            ai_node_senders.push(tx);
            free_ai_nodes.push(id);

            let supervisor = AiNodeSupervisor {
                ai_node_id: id,
                config: config.clone(),
            };

            let f = finished_tx.clone();
            let c = crashed_tx.clone();
            // let s = shutdown_rx.clone();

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
            let sch = AiNodeScheduler {
                free_ai_nodes,
                ai_node_senders,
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
}

impl  AiCluster {
    
    #[tracing::instrument(skip(self))]
    pub async fn send(&self, task: AiNodeTask) -> AppResult<()> {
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