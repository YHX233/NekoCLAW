use thiserror::Error;

pub type SkillResult<T> = Result<T, SkillError>;

#[derive(Error, Debug)]
pub enum SkillError {
    #[error("Skill not found: {0}")]
    NotFound(String),
    
    #[error("Invalid skill definition: {0}")]
    InvalidDefinition(String),
    
    #[error("Skill already exists: {0}")]
    AlreadyExists(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Execution error: {0}")]
    ExecutionError(String),
}
