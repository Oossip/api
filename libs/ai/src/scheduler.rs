use anyhow::anyhow;
use appcore::common::{AppResult, error::app::AppError};
use tokio::sync::{mpsc, watch};

use crate::{
    aitype::{AiNodeTask, AiNodeTaskResult},
    supervisor::{AiNodeCommand, AiNodeFinished},
};

pub struct AiNodeScheduler {
    pub free_ai_nodes: Vec<usize>,
    pub ai_node_senders: Vec<mpsc::Sender<AiNodeCommand>>,
    pub task_rx: mpsc::Receiver<AiNodeTask>,
    pub finished_rx: mpsc::Receiver<AiNodeFinished>,
    pub callback_tx: mpsc::Sender<AiNodeTaskResult>,
    pub crashed_rx: mpsc::Receiver<usize>,
    pub shutdown_rx: watch::Receiver<bool>,
}

#[allow(unreachable_code)]
impl AiNodeScheduler {
    pub async fn run(mut self) -> AppResult<()> {
        println!("📋[AiNode Scheduler] Scheduler started");

        let mut shutting_down = false;

        loop {
            tokio::select! {
                Some(task) = self.task_rx.recv(), if !shutting_down && !self.free_ai_nodes.is_empty() => {
                    let ai_node_id = self.free_ai_nodes.pop().unwrap();
                    let sender = &self.ai_node_senders[ai_node_id];

                    if let Err(e) = sender.send(AiNodeCommand::RunTask(task)).await {
                         eprintln!("[AiNode Scheduler] Sending command task Failed: {}", e)
                    }
                }

                Some(done) = self.finished_rx.recv(), if !shutting_down => {
                    println!("✅ [AiNode Scheduler] Task {} done on AiNode {}",
                        done.result.task_id,
                        done.ai_node_id
                    );

                    self.free_ai_nodes.push(done.ai_node_id);

                    // Try to send the result back
                    self.callback_tx.send(done.result)
                    .await
                    .map_err(|e| { eprintln!("{}", e);  AppError::Internal(anyhow!("Sending command task Failed")) })?;

                    // all AiNodes idle → safe to exit
                    if shutting_down {
                        println!("✅ [AiNode Scheduler] All AiNodes idle — shutting down");
                        break;
                    }
                }

                Some(crashed_id) = self.crashed_rx.recv(), if !shutting_down => {
                    println!("♻️ [AiNode Scheduler] AiNode {} recovered", crashed_id);
                    self.free_ai_nodes.push(crashed_id);
                }

                 // shutdown signal
                _ = self.shutdown_rx.changed() => {
                    if *self.shutdown_rx.borrow() && !shutting_down {
                        println!("📴 [AiNode Scheduler] Scheduler entering shutdown mode");
                        shutting_down = true;

                        // Edge case if we do not have any pending task we stop
                        if self.free_ai_nodes.len() == self.ai_node_senders.len() {
                            break
                        }

                    }
                }
            }
        }

        // tell AiNodes to exit
        println!("Stopping AiNodes...");
        for tx in &self.ai_node_senders {
            println!("Sending Shutdown command...");
            let _ = tx.send(AiNodeCommand::Shutdown).await;
            println!("Sent Shutdown command...");
        }

        Ok(())
    }
}
