use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub agent: AgentConfig,

    #[serde(default)]
    pub gateway: GatewayConfig,

    #[serde(default)]
    pub llm: LlmConfig,

    #[serde(default)]
    pub tools: ToolsConfig,

    #[serde(default)]
    pub security: SecurityConfig,

    #[serde(default)]
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_model")]
    pub model: String,
    
    #[serde(default)]
    pub system_prompt_file: Option<PathBuf>,
    
    #[serde(default = "default_workspace")]
    pub workspace: PathBuf,
}

fn default_model() -> String {
    "openai/gpt-4o".to_string()
}

fn default_workspace() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".nekoclaw")
        .join("workspace")
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            model: default_model(),
            system_prompt_file: None,
            workspace: default_workspace(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    #[serde(default = "default_host")]
    pub host: String,
    
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    18765
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    #[serde(default = "default_provider")]
    pub default_provider: String,
    
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
}

fn default_provider() -> String {
    "openai".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
}

impl ProviderConfig {
    pub fn to_llm_provider_config(&self) -> nekoclaw_llm::ProviderConfig {
        nekoclaw_llm::ProviderConfig {
            provider: self.name.clone(),
            api_key_env: self.api_key_env.clone(),
            api_key: self.api_key.clone(),
            base_url: self.base_url.clone(),
            default_model: self.default_model.clone(),
            organization: None,
        }
    }
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            default_provider: default_provider(),
            providers: vec![
                ProviderConfig {
                    name: "openai".to_string(),
                    api_key: None,
                    api_key_env: Some("OPENAI_API_KEY".to_string()),
                    base_url: Some("https://api.openai.com/v1".to_string()),
                    default_model: Some("gpt-4o".to_string()),
                },
                ProviderConfig {
                    name: "anthropic".to_string(),
                    api_key: None,
                    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
                    base_url: Some("https://api.anthropic.com/v1".to_string()),
                    default_model: Some("claude-3-5-sonnet-20241022".to_string()),
                },
                ProviderConfig {
                    name: "deepseek".to_string(),
                    api_key: None,
                    api_key_env: Some("DEEPSEEK_API_KEY".to_string()),
                    base_url: Some("https://api.deepseek.com/v1".to_string()),
                    default_model: Some("deepseek-chat".to_string()),
                },
                ProviderConfig {
                    name: "gemini".to_string(),
                    api_key: None,
                    api_key_env: Some("GEMINI_API_KEY".to_string()),
                    base_url: Some("https://generativelanguage.googleapis.com/v1beta".to_string()),
                    default_model: Some("gemini-1.5-flash".to_string()),
                },
                ProviderConfig {
                    name: "openrouter".to_string(),
                    api_key: None,
                    api_key_env: Some("OPENROUTER_API_KEY".to_string()),
                    base_url: Some("https://openrouter.ai/api/v1".to_string()),
                    default_model: Some("openai/gpt-4o".to_string()),
                },
                ProviderConfig {
                    name: "iflow".to_string(),
                    api_key: None,
                    api_key_env: Some("IFLOW_API_KEY".to_string()),
                    base_url: Some("https://api.iflow.cn/v1".to_string()),
                    default_model: Some("gpt-4o".to_string()),
                },
            ],
        }
    }
}

impl LlmConfig {
    pub fn get_active_provider(&self) -> Option<&ProviderConfig> {
        self.providers.iter().find(|p| p.name == self.default_provider)
    }
    
    pub fn get_provider(&self, name: &str) -> Option<&ProviderConfig> {
        self.providers.iter().find(|p| p.name == name)
    }
    
    pub fn set_active_provider(&mut self, name: &str) -> bool {
        if self.providers.iter().any(|p| p.name == name) {
            self.default_provider = name.to_string();
            true
        } else {
            false
        }
    }
    
    pub fn is_provider_configured(&self, name: &str) -> bool {
        self.get_provider(name)
            .map(|p| p.api_key.is_some() || p.api_key_env.as_ref().map(|e| std::env::var(e).is_ok()).unwrap_or(false))
            .unwrap_or(false)
    }
    
    pub fn add_or_update_provider(&mut self, config: ProviderConfig) {
        if let Some(idx) = self.providers.iter().position(|p| p.name == config.name) {
            self.providers[idx] = config;
        } else {
            self.providers.push(config);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    #[serde(default = "default_tools")]
    pub enabled: Vec<String>,
    
    #[serde(default)]
    pub sandbox: bool,
    
    #[serde(default)]
    pub allow_commands: Vec<String>,
    
    #[serde(default)]
    pub deny_paths: Vec<String>,
}

fn default_tools() -> Vec<String> {
    vec![
        "read".to_string(),
        "write".to_string(),
        "edit".to_string(),
        "exec".to_string(),
        "glob".to_string(),
        "grep".to_string(),
        "ls".to_string(),
        "web_fetch".to_string(),
    ]
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            enabled: default_tools(),
            sandbox: false,
            allow_commands: vec![],
            deny_paths: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    #[serde(default = "default_audit_log")]
    pub audit_log: bool,
    
    #[serde(default = "default_jwt_expiration")]
    pub jwt_expiration_hours: i64,
}

fn default_audit_log() -> bool {
    true
}

fn default_jwt_expiration() -> i64 {
    168
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            audit_log: default_audit_log(),
            jwt_expiration_hours: default_jwt_expiration(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_ui_mode")]
    pub mode: UiMode,

    #[serde(default = "default_true")]
    pub auto_open_browser: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiMode {
    Tui,
    Web,
    Auto,
}

fn default_ui_mode() -> UiMode {
    UiMode::Auto
}

fn default_true() -> bool {
    true
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            mode: default_ui_mode(),
            auto_open_browser: true,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            agent: AgentConfig::default(),
            gateway: GatewayConfig::default(),
            llm: LlmConfig::default(),
            tools: ToolsConfig::default(),
            security: SecurityConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Config {
    pub fn load(path: &PathBuf) -> Result<Self, anyhow::Error> {
        if path.exists() {
            let content = std::fs::read_to_string(path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }
    
    pub fn save(&self, path: &PathBuf) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
    
    pub fn config_dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".nekoclaw")
    }
    
    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }
    
    pub fn data_dir() -> PathBuf {
        Self::config_dir().join("data")
    }
    
    pub fn skills_dir() -> PathBuf {
        Self::config_dir().join("workspace").join("skills")
    }
}
