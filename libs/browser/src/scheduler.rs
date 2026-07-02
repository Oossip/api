use anyhow::anyhow;
use appcore::common::{AppResult, error::app::AppError};
use tokio::sync::{mpsc, watch};

use crate::{
    btype::{BrowserTask, BrowserTaskResult},
    supervisor::{BrowserCommand, BrowserFinished},
};

pub struct Scheduler {
    pub free_browsers: Vec<usize>,
    pub browser_senders: Vec<mpsc::Sender<BrowserCommand>>,
    pub task_rx: mpsc::Receiver<BrowserTask>,
    pub finished_rx: mpsc::Receiver<BrowserFinished>,
    pub callback_tx: mpsc::Sender<BrowserTaskResult>,
    pub crashed_rx: mpsc::Receiver<usize>,
    pub shutdown_rx: watch::Receiver<bool>,
}

#[allow(unreachable_code)]
impl Scheduler {
    pub async fn run(mut self) -> AppResult<()> {
        println!("📋[Browser Scheduler] Scheduler started");

        let mut shutting_down = false;

        loop {
            tokio::select! {
                Some(task) = self.task_rx.recv(), if !shutting_down && !self.free_browsers.is_empty() => {
                    let browser_id = self.free_browsers.pop().unwrap();
                    let sender = &self.browser_senders[browser_id];

                    if let Err(e) = sender.send(BrowserCommand::RunTask(task)).await {
                         eprintln!("[Browser Scheduler] Sending command task Failed: {}", e)
                    }
                }

                Some(done) = self.finished_rx.recv(), if !shutting_down => {
                    println!("✅ [Browser Scheduler] Task {} done on browser {}",
                        done.result.task_id,
                        done.browser_id
                    );

                    self.free_browsers.push(done.browser_id);

                    // Try to send the result back
                    self.callback_tx.send(done.result)
                    .await
                    .map_err(|e| { eprintln!("{}", e);  AppError::Internal(anyhow!("Sending command task Failed")) })?;

                    // all browsers idle → safe to exit
                    if shutting_down {
                        println!("✅ [Browser Scheduler] All browsers idle — shutting down");
                        break;
                    }
                }

                Some(crashed_id) = self.crashed_rx.recv(), if !shutting_down => {
                    println!("♻️ [Browser Scheduler] Browser {} recovered", crashed_id);
                    self.free_browsers.push(crashed_id);
                }

                 // shutdown signal
                _ = self.shutdown_rx.changed() => {
                    if *self.shutdown_rx.borrow() && !shutting_down {
                        println!("📴 [Browser Scheduler] Scheduler entering shutdown mode");
                        shutting_down = true;

                        // Edge case if we do not have any pending task we stop
                        if self.free_browsers.len() == self.browser_senders.len() {
                            break
                        }

                    }
                }
            }
        }

        // tell browsers to exit
        println!("Stopping browsers...");
        for tx in &self.browser_senders {
            println!("Sending Shutdown command...");
            let _ = tx.send(BrowserCommand::Shutdown).await;
            println!("Sent Shutdown command...");
        }

        Ok(())
    }
}
