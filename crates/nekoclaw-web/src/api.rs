use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use nekoclaw_auth::AuthManager;

#[derive(Debug, Clone)]
pub struct ApiState {
    pub version: String,
    pub gateway_url: String,
    pub auth_manager: Arc<AuthManager>,
}

#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
    pub version: String,
    pub gateway_url: String,
    pub uptime_secs: u64,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: String,
}

pub async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok"
    }))
}

pub async fn status(
    State(state): State<ApiState>,
) -> impl IntoResponse {
    Json(StatusResponse {
        status: "running".to_string(),
        version: state.version,
        gateway_url: state.gateway_url,
        uptime_secs: 0,
    })
}

pub async fn unauthorized() -> impl IntoResponse {
    (
        StatusCode::UNAUTHORIZED,
        Json(ErrorResponse {
            error: "Unauthorized".to_string(),
            code: "UNAUTHORIZED".to_string(),
        }),
    )
}

#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub code: String,
    pub device_name: String,
    pub device_type: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub token: Option<String>,
    pub expires_at: Option<String>,
    pub error: Option<String>,
}

pub async fn auth(
    State(state): State<ApiState>,
    Json(req): Json<AuthRequest>,
) -> impl IntoResponse {
    match state.auth_manager.validate_code(&req.code) {
        Ok(code) => {
            if code.is_valid() {
                let device_type = match req.device_type.as_str() {
                    "cli" => nekoclaw_auth::DeviceType::Cli,
                    "mobile" => nekoclaw_auth::DeviceType::Mobile,
                    _ => nekoclaw_auth::DeviceType::Web,
                };
                
                let token_info = state.auth_manager.use_code(
                    &req.code,
                    req.device_name,
                    device_type,
                    "unknown".to_string(),
                    None,
                );
                
                match token_info {
                    Ok(info) => {
                        Json(AuthResponse {
                            success: true,
                            token: Some(info.token),
                            expires_at: Some(info.expires_at.to_rfc3339()),
                            error: None,
                        })
                    }
                    Err(e) => {
                        Json(AuthResponse {
                            success: false,
                            token: None,
                            expires_at: None,
                            error: Some(format!("Failed to use code: {}", e)),
                        })
                    }
                }
            } else {
                Json(AuthResponse {
                    success: false,
                    token: None,
                    expires_at: None,
                    error: Some("Code has expired".to_string()),
                })
            }
        }
        Err(_) => {
            Json(AuthResponse {
                success: false,
                token: None,
                expires_at: None,
                error: Some("Invalid authorization code".to_string()),
            })
        }
    }
}
