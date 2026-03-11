use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Auth {
        code: String,
        device_name: String,
        device_type: String,
    },
    
    Chat {
        session_id: Option<String>,
        content: String,
    },
    
    ToolCall {
        session_id: Option<String>,
        tool_name: String,
        arguments: serde_json::Value,
    },
    
    SessionCreate {
        name: Option<String>,
        model: Option<String>,
    },
    
    SessionSwitch {
        name: String,
    },
    
    SessionList,
    
    SessionDelete {
        name: String,
    },
    
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    AuthResult {
        success: bool,
        token: Option<String>,
        expires_at: Option<String>,
        error: Option<String>,
    },
    
    ChatResponse {
        session_id: String,
        content: String,
        done: bool,
    },
    
    ChatStream {
        session_id: String,
        delta: String,
    },
    
    ToolResult {
        session_id: String,
        tool_name: String,
        result: serde_json::Value,
        error: Option<String>,
    },
    
    SessionCreated {
        id: String,
        name: String,
    },
    
    SessionList {
        sessions: Vec<SessionInfo>,
    },
    
    SessionSwitched {
        name: String,
    },
    
    SessionDeleted {
        name: String,
    },
    
    Error {
        code: String,
        message: String,
    },
    
    Unauthorized {
        message: String,
    },
    
    Pong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub name: String,
    pub model: String,
    pub message_count: usize,
    pub token_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

impl ClientMessage {
    pub fn parse(data: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(data)
    }
    
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

impl ServerMessage {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
    
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        ServerMessage::Error {
            code: code.into(),
            message: message.into(),
        }
    }
    
    pub fn unauthorized(message: impl Into<String>) -> Self {
        ServerMessage::Unauthorized {
            message: message.into(),
        }
    }
}
