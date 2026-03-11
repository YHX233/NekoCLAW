use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AuthError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub device_id: Uuid,
    pub device_name: String,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Clone)]
pub struct JwtConfig {
    secret: Vec<u8>,
    expiration_hours: i64,
}

impl std::fmt::Debug for JwtConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JwtConfig")
            .field("expiration_hours", &self.expiration_hours)
            .finish()
    }
}

impl JwtConfig {
    pub fn new(secret: &[u8], expiration_hours: i64) -> Self {
        Self {
            secret: secret.to_vec(),
            expiration_hours,
        }
    }
    
    fn encoding_key(&self) -> EncodingKey {
        EncodingKey::from_secret(&self.secret)
    }
    
    fn decoding_key(&self) -> DecodingKey {
        DecodingKey::from_secret(&self.secret)
    }
    
    pub fn generate_token(&self, device_id: Uuid, device_name: String) -> Result<(String, DateTime<Utc>), AuthError> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.expiration_hours);
        
        let claims = Claims {
            sub: Uuid::new_v4(),
            device_id,
            device_name,
            iat: now.timestamp(),
            exp: exp.timestamp(),
        };
        
        let token = encode(&Header::default(), &claims, &self.encoding_key())?;
        Ok((token, exp))
    }
    
    pub fn validate_token(&self, token: &str) -> Result<Claims, AuthError> {
        let token_data = decode::<Claims>(token, &self.decoding_key(), &Validation::default())?;
        
        if token_data.claims.exp < Utc::now().timestamp() {
            return Err(AuthError::TokenExpired);
        }
        
        Ok(token_data.claims)
    }
    
    pub fn refresh_token(&self, claims: &Claims) -> Result<(String, DateTime<Utc>), AuthError> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.expiration_hours);
        
        let new_claims = Claims {
            sub: claims.sub,
            device_id: claims.device_id,
            device_name: claims.device_name.clone(),
            iat: now.timestamp(),
            exp: exp.timestamp(),
        };
        
        let token = encode(&Header::default(), &new_claims, &self.encoding_key())?;
        Ok((token, exp))
    }
}
