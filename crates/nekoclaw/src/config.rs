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
    #[serde(default)]
    pub openai: Option<OpenAiConfig>,
    
    #[serde(default)]
    pub providers: Vec<ProviderEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiConfig {
    #[serde(default = "default_openai_key_env")]
    pub api_key_env: String,
    
    #[serde(default = "default_openai_base_url")]
    pub base_url: String,
}

fn default_openai_key_env() -> String {
    "OPENAI_API_KEY".to_string()
}

fn default_openai_base_url() -> String {
    "https://api.openai.com/v1".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderEntry {
    pub name: String,
    pub base_url: String,
    pub api_key_env: Option<String>,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            openai: Some(OpenAiConfig {
                api_key_env: default_openai_key_env(),
                base_url: default_openai_base_url(),
            }),
            providers: vec![],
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

impl Default for Config {
    fn default() -> Self {
        Self {
            agent: AgentConfig::default(),
            gateway: GatewayConfig::default(),
            llm: LlmConfig::default(),
            tools: ToolsConfig::default(),
            security: SecurityConfig::default(),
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
