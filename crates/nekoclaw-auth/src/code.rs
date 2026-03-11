use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthCodeType {
    #[serde(rename = "one_time")]
    OneTime,
    #[serde(rename = "long_term")]
    LongTerm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthCode {
    pub code: String,
    pub code_type: AuthCodeType,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub used: bool,
    pub used_at: Option<DateTime<Utc>>,
    pub used_by: Option<Uuid>,
    pub description: Option<String>,
}

impl AuthCode {
    pub fn new_one_time() -> Self {
        let code = Self::generate_numeric_code(6);
        let now = Utc::now();
        Self {
            code,
            code_type: AuthCodeType::OneTime,
            created_at: now,
            expires_at: now + Duration::minutes(5),
            used: false,
            used_at: None,
            used_by: None,
            description: None,
        }
    }
    
    pub fn new_long_term(duration_hours: i64, description: Option<String>) -> Self {
        let code = Self::generate_alphanumeric_code(16);
        let now = Utc::now();
        Self {
            code,
            code_type: AuthCodeType::LongTerm,
            created_at: now,
            expires_at: now + Duration::hours(duration_hours),
            used: false,
            used_at: None,
            used_by: None,
            description,
        }
    }
    
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
    
    pub fn is_valid(&self) -> bool {
        !self.used && !self.is_expired()
    }
    
    fn generate_numeric_code(length: usize) -> String {
        use rand::Rng;
        let mut rng = rand::rng();
        (0..length)
            .map(|_| rng.random_range(0..10).to_string())
            .collect()
    }
    
    fn generate_alphanumeric_code(length: usize) -> String {
        use rand::Rng;
        const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let mut rng = rand::rng();
        (0..length)
            .map(|_| {
                let idx = rng.random_range(0..CHARSET.len());
                CHARSET[idx] as char
            })
            .collect()
    }
    
    pub fn display_code(&self) -> String {
        match self.code_type {
            AuthCodeType::OneTime => self.code.clone(),
            AuthCodeType::LongTerm => {
                format!(
                    "{}-{}-{}-{}",
                    &self.code[0..4],
                    &self.code[4..8],
                    &self.code[8..12],
                    &self.code[12..16]
                )
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingAuthRequest {
    pub id: Uuid,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub requested_at: DateTime<Utc>,
}

impl PendingAuthRequest {
    pub fn new(ip_address: String, user_agent: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            ip_address,
            user_agent,
            requested_at: Utc::now(),
        }
    }
}
