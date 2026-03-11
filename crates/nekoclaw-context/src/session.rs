use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub model: String,
    pub system_prompt: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub message_count: usize,
    pub total_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMessage {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub tokens: Option<usize>,
    pub tool_calls: Option<serde_json::Value>,
    pub tool_call_id: Option<String>,
}

impl Session {
    pub fn new(name: String, model: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            model,
            system_prompt: None,
            created_at: now,
            updated_at: now,
            message_count: 0,
            total_tokens: 0,
        }
    }
    
    pub fn with_system_prompt(mut self, prompt: String) -> Self {
        self.system_prompt = Some(prompt);
        self
    }
}

impl SessionMessage {
    pub fn new(session_id: String, role: String, content: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            session_id,
            role,
            content,
            created_at: Utc::now(),
            tokens: None,
            tool_calls: None,
            tool_call_id: None,
        }
    }
    
    pub fn user(session_id: String, content: String) -> Self {
        Self::new(session_id, "user".to_string(), content)
    }
    
    pub fn assistant(session_id: String, content: String) -> Self {
        Self::new(session_id, "assistant".to_string(), content)
    }
    
    pub fn system(session_id: String, content: String) -> Self {
        Self::new(session_id, "system".to_string(), content)
    }
    
    pub fn tool(session_id: String, tool_call_id: String, content: String) -> Self {
        let mut msg = Self::new(session_id, "tool".to_string(), content);
        msg.tool_call_id = Some(tool_call_id);
        msg
    }
    
    pub fn with_tokens(mut self, tokens: usize) -> Self {
        self.tokens = Some(tokens);
        self
    }
    
    pub fn with_tool_calls(mut self, tool_calls: serde_json::Value) -> Self {
        self.tool_calls = Some(tool_calls);
        self
    }
}
