use std::sync::Arc;

use appcore::common::AppResult;
use futures_util::FutureExt;
use tokio::sync::mpsc;
use tokio::time::{Duration, sleep};

use crate::browser::Browser;
use crate::btype::{BrowserTask, BrowserTaskResult};
use crate::config::Config;

#[derive(Debug)]
pub enum BrowserCommand {
    // RunJob {
    //     job: Box<dyn BrowserJob<P>>,
    //     payload: P,
    // },
    RunTask(BrowserTask),
    Shutdown,
}

#[derive(Debug)]
pub struct BrowserFinished {
    pub browser_id: usize,
    pub result: BrowserTaskResult,
}

pub struct BrowserSupervisor {
    pub browser_id: usize,
    pub port: String,
    pub webui_addr: String,
    pub config: Arc<Config>,
}

impl BrowserSupervisor {
    pub async fn run(
        &self,
        rx: mpsc::Receiver<BrowserCommand>,
        finished_tx: mpsc::Sender<BrowserFinished>,
        crashed_tx: mpsc::Sender<usize>,
    ) -> AppResult<()> {
        println!(
            "[BrowserSupervisor] Browser {} starting...",
            self.browser_id
        );

        let mut rx = rx;

        loop {
            let mut browser = Browser::new(
                &self.browser_id,
                &self.port,
                &self.webui_addr,
                self.config.clone(),
            )
            .await?;

            let result = std::panic::AssertUnwindSafe(browser.run(&mut rx, finished_tx.clone()))
                .catch_unwind()
                .await;

            println!("Result got");
            if result.is_err() {
                eprintln!("💥 Browser {} crashed — restarting", self.browser_id);
                crashed_tx.send(self.browser_id).await.ok();

                sleep(Duration::from_secs(3)).await;
                continue;
            } else {
                println!("No error on handling browser");
            }

            break;
        }

        println!("[BrowserSupervisor] Browser {} Stopped...", self.browser_id);

        Ok(())
    }
}
