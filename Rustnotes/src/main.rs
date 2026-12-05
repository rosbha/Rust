mod note;
use crossterm::event::{
    self, Event,
    KeyCode::{self, KeypadBegin},
};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{
        Constraint,
        Direction::{self, Vertical},
        Layout,
    },
    style::{Color, Style},
    widgets::{Block, Borders, Clear, Paragraph},
};
use std::io;
struct NotePopup {
    title: String,
    contents: String,
    active_field: usize,
}

impl NotePopup {
    fn new() -> Self {
        Self {
            title: String::new(),
            contents: String::new(),
            active_field: 0,
        }
    }
}

fn main() -> io::Result<()> {
    let mut notes: Vec<note::Note> = Vec::new();

    let terminal = ratatui::init();

    let result = run(terminal, &mut notes);

    ratatui::restore();

    result
}
fn run(mut terminal: DefaultTerminal, notes: &mut Vec<note::Note>) -> io::Result<()> {
    let mut popup: Option<NotePopup> = None;

    loop {
        terminal.draw(|frame| render(frame, notes, popup.as_ref()))?;

        if let Event::Key(key) = event::read()? {
            if let Some(form) = popup.as_mut() {
                match key.code {
                    KeyCode::Esc => {
                        popup = None;
                    }

                    KeyCode::Tab => {
                        form.active_field = (form.active_field + 1) % 2;
                    }

                    KeyCode::Enter => {
                        if form.active_field == 0 {
                            form.active_field = 1;
                        } else {
                            if !form.title.trim().is_empty() {
                                let new_note = note::Note::new(
                                    form.title.trim().to_string(),
                                    form.contents.trim().to_string(),
                                );

                                notes.push(new_note);
                            }

                            popup = None;
                        }
                    }

                    KeyCode::Backspace => {
                        let input = if form.active_field == 0 {
                            &mut form.title
                        } else {
                            &mut form.contents
                        };

                        input.pop();
                    }

                    KeyCode::Char(c) => {
                        let input = if form.active_field == 0 {
                            &mut form.title
                        } else {
                            &mut form.contents
                        };

                        input.push(c);
                    }

                    _ => {}
                }
            } else {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('n') => {
                        popup = Some(NotePopup::new());
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame, notes: &[note::Note], popup: Option<&NotePopup>) {
    let area = frame.area();

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);

    let header = Paragraph::new("RustNotes - My Personal Notes")
        .block(Block::default().borders(Borders::ALL));

    let body_content = if notes.is_empty() {
        "Welcome to RustNotes!\n\nYour notes will appear here.".to_string()
    } else {
        notes
            .iter()
            .map(|note| {
                format!(
                    "Title: {}\nContent: {}\nDate: {}",
                    note.title, note.contents, note.date
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n----------------\n\n")
    };

    let body = Paragraph::new(body_content)
        .block(Block::default().title(" Dashboard ").borders(Borders::ALL));

    let footer = Paragraph::new("[N] New Note, [D] Delete Note, [U] Update Note, [Q] Quit")
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, layout[0]);
    frame.render_widget(body, layout[1]);
    frame.render_widget(footer, layout[2]);

    if let Some(popup) = popup {
        render_popup(frame, popup);
    }
}
fn render_popup(frame: &mut Frame, popup: &NotePopup) {
    let area = centered_rect(60, 50, frame.area());

    frame.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Length(3),
        ])
        .split(area);

    let title = Paragraph::new(popup.title.as_str()).block(
        Block::default()
            .title(" Title ")
            .borders(Borders::ALL)
            .border_style(if popup.active_field == 0 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            }),
    );

    let content = Paragraph::new(popup.contents.as_str()).block(
        Block::default()
            .title(" Content ")
            .borders(Borders::ALL)
            .border_style(if popup.active_field == 1 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            }),
    );

    let footer = Paragraph::new("Tab: Switch | Enter: Save | Esc: Cancel");

    frame.render_widget(title, chunks[0]);
    frame.render_widget(content, chunks[1]);
    frame.render_widget(footer, chunks[2]);
}
fn centered_rect(
    percent_x: u16,
    percent_y: u16,
    area: ratatui::layout::Rect,
) -> ratatui::layout::Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
