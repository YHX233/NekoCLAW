use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use futures::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, RwLock};
use tokio_tungstenite::{accept_hdr_async, WebSocketStream};
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tracing::{error, info};

use crate::config::GatewayConfig;
use crate::error::GatewayResult;
use crate::protocol::{ClientMessage, ServerMessage, SessionInfo};

use nekoclaw_llm::{LlmClient, LlmProvider, Message, ProviderConfig};
use nekoclaw_tools::ToolExecutor;

pub type ClientId = uuid::Uuid;

pub struct Gateway {
    config: GatewayConfig,
    clients: Arc<RwLock<HashMap<ClientId, ClientInfo>>>,
    sessions: Arc<RwLock<HashMap<String, Session>>>,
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
        let listener = TcpListener::bind(&addr).await?;
        
        info!("NekoCLAW Gateway listening on {}", addr);
        info!("WebSocket URL: {}", self.config.websocket_url());
        info!("HTTP URL: {}", self.config.http_url());
        
        let mut shutdown_rx = self.broadcast_tx.subscribe();
        
        loop {
            tokio::select! {
                accept_result = listener.accept() => {
                    match accept_result {
                        Ok((stream, peer_addr)) => {
                            let gateway = self.clone();
                            tokio::spawn(async move {
                                if let Err(e) = gateway.handle_connection(stream, peer_addr).await {
                                    error!("Connection error: {}", e);
                                }
                            });
                        }
                        Err(e) => {
                            error!("Accept error: {}", e);
                        }
                    }
                }
                
                msg = shutdown_rx.recv() => {
                    if let Ok(BroadcastMessage::Shutdown) = msg {
                        info!("Gateway shutting down");
                        break;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    async fn handle_connection(
        &self,
        stream: TcpStream,
        peer_addr: SocketAddr,
    ) -> GatewayResult<()> {
        let mut user_agent = None;
        
        let ws_stream = accept_hdr_async(stream, |req: &Request, response: Response| {
            if let Some(ua) = req.headers().get("user-agent") {
                user_agent = ua.to_str().ok().map(|s| s.to_string());
            }
            Ok(response)
        })
        .await?;
        
        let client_id = uuid::Uuid::new_v4();
        let client_info = ClientInfo {
            id: client_id,
            authenticated: false,
            device_id: None,
            device_name: None,
            ip_address: peer_addr.ip().to_string(),
            user_agent: user_agent.clone(),
        };
        
        self.clients.write().await.insert(client_id, client_info.clone());
        
        info!("Client {} connected from {}", client_id, peer_addr);
        
        let _ = self.broadcast_tx.send(BroadcastMessage::ClientConnected { client_id });
        
        let result = self.handle_websocket(client_id, ws_stream).await;
        
        self.clients.write().await.remove(&client_id);
        let _ = self.broadcast_tx.send(BroadcastMessage::ClientDisconnected { client_id });
        
        info!("Client {} disconnected", client_id);
        
        result
    }
    
    async fn handle_websocket(
        &self,
        client_id: ClientId,
        ws_stream: WebSocketStream<TcpStream>,
    ) -> GatewayResult<()> {
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();
        
        while let Some(msg) = ws_receiver.next().await {
            match msg {
                Ok(WsMessage::Text(text)) => {
                    match self.handle_message(client_id, &text).await {
                        Ok(Some(response)) => {
                            ws_sender.send(WsMessage::Text(response.into())).await?;
                        }
                        Ok(None) => {}
                        Err(e) => {
                            let error_msg = ServerMessage::error("INTERNAL_ERROR", e.to_string());
                            let error_json = error_msg.to_json()?;
                            ws_sender.send(WsMessage::Text(error_json.into())).await?;
                        }
                    }
                }
                Ok(WsMessage::Ping(data)) => {
                    ws_sender.send(WsMessage::Pong(data)).await?;
                }
                Ok(WsMessage::Close(_)) => {
                    break;
                }
                Err(e) => {
                    error!("WebSocket error for client {}: {}", client_id, e);
                    break;
                }
                _ => {}
            }
        }
        
        Ok(())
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
                let response = self.handle_auth(client_id, code, device_name, device_type).await?;
                Ok(Some(response))
            }
            
            ClientMessage::Ping => {
                Ok(Some(ServerMessage::Pong.to_json()?))
            }
            
            _ if !is_authenticated => {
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
                Message::system(system_prompt),
                Message::user(&content),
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
                                Message::system(system_prompt),
                                Message::user(&content),
                                Message::assistant(response_text.as_str()),
                                Message::user(&format!("Tool result: {}", result_text)),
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
            broadcast_tx: self.broadcast_tx.clone(),
            llm_client: self.llm_client.clone(),
            tool_executor: self.tool_executor.clone(),
        }
    }
}
