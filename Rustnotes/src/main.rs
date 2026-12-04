mod note;
use crossterm::event::{self, Event, KeyCode::KeypadBegin};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{
        Constraint,
        Direction::{self, Vertical},
        Layout,
    },
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};
use std::io;

fn main() -> io::Result<()> {
    let mut notes: Vec<note::Note> = Vec::new();

    let terminal = ratatui::init();

    let result = run(terminal, &mut notes);

    ratatui::restore();

    result
}

fn run(mut terminal: DefaultTerminal, notes: &mut Vec<note::Note>) -> io::Result<()> {
    loop {
        terminal.draw(render)?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                crossterm::event::KeyCode::Char('q') => break,

                crossterm::event::KeyCode::Char('n') => {
                    let new_note = note::get_note_from_terminal();
                    notes.push(new_note);
                }

                _ => {}
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame) {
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

    let body = Paragraph::new("Welcome to RustNotes!\n\nYour notes will appear here.").block(
        Block::default()
            .title(" Dashboard ")
            .borders(Borders::ALL)
            .style(Color::Yellow),
    );

    let footer = Paragraph::new(" [N] New Note, [D] Delete Note, [U] Update Note, [Q] Quit ")
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(header, layout[0]);
    frame.render_widget(body, layout[1]);
    frame.render_widget(footer, layout[2]);
}
