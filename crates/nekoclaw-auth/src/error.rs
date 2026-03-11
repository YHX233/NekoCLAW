use thiserror::Error;

pub type AuthResult<T> = Result<T, AuthError>;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    
    #[error("Auth code expired")]
    CodeExpired,
    
    #[error("Auth code already used")]
    CodeUsed,
    
    #[error("Invalid auth code")]
    InvalidCode,
    
    #[error("Invalid token")]
    InvalidToken,
    
    #[error("Token expired")]
    TokenExpired,
    
    #[error("Device not authorized")]
    DeviceNotAuthorized,
    
    #[error("Device revoked")]
    DeviceRevoked,
    
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
    
    #[error("JWT error: {0}")]
    JwtError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Lock error")]
    LockError,
    
    #[error("{0}")]
    Other(String),
}

impl From<jsonwebtoken::errors::Error> for AuthError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        AuthError::JwtError(err.to_string())
    }
}
