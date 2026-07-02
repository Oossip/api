use crate::btype::{BrowserTaskResult, BrowserTaskType};
use crate::config::Config;
use crate::supervisor::{BrowserCommand, BrowserFinished};
use anyhow::anyhow;
use appcore::common::AppResult;
use appcore::common::error::app::AppError;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use thirtyfour::prelude::*;
use tokio::sync::mpsc;
use tokio::time::{Duration, sleep};

pub struct Browser {
    pub id: usize,
    pub web_driver: Option<WebDriver>,
    pub config: Arc<Config>,
}

impl Browser {
    pub async fn new(
        id: &usize,
        port: &str,
        webui_addr: &str,
        config: Arc<Config>,
    ) -> AppResult<Self> {
        // Start ChromeDriver
        let child = Command::new(config.driver_path.clone())
            .args([format!("--port={}", port)])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect(" Failed to start chromedriver");

        let pid = child.id();

        // Write PID to a file
        let mut file = File::create(
            PathBuf::from(config.pid_folder_path.clone())
                .join(format!("browser_instance_{}.pid", pid)),
        )
        .expect("Failed to create pid file");
        writeln!(file, "{}", pid).expect("Failed to write pid");

        println!("ChromeDriver started with PID {}", pid);

        // We use tokio sleep here
        sleep(Duration::from_secs(3)).await;

        // Launch browser (headless mode)
        let mut caps = DesiredCapabilities::chrome();
        if caps
            .add_arg("--headless")
            .and_then(|_| caps.add_arg("--no-sandbox"))
            .and_then(|_| caps.add_arg("--mute-audio"))
            .and_then(|_| caps.add_arg("--disable-gpu"))
            .and_then(|_| caps.add_arg("--window-size=1280,900"))
            .is_err()
        {
            tracing::error!(
                "Can't Start chrome browser browser fails adding capability argument on webdriver"
            );
            std::process::exit(1);
        }

        let driver = WebDriver::new(webui_addr, caps).await.map_err(|e| {
            tracing::error!("{}", e);
            AppError::Internal(anyhow!("Can't start webdriver"))
        })?;

        println!("Browser started successfully");

        Ok(Self {
            id: *id,
            web_driver: Some(driver),
            config: config.clone(),
        })
    }
}

impl Browser {
    pub async fn close(&mut self) -> AppResult<()> {
        if let Some(driver) = self.web_driver.take() {
            match driver.close_window().await {
                Ok(_) => {
                    println!("WebDriver Original Window closed successfully");
                }
                Err(e) => {
                    tracing::error!("Failed to close WebDriver Original Window: {e}");
                }
            };

            match driver.quit().await {
                Ok(_) => {
                    println!("WebDriver closed successfully");
                }
                Err(e) => {
                    tracing::error!("Failed to close WebDriver: {e}");
                }
            };

            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }

        Ok(())
    }

    #[tracing::instrument(skip(self, rx, finished_tx))]
    pub async fn run(
        &mut self,
        rx: &mut mpsc::Receiver<BrowserCommand>,
        finished_tx: mpsc::Sender<BrowserFinished>,
    ) {
        println!("🚀 Browser {} started", self.id);

        while let Some(cmd) = rx.recv().await {
            println!("[Browser] Received Command");

            if let Some(driver) = self.web_driver.take() {
                println!("In matchin");
                match &cmd {
                    BrowserCommand::RunTask(task) => {
                        println!("Runnin task");
                        if task.task_type == BrowserTaskType::YoutubeVideoCommentsSummarise {
                            match crate::jobs::functions::grab_youtube_video_comments(
                                &driver, &task.url,
                            )
                            .await
                            {
                                Ok(texts) => {
                                    if let Err(error) = finished_tx
                                        .send(BrowserFinished {
                                            browser_id: self.id,
                                            result: BrowserTaskResult {
                                                error: false,
                                                task_id: task.id,
                                                browser_id: self.id,
                                                payload: serde_json::to_string(&texts).unwrap(), // todo: fill this value
                                            },
                                        })
                                        .await
                                    {
                                        println!("Error {}", error);
                                        tracing::error!(
                                            "Error WHile sending youtube video comment Result Message [ {}",
                                            error
                                        );
                                    } else {
                                        println!(
                                            "Browser process youtube video successfully {:?} task {}",
                                            &cmd, task.id
                                        );
                                    }
                                }

                                // Error while extracting comments from  video
                                Err(err) => {
                                    // Todo Do something
                                    tracing::error!("Task {} | {}", task.id, err);
                                    println!("Error: {}", err);

                                    if let Err(error) = finished_tx
                                        .send(BrowserFinished {
                                            browser_id: self.id,
                                            result: BrowserTaskResult {
                                                error: true,
                                                task_id: task.id,
                                                browser_id: self.id,
                                                payload: format!("{}", err),
                                            },
                                        })
                                        .await
                                    {
                                        tracing::error!(
                                            "Error WHile sending youtube video comment Result Message | {}",
                                            error
                                        );
                                    } else {
                                        println!(
                                            "Browser send error successfully {:?} task {}",
                                            &cmd, task.id
                                        );
                                    }
                                }
                            };
                        }
                        // [END] Youtube video summarize

                        // [START] Youtube Short video summarize
                        else if task.task_type
                            == BrowserTaskType::YoutubeShortVideoCommentsSummarise
                        {
                            match crate::jobs::functions::grab_youtube_short_comments(
                                &driver, &task.url,
                            )
                            .await
                            {
                                Ok(texts) => {
                                    if let Err(error) = finished_tx
                                        .send(BrowserFinished {
                                            browser_id: self.id,
                                            result: BrowserTaskResult {
                                                error: false,
                                                task_id: task.id,
                                                browser_id: self.id,
                                                payload: serde_json::to_string(&texts).unwrap(), // todo: fill this value
                                            },
                                        })
                                        .await
                                    {
                                        tracing::error!(
                                            "Error While sending short comments Result Message"
                                        );
                                        tracing::error!("{}", error);
                                    } else {
                                        println!(
                                            "Browser process short youtube successfully {:?} task {}",
                                            cmd, &task.id
                                        );
                                    }
                                }
                                // Error while grabing comments on shorts video
                                Err(err) => {
                                    // Todo Do something
                                    tracing::error!("Cmd {:?} | Task {} | {}", cmd, &task.id, err);

                                    if let Err(error) = finished_tx
                                        .send(BrowserFinished {
                                            browser_id: self.id,
                                            result: BrowserTaskResult {
                                                error: true,
                                                task_id: task.id,
                                                browser_id: self.id,
                                                payload: String::from("error"),
                                            },
                                        })
                                        .await
                                    {
                                        tracing::error!(
                                            "Error WHile sending youtube video comment Error Result Message"
                                        );
                                        tracing::error!("{}", error);
                                    } else {
                                        println!(
                                            "Browser send error successfully {:?} task {}",
                                            &cmd, task.id
                                        );
                                    }
                                }
                            };
                        }
                    }
                    BrowserCommand::Shutdown => {
                        println!("[Browser] Received shutdown command...");
                        break;
                    }
                }

                self.web_driver = Some(driver);
            } else {
                println!("[Browser] no web_driver found");
                tracing::error!("[Browser] No driver to use for the received command");
            }
        }

        println!("[Browser] browser {} is stopping", self.id);

        if let Err(e) = self.close().await {
            tracing::error!("[Browser] Browser can't be stopped: {}", e);
        } else {
            println!("[Browser] has stopped successfully");
        }
    }
}
