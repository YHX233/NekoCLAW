use async_trait::async_trait;
use regex::Regex;
use serde_json::json;
use std::fs::File;
use std::io::{BufRead, BufReader};

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct GrepTool;

#[async_trait]
impl Tool for GrepTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "grep".to_string(),
            description: "Search for a regex pattern in files.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "pattern": {
                        "type": "string",
                        "description": "The regex pattern to search for"
                    },
                    "path": {
                        "type": "string",
                        "description": "The file or directory to search in"
                    },
                    "glob": {
                        "type": "string",
                        "description": "Glob pattern to filter files (e.g., \"*.rs\")"
                    },
                    "case_insensitive": {
                        "type": "boolean",
                        "description": "Case insensitive search"
                    },
                    "show_line_numbers": {
                        "type": "boolean",
                        "description": "Show line numbers"
                    },
                    "max_results": {
                        "type": "integer",
                        "description": "Maximum number of results to return"
                    }
                },
                "required": ["pattern", "path"]
            }),
            required: vec!["pattern".to_string(), "path".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let pattern = args["pattern"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("pattern is required".to_string()))?;
        
        let path = args["path"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("path is required".to_string()))?;
        
        let case_insensitive = args["case_insensitive"].as_bool().unwrap_or(false);
        let show_line_numbers = args["show_line_numbers"].as_bool().unwrap_or(true);
        let max_results = args["max_results"].as_u64().unwrap_or(100) as usize;
        
        let mut regex_builder = regex::RegexBuilder::new(pattern);
        regex_builder.case_insensitive(case_insensitive);
        let regex = regex_builder
            .build()
            .map_err(|e| ToolError::InvalidArguments(format!("Invalid regex: {}", e)))?;
        
        let path = std::path::Path::new(path);
        let mut results = Vec::new();
        
        if path.is_file() {
            search_file(&regex, path, show_line_numbers, max_results, &mut results)?;
        } else if path.is_dir() {
            let glob_pattern = args["glob"].as_str();
            for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    if let Some(glob) = glob_pattern {
                        if !glob::Pattern::new(glob)
                            .map_err(|e| ToolError::InvalidArguments(e.to_string()))?
                            .matches(entry.file_name().to_str().unwrap_or(""))
                        {
                            continue;
                        }
                    }
                    if results.len() >= max_results {
                        break;
                    }
                    search_file(&regex, entry.path(), show_line_numbers, max_results - results.len(), &mut results)?;
                }
            }
        }
        
        Ok(ToolResult::success(json!({
            "matches": results,
            "count": results.len()
        })))
    }
}

fn search_file(
    regex: &Regex,
    path: &std::path::Path,
    _show_line_numbers: bool,
    max_results: usize,
    results: &mut Vec<serde_json::Value>,
) -> Result<(), ToolError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    
    for (line_num, line) in reader.lines().enumerate() {
        if results.len() >= max_results {
            break;
        }
        
        let line = line?;
        if regex.is_match(&line) {
            results.push(json!({
                "file": path.display().to_string(),
                "line_number": line_num + 1,
                "line": line
            }));
        }
    }
    
    Ok(())
}
