use std::path::Path;

use sqlx::SqlitePool;

use crate::error::ContextResult;
use crate::session::{Session, SessionMessage};

pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    pub async fn new(db_path: &Path) -> ContextResult<Self> {
        let db_url = format!("sqlite:{}?mode=rwc", db_path.display());
        let pool = SqlitePool::connect(&db_url).await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                model TEXT NOT NULL,
                system_prompt TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                message_count INTEGER NOT NULL DEFAULT 0,
                total_tokens INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL,
                tokens INTEGER,
                tool_calls TEXT,
                tool_call_id TEXT,
                FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
            );
            CREATE INDEX IF NOT EXISTS idx_messages_session ON messages(session_id);
            CREATE INDEX IF NOT EXISTS idx_messages_created ON messages(created_at);
            "#,
        )
        .execute(&pool)
        .await?;
        
        Ok(Self { pool })
    }
    
    pub async fn create_session(&self, session: &Session) -> ContextResult<()> {
        sqlx::query(
            r#"
            INSERT INTO sessions (id, name, model, system_prompt, created_at, updated_at, message_count, total_tokens)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&session.id)
        .bind(&session.name)
        .bind(&session.model)
        .bind(&session.system_prompt)
        .bind(session.created_at.to_rfc3339())
        .bind(session.updated_at.to_rfc3339())
        .bind(session.message_count as i64)
        .bind(session.total_tokens as i64)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn get_session(&self, name: &str) -> ContextResult<Option<Session>> {
        let row = sqlx::query_as::<_, (String, String, String, Option<String>, String, String, i64, i64)>(
            "SELECT id, name, model, system_prompt, created_at, updated_at, message_count, total_tokens FROM sessions WHERE name = ?"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(row.map(|(id, name, model, system_prompt, created_at, updated_at, message_count, total_tokens)| {
            Session {
                id,
                name,
                model,
                system_prompt,
                created_at: created_at.parse().unwrap_or_else(|_| Utc::now()),
                updated_at: updated_at.parse().unwrap_or_else(|_| Utc::now()),
                message_count: message_count as usize,
                total_tokens: total_tokens as usize,
            }
        }))
    }
    
    pub async fn list_sessions(&self) -> ContextResult<Vec<Session>> {
        let rows = sqlx::query_as::<_, (String, String, String, Option<String>, String, String, i64, i64)>(
            "SELECT id, name, model, system_prompt, created_at, updated_at, message_count, total_tokens FROM sessions ORDER BY updated_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows
            .into_iter()
            .map(|(id, name, model, system_prompt, created_at, updated_at, message_count, total_tokens)| {
                Session {
                    id,
                    name,
                    model,
                    system_prompt,
                    created_at: created_at.parse().unwrap_or_else(|_| Utc::now()),
                    updated_at: updated_at.parse().unwrap_or_else(|_| Utc::now()),
                    message_count: message_count as usize,
                    total_tokens: total_tokens as usize,
                }
            })
            .collect())
    }
    
    pub async fn delete_session(&self, name: &str) -> ContextResult<()> {
        sqlx::query("DELETE FROM sessions WHERE name = ?")
            .bind(name)
            .execute(&self.pool)
            .await?;
        
        Ok(())
    }
    
    pub async fn add_message(&self, message: &SessionMessage) -> ContextResult<()> {
        sqlx::query(
            r#"
            INSERT INTO messages (id, session_id, role, content, created_at, tokens, tool_calls, tool_call_id)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&message.id)
        .bind(&message.session_id)
        .bind(&message.role)
        .bind(&message.content)
        .bind(message.created_at.to_rfc3339())
        .bind(message.tokens.map(|t| t as i64))
        .bind(message.tool_calls.as_ref().map(|t| t.to_string()))
        .bind(&message.tool_call_id)
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            UPDATE sessions 
            SET message_count = message_count + 1,
                total_tokens = total_tokens + ?,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(message.tokens.unwrap_or(0) as i64)
        .bind(Utc::now().to_rfc3339())
        .bind(&message.session_id)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn get_messages(&self, session_id: &str, limit: usize) -> ContextResult<Vec<SessionMessage>> {
        let rows = sqlx::query_as::<_, (String, String, String, String, String, Option<i64>, Option<String>, Option<String>)>(
            "SELECT id, session_id, role, content, created_at, tokens, tool_calls, tool_call_id FROM messages WHERE session_id = ? ORDER BY created_at DESC LIMIT ?"
        )
        .bind(session_id)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;
        
        let mut messages: Vec<SessionMessage> = rows
            .into_iter()
            .map(|(id, session_id, role, content, created_at, tokens, tool_calls, tool_call_id)| {
                SessionMessage {
                    id,
                    session_id,
                    role,
                    content,
                    created_at: created_at.parse().unwrap_or_else(|_| Utc::now()),
                    tokens: tokens.map(|t| t as usize),
                    tool_calls: tool_calls.and_then(|t| serde_json::from_str(&t).ok()),
                    tool_call_id,
                }
            })
            .collect();
        
        messages.reverse();
        Ok(messages)
    }
    
    pub async fn clear_messages(&self, session_id: &str) -> ContextResult<()> {
        sqlx::query("DELETE FROM messages WHERE session_id = ?")
            .bind(session_id)
            .execute(&self.pool)
            .await?;
        
        sqlx::query(
            "UPDATE sessions SET message_count = 0, total_tokens = 0, updated_at = ? WHERE id = ?"
        )
        .bind(Utc::now().to_rfc3339())
        .bind(session_id)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
}

use chrono::Utc;
