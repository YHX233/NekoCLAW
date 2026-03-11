use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::WebError;

#[derive(Clone)]
pub struct AuthState {
    pub is_locked: bool,
}

pub async fn auth_middleware(
    State(auth_state): State<AuthState>,
    request: Request,
    next: Next,
) -> Result<Response, WebError> {
    if auth_state.is_locked {
        let path = request.uri().path();
        
        if path.starts_with("/api/auth") || path == "/health" {
            return Ok(next.run(request).await);
        }
        
        if let Some(auth_header) = request.headers().get("Authorization") {
            if let Ok(auth_str) = auth_header.to_str() {
                if auth_str.starts_with("Bearer ") {
                    return Ok(next.run(request).await);
                }
            }
        }
        
        return Err(WebError::Unauthorized);
    }
    
    Ok(next.run(request).await)
}

pub async fn require_auth(
    request: Request,
    next: Next,
) -> Result<Response, WebError> {
    if let Some(auth_header) = request.headers().get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                return Ok(next.run(request).await);
            }
        }
    }
    
    Err(WebError::Unauthorized)
}
