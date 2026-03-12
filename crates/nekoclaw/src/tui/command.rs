#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    AuthApprove { request_id: Option<String> },
    AuthReject { request_id: Option<String> },
    AuthCode { long_term: bool, hours: Option<i64>, description: Option<String> },
    AuthList,
    AuthRevoke { device_id: String },
    Unlock,
    Provider { provider_name: Option<String> },
    ProviderList,
    ProviderSwitch { name: String },
    ProviderModels,
    SessionNew { name: Option<String> },
    SessionSwitch { name: String },
    SessionList,
    Model { model_name: String },
    ModelList,
    Settings,
    Status,
    Logs { level: Option<String> },
    Read { path: String },
    Write { path: String, content: Option<String> },
    Edit { path: String },
    Ls { path: Option<String> },
    Glob { pattern: String },
    Grep { pattern: String, path: Option<String> },
    Exec { command: String },
    WebSearch { query: String },
    WebFetch { url: String },
    Chat { content: String },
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
            "settings" | "set" => Command::Settings,
            "status" | "st" => Command::Status,
            "logs" | "log" => Self::parse_logs(&parts[1..]),
            "read" | "cat" => Self::parse_read(&parts[1..]),
            "write" => Self::parse_write(&parts[1..]),
            "edit" | "vim" | "nano" => Self::parse_edit(&parts[1..]),
            "ls" | "dir" => Self::parse_ls(&parts[1..]),
            "glob" => Self::parse_glob(&parts[1..]),
            "grep" | "find" => Self::parse_grep(&parts[1..]),
            "exec" | "run" | "bash" => Self::parse_exec(&parts[1..]),
            "websearch" | "search" => Self::parse_websearch(&parts[1..]),
            "webfetch" | "fetch" | "curl" => Self::parse_webfetch(&parts[1..]),
            "help" | "h" | "?" => Command::Help,
            "quit" | "q" | "exit" => Command::Quit,
            _ => Command::Chat { content: input[1..].to_string() },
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
            return Command::ModelList;
        }
        
        Command::Model { model_name: parts[0].to_string() }
    }
    
    fn parse_logs(parts: &[&str]) -> Command {
        let level = parts.get(0).map(|s| s.to_string());
        Command::Logs { level }
    }
    
    fn parse_provider(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::ProviderList;
        }
        
        match parts[0] {
            "list" | "ls" | "l" => Command::ProviderList,
            "use" | "switch" | "u" => {
                if parts.len() > 1 {
                    Command::ProviderSwitch { name: parts[1].to_string() }
                } else {
                    Command::Unknown("/provider use requires provider name".to_string())
                }
            }
            "models" | "model" | "m" => Command::ProviderModels,
            _ => {
                let provider_name = Some(parts[0].to_string());
                Command::Provider { provider_name }
            }
        }
    }
    
    fn parse_read(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/read requires a file path".to_string());
        }
        let path = parts.join(" ");
        Command::Read { path }
    }
    
    fn parse_write(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/write requires a file path".to_string());
        }
        if parts.len() < 2 {
            return Command::Unknown("/write <path> <content>".to_string());
        }
        let path = parts[0].to_string();
        let content = Some(parts[1..].join(" "));
        Command::Write { path, content }
    }
    
    fn parse_edit(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/edit requires a file path".to_string());
        }
        let path = parts.join(" ");
        Command::Edit { path }
    }
    
    fn parse_ls(parts: &[&str]) -> Command {
        let path = parts.get(0).map(|p| p.to_string());
        Command::Ls { path }
    }
    
    fn parse_glob(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/glob requires a pattern".to_string());
        }
        let pattern = parts.join(" ");
        Command::Glob { pattern }
    }
    
    fn parse_grep(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/grep requires a pattern".to_string());
        }
        let pattern = parts[0].to_string();
        let path = parts.get(1).map(|p| p.to_string());
        Command::Grep { pattern, path }
    }
    
    fn parse_exec(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/exec requires a command".to_string());
        }
        let command = parts.join(" ");
        Command::Exec { command }
    }
    
    fn parse_websearch(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/websearch requires a query".to_string());
        }
        let query = parts.join(" ");
        Command::WebSearch { query }
    }
    
    fn parse_webfetch(parts: &[&str]) -> Command {
        if parts.is_empty() {
            return Command::Unknown("/webfetch requires a URL".to_string());
        }
        let url = parts.join(" ");
        Command::WebFetch { url }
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

Provider:
  /provider              List all providers
  /provider list         List all providers
  /provider use <name>   Switch to provider
  /provider models       List available models from current provider

Sessions:
  /session new [name]    Create new session
  /session switch <name> Switch to session
  /session list          List all sessions

Models:
  /model                 List current models
  /model <name>         Switch model

File Operations:
  /read <path>          Read file content
  /write <path> <content> Write content to file
  /edit <path>          Edit file
  /ls [path]            List directory contents
  /glob <pattern>       Find files matching pattern
  /grep <pattern> [path] Search for pattern in files
  /exec <command>       Execute shell command
  /websearch <query>    Search the web
  /webfetch <url>      Fetch web page content

Chat:
  Just type message    Send message to AI (without / prefix)

Settings:
  /settings              Open settings page

Other:
  /status                Show system status
  /logs [level]          Filter logs (debug/info/warn/error)
  /help                  Show this help
  /quit                  Exit NekoCLAW
"#.to_string()
    }
}
