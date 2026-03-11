use async_trait::async_trait;
use serde_json::json;
use std::path::Path;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct EditTool;

#[async_trait]
impl Tool for EditTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "edit".to_string(),
            description: "Edit a file by replacing a specific string with a new string. The old_str must be a unique match in the file.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "file_path": {
                        "type": "string",
                        "description": "The absolute path to the file to edit"
                    },
                    "old_str": {
                        "type": "string",
                        "description": "The text to search for and replace"
                    },
                    "new_str": {
                        "type": "string",
                        "description": "The text to replace it with"
                    }
                },
                "required": ["file_path", "old_str", "new_str"]
            }),
            required: vec!["file_path".to_string(), "old_str".to_string(), "new_str".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let file_path = args["file_path"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("file_path is required".to_string()))?;
        
        let old_str = args["old_str"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("old_str is required".to_string()))?;
        
        let new_str = args["new_str"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("new_str is required".to_string()))?;
        
        if old_str == new_str {
            return Ok(ToolResult::error("old_str and new_str must be different"));
        }
        
        let path = Path::new(file_path);
        
        if !path.exists() {
            return Ok(ToolResult::error(format!("File not found: {}", file_path)));
        }
        
        let content = tokio::fs::read_to_string(path).await?;
        
        let count = content.matches(old_str).count();
        
        if count == 0 {
            return Ok(ToolResult::error(format!("String not found in file: {}", old_str)));
        }
        
        if count > 1 {
            return Ok(ToolResult::error(format!(
                "String appears {} times in file. Please provide a more specific string.",
                count
            )));
        }
        
        let new_content = content.replacen(old_str, new_str, 1);
        tokio::fs::write(path, &new_content).await?;
        
        Ok(ToolResult::success(json!({
            "message": format!("Successfully edited {}", file_path),
            "replacements": 1
        })))
    }
}
