use std::sync::Arc;

use appcore::common::AppResult;
use futures_util::FutureExt;
use tokio::sync::mpsc;
use tokio::time::{Duration, sleep};

use crate::ai_node::AiNode;
use crate::aitype::{AiNodeTask, AiNodeTaskResult};
use crate::config::Config;

#[derive(Debug)]
pub enum AiNodeCommand {
    RunTask(AiNodeTask),
    Shutdown,
}

#[derive(Debug)]
pub struct AiNodeFinished {
    pub ai_node_id: usize,
    pub result: AiNodeTaskResult,
}

pub struct AiNodeSupervisor {
    pub ai_node_id: usize,
    pub config: Arc<Config>,
}

impl AiNodeSupervisor {
    pub async fn run(
        &self,
        rx: mpsc::Receiver<AiNodeCommand>,
        finished_tx: mpsc::Sender<AiNodeFinished>,
        crashed_tx: mpsc::Sender<usize>,
    ) -> AppResult<()> {
        println!(
            "[AiNodeSupervisor] AiNode {} starting...",
            self.ai_node_id
        );

        let mut rx = rx;

        loop {
            let mut ai_node = AiNode::new(
                &self.ai_node_id,
                self.config.clone(),
            ).unwrap();

            let result = std::panic::AssertUnwindSafe(ai_node.run(&mut rx, finished_tx.clone()))
                .catch_unwind()
                .await;

            println!("Result got");
            if result.is_err() {
                eprintln!("💥 AiNode {} crashed — restarting", self.ai_node_id);
                crashed_tx.send(self.ai_node_id).await.ok();

                sleep(Duration::from_secs(3)).await;
                continue;
            } else {
                println!("No error on handling AiNode");
            }

            break;
        }

        println!("[AiNodeSupervisor] AiNode {} Stopped...", self.ai_node_id);

        Ok(())
    }
}
