use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    pub token: String,
    pub device_id: Uuid,
    pub device_name: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl TokenInfo {
    pub fn new(token: String, device_id: Uuid, device_name: String, expires_at: DateTime<Utc>) -> Self {
        Self {
            token,
            device_id,
            device_name,
            issued_at: Utc::now(),
            expires_at,
        }
    }
    
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
}
