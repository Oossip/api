use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum AiNodeTaskType {
    YoutubeVideoCommentsSummarise,
}

impl AiNodeTaskType {
    pub fn from_str(s: &str) -> Option<AiNodeTaskType> {
        match s.to_lowercase().as_str() {
            "youtube_video_comments_summarize" => Some(AiNodeTaskType::YoutubeVideoCommentsSummarise),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AiNodeTask {
    pub id: Uuid,
    pub task_type: AiNodeTaskType,

    // Mainly this will be a converted object to json
    pub payload: String,
}

#[derive(Debug)]
pub struct AiNodeTaskResult {
    pub task_id: Uuid,
    pub ai_node_id: usize,
    pub payload: String,
    pub error: bool,
}
