use chrono::Utc;

pub struct Note {
    pub title: String,
    pub contents: String,
    pub date: String,
}

impl Note {
    pub fn new(title: String, contents: String) -> Self {
        Self {
            title,
            contents,
            date: Utc::now().to_rfc3339(),
        }
    }
}
