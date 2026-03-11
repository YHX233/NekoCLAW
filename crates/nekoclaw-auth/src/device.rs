use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Uuid,
    pub name: String,
    pub device_type: DeviceType,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub authorized_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub is_revoked: bool,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    #[serde(rename = "web")]
    Web,
    #[serde(rename = "cli")]
    Cli,
    #[serde(rename = "api")]
    Api,
    #[serde(rename = "mobile")]
    Mobile,
    #[serde(rename = "other")]
    Other,
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
                DeviceType::Web => write!(f, "web"),
                DeviceType::Cli => write!(f, "cli"),
                DeviceType::Api => write!(f, "api"),
                DeviceType::Mobile => write!(f, "mobile"),
                DeviceType::Other => write!(f, "other"),
            }
        }
    }

impl Device {
    pub fn new(
        name: &str,
        device_type: DeviceType,
        ip_address: &str,
        user_agent: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: name.to_string(),
            device_type,
            ip_address: ip_address.to_string(),
            user_agent,
            authorized_at: now,
            last_seen: now,
            is_revoked: false,
            revoked_at: None,
        }
    }
    
    pub fn update_last_seen(&mut self) {
        self.last_seen = Utc::now();
    }
    
    pub fn revoke(&mut self) {
        self.is_revoked = true;
        self.revoked_at = Some(Utc::now());
    }
}
