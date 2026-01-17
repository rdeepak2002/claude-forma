use serde::{Deserialize, Serialize};

/// Template type for the user interface
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateType {
    /// Plan editor with Google Docs-style commenting
    PlanEditor,
    /// Custom HTML provided by Claude
    Custom,
}

/// A comment on the plan content
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Comment {
    pub id: String,
    pub selection_start: usize,
    pub selection_end: usize,
    pub highlighted_text: String,
    pub comment_text: String,
    pub author: String,
    pub timestamp: String,
    pub resolved: bool,
}

/// Data for the plan editor template
#[derive(Debug, Clone, Deserialize)]
pub struct PlanEditorData {
    /// The plan content to display
    pub plan_content: String,
    /// Existing comments to show
    #[serde(default)]
    pub existing_comments: Vec<Comment>,
}

/// Request to show a user interface
#[derive(Debug, Clone, Deserialize)]
pub struct ShowUserInterfaceRequest {
    /// Template type: "plan_editor" or "custom"
    pub template: TemplateType,
    /// Title for the interface window
    pub title: String,
    /// Data for the plan editor template (required when template="plan_editor")
    pub data: Option<PlanEditorData>,
    /// Custom HTML content (required when template="custom")
    pub custom_html: Option<String>,
    /// Timeout in seconds (default: 300)
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    300
}

/// A comment in the response, with is_new flag
#[derive(Debug, Clone, Serialize)]
pub struct CommentResponse {
    #[serde(flatten)]
    pub comment: Comment,
    pub is_new: bool,
}

/// Response data from the user interface
#[derive(Debug, Clone, Serialize, Default)]
pub struct ResponseData {
    /// Whether the plan was approved (for plan_editor)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approved: Option<bool>,
    /// Edited plan content (for plan_editor)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_content: Option<String>,
    /// All comments including new ones (for plan_editor)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<Vec<CommentResponse>>,
    /// Custom response data (for custom HTML)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_response: Option<serde_json::Value>,
}

/// Response from the show_user_interface tool
#[derive(Debug, Clone, Serialize)]
pub struct UserInterfaceResponse {
    pub success: bool,
    pub cancelled: bool,
    pub timed_out: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_data: Option<ResponseData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl UserInterfaceResponse {
    pub fn success(data: ResponseData) -> Self {
        Self {
            success: true,
            cancelled: false,
            timed_out: false,
            response_data: Some(data),
            error: None,
        }
    }

    pub fn cancelled() -> Self {
        Self {
            success: false,
            cancelled: true,
            timed_out: false,
            response_data: None,
            error: None,
        }
    }

    pub fn timed_out() -> Self {
        Self {
            success: false,
            cancelled: false,
            timed_out: true,
            response_data: None,
            error: Some("Request timed out".to_string()),
        }
    }

    pub fn error(msg: String) -> Self {
        Self {
            success: false,
            cancelled: false,
            timed_out: false,
            response_data: None,
            error: Some(msg),
        }
    }
}
