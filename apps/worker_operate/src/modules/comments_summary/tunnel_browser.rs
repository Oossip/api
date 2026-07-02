use std::sync::Arc;

use appbrowser::{
    BrowserCluster,
    btype::{BrowserTask, BrowserTaskType},
};
use appcore::{common::AppResult, state::AppState};
use appsubs::{
    domain::operation::OperationService,
    infrastructure::{
        repositories::operation_repository::OperationRepository,
        services::cached_repository::SubsCachedRepositoryService,
    },
};

use tokio::{sync::watch, time::sleep};

use crate::modules::comments_summary::config::Config;

/// Sends task to browser for processing
pub struct TunnelBrowser {
    app_state: Arc<AppState>,
    config: Arc<Config>,
    browser_cluster: BrowserCluster,
    shutdown_rx: watch::Receiver<bool>,
}

impl TunnelBrowser {
    pub fn new(
        app_state: Arc<AppState>,
        config: Arc<Config>,
        browser_cluster: BrowserCluster,
        shutdown_rx: watch::Receiver<bool>,
    ) -> Self {
        Self {
            // TODO: use arc + clone to increase only the counter ref
            app_state: app_state,
            config: config,
            browser_cluster,
            shutdown_rx,
        }
    }
}

impl TunnelBrowser {
    #[tracing::instrument(skip(self))]
    pub async fn run(&mut self) -> AppResult<()> {
        let di_container = self.app_state.di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();
        let operation_service = di_container.resolve::<OperationService>().unwrap();
        let subs_cached_repository_service = di_container
            .resolve::<SubsCachedRepositoryService>()
            .unwrap();

        sleep(tokio::time::Duration::from_secs(20)).await;

        println!("[TunnelBrowser] Running loop");

        let mut shutting_down = false;

        loop {
            tokio::select! {
                // Normal work
                result = async {
                    operation_repository.worker_find_pending_operation_task_by_operation(
                        &self.config.operation_id,
                        self.config.max_tasks,
                        None,
                    ).await
                },  if !shutting_down => {
                    if !result.is_err() {
                        let tasks_arr = result.unwrap();

                        if tasks_arr.len() == 0 {
                            // Just wait for a moment
                            println!("No tasks available to process");
                            sleep(tokio::time::Duration::from_secs(1)).await;
                        }

                        for tsk in &tasks_arr {
                            println!("Ohooooo {}", &tsk.id);
                            // Start a task run on the tas
                            let task_run = match operation_service.worker_run_operation_task(tsk).await {
                                Ok(v) => v,
                                Err(_) => {
                                    println!("[TunnelBrowser] Can't Start Task run for task: {}", tsk.id);

                                    continue;
                                }
                            };

                            println!("Task run created");

                            // Retrieve the associated operation
                            let task_operation_wrp = subs_cached_repository_service
                                .get_operation(&task_run.operation_id.to_string())
                                .await;

                            if let Some(operation) = task_operation_wrp {
                                if let Some(task_type) = BrowserTaskType::from_str(&operation.lookup_key) {
                                    // Send task to browser processor
                                    if let Some(url) = task_run.payload.get::<String>(&String::from("url")) {
                                        tracing::info!("Will process the task");
                                        println!("Run Task");
                                        match self.browser_cluster
                                            .send(BrowserTask {
                                                id: task_run.id,
                                                task_type,
                                                payload: serde_json::to_string(&task_run.payload).unwrap(),
                                                url: String::from(url.as_str().unwrap()), // Paying attention to this
                                            })
                                            .await {
                                                Ok(_) => {
                                                    println!("[TunnelBrowser] Tasks Sent Succesffully to browser");
                                                },
                                                Err(_) => {
                                                    // Nothing to do
                                                    // todo:
                                                },
                                            };

                                    } else {
                                        tracing::error!("[TunnelBrowser] Payload do not container url")
                                    }
                                } else {
                                    tracing::error!(
                                        "[TunnelBrowser] Can't find the browser task Enum from string: {}",
                                        operation.lookup_key
                                    );
                                } // Convert task type to enum
                            } else {
                                tracing::error!(
                                    "[TunnelBrowser] Can find operation id: {}, to start task processing",
                                    tsk.operation_id
                                )
                            } // Get operation
                        } // End for task loop
                    } else {
                        tracing::error!("[TunnelBrowser] Can't fetch tasks: {:?}", result.err());
                    }
                },

                _ = self.shutdown_rx.changed() => {
                    if *self.shutdown_rx.borrow() {
                        println!("[TunnelBrowser] Shutdown signal received. Stopping TunnelBrowser.");
                        self.browser_cluster.shutdown().await;

                        // TODO: Review shutting down and break
                        shutting_down = true;

                        break;
                    }
                }
            }
        }

        println!("[TunnelBrowser] Finished");

        Ok(())
    }
}
