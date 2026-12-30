use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MAX_FOLDER_NAME: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistFolder {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub playlist_urns: Vec<String>,
    #[serde(default)]
    pub collapsed: bool,
}

fn clean_name(raw: &str) -> String {
    raw.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_FOLDER_NAME)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn next_id(folders: &[PlaylistFolder]) -> String {
    let base = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_millis() as u64);
    let mut seq = 0_u64;
    loop {
        let candidate = if seq == 0 {
            format!("folder_{base}")
        } else {
            format!("folder_{base}_{seq}")
        };
        if !folders.iter().any(|f| f.id == candidate) {
            return candidate;
        }
        seq += 1;
    }
}

pub fn create_folder(folders: &mut Vec<PlaylistFolder>, name: &str) -> Result<(), String> {
    let name = clean_name(name);
    if name.is_empty() {
        return Err("folder name must not be empty".to_owned());
    }
    let id = next_id(folders);
    folders.push(PlaylistFolder {
        id,
        name,
        playlist_urns: Vec::new(),
        collapsed: false,
    });
    Ok(())
}

pub fn rename_folder(folders: &mut [PlaylistFolder], id: &str, name: &str) -> Result<(), String> {
    let name = clean_name(name);
    if name.is_empty() {
        return Err("folder name must not be empty".to_owned());
    }
    let Some(folder) = folders.iter_mut().find(|f| f.id == id) else {
        return Err("folder not found".to_owned());
    };
    folder.name = name;
    Ok(())
}

pub fn delete_folder(folders: &mut Vec<PlaylistFolder>, id: &str) {
    folders.retain(|f| f.id != id);
}

pub fn assign_playlist(
    folders: &mut [PlaylistFolder],
    folder_id: Option<&str>,
    urn: &str,
) -> Result<(), String> {
    let urn = urn.trim();
    if urn.is_empty() {
        return Err("playlist urn must not be empty".to_owned());
    }
    if let Some(target_id) = folder_id
        && !folders.iter().any(|f| f.id == target_id)
    {
        return Err("folder not found".to_owned());
    }
    for folder in folders.iter_mut() {
        folder.playlist_urns.retain(|u| u != urn);
    }
    if let Some(target_id) = folder_id
        && let Some(folder) = folders.iter_mut().find(|f| f.id == target_id)
    {
        folder.playlist_urns.push(urn.to_owned());
    }
    Ok(())
}

pub fn reorder_folders(folders: &mut Vec<PlaylistFolder>, ids: &[String]) {
    let mut taken = HashSet::new();
    let mut ordered = Vec::with_capacity(folders.len());
    for id in ids {
        if !taken.insert(id.as_str()) {
            continue;
        }
        if let Some(folder) = folders.iter().find(|f| &f.id == id) {
            ordered.push(folder.clone());
        }
    }
    let rest = folders.iter().filter(|f| !taken.contains(f.id.as_str()));
    ordered.extend(rest.cloned());
    *folders = ordered;
}

pub fn toggle_folder(folders: &mut [PlaylistFolder], id: &str) {
    if let Some(folder) = folders.iter_mut().find(|f| f.id == id) {
        folder.collapsed = !folder.collapsed;
    }
}

pub fn clean_folders(folders: Vec<PlaylistFolder>) -> Vec<PlaylistFolder> {
    let mut seen_ids = HashSet::new();
    let mut assigned = HashSet::new();
    let mut out = Vec::with_capacity(folders.len());
    for folder in folders {
        let id = folder.id.trim().to_owned();
        let name = clean_name(&folder.name);
        if id.is_empty() || name.is_empty() || !seen_ids.insert(id.clone()) {
            continue;
        }
        let mut urns = Vec::new();
        for urn in folder.playlist_urns {
            let trimmed = urn.trim();
            if !trimmed.is_empty() && assigned.insert(trimmed.to_owned()) {
                urns.push(trimmed.to_owned());
            }
        }
        out.push(PlaylistFolder {
            id,
            name,
            playlist_urns: urns,
            collapsed: folder.collapsed,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_crud_assign_and_clean() {
        let mut list = Vec::new();
        create_folder(&mut list, "  Chill   Mix  ").unwrap();
        create_folder(&mut list, "Workout").unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Chill Mix");

        let id0 = list[0].id.clone();
        let id1 = list[1].id.clone();
        assign_playlist(&mut list, Some(&id0), "soundcloud:playlists:1").unwrap();
        assign_playlist(&mut list, Some(&id1), "soundcloud:playlists:1").unwrap();
        assert!(list[0].playlist_urns.is_empty());
        assert_eq!(list[1].playlist_urns, vec!["soundcloud:playlists:1"]);

        assign_playlist(&mut list, None, "soundcloud:playlists:1").unwrap();
        assert!(list[1].playlist_urns.is_empty());

        rename_folder(&mut list, &id0, "Late Night").unwrap();
        assert_eq!(list[0].name, "Late Night");

        toggle_folder(&mut list, &id0);
        assert!(list[0].collapsed);

        reorder_folders(&mut list, &[id1.clone(), id0.clone()]);
        assert_eq!(list[0].id, id1);

        delete_folder(&mut list, &id1);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id0);
    }
}
