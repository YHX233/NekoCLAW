use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct GlobTool;

#[async_trait]
impl Tool for GlobTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "glob".to_string(),
            description: "Find files matching a glob pattern in a directory.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "pattern": {
                        "type": "string",
                        "description": "The glob pattern to match (e.g., \"**/*.rs\")"
                    },
                    "path": {
                        "type": "string",
                        "description": "The directory to search in (default: current directory)"
                    }
                },
                "required": ["pattern"]
            }),
            required: vec!["pattern".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let pattern = args["pattern"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("pattern is required".to_string()))?;
        
        let path = args["path"].as_str().unwrap_or(".");
        
        let matches: Vec<String> = glob::glob(&format!("{}/{}", path, pattern))
            .map_err(|e| ToolError::InvalidArguments(e.to_string()))?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.display().to_string())
            .collect();
        
        Ok(ToolResult::success(json!({
            "matches": matches,
            "count": matches.len()
        })))
    }
}
