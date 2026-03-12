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
use nekoclaw_llm::{LlmClient, LlmProvider, ProviderConfig};
use nekoclaw_tools::{ToolExecutor, ToolRegistry};

mod cli;
mod config;
mod tui;

use cli::{Cli, Commands, ConfigCommands, ProviderCommands};
use config::Config;
use tui::{App, AppMode, Command as TuiCommand, CommandParser, EventHandler, InputMode, SettingsTab, ui::draw};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PID_FILE: &str = "nekoclaw.pid";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Cli::parse();
    
    let config_dir = Config::config_dir();
    std::fs::create_dir_all(&config_dir)?;
    
    let config_path = Config::config_path();
    let mut config = Config::load(&config_path).unwrap_or_default();
    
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
        Some(Commands::Start { port, host, no_tui, web, daemon }) => {
            if daemon {
                run_daemon(config, host, port).await?;
            } else if web {
                run_web_mode(config, host, port).await?;
            } else {
                run_gateway(config, host, port, !no_tui).await?;
            }
        }
        Some(Commands::Stop) => {
            stop_daemon().await?;
        }
        Some(Commands::Status) => {
            check_status().await?;
        }
        Some(Commands::Auth { command }) => {
            run_auth_command(config, command).await?;
        }
        Some(Commands::Config { command }) => {
            run_config_command(&mut config, command).await?;
        }
        Some(Commands::Provider { command }) => {
            run_provider_command(&mut config, command).await?;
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

async fn run_daemon(
    config: Config,
    host: String,
    port: u16,
) -> anyhow::Result<()> {
    let pid_file = Config::config_dir().join(PID_FILE);
    
    if pid_file.exists() {
        let pid = std::fs::read_to_string(&pid_file)?;
        println!("Daemon already running (PID: {})", pid.trim());
        return Ok(());
    }
    
    println!("Starting NekoCLAW daemon...");
    
    let gateway_config = GatewayConfig {
        host: host.clone(),
        port,
        ..Default::default()
    };
    
    let gateway = Gateway::new(gateway_config.clone());
    
    let pid = std::process::id();
    std::fs::write(&pid_file, pid.to_string())?;
    
    println!("Daemon started on {}:{}", host, port);
    println!("PID: {}", pid);
    println!("Use 'nekoclaw stop' to stop the daemon");
    
    let result = gateway.run().await;
    
    let _ = std::fs::remove_file(&pid_file);
    
    result.map_err(|e| anyhow::anyhow!("Gateway error: {}", e))
}

async fn stop_daemon() -> anyhow::Result<()> {
    let pid_file = Config::config_dir().join(PID_FILE);
    
    if !pid_file.exists() {
        println!("No daemon is running");
        return Ok(());
    }
    
    let pid_str = std::fs::read_to_string(&pid_file)?;
    let pid: i32 = pid_str.trim().parse()?;
    
    #[cfg(unix)]
    {
        use nix::sys::signal::{self, Signal};
        use nix::unistd::Pid;
        
        signal::kill(Pid::from_raw(pid), Signal::SIGTERM)
            .map_err(|e| anyhow::anyhow!("Failed to stop daemon: {}", e))?;
    }
    
    #[cfg(not(unix))]
    {
        println!("Please manually terminate process {}", pid);
    }
    
    std::fs::remove_file(&pid_file)?;
    println!("Daemon stopped");
    
    Ok(())
}

async fn check_status() -> anyhow::Result<()> {
    let pid_file = Config::config_dir().join(PID_FILE);
    
    if pid_file.exists() {
        let pid = std::fs::read_to_string(&pid_file)?;
        println!("NekoCLAW daemon is running (PID: {})", pid.trim());
    } else {
        println!("NekoCLAW daemon is not running");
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
    let provider = config.llm.default_provider.clone();
    let model = config.llm.get_active_provider()
        .and_then(|p| p.default_model.clone())
        .unwrap_or_else(|| "gpt-4o".to_string());
    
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
            model,
            provider,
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
                            handle_key_event(&mut app, &auth_manager, key).await;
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

/// Run in WebUI mode - starts gateway and opens browser
async fn run_web_mode(
    _config: Config,
    host: String,
    port: u16,
) -> anyhow::Result<()> {
    use std::process::Command;
    
    let gateway_config = GatewayConfig {
        host: host.clone(),
        port,
        ..Default::default()
    };
    
    let gateway = Gateway::new(gateway_config.clone());
    let url = format!("http://{}:{}", host, port);
    
    println!("🚀 Starting NekoCLAW in WebUI mode...");
    println!("   Gateway: {}", url);
    println!("   Press Ctrl+C to stop\n");
    
    // Start gateway in background task
    let gateway_handle = tokio::spawn(async move {
        if let Err(e) = gateway.run().await {
            error!("Gateway error: {}", e);
        }
    });
    
    // Wait a moment for gateway to start
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    
    // Try to open browser
    let open_result = if cfg!(target_os = "macos") {
        Command::new("open").arg(&url).spawn()
    } else if cfg!(target_os = "linux") {
        Command::new("xdg-open").arg(&url).spawn()
    } else if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", &url]).spawn()
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "Unsupported platform"
        ))
    };
    
    match open_result {
        Ok(_) => println!("✅ Browser opened automatically"),
        Err(e) => println!("⚠️  Could not open browser: {}", e),
    }
    
    // Wait for gateway to finish (or user presses Ctrl+C)
    let _ = gateway_handle.await;
    
    Ok(())
}

async fn handle_key_event(
    app: &mut App,
    auth_manager: &Arc<AuthManager>,
    key: crossterm::event::KeyEvent,
) {
    match app.mode {
        AppMode::Main => handle_main_mode_key(app, auth_manager, key).await,
        AppMode::Settings => handle_settings_mode_key(app, key).await,
        AppMode::ProviderSelect => handle_provider_select_key(app, key).await,
        AppMode::ModelSelect => handle_model_select_key(app, key).await,
    }
}

async fn handle_main_mode_key(
    app: &mut App,
    auth_manager: &Arc<AuthManager>,
    key: crossterm::event::KeyEvent,
) {
    match app.input_mode {
        InputMode::Normal => {
            match key.code {
                KeyCode::Char('i') => {
                    app.input_mode = InputMode::Editing;
                }
                KeyCode::Char('q') => {
                    app.running = false;
                }
                KeyCode::Char('h') => {
                    app.add_message(CommandParser::help_text());
                }
                _ => {}
            }
        }
        InputMode::Editing => {
            match key.code {
                KeyCode::Enter => {
                    let input = app.input.clone();
                    app.input.clear();
                    
                    let cmd = CommandParser::parse(&input);
                    handle_tui_command(app, auth_manager, cmd).await;
                    
                    app.input_mode = InputMode::Normal;
                }
                KeyCode::Char(c) => {
                    if key.modifiers == KeyModifiers::CONTROL && c == 'c' {
                        app.input_mode = InputMode::Normal;
                    } else {
                        app.input.push(c);
                    }
                }
                KeyCode::Backspace => {
                    app.input.pop();
                }
                KeyCode::Esc => {
                    app.input_mode = InputMode::Normal;
                }
                _ => {}
            }
        }
    }
}

async fn handle_settings_mode_key(app: &mut App, key: crossterm::event::KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.exit_special_mode();
        }
        KeyCode::Tab | KeyCode::Right => {
            app.next_settings_tab();
        }
        KeyCode::BackTab | KeyCode::Left => {
            app.prev_settings_tab();
        }
        KeyCode::Down => {
            match app.settings_tab {
                SettingsTab::Providers => {
                    if app.settings_selected < app.providers.len().saturating_sub(1) {
                        app.settings_selected += 1;
                    }
                }
                _ => {}
            }
        }
        KeyCode::Up => {
            if app.settings_selected > 0 {
                app.settings_selected -= 1;
            }
        }
        KeyCode::Enter => {
            match app.settings_tab {
                SettingsTab::Providers => {
                    if let Some((provider, _)) = app.providers.get(app.settings_selected) {
                        let provider_name = provider.as_str().to_string();
                        app.provider = provider_name.clone();
                        app.add_log(tui::LogLevel::Info, format!("Switched to provider: {}", provider_name));
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

async fn handle_provider_select_key(app: &mut App, key: crossterm::event::KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.exit_special_mode();
        }
        KeyCode::Down => {
            if app.selected_provider < app.providers.len().saturating_sub(1) {
                app.selected_provider += 1;
            }
        }
        KeyCode::Up => {
            if app.selected_provider > 0 {
                app.selected_provider -= 1;
            }
        }
        KeyCode::Enter => {
            if let Some((provider, _)) = app.providers.get(app.selected_provider) {
                let provider_name = provider.as_str().to_string();
                app.provider = provider_name.clone();
                app.add_log(tui::LogLevel::Info, format!("Switched to provider: {}", provider_name));
                app.exit_special_mode();
            }
        }
        _ => {}
    }
}

async fn handle_model_select_key(app: &mut App, key: crossterm::event::KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.exit_special_mode();
        }
        KeyCode::Down => {
            if app.selected_model < app.available_models.len().saturating_sub(1) {
                app.selected_model += 1;
            }
        }
        KeyCode::Up => {
            if app.selected_model > 0 {
                app.selected_model -= 1;
            }
        }
        KeyCode::Enter => {
            if let Some(model) = app.available_models.get(app.selected_model) {
                app.model = model.clone();
                app.add_log(tui::LogLevel::Info, format!("Switched to model: {}", model));
                app.exit_special_mode();
            }
        }
        _ => {}
    }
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
                app.provider = name.clone();
                app.add_log(tui::LogLevel::Info, format!("Switched to provider: {}", name));
            } else {
                app.enter_provider_select();
            }
        }
        TuiCommand::ProviderList => {
            app.add_log(tui::LogLevel::Info, "Available providers:".to_string());
            let providers: Vec<_> = app.providers.iter().map(|(p, c)| (p.as_str().to_string(), *c)).collect();
            let current_provider = app.provider.clone();
            for (provider_name, configured) in providers {
                let status = if provider_name == current_provider {
                    "● active"
                } else if configured {
                    "○ configured"
                } else {
                    "✗ not configured"
                };
                app.add_log(tui::LogLevel::Info, format!("  {} - {}", provider_name, status));
            }
        }
        TuiCommand::ProviderSwitch { name } => {
            if app.providers.iter().any(|(p, _)| p.as_str() == name) {
                app.provider = name.clone();
                app.add_log(tui::LogLevel::Info, format!("Switched to provider: {}", name));
            } else {
                app.add_log(tui::LogLevel::Error, format!("Unknown provider: {}", name));
            }
        }
        TuiCommand::ProviderModels => {
            let provider = LlmProvider::from_str(&app.provider);
            if !provider.supports_models_endpoint() {
                app.add_log(tui::LogLevel::Warn, format!("Provider '{}' does not support model listing via API", app.provider));
                return;
            }
            
            let config = ProviderConfig::for_provider(provider);
            match LlmClient::new(config) {
                Ok(client) => {
                    app.add_log(tui::LogLevel::Info, "Fetching models...".to_string());
                    match client.list_models().await {
                        Ok(models) => {
                            app.available_models = models.clone();
                            app.add_log(tui::LogLevel::Info, format!("Found {} models", models.len()));
                            for model in models.iter().take(10) {
                                app.add_log(tui::LogLevel::Info, format!("  - {}", model));
                            }
                            if models.len() > 10 {
                                app.add_log(tui::LogLevel::Info, format!("  ... and {} more", models.len() - 10));
                            }
                        }
                        Err(e) => {
                            app.add_log(tui::LogLevel::Error, format!("Failed to fetch models: {}", e));
                        }
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Failed to create client: {}", e));
                }
            }
        }
        TuiCommand::Settings => {
            app.enter_settings();
        }
        TuiCommand::ModelList => {
            if app.available_models.is_empty() {
                app.add_log(tui::LogLevel::Info, "No models loaded. Use /provider models to fetch.".to_string());
            } else {
                let model_count = app.available_models.len();
                let models: Vec<_> = app.available_models.clone();
                let current_model = app.model.clone();
                app.add_log(tui::LogLevel::Info, format!("Available models ({}):", model_count));
                for model in models {
                    let prefix = if model == current_model { "● " } else { "  " };
                    app.add_log(tui::LogLevel::Info, format!("{}{}", prefix, model));
                }
            }
        }
        TuiCommand::Model { model_name } => {
            app.model = model_name.clone();
            app.add_log(tui::LogLevel::Info, format!("Switched to model: {}", model_name));
        }
        TuiCommand::Help => {
            app.add_message(CommandParser::help_text());
        }
        TuiCommand::Quit => {
            app.running = false;
        }
        TuiCommand::Status => {
            app.add_log(tui::LogLevel::Info, format!(
                "Status: {} | Provider: {} | Model: {} | Sessions: {} | Pending: {}",
                if app.is_locked { "LOCKED" } else { "UNLOCKED" },
                app.provider,
                app.model,
                app.sessions.len(),
                app.pending_requests.len()
            ));
        }
        TuiCommand::Unknown(cmd) => {
            app.add_log(tui::LogLevel::Warn, format!("Unknown command: {}", cmd));
        }
        TuiCommand::Read { path } => {
            let tool_executor = ToolExecutor::default();
            match tool_executor.execute("read", serde_json::json!({ "path": path })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    let lines: Vec<&str> = output.lines().take(50).collect();
                    for line in lines {
                        app.add_log(tui::LogLevel::Info, line.to_string());
                    }
                    if output.lines().count() > 50 {
                        app.add_log(tui::LogLevel::Info, format!("... and {} more lines", output.lines().count() - 50));
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Read failed: {}", e));
                }
            }
        }
        TuiCommand::Write { path, content } => {
            let tool_executor = ToolExecutor::default();
            let content = content.unwrap_or_default();
            match tool_executor.execute("write", serde_json::json!({ "path": path, "content": content })).await {
                Ok(_) => {
                    app.add_log(tui::LogLevel::Info, format!("Written to {}", path));
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Write failed: {}", e));
                }
            }
        }
        TuiCommand::Edit { path } => {
            app.add_log(tui::LogLevel::Info, format!("Edit mode for {} - use /read first, then /write to save", path));
        }
        TuiCommand::Ls { path } => {
            let tool_executor = ToolExecutor::default();
            let path = path.unwrap_or_else(|| ".".to_string());
            match tool_executor.execute("ls", serde_json::json!({ "path": path })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    for line in output.lines() {
                        app.add_log(tui::LogLevel::Info, line.to_string());
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Ls failed: {}", e));
                }
            }
        }
        TuiCommand::Glob { pattern } => {
            let tool_executor = ToolExecutor::default();
            match tool_executor.execute("glob", serde_json::json!({ "pattern": pattern })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    if output.is_empty() {
                        app.add_log(tui::LogLevel::Info, "No matches found".to_string());
                    } else {
                        for line in output.lines() {
                            app.add_log(tui::LogLevel::Info, line.to_string());
                        }
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Glob failed: {}", e));
                }
            }
        }
        TuiCommand::Grep { pattern, path } => {
            let tool_executor = ToolExecutor::default();
            let path = path.unwrap_or_else(|| ".".to_string());
            match tool_executor.execute("grep", serde_json::json!({ "pattern": pattern, "path": path })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    if output.is_empty() {
                        app.add_log(tui::LogLevel::Info, "No matches found".to_string());
                    } else {
                        for line in output.lines().take(50) {
                            app.add_log(tui::LogLevel::Info, line.to_string());
                        }
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Grep failed: {}", e));
                }
            }
        }
        TuiCommand::Exec { command } => {
            let tool_executor = ToolExecutor::default();
            match tool_executor.execute("exec", serde_json::json!({ "command": command })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    for line in output.lines().take(100) {
                        app.add_log(tui::LogLevel::Info, line.to_string());
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("Exec failed: {}", e));
                }
            }
        }
        TuiCommand::WebSearch { query } => {
            let tool_executor = ToolExecutor::default();
            match tool_executor.execute("web_search", serde_json::json!({ "query": query })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    for line in output.lines().take(20) {
                        app.add_log(tui::LogLevel::Info, line.to_string());
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("WebSearch failed: {}", e));
                }
            }
        }
        TuiCommand::WebFetch { url } => {
            let tool_executor = ToolExecutor::default();
            match tool_executor.execute("web_fetch", serde_json::json!({ "url": url })).await {
                Ok(result) => {
                    let output = result.output.as_str().unwrap_or("");
                    for line in output.lines().take(50) {
                        app.add_log(tui::LogLevel::Info, line.to_string());
                    }
                }
                Err(e) => {
                    app.add_log(tui::LogLevel::Error, format!("WebFetch failed: {}", e));
                }
            }
        }
        TuiCommand::Chat { content } => {
            app.add_chat_message(tui::ChatRole::User, content.clone());
            app.add_log(tui::LogLevel::Info, format!("You: {}", content));
            app.add_chat_message(tui::ChatRole::System, "Chat requires WebSocket connection to Gateway. Use /unlock first, then connect via Web UI.".to_string());
        }
        TuiCommand::SessionNew { name } => {
            let session_name = name.unwrap_or_else(|| format!("session_{}", chrono::Utc::now().format("%Y%m%d_%H%M%S")));
            app.sessions.push(tui::SessionInfo {
                id: session_name.clone(),
                name: session_name.clone(),
                status: tui::SessionStatus::Active,
                model: app.model.clone(),
                message_count: 0,
                token_count: 0,
            });
            app.active_session = Some(session_name.clone());
            app.add_log(tui::LogLevel::Info, format!("Created session: {}", session_name));
        }
        TuiCommand::SessionSwitch { name } => {
            if app.sessions.iter().any(|s| s.name == name) {
                app.active_session = Some(name.clone());
                app.add_log(tui::LogLevel::Info, format!("Switched to session: {}", name));
            } else {
                app.add_log(tui::LogLevel::Error, format!("Session not found: {}", name));
            }
        }
        TuiCommand::SessionList => {
            app.add_log(tui::LogLevel::Info, "Sessions:".to_string());
            let active_session = app.active_session.clone();
            let sessions: Vec<_> = app.sessions.iter().map(|s| s.name.clone()).collect();
            for name in sessions {
                let session = app.sessions.iter().find(|s| s.name == name).unwrap();
                let status = match session.status {
                    tui::SessionStatus::Active => "active",
                    tui::SessionStatus::Idle => "idle",
                    tui::SessionStatus::Error => "error",
                };
                let marker = if active_session.as_deref() == Some(&name) { "●" } else { "○" };
                app.add_log(tui::LogLevel::Info, format!("  {} {} ({})", marker, name, status));
            }
        }
        TuiCommand::Logs { level } => {
            app.log_filter = level.and_then(|l| match l.to_lowercase().as_str() {
                "debug" => Some(tui::LogLevel::Debug),
                "info" => Some(tui::LogLevel::Info),
                "warn" | "warning" => Some(tui::LogLevel::Warn),
                "error" => Some(tui::LogLevel::Error),
                _ => None,
            });
            if let Some(ref l) = app.log_filter {
                app.add_log(tui::LogLevel::Info, format!("Log filter set to: {:?}", l));
            } else {
                app.add_log(tui::LogLevel::Info, "Log filter cleared".to_string());
            }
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

async fn run_config_command(config: &mut Config, command: ConfigCommands) -> anyhow::Result<()> {
    match command {
        ConfigCommands::Show => {
            println!("{}", toml::to_string_pretty(&config)?);
        }
        ConfigCommands::Edit => {
            let config_path = Config::config_path();
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
            std::process::Command::new(editor)
                .arg(&config_path)
                .status()?;
        }
        ConfigCommands::Init => {
            let config_path = Config::config_path();
            config.save(&config_path)?;
            println!("Created config at {:?}", config_path);
        }
        ConfigCommands::Set { key, value } => {
            match key.as_str() {
                "provider" => {
                    if config.llm.set_active_provider(&value) {
                        config.save(&Config::config_path())?;
                        println!("Set default provider to: {}", value);
                    } else {
                        println!("Provider '{}' not found in config", value);
                    }
                }
                "model" => {
                    if let Some(provider) = config.llm.get_active_provider() {
                        let mut provider = provider.clone();
                        provider.default_model = Some(value.clone());
                        config.llm.add_or_update_provider(provider);
                        config.save(&Config::config_path())?;
                        println!("Set default model to: {}", value);
                    }
                }
                _ => {
                    println!("Unknown config key: {}", key);
                }
            }
        }
        ConfigCommands::Get { key } => {
            match key.as_str() {
                "provider" => {
                    println!("Default provider: {}", config.llm.default_provider);
                }
                "model" => {
                    let model = config.llm.get_active_provider()
                        .and_then(|p| p.default_model.clone())
                        .unwrap_or_else(|| "gpt-4o".to_string());
                    println!("Default model: {}", model);
                }
                _ => {
                    println!("Unknown config key: {}", key);
                }
            }
        }
    }
    Ok(())
}

async fn run_provider_command(config: &mut Config, command: ProviderCommands) -> anyhow::Result<()> {
    match command {
        ProviderCommands::List => {
            println!("Available providers:");
            for provider in LlmProvider::all_providers() {
                let is_active = provider.as_str() == config.llm.default_provider;
                let is_configured = config.llm.is_provider_configured(provider.as_str());
                let status = if is_active {
                    "● active"
                } else if is_configured {
                    "○ configured"
                } else {
                    "✗ not configured"
                };
                println!("  {:12} {}", provider.as_str(), status);
            }
        }
        ProviderCommands::Use { name } => {
            if config.llm.set_active_provider(&name) {
                config.save(&Config::config_path())?;
                println!("Switched to provider: {}", name);
            } else {
                println!("Provider '{}' not found. Add it first with 'nekoclaw provider add'.", name);
            }
        }
        ProviderCommands::Current => {
            println!("Current provider: {}", config.llm.default_provider);
            if let Some(provider) = config.llm.get_active_provider() {
                println!("  Base URL: {}", provider.base_url.as_deref().unwrap_or("default"));
                println!("  Default model: {}", provider.default_model.as_deref().unwrap_or("none"));
                let is_configured = config.llm.is_provider_configured(&provider.name);
                println!("  Configured: {}", if is_configured { "yes" } else { "no" });
            }
        }
        ProviderCommands::Models { provider } => {
            let provider_name = provider.as_deref().unwrap_or(&config.llm.default_provider);
            let llm_provider = LlmProvider::from_str(provider_name);
            
            if !llm_provider.supports_models_endpoint() {
                println!("Provider '{}' does not support model listing via API", provider_name);
                return Ok(());
            }
            
            let provider_config = config.llm.get_provider(provider_name)
                .map(|p| p.to_llm_provider_config())
                .unwrap_or_else(|| ProviderConfig::for_provider(llm_provider));
            
            let client = LlmClient::new(provider_config)?;
            let models = client.list_models().await?;
            
            println!("Available models from {}:", provider_name);
            for model in models {
                println!("  - {}", model);
            }
        }
        ProviderCommands::Add { name, base_url, api_key_env, default_model } => {
            let provider_config = config::ProviderConfig {
                name: name.clone(),
                api_key: None,
                api_key_env: api_key_env.or_else(|| LlmProvider::from_str(&name).default_api_key_env()),
                base_url: base_url.or_else(|| LlmProvider::from_str(&name).default_base_url()),
                default_model: default_model.or_else(|| LlmProvider::from_str(&name).default_model()),
            };
            config.llm.add_or_update_provider(provider_config);
            config.save(&Config::config_path())?;
            println!("Added/updated provider: {}", name);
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
                model.unwrap_or_else(|| config.llm.get_active_provider()
                    .and_then(|p| p.default_model.clone())
                    .unwrap_or_else(|| "gpt-4o".to_string())),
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
    
    println!("\n[LLM Providers]");
    println!("  Default provider: {}", config.llm.default_provider);
    for provider in &config.llm.providers {
        let is_active = provider.name == config.llm.default_provider;
        let is_configured = config.llm.is_provider_configured(&provider.name);
        let status = if is_active { "●" } else if is_configured { "○" } else { "✗" };
        println!("  {} {} (model: {})", 
            status, 
            provider.name,
            provider.default_model.as_deref().unwrap_or("none")
        );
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
