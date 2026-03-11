use thiserror::Error;

pub type ContextResult<T> = Result<T, ContextError>;

#[derive(Error, Debug)]
pub enum ContextError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Session not found: {0}")]
    SessionNotFound(String),
    
    #[error("Session already exists: {0}")]
    SessionExists(String),
    
    #[error("Invalid message: {0}")]
    InvalidMessage(String),
    
    #[error("Context too large")]
    ContextTooLarge,
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
