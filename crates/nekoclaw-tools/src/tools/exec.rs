use async_trait::async_trait;
use serde_json::json;
use std::process::Command;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct ExecTool {
    allowed_commands: Vec<String>,
    timeout_secs: u64,
}

impl Default for ExecTool {
    fn default() -> Self {
        Self {
            allowed_commands: vec![],
            timeout_secs: 300,
        }
    }
}

impl ExecTool {
    pub fn new(allowed_commands: Vec<String>, timeout_secs: u64) -> Self {
        Self {
            allowed_commands,
            timeout_secs,
        }
    }
    
    fn is_command_allowed(&self, command: &str) -> bool {
        if self.allowed_commands.is_empty() {
            return true;
        }
        
        let cmd = command.split_whitespace().next().unwrap_or("");
        self.allowed_commands.iter().any(|allowed| cmd == allowed || cmd.ends_with(&format!("/{}", allowed)))
    }
}

#[async_trait]
impl Tool for ExecTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "exec".to_string(),
            description: "Execute a shell command on the local system.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "The command to execute"
                    },
                    "timeout": {
                        "type": "integer",
                        "description": "Timeout in seconds (default: 300)"
                    },
                    "cwd": {
                        "type": "string",
                        "description": "Working directory for the command"
                    }
                },
                "required": ["command"]
            }),
            required: vec!["command".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let command = args["command"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("command is required".to_string()))?
            .to_string();
        
        if !self.is_command_allowed(&command) {
            return Ok(ToolResult::error(format!("Command not allowed: {}", command)));
        }
        
        let cwd = args["cwd"].as_str().map(|s| s.to_string());
        
        let output = tokio::task::spawn_blocking(move || {
            let mut cmd = if cfg!(target_os = "windows") {
                Command::new("cmd")
            } else {
                Command::new("sh")
            };
            
            if cfg!(target_os = "windows") {
                cmd.arg("/C").arg(&command);
            } else {
                cmd.arg("-c").arg(&command);
            }
            
            if let Some(ref dir) = cwd {
                cmd.current_dir(dir);
            }
            
            cmd.output()
        })
        .await
        .map_err(|e| ToolError::ExecutionError(e.to_string()))??;
        
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        
        Ok(ToolResult::success(json!({
            "stdout": stdout,
            "stderr": stderr,
            "exit_code": output.status.code(),
            "success": output.status.success()
        })))
    }
}
