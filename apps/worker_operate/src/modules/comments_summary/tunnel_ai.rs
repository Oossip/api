use std::{collections::HashMap, sync::Arc};

use appbrowser::btype::BrowserTaskResult;
use appcore::{common::AppResult, state::AppState};
use appsubs::{
    domain::operation::OperationService,
    infrastructure::repositories::operation_repository::OperationRepository,
};
use tokio::sync::{mpsc, watch};

use crate::modules::comments_summary::config::Config;

pub struct TunnelAi {
    app_state: Arc<AppState>,
    config: Arc<Config>,
    task_rx: mpsc::Receiver<BrowserTaskResult>,
    shutdown_rx: watch::Receiver<bool>,
}

impl TunnelAi {
    pub fn new(
        app_state: Arc<AppState>,
        config: Arc<Config>,
        task_rx: mpsc::Receiver<BrowserTaskResult>,
        shutdown_rx: watch::Receiver<bool>,
    ) -> Self {
        Self {
            // TODO: use arc + clone to increase only the counter ref
            app_state,
            config,
            task_rx,
            shutdown_rx,
        }
    }
}

impl TunnelAi {
    pub async fn run(mut self) -> AppResult<()> {
        let di_container = self.app_state.di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();
        let operation_service = di_container.resolve::<OperationService>().unwrap();

        println!("[TunnelAi] run started");

        let mut shutting_down = false;

        loop {
            tokio::select! {
                Some(task) = self.task_rx.recv(), if !shutting_down => {
                    let task_run_wrp = match operation_repository.find_operation_task_run_by_id(task.task_id, None)
                    .await {
                        Ok(task_run_wrp) => {
                            task_run_wrp
                        },
                        Err(err) => {
                            eprintln!("[TunnelAi] Error: {}", err);
                            None
                        },
                    };

                    if let Some(task_run) = task_run_wrp {
                        println!("[Tunnel AI] Payload received: {}", task.payload);

                        if (task.error) {
                            println!("[TunnelAi] Received error fro browser: {}", task.payload);
                        } else {
                            // Parse the task payload and use to complete the job


                            // TODO: implement a ai balancer to handle
                            // multiple income as Browser Balancer



                            match operation_service
                            .worker_set_opertaion_task_run_success_result(
                                &task_run,
                                HashMap::from(
                                [
                                    (String::from("data"), serde_json::from_str::<serde_json::Value>(&task.payload).unwrap()),
                                ]
                            ))
                            .await {
                                Ok(_) => {},
                                Err(err) => {
                                    eprintln!("[TunnelAi] Error: {}", err);
                                },
                            };
                        }
                    }
                }

                 // shutdown signal
                _ = self.shutdown_rx.changed() => {
                    if *self.shutdown_rx.borrow() && !shutting_down {
                        println!("📴 [TunnelAi] Tunning shutdown mode");
                        shutting_down = true;

                        // TODO: we have to review all this shutting_down and break
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}
