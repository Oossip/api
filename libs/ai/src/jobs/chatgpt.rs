use std::sync::Arc;

use anyhow::anyhow;
use appcore::common::{AppResult, error::app::AppError};
use chat_gpt_lib_rs::{
    OpenAIClient,
    api_resources::chat::{
        ChatMessage, ChatRole, CreateChatCompletionRequest, create_chat_completion,
    },
};

use crate::config::Config;

pub struct ChatCompletion {
    client: OpenAIClient,
    model: String,
    max_output_token: u32
}

impl ChatCompletion {
    /// Initialise le client OpenAI
    pub fn new(config: Arc<Config>) -> Self {
        let client = OpenAIClient::new(Some(config.chatgpt_api_key.clone())).unwrap();

        Self {
            client,
            model: config.chatgpt_model.clone(),
            max_output_token: config.max_output_token
        }
    }

    pub async fn summarize_youtube_comments(&self, content: &str) -> AppResult<String> {
        let request = CreateChatCompletionRequest {
            model: chat_gpt_lib_rs::api_resources::models::Model::Other(self.model.clone()),
            messages: vec![
                ChatMessage {
                    role: ChatRole::System,
                    content: String::from(include_str!(
                        "instructions/sumarize_youtube_comments.txt"
                    )),
                    name: None,
                },
                ChatMessage {
                    role: ChatRole::User,
                    content: String::from(content),
                    name: None,
                },
            ],
            max_tokens: Some(256),
            ..Default::default()
        };

        let response = create_chat_completion(&self.client, &request)
            .await
            .map_err(|e| {
                tracing::error!("[Chatgpt] Can't get chat response | {}", e);

                AppError::Internal(anyhow!("Unable to get response from Chatgpt"))
            })?;

        
        let reply = response
            .choices
            .first()
            .and_then(|c| Some(c.message.clone()))
            .map(|m| m.content.clone())
            .unwrap_or_default();

        Ok(reply)
    }
}
