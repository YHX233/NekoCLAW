use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    #[serde(default)]
    pub required: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub output: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl ToolResult {
    pub fn success(output: impl Into<serde_json::Value>) -> Self {
        Self {
            success: true,
            output: output.into(),
            error: None,
        }
    }
    
    pub fn error(error: impl Into<String>) -> Self {
        Self {
            success: false,
            output: serde_json::Value::Null,
            error: Some(error.into()),
        }
    }
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn definition(&self) -> ToolDefinition;
    
    async fn execute(&self, args: serde_json::Value) -> crate::error::ToolResult<ToolResult>;
}

pub mod read;
pub mod write;
pub mod edit;
pub mod exec;
pub mod glob;
pub mod grep;
pub mod ls;
pub mod web_fetch;
pub mod web_search;

pub use read::ReadTool;
pub use write::WriteTool;
pub use edit::EditTool;
pub use exec::ExecTool;
pub use glob::GlobTool;
pub use grep::GrepTool;
pub use ls::LsTool;
pub use web_fetch::WebFetchTool;
pub use web_search::WebSearchTool;
