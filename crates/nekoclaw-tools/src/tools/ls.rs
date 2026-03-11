use async_trait::async_trait;
use serde_json::json;
use std::fs;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct LsTool;

#[async_trait]
impl Tool for LsTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "ls".to_string(),
            description: "List files and directories in a given path.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The directory to list (default: current directory)"
                    },
                    "show_hidden": {
                        "type": "boolean",
                        "description": "Show hidden files"
                    }
                },
                "required": []
            }),
            required: vec![],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let path = args["path"].as_str().unwrap_or(".");
        let show_hidden = args["show_hidden"].as_bool().unwrap_or(false);
        
        let dir = std::path::Path::new(path);
        
        if !dir.exists() {
            return Ok(ToolResult::error(format!("Directory not found: {}", path)));
        }
        
        if !dir.is_dir() {
            return Ok(ToolResult::error(format!("Not a directory: {}", path)));
        }
        
        let mut entries: Vec<serde_json::Value> = Vec::new();
        
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            
            if !show_hidden && name.starts_with('.') {
                continue;
            }
            
            let metadata = entry.metadata()?;
            let file_type = if metadata.is_dir() {
                "directory"
            } else if metadata.is_symlink() {
                "symlink"
            } else {
                "file"
            };
            
            entries.push(json!({
                "name": name,
                "type": file_type,
                "size": metadata.len(),
                "modified": chrono::DateTime::<chrono::Utc>::from(metadata.modified()?)
                    .to_rfc3339()
            }));
        }
        
        entries.sort_by(|a, b| {
            let a_type = a["type"].as_str().unwrap_or("");
            let b_type = b["type"].as_str().unwrap_or("");
            
            if a_type == "directory" && b_type != "directory" {
                std::cmp::Ordering::Less
            } else if a_type != "directory" && b_type == "directory" {
                std::cmp::Ordering::Greater
            } else {
                a["name"].as_str().unwrap_or("").cmp(b["name"].as_str().unwrap_or(""))
            }
        });
        
        Ok(ToolResult::success(json!({
            "path": path,
            "entries": entries,
            "count": entries.len()
        })))
    }
}
