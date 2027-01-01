use std::fs;
use std::path::Path;

use sc_store::legacy::parse_zustand;

use crate::stored::{Stored, usable};

const SESSION_FILE: &str = "auth_session.json";
const ZUSTAND_FILE: &str = "sc-auth.json";

pub(crate) fn import(data_dir: &Path) -> Option<Stored> {
    let imported = session_file(&data_dir.join(SESSION_FILE))
        .or_else(|| zustand_file(&data_dir.join(ZUSTAND_FILE)));
    if imported.is_some() {
        tracing::info!("[Auth] session imported from the old app files");
    }
    imported
}

fn session_file(path: &Path) -> Option<Stored> {
    let bytes = fs::read(path).ok()?;
    let stored: Stored = serde_json::from_slice(&bytes).ok()?;
    stored
        .token
        .as_deref()
        .is_some_and(usable)
        .then_some(stored)
}

fn zustand_file(path: &Path) -> Option<Stored> {
    let bytes = fs::read(path).ok()?;
    let doc = parse_zustand(&bytes).ok()?;
    let token = doc.state.get("sessionId")?.as_str()?;
    usable(token).then(|| Stored::signed_in(token.to_string(), false))
}
