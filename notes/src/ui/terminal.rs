use crate::models::note::Note;
use chrono::Utc;
use std::io::{self, Write};

pub fn get_note_from_terminal() -> Note {
    let id: u32;

    println!("####### Enter Note Details #######");

    // Keep asking until a valid ID is entered
    loop {
        let mut input = String::new();

        println!("Note ID:");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read Note ID");

        match input.trim().parse::<u32>() {
            Ok(value) => {
                id = value;
                break;
            }
            Err(_) => {
                println!("Invalid ID! Please enter a number.");
            }
        }
    }

    let mut title = String::new();
    println!("Note Title:");

    io::stdin()
        .read_line(&mut title)
        .expect("Failed to read Note Title");

    let mut contents = String::new();
    println!("Note Contents:");

    io::stdin()
        .read_line(&mut contents)
        .expect("Failed to read Note Contents");

    Note {
        id,
        title: title.trim().to_string(),
        contents: contents.trim().to_string(),
        date: Utc::now().to_string(),
    }
}

pub fn get_menu_choice() -> char {
    print!(
        "\n[N] New Note [V] View Notes  [D] Delete Note [S] Search Note [U] Update Note [Q] ExitChoose an option: "
    );

    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_uppercase().chars().next().unwrap_or(' ')
}

pub fn delete_note_by_id(notes: &mut Vec<Note>) {
    print!("Enter Note ID to delete: ");
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let target_id = match input.trim().parse::<u32>() {
        Ok(id) => id,
        Err(_) => {
            println!("Invalid ID! Please enter a number.");
            return;
        }
    };

    let original_len = notes.len();

    notes.retain(|note| note.id != target_id);

    if notes.len() < original_len {
        println!("Note deleted successfully!");
    } else {
        println!("Note with ID {} not found.", target_id);
    }
}
