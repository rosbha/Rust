use crate::models::note::Note;
pub fn view_all_notes(notes: &[Note]) {
    for note in notes.iter() {
        println!("Note Id:{}", note.id);
        println!("Note Title: {}", note.title);
        println!("Note Contents:{}", note.contents);
        println!("Note Created date:{}", note.date);
    }
}

pub fn search_note_by_title(notes: &Vec<Note>) {
    let mut title = String::new();

    println!("Enter note title to search:");

    io::stdin()
        .read_line(&mut title)
        .expect("Failed to read title");

    let search_title = title.trim().to_lowercase();

    match notes
        .iter()
        .find(|note| note.title.to_lowercase().contains(&search_title))
    {
        Some(note) => {
            println!("Note found!");
            println!("ID: {}", note.id);
            println!("Title: {}", note.title);
            println!("Contents: {}", note.contents);
            println!("Date: {}", note.date);
        }

        None => {
            println!("No matching note found.");
        }
    }
}
use std::io::{self, Write};

pub fn update_note_by_title(notes: &mut Vec<Note>) {
    let mut title = String::new();

    print!("Enter the title of the note to update: ");
    io::stdout().flush().expect("Failed to flush stdout");

    io::stdin()
        .read_line(&mut title)
        .expect("Failed to read title");

    let search_title = title.trim().to_lowercase();

    match notes
        .iter_mut()
        .find(|note| note.title.to_lowercase() == search_title)
    {
        Some(note) => {
            println!("Note found!");
            println!("Current title: {}", note.title);
            println!("Current contents: {}", note.contents);

            let mut new_title = String::new();
            let mut new_contents = String::new();

            print!("Enter new title: ");
            io::stdout().flush().expect("Failed to flush stdout");

            io::stdin()
                .read_line(&mut new_title)
                .expect("Failed to read new title");

            print!("Enter new contents: ");
            io::stdout().flush().expect("Failed to flush stdout");

            io::stdin()
                .read_line(&mut new_contents)
                .expect("Failed to read new contents");

            note.title = new_title.trim().to_string();
            note.contents = new_contents.trim().to_string();

            println!("Note updated successfully!");
        }

        None => {
            println!("Note not found!");
        }
    }
}
