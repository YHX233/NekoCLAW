use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub enum LlmProvider {
    OpenAI,
    Azure,
    Anthropic,
    Local(String),
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub provider: String,
    pub api_key_env: Option<String>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub default_model: Option<String>,
    pub organization: Option<String>,
}

impl ProviderConfig {
    pub fn openai() -> Self {
        Self {
            provider: "openai".to_string(),
            api_key_env: Some("OPENAI_API_KEY".to_string()),
            api_key: None,
            base_url: Some("https://api.openai.com/v1".to_string()),
            default_model: Some("gpt-4o".to_string()),
            organization: None,
        }
    }
    
    pub fn local(base_url: impl Into<String>) -> Self {
        Self {
            provider: "local".to_string(),
            api_key_env: None,
            api_key: None,
            base_url: Some(base_url.into()),
            default_model: None,
            organization: None,
        }
    }
    
    pub fn get_api_key(&self) -> Option<String> {
        if let Some(key) = &self.api_key {
            return Some(key.clone());
        }
        
        if let Some(env_var) = &self.api_key_env {
            std::env::var(env_var).ok()
        } else {
            None
        }
    }
    
    pub fn get_base_url(&self) -> String {
        self.base_url.clone().unwrap_or_else(|| "https://api.openai.com/v1".to_string())
    }
    
    pub fn get_default_model(&self) -> String {
        self.default_model.clone().unwrap_or_else(|| "gpt-4o".to_string())
    }
}
