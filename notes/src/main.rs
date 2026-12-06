mod models;
mod serve;
mod ui;
use crate::serve::note_service::{search_note_by_title, update_note_by_title, view_all_notes};
use crate::ui::terminal::{delete_note_by_id, get_menu_choice};
use models::note::Note;
use ui::terminal::get_note_from_terminal;
fn main() {
    let mut notes: Vec<Note> = Vec::new();
    loop {
        println!("Wellcome to Rust Notes!");
        let choice = get_menu_choice();
        match choice {
            'N' => {
                let note1 = get_note_from_terminal();
                notes.push(note1);
                println!("Note Inserted successfully");
            }
            'D' => {
                delete_note_by_id(&mut notes);
            }
            'V' => {
                view_all_notes(&notes);
            }
            'S' => {
                search_note_by_title(&notes);
            }
            'U' => {
                update_note_by_title(&mut notes);
            }
            'Q' => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option. Try again."),
        }
    }
}
