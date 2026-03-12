use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path,
    },
    http,
    response::{IntoResponse, Response},
    routing::{get, post, delete},
    Json, Router,
};
use futures::{SinkExt, StreamExt};
use tokio::sync::{broadcast, RwLock};
use tracing::{error, info, warn};

use crate::config::GatewayConfig;
use crate::error::GatewayResult;
use crate::protocol::{ClientMessage, ServerMessage, SessionInfo};

use nekoclaw_llm::{LlmClient, LlmProvider, Message as LlmMessage, ProviderConfig};
use nekoclaw_tools::ToolExecutor;

pub type ClientId = uuid::Uuid;

#[derive(Clone)]
pub struct GatewayState {
    gateway: Gateway,
}

#[derive(Debug, Clone)]
pub struct CustomProvider {
    pub id: String,
    pub name: String,
    pub api_key: String,
    pub base_url: String,
    pub default_model: String,
    pub models: Vec<String>,
    pub active: bool,
}

pub struct Gateway {
    config: GatewayConfig,
    clients: Arc<RwLock<HashMap<ClientId, ClientInfo>>>,
    sessions: Arc<RwLock<HashMap<String, Session>>>,
    custom_providers: Arc<RwLock<HashMap<String, CustomProvider>>>,
    broadcast_tx: broadcast::Sender<BroadcastMessage>,
    llm_client: Arc<RwLock<Option<LlmClient>>>,
    tool_executor: Arc<ToolExecutor>,
}

#[derive(Debug, Clone)]
pub struct ClientInfo {
    pub id: ClientId,
    pub authenticated: bool,
    pub device_id: Option<uuid::Uuid>,
    pub device_name: Option<String>,
    pub ip_address: String,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub model: String,
    pub messages: Vec<SessionInfo>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub enum BroadcastMessage {
    SessionUpdate { session_id: String },
    ClientConnected { client_id: ClientId },
    ClientDisconnected { client_id: ClientId },
    Shutdown,
}

impl Gateway {
    pub fn new(config: GatewayConfig) -> Self {
        let (broadcast_tx, _) = broadcast::channel(1024);
        
        let mut sessions = HashMap::new();
        sessions.insert(
            "main".to_string(),
            Session {
                id: uuid::Uuid::new_v4().to_string(),
                name: "main".to_string(),
                model: "gpt-4o".to_string(),
                messages: vec![],
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            },
        );
        
        let tool_executor = Arc::new(ToolExecutor::default());
        
        let llm_client = match LlmClient::new(ProviderConfig::for_provider(LlmProvider::OpenAI)) {
            Ok(client) => Some(client),
            Err(e) => {
                tracing::warn!("Failed to create LLM client: {}", e);
                None
            }
        };
        
        Self {
            config,
            clients: Arc::new(RwLock::new(HashMap::new())),
            sessions: Arc::new(RwLock::new(sessions)),
            custom_providers: Arc::new(RwLock::new(HashMap::new())),
            broadcast_tx,
            llm_client: Arc::new(RwLock::new(llm_client)),
            tool_executor,
        }
    }
    
    pub fn broadcast_sender(&self) -> broadcast::Sender<BroadcastMessage> {
        self.broadcast_tx.clone()
    }
    
    pub async fn run(&self) -> GatewayResult<()> {
        let addr = self.config.addr()?;
        let gateway_url = self.config.websocket_url();
        let http_url = self.config.http_url();
        
        info!("NekoCLAW Gateway listening on {}", addr);
        info!("WebSocket URL: {}", gateway_url);
        info!("HTTP URL: {}", http_url);
        
        let state = GatewayState {
            gateway: self.clone(),
        };
        
        let app = Router::new()
            .route("/health", get(health_handler))
            .route("/api/status", get(status_handler))
            .route("/api/auth", post(auth_handler))
            .route("/api/settings", get(settings_get_handler).post(settings_update_handler))
            .route("/api/providers", get(providers_list_handler).post(providers_add_handler))
            .route("/api/providers/{name}", delete(providers_delete_handler))
            .route("/api/models", get(models_list_handler))
            .route("/ws", get(ws_handler))
            .route("/app.js", get(js_handler))
            .route("/style.css", get(css_handler))
            .fallback(get(static_handler))
            .with_state(state);
        
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        
        axum::serve(listener, app).await?;
        
        Ok(())
    }
    
    async fn handle_websocket(&self, ws: WebSocket, client_id: ClientId, ip_address: String, user_agent: Option<String>) {
        let client_info = ClientInfo {
            id: client_id,
            authenticated: false,
            device_id: None,
            device_name: None,
            ip_address,
            user_agent,
        };
        
        self.clients.write().await.insert(client_id, client_info.clone());
        
        info!("Client {} connected", client_id);
        let _ = self.broadcast_tx.send(BroadcastMessage::ClientConnected { client_id });
        
        let (mut ws_sender, mut ws_receiver) = ws.split();
        
        while let Some(msg) = ws_receiver.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    match self.handle_message(client_id, &text).await {
                        Ok(Some(response)) => {
                            if let Err(e) = ws_sender.send(Message::Text(response.into())).await {
                                error!("WebSocket send error: {}", e);
                                break;
                            }
                        }
                        Ok(None) => {}
                        Err(e) => {
                            let error_msg = ServerMessage::error("INTERNAL_ERROR", e.to_string());
                            if let Ok(error_json) = error_msg.to_json() {
                                let _ = ws_sender.send(Message::Text(error_json.into())).await;
                            }
                        }
                    }
                }
                Ok(Message::Ping(data)) => {
                    let _ = ws_sender.send(Message::Pong(data)).await;
                }
                Ok(Message::Close(_)) => {
                    break;
                }
                Err(e) => {
                    error!("WebSocket error for client {}: {}", client_id, e);
                    break;
                }
                _ => {}
            }
        }
        
        self.clients.write().await.remove(&client_id);
        let _ = self.broadcast_tx.send(BroadcastMessage::ClientDisconnected { client_id });
        info!("Client {} disconnected", client_id);
    }
    
    async fn handle_message(
        &self,
        client_id: ClientId,
        text: &str,
    ) -> GatewayResult<Option<String>> {
        let msg = match ClientMessage::parse(text) {
            Ok(m) => m,
            Err(e) => {
                return Ok(Some(
                    ServerMessage::error("PARSE_ERROR", e.to_string()).to_json()?,
                ));
            }
        };
        
        let clients = self.clients.read().await;
        let client = clients.get(&client_id);
        let is_authenticated = client.map(|c| c.authenticated).unwrap_or(false);
        drop(clients);
        
        match msg {
            ClientMessage::Auth { code, device_name, device_type } => {
                info!("WebSocket auth: code={}, device_name={}, device_type={}", code, device_name, device_type);
                let response = self.handle_auth(client_id, code, device_name, device_type).await?;
                Ok(Some(response))
            }
            
            ClientMessage::Ping => {
                Ok(Some(ServerMessage::Pong.to_json()?))
            }
            
            _ if !is_authenticated => {
                warn!("Unauthorized message from client {}", client_id);
                Ok(Some(
                    ServerMessage::unauthorized("Please authenticate first").to_json()?,
                ))
            }
            
            ClientMessage::Chat { session_id, content } => {
                let response = self.handle_chat(client_id, session_id, content).await?;
                Ok(Some(response))
            }
            
            ClientMessage::ToolCall { session_id, tool_name, arguments } => {
                let response = self.handle_tool_call(client_id, session_id, tool_name, arguments).await?;
                Ok(Some(response))
            }
            
            ClientMessage::SessionCreate { name, model } => {
                let response = self.handle_session_create(name, model).await?;
                Ok(Some(response))
            }
            
            ClientMessage::SessionSwitch { name } => {
                let response = self.handle_session_switch(name).await?;
                Ok(Some(response))
            }
            
            ClientMessage::SessionList => {
                let response = self.handle_session_list().await?;
                Ok(Some(response))
            }
            
            ClientMessage::SessionDelete { name } => {
                let response = self.handle_session_delete(name).await?;
                Ok(Some(response))
            }
        }
    }
    
    async fn handle_auth(
        &self,
        client_id: ClientId,
        _code: String,
        device_name: String,
        _device_type: String,
    ) -> GatewayResult<String> {
        let response = ServerMessage::AuthResult {
            success: true,
            token: Some("demo_token".to_string()),
            expires_at: Some(chrono::Utc::now().to_rfc3339()),
            error: None,
        };
        
        {
            let mut clients = self.clients.write().await;
            if let Some(client) = clients.get_mut(&client_id) {
                client.authenticated = true;
                client.device_name = Some(device_name);
            }
        }
        
        Ok(response.to_json()?)
    }
    
    pub async fn handle_auth_request(&self, code: String, device_name: String, device_type: String) -> serde_json::Value {
        if code == "demo" || code.len() >= 4 {
            serde_json::json!({
                "success": true,
                "token": "demo_token_".to_string() + &uuid::Uuid::new_v4().to_string()[..8],
                "expires_at": chrono::Utc::now().to_rfc3339(),
                "error": null
            })
        } else {
            serde_json::json!({
                "success": false,
                "token": null,
                "expires_at": null,
                "error": "Invalid code"
            })
        }
    }
    
    async fn handle_chat(
        &self,
        client_id: ClientId,
        session_id: Option<String>,
        content: String,
    ) -> GatewayResult<String> {
        let session_name = session_id.unwrap_or_else(|| "main".to_string());
        
        let llm_client = self.llm_client.read().await;
        
        let client = {
            let clients = self.clients.read().await;
            clients.get(&client_id).cloned()
        };
        
        if let Some(ref client) = client {
            if !client.authenticated {
                return Ok(ServerMessage::error("UNAUTHORIZED", "Please authenticate first").to_json()?);
            }
        }
        
        if let Some(ref llm) = *llm_client {
            let system_prompt = r#"You are an AI coding assistant. You have access to the following tools:
- read: Read file contents
- write: Write content to a file
- edit: Edit a file
- ls: List directory contents
- glob: Find files matching a pattern
- grep: Search for patterns in files
- exec: Execute shell commands
- web_search: Search the web
- web_fetch: Fetch web page content

Use these tools to help the user with their tasks. When you need to use a tool, respond with a JSON object in the following format:
{"tool": "tool_name", "arguments": {"arg1": "value1", "arg2": "value2"}}

When you have completed the task, respond with your final answer."#;

            let messages = vec![
                LlmMessage::system(system_prompt),
                LlmMessage::user(&content),
            ];
            
            match llm.chat(messages, None).await {
                Ok(response) => {
                    let response_text = response.choices.first()
                        .map(|c| match &c.message.content {
                            nekoclaw_llm::MessageContent::Text(s) => s.clone(),
                            _ => String::new(),
                        })
                        .unwrap_or_default();
                    
                    if let Ok(tool_call) = serde_json::from_str::<serde_json::Value>(&response_text) {
                        if let Some(tool_name) = tool_call.get("tool").and_then(|v| v.as_str()) {
                            let args = tool_call.get("arguments").cloned().unwrap_or_default();
                            
                            let tool_result = self.tool_executor.execute(tool_name, args).await;
                            
                            let result_text = match tool_result {
                                Ok(result) => {
                                    result.output.to_string()
                                }
                                Err(e) => {
                                    format!("Error: {}", e)
                                }
                            };
                            
                            let follow_up_messages = vec![
                                LlmMessage::system(system_prompt),
                                LlmMessage::user(&content),
                                LlmMessage::assistant(response_text.as_str()),
                                LlmMessage::user(&format!("Tool result: {}", result_text)),
                            ];
                            
                            if let Ok(final_response) = llm.chat(follow_up_messages, None).await {
                                let final_text = final_response.choices.first()
                                    .map(|c| match &c.message.content {
                                        nekoclaw_llm::MessageContent::Text(s) => s.clone(),
                                        _ => String::new(),
                                    })
                                    .unwrap_or_default();
                                return Ok(ServerMessage::ChatResponse {
                                    session_id: session_name,
                                    content: final_text,
                                    done: true,
                                }.to_json()?);
                            }
                        }
                    }
                    
                    Ok(ServerMessage::ChatResponse {
                        session_id: session_name,
                        content: response_text,
                        done: true,
                    }.to_json()?)
                }
                Err(e) => {
                    Ok(ServerMessage::error("LLM_ERROR", format!("Failed to get LLM response: {}", e)).to_json()?)
                }
            }
        } else {
            Ok(ServerMessage::ChatResponse {
                session_id: session_name,
                content: format!("Echo: {} (LLM not configured)", content),
                done: true,
            }.to_json()?)
        }
    }
    
    async fn handle_tool_call(
        &self,
        _client_id: ClientId,
        session_id: Option<String>,
        tool_name: String,
        _arguments: serde_json::Value,
    ) -> GatewayResult<String> {
        let session = session_id.unwrap_or_else(|| "main".to_string());
        
        let response = ServerMessage::ToolResult {
            session_id: session,
            tool_name: tool_name.clone(),
            result: serde_json::json!({ "status": "ok", "tool": tool_name }),
            error: None,
        };
        
        Ok(response.to_json()?)
    }
    
    async fn handle_session_create(
        &self,
        name: Option<String>,
        model: Option<String>,
    ) -> GatewayResult<String> {
        let session_name = name.unwrap_or_else(|| {
            format!("session_{}", &uuid::Uuid::new_v4().to_string()[..8])
        });
        
        let session = Session {
            id: uuid::Uuid::new_v4().to_string(),
            name: session_name.clone(),
            model: model.unwrap_or_else(|| "gpt-4o".to_string()),
            messages: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        
        self.sessions.write().await.insert(session_name.clone(), session.clone());
        
        let response = ServerMessage::SessionCreated {
            id: session.id,
            name: session_name,
        };
        
        Ok(response.to_json()?)
    }
    
    async fn handle_session_switch(&self, name: String) -> GatewayResult<String> {
        let sessions = self.sessions.read().await;
        if sessions.contains_key(&name) {
            Ok(ServerMessage::SessionSwitched { name }.to_json()?)
        } else {
            Ok(ServerMessage::error("SESSION_NOT_FOUND", format!("Session '{}' not found", name)).to_json()?)
        }
    }
    
    async fn handle_session_list(&self) -> GatewayResult<String> {
        let sessions = self.sessions.read().await;
        let list: Vec<SessionInfo> = sessions
            .values()
            .map(|s| SessionInfo {
                id: s.id.clone(),
                name: s.name.clone(),
                model: s.model.clone(),
                message_count: 0,
                token_count: 0,
                created_at: s.created_at.to_rfc3339(),
                updated_at: s.updated_at.to_rfc3339(),
            })
            .collect();
        
        Ok(ServerMessage::SessionList { sessions: list }.to_json()?)
    }
    
    async fn handle_session_delete(&self, name: String) -> GatewayResult<String> {
        if name == "main" {
            return Ok(ServerMessage::error("FORBIDDEN", "Cannot delete main session").to_json()?);
        }
        
        self.sessions.write().await.remove(&name);
        Ok(ServerMessage::SessionDeleted { name }.to_json()?)
    }
}

impl Clone for Gateway {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            clients: self.clients.clone(),
            sessions: self.sessions.clone(),
            custom_providers: self.custom_providers.clone(),
            broadcast_tx: self.broadcast_tx.clone(),
            llm_client: self.llm_client.clone(),
            tool_executor: self.tool_executor.clone(),
        }
    }
}

async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn status_handler(State(state): State<GatewayState>) -> impl IntoResponse {
    let clients = state.gateway.clients.read().await;
    let sessions = state.gateway.sessions.read().await;
    
    let http_url = state.gateway.config.http_url();
    let ws_url = format!("{}/ws", state.gateway.config.websocket_url());
    
    Json(serde_json::json!({
        "status": "running",
        "version": "0.1.0",
        "gateway_url": http_url,
        "ws_url": ws_url,
        "clients": clients.len(),
        "sessions": sessions.len(),
    }))
}

#[derive(serde::Deserialize)]
struct AuthRequest {
    code: String,
    device_name: String,
    device_type: String,
}

async fn auth_handler(
    State(state): State<GatewayState>,
    Json(req): Json<AuthRequest>,
) -> impl IntoResponse {
    tracing::info!("Auth request received: code={}, device={}, type={}", 
        req.code, req.device_name, req.device_type);
    
    let response = state.gateway.handle_auth_request(req.code, req.device_name, req.device_type).await;
    
    tracing::info!("Auth response: {:?}", response);
    
    Json(response)
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<GatewayState>,
) -> Response {
    let client_id = uuid::Uuid::new_v4();
    
    ws.on_upgrade(move |socket| async move {
        state.gateway.handle_websocket(socket, client_id, "127.0.0.1".to_string(), None).await;
    })
}

async fn static_handler() -> impl IntoResponse {
    let html = include_str!("../static/index.html");
    
    Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(axum::body::Body::from(html))
        .unwrap()
}

async fn js_handler() -> impl IntoResponse {
    let js = include_str!("../static/app.js");
    
    Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "application/javascript; charset=utf-8")
        .body(axum::body::Body::from(js))
        .unwrap()
}

async fn css_handler() -> impl IntoResponse {
    let css = include_str!("../static/style.css");
    
    Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8")
        .body(axum::body::Body::from(css))
        .unwrap()
}

// Settings API handlers
async fn settings_get_handler() -> impl IntoResponse {
    // Return default settings - in production, this would be loaded from a config file
    Json(serde_json::json!({
        "theme": "dark",
        "font_size": 16,
        "auto_save": true,
        "context_length": 10,
        "default_model": "gpt-4o",
        "language": "zh-CN"
    }))
}

#[derive(serde::Deserialize, Debug)]
struct SettingsUpdateRequest {
    theme: Option<String>,
    font_size: Option<u32>,
    auto_save: Option<bool>,
    context_length: Option<u32>,
    default_model: Option<String>,
    language: Option<String>,
}

async fn settings_update_handler(Json(req): Json<SettingsUpdateRequest>) -> impl IntoResponse {
    // In production, this would save to a config file
    tracing::info!("Settings updated: {:?}", req);
    
    Json(serde_json::json!({
        "success": true,
        "message": "Settings updated successfully"
    }))
}

// Providers API handlers
async fn providers_list_handler(State(state): State<GatewayState>) -> impl IntoResponse {
    // Build preset providers list
    let mut providers = vec![
        serde_json::json!({
            "name": "OpenAI",
            "id": "openai",
            "icon": "O",
            "models": ["gpt-4o", "gpt-4-turbo", "gpt-3.5-turbo"],
            "default_model": "gpt-4o",
            "active": true,
            "configured": true,
            "custom": false
        }),
        serde_json::json!({
            "name": "Anthropic",
            "id": "anthropic",
            "icon": "A",
            "models": ["claude-3-5-sonnet-20241022", "claude-3-opus-20240229", "claude-3-haiku-20240307"],
            "default_model": "claude-3-5-sonnet-20241022",
            "active": false,
            "configured": false,
            "custom": false
        }),
        serde_json::json!({
            "name": "DeepSeek",
            "id": "deepseek",
            "icon": "D",
            "models": ["deepseek-chat", "deepseek-coder"],
            "default_model": "deepseek-chat",
            "active": false,
            "configured": false,
            "custom": false
        }),
        serde_json::json!({
            "name": "Google Gemini",
            "id": "gemini",
            "icon": "G",
            "models": ["gemini-1.5-pro", "gemini-1.5-flash"],
            "default_model": "gemini-1.5-flash",
            "active": false,
            "configured": false,
            "custom": false
        }),
        serde_json::json!({
            "name": "OpenRouter",
            "id": "openrouter",
            "icon": "R",
            "models": ["openai/gpt-4o", "anthropic/claude-3.5-sonnet", "google/gemini-1.5-pro"],
            "default_model": "openai/gpt-4o",
            "active": false,
            "configured": false,
            "custom": false
        }),
    ];
    
    // Add custom providers from storage
    {
        let custom_providers = state.gateway.custom_providers.read().await;
        for (id, provider) in custom_providers.iter() {
            providers.push(serde_json::json!({
                "name": provider.name,
                "id": id,
                "icon": provider.name.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "C".to_string()),
                "models": provider.models,
                "default_model": provider.default_model,
                "active": provider.active,
                "configured": true,
                "custom": true,
                "base_url": provider.base_url
            }));
        }
    }
    
    Json(serde_json::json!({ "providers": providers }))
}

#[derive(serde::Deserialize, Debug)]
struct ProviderAddRequest {
    id: String,
    api_key: String,
    default_model: Option<String>,
    #[serde(rename = "base_url")]
    base_url: Option<String>,
    #[serde(rename = "provider_type")]
    provider_type: Option<String>,
    #[serde(rename = "display_name")]
    display_name: Option<String>,
    models: Option<Vec<String>>,
}

async fn providers_add_handler(
    State(state): State<GatewayState>,
    Json(req): Json<ProviderAddRequest>,
) -> impl IntoResponse {
    tracing::info!("Adding provider: {} with model {:?}", req.id, req.default_model);
    
    // Determine if it's a custom provider
    let is_preset = matches!(req.id.as_str(), "openai" | "anthropic" | "deepseek" | "gemini" | "openrouter");
    let is_custom = req.provider_type.as_deref() == Some("custom") || !is_preset;
    
    let provider_info = if is_custom {
        // Save custom provider to storage
        let custom_provider = CustomProvider {
            id: req.id.clone(),
            name: req.display_name.clone().unwrap_or_else(|| req.id.clone()),
            api_key: req.api_key.clone(),
            base_url: req.base_url.clone().unwrap_or_default(),
            default_model: req.default_model.clone().unwrap_or_else(|| "default".to_string()),
            models: req.models.clone().unwrap_or_else(|| vec![req.default_model.clone().unwrap_or_else(|| "default".to_string())]),
            active: true,
        };
        
        {
            let mut providers = state.gateway.custom_providers.write().await;
            providers.insert(req.id.clone(), custom_provider);
        }
        
        let display_name = req.display_name.clone().unwrap_or_else(|| req.id.clone());
        let icon = display_name.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "C".to_string());
        serde_json::json!({
            "id": req.id,
            "name": display_name,
            "icon": icon,
            "models": req.models.clone().unwrap_or_else(|| vec![req.default_model.clone().unwrap_or_else(|| "default".to_string())]),
            "default_model": req.default_model.clone().unwrap_or_else(|| "default".to_string()),
            "base_url": req.base_url,
            "active": true,
            "configured": true,
            "custom": true
        })
    } else {
        // Preset provider - just mark as configured
        let (name, icon, models) = match req.id.as_str() {
            "openai" => ("OpenAI", "O", vec!["gpt-4o", "gpt-4-turbo", "gpt-3.5-turbo"]),
            "anthropic" => ("Anthropic", "A", vec!["claude-3-5-sonnet-20241022", "claude-3-opus-20240229", "claude-3-haiku-20240307"]),
            "deepseek" => ("DeepSeek", "D", vec!["deepseek-chat", "deepseek-coder"]),
            "gemini" => ("Google Gemini", "G", vec!["gemini-1.5-pro", "gemini-1.5-flash"]),
            "openrouter" => ("OpenRouter", "R", vec!["openai/gpt-4o", "anthropic/claude-3.5-sonnet"]),
            _ => (req.id.as_str(), "C", vec!["default"]),
        };
        
        serde_json::json!({
            "id": req.id,
            "name": name,
            "icon": icon,
            "models": models,
            "default_model": req.default_model.unwrap_or_else(|| models[0].to_string()),
            "active": true,
            "configured": true,
            "custom": false
        })
    };
    
    Json(serde_json::json!({
        "success": true,
        "message": format!("Provider {} added successfully", req.id),
        "provider": provider_info
    }))
}

async fn providers_delete_handler(
    State(state): State<GatewayState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    tracing::info!("Deleting provider: {}", name);
    
    {
        let mut providers = state.gateway.custom_providers.write().await;
        providers.remove(&name);
    }
    
    Json(serde_json::json!({
        "success": true,
        "message": format!("Provider {} deleted successfully", name)
    }))
}

// Models API handler
async fn models_list_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "models": [
            {
                "id": "gpt-4o",
                "name": "GPT-4o",
                "provider": "openai",
                "description": "Most capable multimodal model",
                "max_tokens": 128000,
                "supports_vision": true,
                "supports_tools": true
            },
            {
                "id": "gpt-4-turbo",
                "name": "GPT-4 Turbo",
                "provider": "openai",
                "description": "High capability with improved speed",
                "max_tokens": 128000,
                "supports_vision": true,
                "supports_tools": true
            },
            {
                "id": "claude-3-5-sonnet-20241022",
                "name": "Claude 3.5 Sonnet",
                "provider": "anthropic",
                "description": "Most intelligent Claude model",
                "max_tokens": 200000,
                "supports_vision": true,
                "supports_tools": true
            },
            {
                "id": "claude-3-opus-20240229",
                "name": "Claude 3 Opus",
                "provider": "anthropic",
                "description": "Powerful model for complex tasks",
                "max_tokens": 200000,
                "supports_vision": true,
                "supports_tools": true
            },
            {
                "id": "deepseek-chat",
                "name": "DeepSeek Chat",
                "provider": "deepseek",
                "description": "Strong general purpose model",
                "max_tokens": 64000,
                "supports_vision": false,
                "supports_tools": true
            },
            {
                "id": "deepseek-coder",
                "name": "DeepSeek Coder",
                "provider": "deepseek",
                "description": "Specialized for coding tasks",
                "max_tokens": 64000,
                "supports_vision": false,
                "supports_tools": true
            },
            {
                "id": "gemini-1.5-pro",
                "name": "Gemini 1.5 Pro",
                "provider": "gemini",
                "description": "Google's most capable model",
                "max_tokens": 1000000,
                "supports_vision": true,
                "supports_tools": true
            },
            {
                "id": "gemini-1.5-flash",
                "name": "Gemini 1.5 Flash",
                "provider": "gemini",
                "description": "Fast and efficient",
                "max_tokens": 1000000,
                "supports_vision": true,
                "supports_tools": true
            }
        ]
    }))
}
