use thiserror::Error;

pub type ToolResult<T> = Result<T, ToolError>;

#[derive(Error, Debug)]
pub enum ToolError {
    #[error("Tool not found: {0}")]
    NotFound(String),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Invalid arguments: {0}")]
    InvalidArguments(String),
    
    #[error("Execution error: {0}")]
    ExecutionError(String),
    
    #[error("Timeout")]
    Timeout,
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Path not allowed: {0}")]
    PathNotAllowed(String),
    
    #[error("Command not allowed: {0}")]
    CommandNotAllowed(String),
    
    #[error("Sandbox violation: {0}")]
    SandboxViolation(String),
}

impl From<std::string::FromUtf8Error> for ToolError {
    fn from(err: std::string::FromUtf8Error) -> Self {
        ToolError::ExecutionError(err.to_string())
    }
}
