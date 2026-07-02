#[derive(Clone, Debug)]
pub struct Config {
    pub chatgpt_api_endpoint: String,
    pub chatgpt_api_key: String,
    pub chatgpt_model: String,
    pub max_output_token: u32,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            chatgpt_api_endpoint: std::env::var("AI_CHATGPT_API_ENDPOINT")
                .ok()
                .expect("Env variable AI_CHATGPT_API_ENDPOINT must be provided"),
            chatgpt_api_key: std::env::var("AI_CHATGPT_API_KEY")
                .ok()
                .expect("Env variable AI_CHATGPT_API_KEY must be provided"),
            chatgpt_model: std::env::var("AI_CHATGPT_MODEL")
                .ok()
                .expect("Env variable AI_CHATGPT_MODEL must be provided"),
            max_output_token: std::env::var("AI_CHATGPT_MAX_OUTPUT_TOKEN")
                .ok()
                .and_then(|p| p.parse().ok())
                .expect(
                    "Env variable  AI_CHATGPT_MAX_OUTPUT_TOKEN must be provided as an unsigned integer",
                ),
        }
    }
}
