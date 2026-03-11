use parking_lot::RwLock;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;
use chrono::Utc;

use crate::{AuthCode, AuthError, AuthResult, Claims, Device, DeviceType, JwtConfig, PendingAuthRequest, TokenInfo};

const JWT_SECRET_KEY: &[u8] = b"nekoclaw_jwt_secret_key_change_in_production";
const DEFAULT_JWT_EXPIRATION_HOURS: i64 = 24 * 7;

#[derive(Debug, Clone)]
pub struct AuthManager {
    jwt_config: JwtConfig,
    codes: Arc<RwLock<HashMap<String, AuthCode>>>,
    devices: Arc<RwLock<HashMap<Uuid, Device>>>,
    tokens: Arc<RwLock<HashMap<String, TokenInfo>>>,
    pending_requests: Arc<RwLock<Vec<PendingAuthRequest>>>,
    is_locked: Arc<RwLock<bool>>,
    db_pool: Option<SqlitePool>,
}

impl AuthManager {
    pub fn new() -> Self {
        Self::with_secret(JWT_SECRET_KEY, DEFAULT_JWT_EXPIRATION_HOURS)
    }
    
    pub fn with_secret(secret: &[u8], expiration_hours: i64) -> Self {
        Self {
            jwt_config: JwtConfig::new(secret, expiration_hours),
            codes: Arc::new(RwLock::new(HashMap::new())),
            devices: Arc::new(RwLock::new(HashMap::new())),
            tokens: Arc::new(RwLock::new(HashMap::new())),
            pending_requests: Arc::new(RwLock::new(Vec::new())),
            is_locked: Arc::new(RwLock::new(true)),
            db_pool: None,
        }
    }
    
    pub async fn with_database(db_path: &Path) -> AuthResult<Self> {
        let db_url = format!("sqlite:{}?mode=rwc", db_path.display());
        let pool = SqlitePool::connect(&db_url).await?;
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS devices (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                device_type TEXT NOT NULL,
                ip_address TEXT NOT NULL,
                user_agent TEXT,
                authorized_at TEXT NOT NULL,
                last_seen TEXT NOT NULL,
                is_revoked INTEGER NOT NULL DEFAULT 0,
                revoked_at TEXT
            );
            CREATE TABLE IF NOT EXISTS auth_codes (
                code TEXT PRIMARY KEY,
                code_type TEXT NOT NULL,
                created_at TEXT NOT NULL,
                expires_at TEXT NOT NULL,
                used INTEGER NOT NULL DEFAULT 0,
                used_at TEXT,
                used_by TEXT,
                description TEXT
            );
            CREATE TABLE IF NOT EXISTS tokens (
                token_hash TEXT PRIMARY KEY,
                device_id TEXT NOT NULL,
                device_name TEXT NOT NULL,
                issued_at TEXT NOT NULL,
                expires_at TEXT NOT NULL,
                FOREIGN KEY (device_id) REFERENCES devices(id)
            );
            "#,
        )
        .execute(&pool)
        .await?;
        
        let mut manager = Self::new();
        manager.db_pool = Some(pool);
        Ok(manager)
    }
    
    pub fn is_locked(&self) -> bool {
        *self.is_locked.read()
    }
    
    pub fn unlock(&self) {
        *self.is_locked.write() = false;
    }
    
    pub fn lock(&self) {
        *self.is_locked.write() = true;
    }
    
    pub fn generate_one_time_code(&self) -> AuthCode {
        let code = AuthCode::new_one_time();
        self.codes.write().insert(code.code.clone(), code.clone());
        code
    }
    
    pub fn generate_long_term_code(&self, duration_hours: i64, description: Option<String>) -> AuthCode {
        let code = AuthCode::new_long_term(duration_hours, description);
        self.codes.write().insert(code.code.clone(), code.clone());
        code
    }
    
    pub fn validate_code(&self, code_str: &str) -> AuthResult<AuthCode> {
        let code_str = code_str.replace('-', "");
        let codes = self.codes.read();
        
        let code = codes
            .get(&code_str)
            .ok_or(AuthError::InvalidCode)?
            .clone();
        
        if code.is_expired() {
            return Err(AuthError::CodeExpired);
        }
        
        if code.used {
            return Err(AuthError::CodeUsed);
        }
        
        Ok(code)
    }
    
    pub fn use_code(
        &self,
        code_str: &str,
        device_name: String,
        device_type: DeviceType,
        ip_address: String,
        user_agent: Option<String>,
    ) -> AuthResult<TokenInfo> {
        let code_str_normalized = code_str.replace('-', "");
        
        {
            let mut codes = self.codes.write();
            let code = codes
                .get_mut(&code_str_normalized)
                .ok_or(AuthError::InvalidCode)?;
            
            if code.is_expired() {
                return Err(AuthError::CodeExpired);
            }
            
            if code.used {
                return Err(AuthError::CodeUsed);
            }
            
            code.used = true;
            code.used_at = Some(Utc::now());
        }
        
        let device_name_str = device_name.as_str();
        let ip_address_str = ip_address.as_str();
        let device = Device::new(device_name_str, device_type, ip_address_str, user_agent);
        let device_id = device.id;
        let device_name_for_token = device.name.clone();
        
        self.devices.write().insert(device_id, device);
        
        let (token, expires_at) = self
            .jwt_config
            .generate_token(device_id, device_name)?;
        
        let token_info = TokenInfo::new(token.clone(), device_id, device_name_for_token, expires_at);
        self.tokens.write().insert(hash_token(&token), token_info.clone());
        
        self.unlock();
        
        Ok(token_info)
    }
    
    pub fn validate_token(&self, token: &str) -> AuthResult<Claims> {
        if self.is_locked() {
            return Err(AuthError::Unauthorized("Gateway is locked. Please authorize via CLI first.".to_string()));
        }
        
        let claims = self.jwt_config.validate_token(token)?;
        
        let devices = self.devices.read();
        let device = devices
            .get(&claims.device_id)
            .ok_or(AuthError::DeviceNotAuthorized)?;
        
        if device.is_revoked {
            return Err(AuthError::DeviceRevoked);
        }
        
        Ok(claims)
    }
    
    pub fn refresh_token(&self, token: &str) -> AuthResult<TokenInfo> {
        let claims = self.validate_token(token)?;
        
        let (new_token, expires_at) = self
            .jwt_config
            .refresh_token(&claims)?;
        
        let token_info = TokenInfo::new(
            new_token.clone(),
            claims.device_id,
            claims.device_name.clone(),
            expires_at,
        );
        
        self.tokens.write().insert(hash_token(&new_token), token_info.clone());
        
        Ok(token_info)
    }
    
    pub fn add_pending_request(&self, ip_address: String, user_agent: Option<String>) -> Uuid {
        let request = PendingAuthRequest::new(ip_address, user_agent);
        let id = request.id;
        self.pending_requests.write().push(request);
        id
    }
    
    pub fn get_pending_requests(&self) -> Vec<PendingAuthRequest> {
        self.pending_requests.read().clone()
    }
    
    pub fn approve_pending_request(&self, request_id: Uuid) -> AuthResult<AuthCode> {
        let mut pending = self.pending_requests.write();
        let idx = pending
            .iter()
            .position(|r| r.id == request_id)
            .ok_or(AuthError::InvalidCode)?;
        
        pending.remove(idx);
        Ok(self.generate_one_time_code())
    }
    
    pub fn reject_pending_request(&self, request_id: Uuid) -> AuthResult<()> {
        let mut pending = self.pending_requests.write();
        let idx = pending
            .iter()
            .position(|r| r.id == request_id)
            .ok_or(AuthError::InvalidCode)?;
        
        pending.remove(idx);
        Ok(())
    }
    
    pub fn list_devices(&self) -> Vec<Device> {
        self.devices.read().values().cloned().collect()
    }
    
    pub fn revoke_device(&self, device_id: Uuid) -> AuthResult<()> {
        let mut devices = self.devices.write();
        let device = devices
            .get_mut(&device_id)
            .ok_or(AuthError::DeviceNotAuthorized)?;
        
        device.revoke();
        Ok(())
    }
    
    pub fn list_codes(&self) -> Vec<AuthCode> {
        self.codes.read().values().cloned().collect()
    }
    
    pub fn cleanup_expired(&self) {
        let now = Utc::now();
        
        self.codes.write().retain(|_, c| !c.is_expired());
        
        self.tokens.write().retain(|_, t| t.expires_at > now);
    }
}

fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

impl Default for AuthManager {
    fn default() -> Self {
        Self::new()
    }
}
