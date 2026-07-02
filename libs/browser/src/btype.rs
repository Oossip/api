use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum BrowserTaskType {
    YoutubeVideoCommentsSummarise,
    YoutubeShortVideoCommentsSummarise,
}

impl BrowserTaskType {
    pub fn from_str(s: &str) -> Option<BrowserTaskType> {
        match s.to_lowercase().as_str() {
            "youtube_video_comments_summarize" => {
                Some(BrowserTaskType::YoutubeVideoCommentsSummarise)
            }
            "youtube_short_video_comments_summarize" => {
                Some(BrowserTaskType::YoutubeShortVideoCommentsSummarise)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BrowserTask {
    pub id: Uuid,
    pub task_type: BrowserTaskType,

    // Mainly this will be a converted object to json
    pub payload: String,

    // In case we do have url to load before any action
    pub url: String,
}

#[derive(Debug)]
pub struct BrowserTaskResult {
    pub task_id: Uuid,
    pub browser_id: usize,
    pub payload: String,
    pub error: bool,
}
