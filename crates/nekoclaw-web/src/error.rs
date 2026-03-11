use thiserror::Error;

pub type WebResult<T> = Result<T, WebError>;

#[derive(Error, Debug)]
pub enum WebError {
    #[error("HTTP error: {0}")]
    Http(#[from] hyper::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Unauthorized")]
    Unauthorized,
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    #[error("Internal error: {0}")]
    Internal(String),
}

impl axum::response::IntoResponse for WebError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            WebError::Unauthorized => (hyper::StatusCode::UNAUTHORIZED, "Unauthorized"),
            WebError::NotFound(_) => (hyper::StatusCode::NOT_FOUND, "Not found"),
            WebError::BadRequest(_) => (hyper::StatusCode::BAD_REQUEST, "Bad request"),
            _ => (hyper::StatusCode::INTERNAL_SERVER_ERROR, "Internal error"),
        };
        
        let body = serde_json::json!({
            "error": message,
            "message": self.to_string()
        });
        
        (status, axum::Json(body)).into_response()
    }
}
