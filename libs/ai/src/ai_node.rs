use std::sync::Arc;

use appcore::common::AppResult;
use tokio::sync::mpsc;

use crate::{
    aitype::{AiNodeTaskResult, AiNodeTaskType},
    config::Config,
    jobs,
    supervisor::{AiNodeCommand, AiNodeFinished},
};

pub struct AiNode {
    pub id: usize,
    pub config: Arc<Config>,
    chat_gpt: jobs::chatgpt::ChatCompletion,
}

impl AiNode {
    pub fn new(id: &usize, config: Arc<Config>) -> AppResult<Self> {
        let chat_gpt = jobs::chatgpt::ChatCompletion::new(config.clone());
        Ok(Self {
            id: *id,
            config,
            chat_gpt,
        })
    }
}

impl AiNode {
    #[tracing::instrument(skip(self, rx, finished_tx))]
    pub async fn run(
        &mut self,
        rx: &mut mpsc::Receiver<AiNodeCommand>,
        finished_tx: mpsc::Sender<AiNodeFinished>,
    ) {
        println!("🚀 AiNode {} started", self.id);

        while let Some(cmd) = rx.recv().await {
            println!("[AiNode] Received Command");

            match &cmd {
                AiNodeCommand::RunTask(task) => {
                    println!("Runnin task");
                    if task.task_type == AiNodeTaskType::YoutubeVideoCommentsSummarise {

                        // TODO: here get the payload
                        // Trunk the message and adapt it to the context length authorized

                        match self
                            .chat_gpt
                            .summarize_youtube_comments(&String::from(
                                "TODO: Load extracted text here",
                            ))
                            .await
                        {
                            Ok(texts) => {
                                if let Err(error) = finished_tx
                                    .send(AiNodeFinished {
                                        ai_node_id: self.id,
                                        result: AiNodeTaskResult {
                                            error: false,
                                            task_id: task.id,
                                            ai_node_id: self.id,
                                            payload: serde_json::to_string(&texts).unwrap(), // todo: fill this value
                                        },
                                    })
                                    .await
                                {
                                    println!("Error {}", error);
                                    tracing::error!(
                                        "Error While sending youtube summeriez ai Result Message [ {}",
                                        error
                                    );
                                } else {
                                    println!(
                                        "AiNode process youtube video summarize successfully {:?} task {}",
                                        &cmd, task.id
                                    );
                                }
                            }

                            // Error while processing comments from  video whit ai
                            Err(err) => {
                                // Todo Do something
                                tracing::error!("Task {} | {}", task.id, err);
                                println!("Error: {}", err);

                                if let Err(error) = finished_tx
                                    .send(AiNodeFinished {
                                        ai_node_id: self.id,
                                        result: AiNodeTaskResult {
                                            error: true,
                                            task_id: task.id,
                                            ai_node_id: self.id,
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
                                        "AiNode send error successfully {:?} task {}",
                                        &cmd, task.id
                                    );
                                }
                            } // Error while executing ai runtime
                        };
                    }
                    // [END] Youtube video summarize
                }

                AiNodeCommand::Shutdown => {
                    println!("[AiNode] Received shutdown command...");
                    break;
                }
            }
        }

        println!("[AiNode] AiNode {} is stopping", self.id);
        // We do not have somthing special to be done here as shutdown command
        println!("[AiNode] has stopped successfully");
    }
}
