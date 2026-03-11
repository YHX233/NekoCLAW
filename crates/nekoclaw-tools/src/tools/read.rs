use async_trait::async_trait;
use serde_json::json;
use std::path::Path;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct ReadTool;

#[async_trait]
impl Tool for ReadTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "read".to_string(),
            description: "Read the contents of a file from the local filesystem.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "file_path": {
                        "type": "string",
                        "description": "The absolute path to the file to read"
                    },
                    "offset": {
                        "type": "integer",
                        "description": "The line number to start reading from (1-based)"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "The number of lines to read"
                    }
                },
                "required": ["file_path"]
            }),
            required: vec!["file_path".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let file_path = args["file_path"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("file_path is required".to_string()))?;
        
        let offset = args["offset"].as_u64().unwrap_or(1) as usize;
        let limit = args["limit"].as_u64().unwrap_or(2000) as usize;
        
        let path = Path::new(file_path);
        
        if !path.exists() {
            return Ok(ToolResult::error(format!("File not found: {}", file_path)));
        }
        
        if !path.is_file() {
            return Ok(ToolResult::error(format!("Not a file: {}", file_path)));
        }
        
        let content = tokio::fs::read_to_string(path).await?;
        
        let lines: Vec<&str> = content.lines().collect();
        let total_lines = lines.len();
        
        let start = (offset.saturating_sub(1)).min(total_lines);
        let end = (start + limit).min(total_lines);
        
        let selected_lines = &lines[start..end];
        
        let output = selected_lines
            .iter()
            .enumerate()
            .map(|(i, line)| format!("{:>6}→{}", start + i + 1, line))
            .collect::<Vec<_>>()
            .join("\n");
        
        Ok(ToolResult::success(json!({
            "content": output,
            "total_lines": total_lines,
            "lines_returned": selected_lines.len(),
            "start_line": start + 1,
            "end_line": end
        })))
    }
}
