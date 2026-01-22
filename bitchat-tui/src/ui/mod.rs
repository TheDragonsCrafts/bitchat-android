use crossterm::{
    event::{self, Event, KeyCode},
};
use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::{io, time::Duration};
use tui_input::{backend::crossterm::EventHandler, Input};

pub struct App {
    pub input: Input,
    pub messages: Vec<ChatMessage>,
    pub peers: Vec<Peer>,
    pub current_channel: String,
    pub should_quit: bool,
}

pub struct ChatMessage {
    pub sender: String,
    pub content: String,
    pub is_me: bool,
    pub timestamp: String,
}

pub struct Peer {
    pub name: String,
    pub status: PeerStatus,
    pub fingerprint: String,
}

pub enum PeerStatus {
    Online,
    Offline,
    Connecting,
}

impl App {
    pub fn new() -> Self {
        Self {
            input: Input::default(),
            messages: vec![
                ChatMessage {
                    sender: "System".to_string(),
                    content: "Welcome to BitChat TUI v0.1.0".to_string(),
                    is_me: false,
                    timestamp: "12:00".to_string(),
                }
            ],
            peers: vec![
                Peer { name: "#general".to_string(), status: PeerStatus::Online, fingerprint: "".to_string() },
                Peer { name: "Alice".to_string(), status: PeerStatus::Online, fingerprint: "abcd...".to_string() },
                Peer { name: "Bob".to_string(), status: PeerStatus::Offline, fingerprint: "efgh...".to_string() },
            ],
            current_channel: "#general".to_string(),
            should_quit: false,
        }
    }

    pub fn on_tick(&mut self) {}
}

pub fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, &app))?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Enter => {
                        let input_value = app.input.value().to_string();
                        if !input_value.is_empty() {
                            app.messages.push(ChatMessage {
                                sender: "Me".to_string(),
                                content: input_value,
                                is_me: true,
                                timestamp: "Now".to_string(),
                            });
                            app.input.reset();
                        }
                    }
                    KeyCode::Esc => {
                        app.should_quit = true;
                    }
                    _ => {
                        app.input.handle_event(&Event::Key(key));
                    }
                }
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

fn ui(f: &mut Frame, app: &App) {
    let size = f.size();

    // Main layout: Top bar, Middle (Sidebar + Chat), Bottom (Input)
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top status line
            Constraint::Min(1),    // Main content
            Constraint::Length(3), // Input bar
        ].as_ref())
        .split(size);

    // Top Status Bar
    let status_text = format!("BitChat TUI | Channel: {} | Status: Connected (Tor: On)", app.current_channel);
    let status_bar = Paragraph::new(status_text)
        .style(Style::default().fg(Color::Black).bg(Color::Cyan));
    f.render_widget(status_bar, chunks[0]);

    // Middle Split: Sidebar vs Chat
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20), // Sidebar
            Constraint::Percentage(80), // Chat
        ].as_ref())
        .split(chunks[1]);

    // Sidebar (Peers/Channels)
    let peers: Vec<ListItem> = app.peers
        .iter()
        .map(|p| {
            let (symbol, color) = match p.status {
                PeerStatus::Online => ("●", Color::Green),
                PeerStatus::Offline => ("○", Color::Gray),
                PeerStatus::Connecting => ("◌", Color::Yellow),
            };
            let content = format!("{} {}", symbol, p.name);
            ListItem::new(content).style(Style::default().fg(color))
        })
        .collect();

    let sidebar = List::new(peers)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).title(" Peers "))
        .highlight_style(Style::default().add_modifier(Modifier::BOLD));
    f.render_widget(sidebar, main_chunks[0]);

    // Chat Area
    let messages: Vec<ListItem> = app.messages
        .iter()
        .map(|m| {
            let sender_style = if m.is_me {
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            };

            let header = Line::from(vec![
                Span::styled(format!("[{}] ", m.timestamp), Style::default().fg(Color::DarkGray)),
                Span::styled(format!("{}: ", m.sender), sender_style),
                Span::raw(&m.content),
            ]);

            ListItem::new(header)
        })
        .collect();

    let chat_box = List::new(messages)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).title(" Chat "));

    // Note: To properly scroll to bottom, we usually use state.select(last_index).
    // For now, we just render the list.
    f.render_widget(chat_box, main_chunks[1]);

    // Input Bar
    let input_paragraph = Paragraph::new(app.input.value())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).title(" Message "));
    f.render_widget(input_paragraph, chunks[2]);

    // Cursor
    f.set_cursor(
        chunks[2].x + app.input.visual_cursor() as u16 + 1,
        chunks[2].y + 1,
    );
}
