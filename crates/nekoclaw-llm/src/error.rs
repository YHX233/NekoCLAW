use thiserror::Error;

pub type LlmResult<T> = Result<T, LlmError>;

#[derive(Error, Debug)]
pub enum LlmError {
    #[error("HTTP request error: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("Stream error: {0}")]
    StreamError(String),
    
    #[error("API error: {0}")]
    ApiError(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Invalid response: {0}")]
    InvalidResponse(String),
    
    #[error("Model not found: {0}")]
    ModelNotFound(String),
    
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    
    #[error("Timeout")]
    Timeout,
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
}

impl From<std::io::Error> for LlmError {
    fn from(err: std::io::Error) -> Self {
        LlmError::StreamError(err.to_string())
    }
}
