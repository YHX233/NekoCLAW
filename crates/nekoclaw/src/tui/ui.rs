use chrono::Utc;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Tabs, Wrap},
    Frame,
};

use nekoclaw_auth::AuthCodeType;
use nekoclaw_llm::LlmProvider;

use super::app::{App, AppMode, InputMode, SessionStatus, SettingsTab};

pub fn draw(f: &mut Frame, app: &App) {
    match app.mode {
        AppMode::Main => draw_main(f, app),
        AppMode::Settings => draw_settings(f, app),
        AppMode::ProviderSelect => draw_provider_select(f, app),
        AppMode::ModelSelect => draw_model_select(f, app),
    }
}

fn draw_main(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(8),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.area());
    
    draw_header(f, app, chunks[0]);
    draw_sessions_table(f, app, chunks[1]);
    draw_main_area(f, app, chunks[2]);
    draw_input(f, app, chunks[3]);
}

fn draw_settings(f: &mut Frame, app: &App) {
    let area = centered_rect(80, 80, f.area());
    
    f.render_widget(Clear, area);
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);
    
    let titles = vec!["General", "Providers", "Models", "Gateway"];
    let tabs = Tabs::new(titles.iter().map(|t| Line::from(*t)).collect::<Vec<_>>())
        .select(match app.settings_tab {
            SettingsTab::General => 0,
            SettingsTab::Providers => 1,
            SettingsTab::Models => 2,
            SettingsTab::Gateway => 3,
            SettingsTab::Tools => 4,
            SettingsTab::Security => 5,
        })
        .block(
            Block::default()
                .title(" Settings ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD));
    
    f.render_widget(tabs, chunks[0]);
    
    match app.settings_tab {
        SettingsTab::General => draw_settings_general(f, app, chunks[1]),
        SettingsTab::Providers => draw_settings_providers(f, app, chunks[1]),
        SettingsTab::Models => draw_settings_models(f, app, chunks[1]),
        SettingsTab::Gateway => draw_settings_gateway(f, app, chunks[1]),
        SettingsTab::Tools => draw_settings_tools(f, app, chunks[1]),
        SettingsTab::Security => draw_settings_security(f, app, chunks[1]),
    }
    
    let help = Paragraph::new("Tab/→: Next tab | Shift+Tab/←: Prev tab | Esc: Close")
        .style(Style::default().fg(Color::Gray))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(help, chunks[2]);
}

fn draw_settings_general(f: &mut Frame, app: &App, area: Rect) {
    let text = vec![
        Line::from(vec![
            Span::styled("Version: ", Style::default().fg(Color::Cyan)),
            Span::raw(&app.version),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Gateway URL: ", Style::default().fg(Color::Cyan)),
            Span::raw(&app.gateway_url),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Current Provider: ", Style::default().fg(Color::Cyan)),
            Span::styled(&app.provider, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::styled("Current Model: ", Style::default().fg(Color::Cyan)),
            Span::styled(&app.model, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Uptime: ", Style::default().fg(Color::Cyan)),
            Span::raw(app.format_uptime()),
        ]),
        Line::from(vec![
            Span::styled("Status: ", Style::default().fg(Color::Cyan)),
            Span::styled(
                if app.is_locked { "🔒 Locked" } else { "● Running" },
                Style::default().fg(if app.is_locked { Color::Red } else { Color::Green }),
            ),
        ]),
    ];
    
    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .wrap(Wrap { trim: true });
    
    f.render_widget(paragraph, area);
}

fn draw_settings_providers(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .providers
        .iter()
        .enumerate()
        .map(|(i, (provider, configured))| {
            let is_selected = i == app.settings_selected;
            let is_active = provider.as_str() == app.provider;
            
            let status = if is_active {
                "● "
            } else if *configured {
                "○ "
            } else {
                "✗ "
            };
            
            let status_color = if is_active {
                Color::Green
            } else if *configured {
                Color::Gray
            } else {
                Color::Red
            };
            
            let style = if is_selected {
                Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            
            ListItem::new(Line::from(vec![
                Span::styled(status, Style::default().fg(status_color)),
                Span::styled(format!("{:12}", provider.as_str()), style),
                Span::styled(
                    if is_active {
                        " [ACTIVE]"
                    } else if *configured {
                        " [configured]"
                    } else {
                        " [not configured]"
                    },
                    Style::default().fg(Color::Gray),
                ),
            ]))
        })
        .collect();
    
    let list = List::new(items)
        .block(
            Block::default()
                .title(" Providers (Enter to select) ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        );
    
    f.render_widget(list, area);
}

fn draw_settings_models(f: &mut Frame, app: &App, area: Rect) {
    let text = if app.available_models.is_empty() {
        vec![
            Line::from("No models loaded yet."),
            Line::from(""),
            Line::from("Use /provider models to fetch models from the current provider."),
        ]
    } else {
        app.available_models
            .iter()
            .map(|m| Line::from(Span::raw(m)))
            .collect()
    };
    
    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .title(" Available Models ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .wrap(Wrap { trim: true });
    
    f.render_widget(paragraph, area);
}

fn draw_settings_gateway(f: &mut Frame, app: &App, area: Rect) {
    let text = vec![
        Line::from(vec![
            Span::styled("Host: ", Style::default().fg(Color::Cyan)),
            Span::raw("127.0.0.1"),
        ]),
        Line::from(vec![
            Span::styled("Port: ", Style::default().fg(Color::Cyan)),
            Span::raw("18765"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("WebSocket: ", Style::default().fg(Color::Cyan)),
            Span::raw(&app.gateway_url),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Max Connections: ", Style::default().fg(Color::Cyan)),
            Span::raw("100"),
        ]),
        Line::from(vec![
            Span::styled("Max Message Size: ", Style::default().fg(Color::Cyan)),
            Span::raw("10MB"),
        ]),
    ];
    
    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .title(" Gateway Configuration ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .wrap(Wrap { trim: true });
    
    f.render_widget(paragraph, area);
}

fn draw_settings_tools(f: &mut Frame, app: &App, area: Rect) {
    let text = vec![
        Line::from(vec![
            Span::styled("Enabled Tools: ", Style::default().fg(Color::Cyan)),
        ]),
        Line::from("  • read - Read file contents"),
        Line::from("  • write - Write content to a file"),
        Line::from("  • edit - Edit a file"),
        Line::from("  • ls - List directory contents"),
        Line::from("  • glob - Find files matching a pattern"),
        Line::from("  • grep - Search for patterns in files"),
        Line::from("  • exec - Execute shell commands"),
        Line::from("  • web_fetch - Fetch web page content"),
        Line::from("  • web_search - Search the web"),
        Line::from(""),
        Line::from(vec![
            Span::styled("Sandbox Mode: ", Style::default().fg(Color::Cyan)),
            Span::raw("Disabled"),
        ]),
        Line::from(vec![
            Span::styled("Allowed Commands: ", Style::default().fg(Color::Cyan)),
            Span::raw("All (not restricted)"),
        ]),
        Line::from(""),
        Line::from("Press 'e' to edit enabled tools"),
    ];
    
    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .title(" Tools Configuration ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .wrap(Wrap { trim: true });
    
    f.render_widget(paragraph, area);
}

fn draw_settings_security(f: &mut Frame, app: &App, area: Rect) {
    let text = vec![
        Line::from(vec![
            Span::styled("Audit Log: ", Style::default().fg(Color::Cyan)),
            Span::raw("Enabled"),
        ]),
        Line::from(vec![
            Span::styled("JWT Expiration: ", Style::default().fg(Color::Cyan)),
            Span::raw("168 hours (7 days)"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Security Settings: ", Style::default().fg(Color::Cyan)),
        ]),
        Line::from("  • All connections are local (127.0.0.1)"),
        Line::from("  • JWT tokens required for authentication"),
        Line::from("  • Device authorization via codes"),
    ];
    
    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .title(" Security Configuration ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .wrap(Wrap { trim: true });
    
    f.render_widget(paragraph, area);
}

fn draw_provider_select(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 70, f.area());
    
    f.render_widget(Clear, area);
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);
    
    let title = Paragraph::new("Select Provider")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(title, chunks[0]);
    
    let items: Vec<ListItem> = app
        .providers
        .iter()
        .enumerate()
        .map(|(i, (provider, configured))| {
            let is_selected = i == app.selected_provider;
            let is_active = provider.as_str() == app.provider;
            
            let status = if is_active {
                "● "
            } else if *configured {
                "○ "
            } else {
                "✗ "
            };
            
            let status_color = if is_active {
                Color::Green
            } else if *configured {
                Color::Gray
            } else {
                Color::Red
            };
            
            let style = if is_selected {
                Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            
            ListItem::new(Line::from(vec![
                Span::styled(status, Style::default().fg(status_color)),
                Span::styled(format!("{:12}", provider.as_str()), style),
                Span::styled(
                    if is_active {
                        " [ACTIVE]"
                    } else if *configured {
                        " [ready]"
                    } else {
                        " [needs API key]"
                    },
                    Style::default().fg(Color::Gray),
                ),
            ]))
        })
        .collect();
    
    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(Style::default().bg(Color::Blue));
    
    f.render_widget(list, chunks[1]);
    
    let help = Paragraph::new("↑/↓: Navigate | Enter: Select | Esc: Cancel")
        .style(Style::default().fg(Color::Gray))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(help, chunks[2]);
}

fn draw_model_select(f: &mut Frame, app: &App) {
    let area = centered_rect(70, 80, f.area());
    
    f.render_widget(Clear, area);
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);
    
    let title = Paragraph::new(format!("Select Model ({})", app.provider))
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(title, chunks[0]);
    
    if app.available_models.is_empty() {
        let msg = Paragraph::new("No models available.\n\nUse /provider models to fetch from API.")
            .style(Style::default().fg(Color::Yellow))
            .alignment(ratatui::layout::Alignment::Center);
        f.render_widget(msg, chunks[1]);
    } else {
        let items: Vec<ListItem> = app
            .available_models
            .iter()
            .enumerate()
            .map(|(i, model)| {
                let is_selected = i == app.selected_model;
                let is_active = model == &app.model;
                
                let style = if is_selected {
                    Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
                } else if is_active {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default()
                };
                
                let prefix = if is_active { "● " } else { "  " };
                
                ListItem::new(Line::from(vec![
                    Span::raw(prefix),
                    Span::styled(model.clone(), style),
                ]))
            })
            .collect();
        
        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .highlight_style(Style::default().bg(Color::Blue));
        
        f.render_widget(list, chunks[1]);
    }
    
    let help = Paragraph::new("↑/↓: Navigate | Enter: Select | Esc: Cancel")
        .style(Style::default().fg(Color::Gray))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(help, chunks[2]);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let status_color = if app.is_locked {
        Color::Red
    } else {
        Color::Green
    };
    
    let status_text = if app.is_locked {
        "🔒 Locked"
    } else {
        "● Running"
    };
    
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            format!("NekoCLAW v{} ", app.version),
            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        ),
        Span::raw("│ "),
        Span::styled(status_text, Style::default().fg(status_color)),
        Span::raw(" │ "),
        Span::styled(
            app.gateway_url.clone(),
            Style::default().fg(Color::Cyan),
        ),
        Span::raw(" │ Model: "),
        Span::styled(
            app.model.clone(),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw(" │ Uptime: "),
        Span::styled(
            app.format_uptime(),
            Style::default().fg(Color::Gray),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta)),
    );
    
    f.render_widget(header, area);
}

fn draw_sessions_table(f: &mut Frame, app: &App, area: Rect) {
    let rows: Vec<ListItem> = app
        .sessions
        .iter()
        .map(|s| {
            let status_icon = match s.status {
                SessionStatus::Active => "●",
                SessionStatus::Idle => "○",
                SessionStatus::Error => "✗",
            };
            let status_color = match s.status {
                SessionStatus::Active => Color::Green,
                SessionStatus::Idle => Color::Gray,
                SessionStatus::Error => Color::Red,
            };
            
            ListItem::new(Line::from(vec![
                Span::styled(status_icon, Style::default().fg(status_color)),
                Span::raw(" "),
                Span::styled(
                    format!("{:10}", s.name),
                    Style::default().fg(Color::White),
                ),
                Span::raw(" │ "),
                Span::styled(
                    format!("{:12}", s.model),
                    Style::default().fg(Color::Cyan),
                ),
                Span::raw(" │ "),
                Span::styled(
                    format!("{:5} msgs", s.message_count),
                    Style::default().fg(Color::Gray),
                ),
                Span::raw(" │ "),
                Span::styled(
                    format!("{:6} tokens", s.token_count),
                    Style::default().fg(Color::Yellow),
                ),
            ]))
        })
        .collect();
    
    let sessions = List::new(rows)
        .block(
            Block::default()
                .title(" Sessions ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        );
    
    f.render_widget(sessions, area);
}

fn draw_main_area(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);
    
    draw_logs_panel(f, app, chunks[0]);
    draw_pending_requests(f, app, chunks[1]);
}

fn draw_logs_panel(f: &mut Frame, app: &App, area: Rect) {
    let logs: Vec<ListItem> = app
        .logs
        .iter()
        .rev()
        .take(area.height.saturating_sub(2) as usize)
        .rev()
        .map(|l| {
            let time = l.timestamp.format("%H:%M:%S");
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("[{:?}] ", l.level),
                    Style::default().fg(l.level.color()),
                ),
                Span::styled(
                    format!("{} ", time),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::raw(&l.message),
            ]))
        })
        .collect();
    
    let logs_widget = List::new(logs)
        .block(
            Block::default()
                .title(" Logs ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green)),
        );
    
    f.render_widget(logs_widget, area);
}

fn draw_pending_requests(f: &mut Frame, app: &App, area: Rect) {
    let mut items = Vec::new();
    
    if !app.pending_requests.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "Pending Auth Requests:",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ))));
        
        for (i, req) in app.pending_requests.iter().enumerate() {
            let elapsed = req.requested_at.signed_duration_since(Utc::now()).num_seconds().abs();
            let mins = elapsed / 60;
            let secs = elapsed % 60;
            
            items.push(ListItem::new(Line::from(vec![
                Span::styled(
                    format!("[{}] ", i + 1),
                    Style::default().fg(Color::Cyan),
                ),
                Span::raw(&req.ip_address),
                Span::raw(" - "),
                Span::styled(
                    format!("{:02}:{:02} ago", mins, secs),
                    Style::default().fg(Color::Gray),
                ),
            ])));
        }
    }
    
    if !app.active_codes.is_empty() {
        items.push(ListItem::new(Line::from("")));
        items.push(ListItem::new(Line::from(Span::styled(
            "Active Codes:",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        ))));
        
        for code in &app.active_codes {
            if code.is_valid() {
                let remaining = code.expires_at.signed_duration_since(Utc::now()).num_minutes();
                let code_type = match code.code_type {
                    AuthCodeType::OneTime => "OT",
                    AuthCodeType::LongTerm => "LT",
                };
                
                items.push(ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("[{}] ", code_type),
                        Style::default().fg(Color::Magenta),
                    ),
                    Span::styled(
                        code.display_code(),
                        Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" - "),
                    Span::styled(
                        format!("{}min left", remaining),
                        Style::default().fg(Color::Gray),
                    ),
                ])));
            }
        }
    }
    
    if !app.devices.is_empty() {
        items.push(ListItem::new(Line::from("")));
        items.push(ListItem::new(Line::from(Span::styled(
            "Authorized Devices:",
            Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD),
        ))));
        
        for device in &app.devices {
            let status = if device.is_revoked {
                "✗"
            } else {
                "●"
            };
            let color = if device.is_revoked {
                Color::Red
            } else {
                Color::Green
            };
            
            items.push(ListItem::new(Line::from(vec![
                Span::styled(status, Style::default().fg(color)),
                Span::raw(" "),
                Span::raw(&device.name),
                Span::raw(" ("),
                Span::raw(&device.ip_address),
                Span::raw(")"),
            ])));
        }
    }
    
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No pending requests",
            Style::default().fg(Color::Gray),
        ))));
    }
    
    let panel = List::new(items)
        .block(
            Block::default()
                .title(" Auth & Info ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        );
    
    f.render_widget(panel, area);
}

fn draw_input(f: &mut Frame, app: &App, area: Rect) {
    let style = match app.input_mode {
        InputMode::Normal => Style::default().fg(Color::Gray),
        InputMode::Editing => Style::default().fg(Color::Yellow),
    };
    
    let input = Paragraph::new(app.input.as_str())
        .style(style)
        .block(
            Block::default()
                .title(" Command (press 'i' to edit, Esc to cancel) ")
                .borders(Borders::ALL)
                .border_style(style),
        );
    
    f.render_widget(input, area);
    
    if app.input_mode == InputMode::Editing {
        let cursor_x = area.x + app.input.len() as u16 + 1;
        if cursor_x < area.x + area.width {
            f.set_cursor_position((cursor_x, area.y + 1));
        }
    }
}
