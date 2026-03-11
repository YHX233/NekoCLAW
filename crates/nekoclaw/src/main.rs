use std::sync::Arc;
use std::time::Duration;

use clap::Parser;
use crossterm::{
    event::{KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::sync::mpsc;
use tracing::{error, info};

use nekoclaw_auth::AuthManager;
use nekoclaw_context::ContextManager;
use nekoclaw_gateway::{Gateway, GatewayConfig};

mod cli;
mod config;
mod tui;

use cli::{Cli, Commands};
use config::Config;
use tui::{App, Command as TuiCommand, CommandParser, EventHandler, ui::draw};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Cli::parse();
    
    let config_dir = Config::config_dir();
    std::fs::create_dir_all(&config_dir)?;
    
    let config_path = Config::config_path();
    let config = Config::load(&config_path).unwrap_or_default();
    
    if !config_path.exists() {
        config.save(&config_path)?;
        info!("Created default config at {:?}", config_path);
    }
    
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
    
    match args.command {
        Some(Commands::Start { port, host, no_tui }) => {
            run_gateway(config, host, port, !no_tui).await?;
        }
        Some(Commands::Auth { command }) => {
            run_auth_command(config, command).await?;
        }
        Some(Commands::Config { command }) => {
            run_config_command(config, command)?;
        }
        Some(Commands::Session { command }) => {
            run_session_command(config, command).await?;
        }
        Some(Commands::Doctor) => {
            run_doctor(&config)?;
        }
        Some(Commands::Version) => {
            println!("NekoCLAW v{}", VERSION);
        }
        None => {
            let host = config.gateway.host.clone();
            let port = config.gateway.port;
            run_gateway(config, host, port, true).await?;
        }
    }
    
    Ok(())
}

async fn run_gateway(
    config: Config,
    host: String,
    port: u16,
    with_tui: bool,
) -> anyhow::Result<()> {
    let gateway_config = GatewayConfig {
        host: host.clone(),
        port,
        ..Default::default()
    };
    
    let auth_manager = Arc::new(AuthManager::new());
    let gateway = Gateway::new(gateway_config.clone());
    
    let gateway_url = format!("ws://{}:{}", host, port);
    
    if with_tui {
        enable_raw_mode()?;
        let mut stdout = std::io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        
        let tick_rate = Duration::from_millis(250);
        let mut events = EventHandler::new(tick_rate);
        
        let mut app = App::new(
            VERSION.to_string(),
            gateway_url.clone(),
            config.agent.model.clone(),
        );
        
        let (_tx, _rx) = mpsc::unbounded_channel::<()>();
        
        let _gateway_handle = {
            let gateway = gateway.clone();
            tokio::spawn(async move {
                if let Err(e) = gateway.run().await {
                    error!("Gateway error: {}", e);
                }
            })
        };
        
        while app.running {
            tokio::select! {
                Some(event) = events.next() => {
                    match event {
                        tui::Event::Key(key) => {
                            match app.input_mode {
                                tui::InputMode::Normal => {
                                    match key.code {
                                        KeyCode::Char('i') => {
                                            app.input_mode = tui::InputMode::Editing;
                                        }
                                        KeyCode::Char('q') => {
                                            break;
                                        }
                                        KeyCode::Char('h') => {
                                            app.add_message(CommandParser::help_text());
                                        }
                                        _ => {}
                                    }
                                }
                                tui::InputMode::Editing => {
                                    match key.code {
                                        KeyCode::Enter => {
                                            let input = app.input.clone();
                                            app.input.clear();
                                            
                                            let cmd = CommandParser::parse(&input);
                                            handle_tui_command(&mut app, &auth_manager, cmd).await;
                                            
                                            app.input_mode = tui::InputMode::Normal;
                                        }
                                        KeyCode::Char(c) => {
                                            if key.modifiers == KeyModifiers::CONTROL && c == 'c' {
                                                app.input_mode = tui::InputMode::Normal;
                                            } else {
                                                app.input.push(c);
                                            }
                                        }
                                        KeyCode::Backspace => {
                                            app.input.pop();
                                        }
                                        KeyCode::Esc => {
                                            app.input_mode = tui::InputMode::Normal;
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                        tui::Event::Tick => {
                            app.tick();
                        }
                        _ => {}
                    }
                }
            }
            
            terminal.draw(|f| draw(f, &app))?;
        }
        
        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen
        )?;
        terminal.show_cursor()?;
    } else {
        gateway.run().await?;
    }
    
    Ok(())
}

async fn handle_tui_command(
    app: &mut App,
    auth_manager: &Arc<AuthManager>,
    cmd: TuiCommand,
) {
    match cmd {
        TuiCommand::AuthApprove { request_id } => {
            if app.pending_requests.is_empty() {
                app.add_log(tui::LogLevel::Warn, "No pending auth requests".to_string());
                return;
            }
            
            let idx = request_id
                .and_then(|s| s.parse::<usize>().ok())
                .map(|i| i.saturating_sub(1))
                .unwrap_or(0);
            
            if idx < app.pending_requests.len() {
                let request = app.pending_requests.remove(idx);
                let code = auth_manager.generate_one_time_code();
                
                app.add_log(tui::LogLevel::Info, format!(
                    "Approved request from {}. Auth code: {}",
                    request.ip_address,
                    code.display_code()
                ));
                
                app.active_codes.push(code);
                app.is_locked = false;
            }
        }
        TuiCommand::AuthReject { request_id } => {
            let idx = request_id
                .and_then(|s| s.parse::<usize>().ok())
                .map(|i| i.saturating_sub(1))
                .unwrap_or(0);
            
            if idx < app.pending_requests.len() {
                let request = app.pending_requests.remove(idx);
                app.add_log(tui::LogLevel::Info, format!(
                    "Rejected request from {}",
                    request.ip_address
                ));
            }
        }
        TuiCommand::AuthCode { long_term, hours, description } => {
            let code = if long_term {
                let h = hours.unwrap_or(24);
                auth_manager.generate_long_term_code(h, description)
            } else {
                auth_manager.generate_one_time_code()
            };
            
            app.add_log(tui::LogLevel::Info, format!(
                "Generated {} code: {} (expires in {})",
                if long_term { "long-term" } else { "one-time" },
                code.display_code(),
                format_duration_until(code.expires_at)
            ));
            
            app.active_codes.push(code);
        }
        TuiCommand::AuthList => {
            let devices = auth_manager.list_devices();
            if devices.is_empty() {
                app.add_log(tui::LogLevel::Info, "No authorized devices".to_string());
            } else {
                for device in devices {
                    app.add_log(tui::LogLevel::Info, format!(
                        "Device: {} ({}) - {}",
                        device.name,
                        device.device_type,
                        if device.is_revoked { "revoked" } else { "active" }
                    ));
                }
            }
        }
        TuiCommand::AuthRevoke { device_id } => {
            if let Ok(uuid) = uuid::Uuid::parse_str(&device_id) {
                if auth_manager.revoke_device(uuid).is_ok() {
                    app.add_log(tui::LogLevel::Info, format!("Revoked device: {}", device_id));
                } else {
                    app.add_log(tui::LogLevel::Error, format!("Failed to revoke device: {}", device_id));
                }
            } else {
                app.add_log(tui::LogLevel::Error, format!("Invalid device ID: {}", device_id));
            }
        }
        TuiCommand::Unlock => {
            app.is_locked = false;
            app.add_log(tui::LogLevel::Info, "Gateway unlocked manually".to_string());
        }
        TuiCommand::Provider { provider_name } => {
            if let Some(name) = provider_name {
                app.add_log(tui::LogLevel::Info, format!(
                    "To switch provider to '{}', set the appropriate API key environment variable and restart.",
                    name
                ));
                app.add_log(tui::LogLevel::Info, format!(
                    "Example: export OPENAI_API_KEY=your_key (for openai) or export ANTHROPIC_API_KEY=your_key (for anthropic)"
                ));
            } else {
                app.add_log(tui::LogLevel::Info, "Current provider: openai (default)".to_string());
                app.add_log(tui::LogLevel::Info, "Available: openai, anthropic, or custom".to_string());
                app.add_log(tui::LogLevel::Info, "Use /provider <name> for instructions".to_string());
            }
        }
        TuiCommand::Help => {
            app.add_message(CommandParser::help_text());
        }
        TuiCommand::Quit => {
            app.running = false;
        }
        TuiCommand::Status => {
            app.add_log(tui::LogLevel::Info, format!(
                "Status: {} | Sessions: {} | Pending: {}",
                if app.is_locked { "LOCKED" } else { "UNLOCKED" },
                app.sessions.len(),
                app.pending_requests.len()
            ));
        }
        TuiCommand::Unknown(cmd) => {
            app.add_log(tui::LogLevel::Warn, format!("Unknown command: {}", cmd));
        }
        _ => {
            app.add_log(tui::LogLevel::Info, format!("Command not yet implemented: {:?}", cmd));
        }
    }
}

fn format_duration_until(expires_at: chrono::DateTime<chrono::Utc>) -> String {
    let duration = expires_at - chrono::Utc::now();
    let total_secs = duration.num_seconds();
    
    if total_secs <= 0 {
        return "expired".to_string();
    }
    
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    
    if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

async fn run_auth_command(_config: Config, command: cli::AuthCommands) -> anyhow::Result<()> {
    let auth_manager = AuthManager::new();
    
    match command {
        cli::AuthCommands::Code { long_term, hours, description } => {
            let code = if long_term {
                let h = hours.unwrap_or(24);
                auth_manager.generate_long_term_code(h, description)
            } else {
                auth_manager.generate_one_time_code()
            };
            
            println!("Authorization Code: {}", code.display_code());
            println!("Type: {:?}", code.code_type);
            println!("Expires: {}", code.expires_at.format("%Y-%m-%d %H:%M:%S UTC"));
        }
        cli::AuthCommands::List => {
            println!("Authorized Devices:");
            for device in auth_manager.list_devices() {
                println!("  - {} ({}) - {}", device.name, device.device_type, device.ip_address);
            }
        }
        cli::AuthCommands::Revoke { device_id } => {
            if let Ok(uuid) = uuid::Uuid::parse_str(&device_id) {
                auth_manager.revoke_device(uuid)?;
                println!("Device {} revoked", device_id);
            }
        }
    }
    
    Ok(())
}

fn run_config_command(config: Config, command: cli::ConfigCommands) -> anyhow::Result<()> {
    match command {
        cli::ConfigCommands::Show => {
            println!("{}", toml::to_string_pretty(&config)?);
        }
        cli::ConfigCommands::Edit => {
            let config_path = Config::config_path();
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
            std::process::Command::new(editor)
                .arg(&config_path)
                .status()?;
        }
        cli::ConfigCommands::Init => {
            let config_path = Config::config_path();
            config.save(&config_path)?;
            println!("Created config at {:?}", config_path);
        }
    }
    Ok(())
}

async fn run_session_command(config: Config, command: cli::SessionCommands) -> anyhow::Result<()> {
    let data_dir = Config::data_dir();
    let context = ContextManager::new(data_dir).await?;
    
    match command {
        cli::SessionCommands::List => {
            println!("Sessions:");
            for session in context.list_sessions() {
                println!("  - {} ({}) - {} messages", session.name, session.model, session.message_count);
            }
        }
        cli::SessionCommands::New { name, model } => {
            let session_name = name.unwrap_or_else(|| format!("session_{}", chrono::Utc::now().format("%Y%m%d_%H%M%S")));
            let session = nekoclaw_context::Session::new(
                session_name.clone(),
                model.unwrap_or(config.agent.model.clone()),
            );
            context.create_session(session).await?;
            println!("Created session: {}", session_name);
        }
        cli::SessionCommands::Delete { name } => {
            context.delete_session(&name).await?;
            println!("Deleted session: {}", name);
        }
        cli::SessionCommands::Clear { session } => {
            context.clear_session(&session).await?;
            println!("Cleared session: {}", session);
        }
    }
    
    Ok(())
}

fn run_doctor(config: &Config) -> anyhow::Result<()> {
    println!("NekoCLAW Doctor");
    println!("===============");
    
    println!("\n[Config]");
    println!("  Config dir: {:?}", Config::config_dir());
    println!("  Config file: {:?}", Config::config_path());
    
    println!("\n[Gateway]");
    println!("  Host: {}", config.gateway.host);
    println!("  Port: {}", config.gateway.port);
    
    println!("\n[LLM]");
    if let Some(openai) = &config.llm.openai {
        let has_key = std::env::var(&openai.api_key_env).is_ok();
        println!("  OpenAI API Key: {}", if has_key { "✓ set" } else { "✗ not set" });
        println!("  Base URL: {}", openai.base_url);
    }
    
    println!("\n[Tools]");
    println!("  Enabled: {:?}", config.tools.enabled);
    println!("  Sandbox: {}", config.tools.sandbox);
    
    println!("\n[Security]");
    println!("  Audit log: {}", config.security.audit_log);
    println!("  JWT expiration: {} hours", config.security.jwt_expiration_hours);
    
    println!("\n[Directories]");
    let dirs = vec![
        ("Config", Config::config_dir()),
        ("Data", Config::data_dir()),
        ("Skills", Config::skills_dir()),
    ];
    
    for (name, path) in dirs {
        let exists = path.exists();
        println!("  {}: {:?} {}", name, path, if exists { "✓" } else { "(will create)" });
    }
    
    Ok(())
}
