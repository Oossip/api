use std::str::FromStr;

use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Config {
    pub max_tasks: i32,
    pub operation_id: Uuid,
    pub browsers: Vec<(String, String)>,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            max_tasks: std::env::var("COMMENTS_SUMMARY_MAX_TASKS")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8000),
            operation_id: Uuid::from_str(
                &std::env::var("COMMENTS_SUMMARY_OPERATION_ID").ok().unwrap(),
            )
            .unwrap(),
            browsers: Config::parse_browsers(),
        }
    }

    fn parse_browsers() -> Vec<(String, String)> {
        let raw = std::env::var("COMMENTS_SUMMARY_BROWSERS")
            .expect("COMMENTS_SUMMARY_BROWSERS env var not set");

        raw.split(',')
            .map(|s| {
                let s = s.trim().to_string();

                // split on the last ':' to get the port
                let port = s
                    .rsplit_once(':')
                    .map(|(_, port)| port.to_string())
                    .expect("URL must contain a port");

                (port, s)
            })
            .collect()
    }
}
