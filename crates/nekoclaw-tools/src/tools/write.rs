use async_trait::async_trait;
use serde_json::json;
use std::path::Path;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct WriteTool;

#[async_trait]
impl Tool for WriteTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "write".to_string(),
            description: "Write content to a file on the local filesystem. Creates the file if it doesn't exist, overwrites if it does.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "file_path": {
                        "type": "string",
                        "description": "The absolute path to the file to write"
                    },
                    "content": {
                        "type": "string",
                        "description": "The content to write to the file"
                    }
                },
                "required": ["file_path", "content"]
            }),
            required: vec!["file_path".to_string(), "content".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let file_path = args["file_path"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("file_path is required".to_string()))?;
        
        let content = args["content"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("content is required".to_string()))?;
        
        let path = Path::new(file_path);
        
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        tokio::fs::write(path, content).await?;
        
        Ok(ToolResult::success(json!({
            "message": format!("Successfully wrote {} bytes to {}", content.len(), file_path),
            "bytes_written": content.len()
        })))
    }
}
