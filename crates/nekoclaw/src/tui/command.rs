#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    AuthApprove { request_id: Option<String> },
    AuthReject { request_id: Option<String> },
    AuthCode { long_term: bool, hours: Option<i64>, description: Option<String> },
    AuthList,
    AuthRevoke { device_id: String },
    Unlock,
    Provider { provider_name: Option<String> },
    SessionNew { name: Option<String> },
    SessionSwitch { name: String },
    SessionList,
    Model { model_name: String },
    Status,
    Logs { level: Option<String> },
    Help,
    Quit,
    Unknown(String),
}

pub struct CommandParser;

impl CommandParser {
    pub fn parse(input: &str) -> Command {
        let input = input.trim();
        
        if !input.starts_with('/') {
            return Command::Unknown(input.to_string());
        }
        
        let parts: Vec<&str> = input[1..].split_whitespace().collect();
        
        if parts.is_empty() {
            return Command::Unknown(input.to_string());
        }
        
        match parts[0] {
            "auth" => Self::parse_auth(&parts[1..]),
            "unlock" | "u" => Command::Unlock,
            "provider" | "p" => Self::parse_provider(&parts[1..]),
            "session" | "s" => Self::parse_session(&parts[1..]),
            "model" | "m" => Self::parse_model(&parts[1..]),
            "status" | "st" => Command::Status,
            "logs" | "log" => Self::parse_logs(&parts[1..]),
            "help" | "h" | "?" => Command::Help,
            "quit" | "q" | "exit" => Command::Quit,
            _ => Command::Unknown(input.to_string()),
        }
    }
    
    fn parse_auth(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/auth requires subcommand".to_string());
        }
        
        match parts[0] {
            "approve" | "a" => {
                let request_id = parts.get(1).map(|s| s.to_string());
                Command::AuthApprove { request_id }
            }
            "reject" | "r" => {
                let request_id = parts.get(1).map(|s| s.to_string());
                Command::AuthReject { request_id }
            }
            "code" | "c" => {
                let mut long_term = false;
                let mut hours = None;
                let mut description = None;
                
                let mut i = 1;
                while i < parts.len() {
                    match parts[i] {
                        "--long" | "-l" | "long" => {
                            long_term = true;
                        }
                        "--hours" | "-h" => {
                            i += 1;
                            if i < parts.len() {
                                hours = parts[i].parse().ok();
                            }
                        }
                        "--desc" | "-d" => {
                            i += 1;
                            if i < parts.len() {
                                description = Some(parts[i].to_string());
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
                
                Command::AuthCode { long_term, hours, description }
            }
            "list" | "ls" | "l" => Command::AuthList,
            "revoke" => {
                if parts.len() > 1 {
                    Command::AuthRevoke { device_id: parts[1].to_string() }
                } else {
                    Command::Unknown("/auth revoke requires device_id".to_string())
                }
            }
            _ => Command::Unknown(format!("/auth {} - unknown subcommand", parts[0])),
        }
    }
    
    fn parse_session(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/session requires subcommand".to_string());
        }
        
        match parts[0] {
            "new" | "n" => {
                let name = parts.get(1).map(|s| s.to_string());
                Command::SessionNew { name }
            }
            "switch" | "s" => {
                if parts.len() > 1 {
                    Command::SessionSwitch { name: parts[1].to_string() }
                } else {
                    Command::Unknown("/session switch requires name".to_string())
                }
            }
            "list" | "ls" | "l" => Command::SessionList,
            _ => Command::Unknown(format!("/session {} - unknown subcommand", parts[0])),
        }
    }
    
    fn parse_model(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/model requires model name".to_string());
        }
        
        Command::Model { model_name: parts[0].to_string() }
    }
    
    fn parse_logs(parts: &[&str]) -> Command {
        let level = parts.get(0).map(|s| s.to_string());
        Command::Logs { level }
    }
    
    fn parse_provider(parts: &[&str]) -> Command {
        let provider_name = parts.get(0).map(|s| s.to_string());
        Command::Provider { provider_name }
    }
    
    pub fn help_text() -> String {
        r#"NekoCLAW CLI Commands:

Authentication:
  /auth approve [id]     Approve pending auth request
  /auth reject [id]      Reject pending auth request
  /auth code             Generate one-time auth code (6 digits, 5 min)
  /auth code --long [--hours N] [--desc "text"]
                         Generate long-term auth code (16 chars)
  /auth list             List authorized devices
  /auth revoke <id>      Revoke device authorization
  /unlock                Unlock the gateway (manual unlock)

Sessions:
  /session new [name]    Create new session
  /session switch <name> Switch to session
  /session list          List all sessions

Other:
  /model <name>          Switch model
  /status                Show system status
  /logs [level]          Filter logs (debug/info/warn/error)
  /help                  Show this help
  /quit                  Exit NekoCLAW

Provider:
  /provider [name]       Show or switch API provider (openai/anthropic/etc)

Shortcuts: /u = /unlock, /p = /provider, /s = /session, /m = /model, /st = /status, /h = /help, /q = /quit
"#.to_string()
    }
}
