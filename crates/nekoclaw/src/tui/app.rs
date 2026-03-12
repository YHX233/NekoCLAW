use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};

use nekoclaw_auth::{AuthCode, Device, PendingAuthRequest};
use nekoclaw_llm::LlmProvider;

#[derive(Debug, Clone)]
pub struct SessionInfo {
    pub id: String,
    pub name: String,
    pub status: SessionStatus,
    pub model: String,
    pub message_count: usize,
    pub token_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SessionStatus {
    Active,
    Idle,
    Error,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChatRole {
    User,
    Assistant,
    System,
}

impl LogLevel {
    pub fn color(&self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            LogLevel::Debug => Color::Gray,
            LogLevel::Info => Color::Cyan,
            LogLevel::Warn => Color::Yellow,
            LogLevel::Error => Color::Red,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    Main,
    Settings,
    ProviderSelect,
    ModelSelect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SettingsTab {
    General,
    Providers,
    Models,
    Gateway,
    Tools,
    Security,
}

pub struct App {
    pub running: bool,
    pub version: String,
    pub gateway_url: String,
    pub model: String,
    pub provider: String,
    pub start_time: Instant,
    pub is_locked: bool,
    
    pub mode: AppMode,
    pub settings_tab: SettingsTab,
    pub settings_selected: usize,
    
    pub sessions: Vec<SessionInfo>,
    pub active_session: Option<String>,
    
    pub pending_requests: Vec<PendingAuthRequest>,
    pub devices: Vec<Device>,
    pub active_codes: Vec<AuthCode>,
    
    pub logs: Vec<LogEntry>,
    pub log_filter: Option<LogLevel>,
    
    pub input: String,
    pub input_mode: InputMode,
    pub messages: Vec<String>,
    pub chat_messages: Vec<ChatMessage>,
    
    pub selected_tab: usize,
    pub scroll_offset: usize,
    
    pub providers: Vec<(LlmProvider, bool)>,
    pub available_models: Vec<String>,
    pub selected_provider: usize,
    pub selected_model: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputMode {
    Normal,
    Editing,
}

impl App {
    pub fn new(version: String, gateway_url: String, model: String, provider: String) -> Self {
        let providers = nekoclaw_llm::get_available_providers();
        
        Self {
            running: true,
            version,
            gateway_url,
            model,
            provider,
            start_time: Instant::now(),
            is_locked: true,
            mode: AppMode::Main,
            settings_tab: SettingsTab::General,
            settings_selected: 0,
            sessions: vec![SessionInfo {
                id: "main".to_string(),
                name: "main".to_string(),
                status: SessionStatus::Active,
                model: "gpt-4o".to_string(),
                message_count: 0,
                token_count: 0,
            }],
            active_session: Some("main".to_string()),
            pending_requests: Vec::new(),
            devices: Vec::new(),
            active_codes: Vec::new(),
            logs: vec![
                LogEntry {
                    timestamp: Utc::now(),
                    level: LogLevel::Info,
                    message: "NekoCLAW Gateway started".to_string(),
                },
                LogEntry {
                    timestamp: Utc::now(),
                    level: LogLevel::Warn,
                    message: "Gateway is locked. Waiting for CLI authorization.".to_string(),
                },
            ],
            log_filter: None,
            input: String::new(),
            input_mode: InputMode::Normal,
            messages: Vec::new(),
            chat_messages: Vec::new(),
            selected_tab: 0,
            scroll_offset: 0,
            providers,
            available_models: Vec::new(),
            selected_provider: 0,
            selected_model: 0,
        }
    }
    
    pub fn enter_settings(&mut self) {
        self.mode = AppMode::Settings;
        self.settings_tab = SettingsTab::General;
        self.settings_selected = 0;
    }
    
    pub fn enter_provider_select(&mut self) {
        self.mode = AppMode::ProviderSelect;
        self.selected_provider = 0;
    }
    
    pub fn enter_model_select(&mut self) {
        self.mode = AppMode::ModelSelect;
        self.selected_model = 0;
    }
    
    pub fn exit_special_mode(&mut self) {
        self.mode = AppMode::Main;
        self.input_mode = InputMode::Normal;
    }
    
    pub fn next_settings_tab(&mut self) {
        self.settings_tab = match self.settings_tab {
            SettingsTab::General => SettingsTab::Providers,
            SettingsTab::Providers => SettingsTab::Models,
            SettingsTab::Models => SettingsTab::Gateway,
            SettingsTab::Gateway => SettingsTab::Tools,
            SettingsTab::Tools => SettingsTab::Security,
            SettingsTab::Security => SettingsTab::General,
        };
        self.settings_selected = 0;
    }
    
    pub fn prev_settings_tab(&mut self) {
        self.settings_tab = match self.settings_tab {
            SettingsTab::General => SettingsTab::Security,
            SettingsTab::Providers => SettingsTab::General,
            SettingsTab::Models => SettingsTab::Providers,
            SettingsTab::Gateway => SettingsTab::Models,
            SettingsTab::Tools => SettingsTab::Gateway,
            SettingsTab::Security => SettingsTab::Tools,
        };
        self.settings_selected = 0;
    }
    
    pub fn tick(&mut self) {
        self.logs.retain(|l| {
            if let Some(filter) = self.log_filter {
                match (filter, l.level) {
                    (LogLevel::Error, LogLevel::Error) => true,
                    (LogLevel::Warn, LogLevel::Error | LogLevel::Warn) => true,
                    (LogLevel::Info, LogLevel::Error | LogLevel::Warn | LogLevel::Info) => true,
                    (LogLevel::Debug, _) => true,
                    _ => false,
                }
            } else {
                true
            }
        });
        
        if self.logs.len() > 100 {
            self.logs.drain(0..self.logs.len() - 100);
        }
    }
    
    pub fn add_log(&mut self, level: LogLevel, message: String) {
        self.logs.push(LogEntry {
            timestamp: Utc::now(),
            level,
            message,
        });
    }
    
    pub fn add_message(&mut self, msg: String) {
        self.messages.push(msg);
        if self.messages.len() > 50 {
            self.messages.remove(0);
        }
    }
    
    pub fn add_chat_message(&mut self, role: ChatRole, content: String) {
        self.chat_messages.push(ChatMessage {
            role,
            content,
            timestamp: Utc::now(),
        });
        if self.chat_messages.len() > 100 {
            self.chat_messages.remove(0);
        }
    }
    
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
    
    pub fn format_uptime(&self) -> String {
        let d = self.uptime();
        let hours = d.as_secs() / 3600;
        let mins = (d.as_secs() % 3600) / 60;
        let secs = d.as_secs() % 60;
        format!("{:02}:{:02}:{:02}", hours, mins, secs)
    }
}
