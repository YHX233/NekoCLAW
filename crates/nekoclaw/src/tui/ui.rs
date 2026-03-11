use chrono::Utc;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use nekoclaw_auth::AuthCodeType;

use super::app::{App, InputMode, SessionStatus};

pub fn draw(f: &mut Frame, app: &App) {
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
