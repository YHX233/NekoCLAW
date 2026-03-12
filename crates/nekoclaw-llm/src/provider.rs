use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LlmProvider {
    OpenAI,
    Azure,
    Anthropic,
    DeepSeek,
    Gemini,
    #[serde(rename = "openrouter")]
    OpenRouter,
    #[serde(rename = "iflow")]
    IFlow,
    #[serde(untagged)]
    Local(String),
    #[serde(untagged)]
    Custom(String),
}

impl LlmProvider {
    pub fn as_str(&self) -> &str {
        match self {
            LlmProvider::OpenAI => "openai",
            LlmProvider::Azure => "azure",
            LlmProvider::Anthropic => "anthropic",
            LlmProvider::DeepSeek => "deepseek",
            LlmProvider::Gemini => "gemini",
            LlmProvider::OpenRouter => "openrouter",
            LlmProvider::IFlow => "iflow",
            LlmProvider::Local(s) => s.as_str(),
            LlmProvider::Custom(s) => s.as_str(),
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "openai" => LlmProvider::OpenAI,
            "azure" => LlmProvider::Azure,
            "anthropic" | "claude" => LlmProvider::Anthropic,
            "deepseek" => LlmProvider::DeepSeek,
            "gemini" | "google" => LlmProvider::Gemini,
            "openrouter" => LlmProvider::OpenRouter,
            "iflow" => LlmProvider::IFlow,
            s if s.starts_with("local") || s.starts_with("http") => LlmProvider::Local(s.to_string()),
            s => LlmProvider::Custom(s.to_string()),
        }
    }

    pub fn default_base_url(&self) -> Option<String> {
        match self {
            LlmProvider::OpenAI => Some("https://api.openai.com/v1".to_string()),
            LlmProvider::Azure => None,
            LlmProvider::Anthropic => Some("https://api.anthropic.com/v1".to_string()),
            LlmProvider::DeepSeek => Some("https://api.deepseek.com/v1".to_string()),
            LlmProvider::Gemini => Some("https://generativelanguage.googleapis.com/v1beta".to_string()),
            LlmProvider::OpenRouter => Some("https://openrouter.ai/api/v1".to_string()),
            LlmProvider::IFlow => Some("https://api.iflow.cn/v1".to_string()),
            LlmProvider::Local(_) => None,
            LlmProvider::Custom(_) => None,
        }
    }

    pub fn default_api_key_env(&self) -> Option<String> {
        match self {
            LlmProvider::OpenAI => Some("OPENAI_API_KEY".to_string()),
            LlmProvider::Azure => Some("AZURE_OPENAI_API_KEY".to_string()),
            LlmProvider::Anthropic => Some("ANTHROPIC_API_KEY".to_string()),
            LlmProvider::DeepSeek => Some("DEEPSEEK_API_KEY".to_string()),
            LlmProvider::Gemini => Some("GEMINI_API_KEY".to_string()),
            LlmProvider::OpenRouter => Some("OPENROUTER_API_KEY".to_string()),
            LlmProvider::IFlow => Some("IFLOW_API_KEY".to_string()),
            LlmProvider::Local(_) => None,
            LlmProvider::Custom(_) => None,
        }
    }

    pub fn default_model(&self) -> Option<String> {
        match self {
            LlmProvider::OpenAI => Some("gpt-4o".to_string()),
            LlmProvider::Azure => Some("gpt-4".to_string()),
            LlmProvider::Anthropic => Some("claude-3-5-sonnet-20241022".to_string()),
            LlmProvider::DeepSeek => Some("deepseek-chat".to_string()),
            LlmProvider::Gemini => Some("gemini-1.5-flash".to_string()),
            LlmProvider::OpenRouter => Some("openai/gpt-4o".to_string()),
            LlmProvider::IFlow => Some("gpt-4o".to_string()),
            LlmProvider::Local(_) => None,
            LlmProvider::Custom(_) => None,
        }
    }

    pub fn supports_models_endpoint(&self) -> bool {
        match self {
            LlmProvider::OpenAI | LlmProvider::DeepSeek | LlmProvider::OpenRouter => true,
            LlmProvider::Anthropic => false,
            LlmProvider::Gemini => false,
            LlmProvider::Azure => false,
            LlmProvider::IFlow => false, // iFlow 不支持 /models 端点
            LlmProvider::Local(_) => true,
            LlmProvider::Custom(_) => true,
        }
    }

    pub fn all_providers() -> Vec<LlmProvider> {
        vec![
            LlmProvider::OpenAI,
            LlmProvider::Anthropic,
            LlmProvider::DeepSeek,
            LlmProvider::Gemini,
            LlmProvider::OpenRouter,
            LlmProvider::IFlow,
            LlmProvider::Azure,
        ]
    }
}

impl Default for LlmProvider {
    fn default() -> Self {
        LlmProvider::OpenAI
    }
}

impl std::fmt::Display for LlmProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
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
        Self::for_provider(LlmProvider::OpenAI)
    }

    pub fn anthropic() -> Self {
        Self::for_provider(LlmProvider::Anthropic)
    }

    pub fn deepseek() -> Self {
        Self::for_provider(LlmProvider::DeepSeek)
    }

    pub fn gemini() -> Self {
        Self::for_provider(LlmProvider::Gemini)
    }

    pub fn openrouter() -> Self {
        Self::for_provider(LlmProvider::OpenRouter)
    }
    
    pub fn for_provider(provider: LlmProvider) -> Self {
        Self {
            provider: provider.as_str().to_string(),
            api_key_env: provider.default_api_key_env(),
            api_key: None,
            base_url: provider.default_base_url(),
            default_model: provider.default_model(),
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

    pub fn get_provider(&self) -> LlmProvider {
        LlmProvider::from_str(&self.provider)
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

    pub fn is_configured(&self) -> bool {
        self.get_api_key().is_some() || self.api_key_env.is_none()
    }
}
