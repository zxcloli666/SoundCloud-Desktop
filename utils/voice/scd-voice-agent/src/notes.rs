use serde_json::Value;

pub const NOTES_CAP: usize = 30;
pub const NOTE_MAX: usize = 160;

fn tidy(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(NOTE_MAX)
        .collect()
}

fn fold(text: &str) -> String {
    tidy(text)
        .to_lowercase()
        .trim_end_matches(['.', '!', '?', '…'])
        .to_owned()
}

pub fn notes_from_legacy(raw: &Value) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    for item in raw.as_array().into_iter().flatten() {
        let Some(text) = item.as_str() else {
            continue;
        };
        let note = tidy(text);
        if note.is_empty() || notes.iter().any(|seen| fold(seen) == fold(&note)) {
            continue;
        }
        notes.push(note);
    }
    notes.truncate(NOTES_CAP);
    notes
}
