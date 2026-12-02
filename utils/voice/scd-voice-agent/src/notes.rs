use serde_json::Value;

pub const NOTES_CAP: usize = 30;
pub const NOTE_MAX: usize = 160;
const LOOSE_MIN: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Ok,
    Empty,
    Full,
}

impl Kept {
    pub fn reason(self) -> &'static str {
        match self {
            Kept::Ok => "ok",
            Kept::Empty => "empty",
            Kept::Full => "full",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forgot {
    Ok,
    NotFound,
    Ambiguous,
}

impl Forgot {
    pub fn reason(self) -> &'static str {
        match self {
            Forgot::Ok => "ok",
            Forgot::NotFound => "not_found",
            Forgot::Ambiguous => "ambiguous",
        }
    }
}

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

pub fn add_note(notes: &[String], text: &str) -> (Vec<String>, Kept) {
    let note = tidy(text);
    if note.is_empty() {
        return (notes.to_vec(), Kept::Empty);
    }
    let key = fold(&note);
    let mut rest: Vec<String> = notes
        .iter()
        .filter(|existing| fold(existing) != key)
        .cloned()
        .collect();
    if rest.len() >= NOTES_CAP {
        return (notes.to_vec(), Kept::Full);
    }
    rest.push(note);
    (rest, Kept::Ok)
}

pub fn drop_note(notes: &[String], text: &str) -> (Vec<String>, Forgot) {
    let key = fold(text);
    if key.is_empty() {
        return (notes.to_vec(), Forgot::NotFound);
    }
    let same: Vec<usize> = notes
        .iter()
        .enumerate()
        .filter_map(|(idx, note)| (fold(note) == key).then_some(idx))
        .collect();
    let loose: Vec<usize> = if key.chars().count() < LOOSE_MIN {
        Vec::new()
    } else {
        notes
            .iter()
            .enumerate()
            .filter_map(|(idx, note)| fold(note).contains(&key).then_some(idx))
            .collect()
    };
    let hits = if !same.is_empty() { &same } else { &loose };
    if hits.is_empty() {
        return (notes.to_vec(), Forgot::NotFound);
    }
    if same.is_empty() && hits.len() > 1 {
        return (notes.to_vec(), Forgot::Ambiguous);
    }
    let kept = notes
        .iter()
        .enumerate()
        .filter(|(idx, _)| !hits.contains(idx))
        .map(|(_, note)| note.clone())
        .collect();
    (kept, Forgot::Ok)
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
