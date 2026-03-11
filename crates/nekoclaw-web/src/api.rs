use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ApiState {
    pub version: String,
    pub gateway_url: String,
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
    State(_state): State<ApiState>,
    Json(_req): Json<AuthRequest>,
) -> impl IntoResponse {
    Json(AuthResponse {
        success: false,
        token: None,
        expires_at: None,
        error: Some("Please authorize via CLI first".to_string()),
    })
}
