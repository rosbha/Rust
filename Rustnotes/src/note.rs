use chrono::Utc;
use std::io;

pub struct Note {
    pub title: String,
    pub contents: String,
    pub date: String,
}

pub fn get_note_from_terminal() -> Note {
    println!("Enter the title of the note:");

    let mut title = String::new();
    io::stdin()
        .read_line(&mut title)
        .expect("Failed to read title");

    println!("Enter the content of the note:");

    let mut contents = String::new();
    io::stdin()
        .read_line(&mut contents)
        .expect("Failed to read content");

    let date = Utc::now().to_rfc3339();

    Note {
        title: title.trim().to_string(),
        contents: contents.trim().to_string(),
        date,
    }
}
