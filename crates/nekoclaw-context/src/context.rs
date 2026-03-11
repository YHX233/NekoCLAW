use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::RwLock;

use crate::error::{ContextError, ContextResult};
use crate::session::{Session, SessionMessage};
use crate::storage::Storage;

pub struct ContextManager {
    storage: Arc<Storage>,
    sessions: Arc<RwLock<HashMap<String, Session>>>,
    max_context_tokens: usize,
}

impl ContextManager {
    pub async fn new(data_dir: PathBuf) -> ContextResult<Self> {
        std::fs::create_dir_all(&data_dir).ok();
        let db_path = data_dir.join("sessions.db");
        let storage = Storage::new(&db_path).await?;
        
        let sessions = Arc::new(RwLock::new(HashMap::new()));
        
        let manager = Self {
            storage: Arc::new(storage),
            sessions,
            max_context_tokens: 128000,
        };
        
        manager.load_sessions().await?;
        
        Ok(manager)
    }
    
    pub fn with_max_tokens(mut self, max_tokens: usize) -> Self {
        self.max_context_tokens = max_tokens;
        self
    }
    
    async fn load_sessions(&self) -> ContextResult<()> {
        let sessions = self.storage.list_sessions().await?;
        let needs_main = {
            let mut map = self.sessions.write();
            for session in sessions {
                map.insert(session.name.clone(), session);
            }
            !map.contains_key("main")
        };
        
        if needs_main {
            let main = Session::new("main".to_string(), "gpt-4o".to_string());
            self.create_session(main).await?;
        }
        
        Ok(())
    }
    
    pub async fn create_session(&self, session: Session) -> ContextResult<()> {
        self.storage.create_session(&session).await?;
        self.sessions.write().insert(session.name.clone(), session);
        Ok(())
    }
    
    pub fn get_session(&self, name: &str) -> Option<Session> {
        self.sessions.read().get(name).cloned()
    }
    
    pub fn list_sessions(&self) -> Vec<Session> {
        self.sessions.read().values().cloned().collect()
    }
    
    pub async fn delete_session(&self, name: &str) -> ContextResult<()> {
        if name == "main" {
            return Err(ContextError::InvalidMessage("Cannot delete main session".to_string()));
        }
        
        self.storage.delete_session(name).await?;
        self.sessions.write().remove(name);
        Ok(())
    }
    
    pub async fn add_message(&self, session_name: &str, message: SessionMessage) -> ContextResult<()> {
        let session = self
            .sessions
            .read()
            .get(session_name)
            .cloned()
            .ok_or_else(|| ContextError::SessionNotFound(session_name.to_string()))?;
        
        let mut msg = message;
        msg.session_id = session.id.clone();
        
        self.storage.add_message(&msg).await?;
        
        if let Some(tokens) = msg.tokens {
            if let Some(s) = self.sessions.write().get_mut(session_name) {
                s.message_count += 1;
                s.total_tokens += tokens;
            }
        }
        
        Ok(())
    }
    
    pub async fn get_messages(&self, session_name: &str, limit: usize) -> ContextResult<Vec<SessionMessage>> {
        let session = self
            .sessions
            .read()
            .get(session_name)
            .cloned()
            .ok_or_else(|| ContextError::SessionNotFound(session_name.to_string()))?;
        
        self.storage.get_messages(&session.id, limit).await
    }
    
    pub async fn clear_session(&self, session_name: &str) -> ContextResult<()> {
        let session = self
            .sessions
            .read()
            .get(session_name)
            .cloned()
            .ok_or_else(|| ContextError::SessionNotFound(session_name.to_string()))?;
        
        self.storage.clear_messages(&session.id).await?;
        
        if let Some(s) = self.sessions.write().get_mut(session_name) {
            s.message_count = 0;
            s.total_tokens = 0;
        }
        
        Ok(())
    }
    
    pub async fn get_context_for_llm(&self, session_name: &str) -> ContextResult<Vec<nekoclaw_llm::Message>> {
        let messages = self.get_messages(session_name, 100).await?;
        
        let llm_messages: Vec<nekoclaw_llm::Message> = messages
            .into_iter()
            .map(|m| {
                match m.role.as_str() {
                    "user" => nekoclaw_llm::Message::user(m.content),
                    "assistant" => nekoclaw_llm::Message::assistant(m.content),
                    "system" => nekoclaw_llm::Message::system(m.content),
                    "tool" => nekoclaw_llm::Message::tool_result(
                        m.tool_call_id.unwrap_or_default(),
                        m.content,
                    ),
                    _ => nekoclaw_llm::Message::user(m.content),
                }
            })
            .collect();
        
        Ok(llm_messages)
    }
}
