use serde::{Deserialize, Serialize};

pub const ROOMS_SHOWN: usize = 8;
pub const CODE_LENGTH: usize = 6;

const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OpenRoomTrack {
    pub title: String,
    pub artist: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OpenRoomEntry {
    #[serde(alias = "hostId")]
    pub host_id: String,
    #[serde(alias = "hostName")]
    pub host_name: String,
    pub track: Option<OpenRoomTrack>,
    pub listeners: usize,
    pub capacity: usize,
    pub full: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenRoomShown {
    pub host: String,
    pub track: Option<String>,
    pub listeners: usize,
    pub capacity: usize,
    pub full: bool,
}

pub fn clean_code(input: &str) -> String {
    input
        .chars()
        .map(|ch| ch.to_ascii_uppercase())
        .filter(|ch| ch.is_ascii() && CODE_ALPHABET.contains(&(*ch as u8)))
        .take(CODE_LENGTH)
        .collect()
}

fn fold(text: &str) -> String {
    text.trim().to_lowercase()
}

pub fn pick_open<'a>(rooms: &'a [OpenRoomEntry], host: &str) -> Option<&'a OpenRoomEntry> {
    let wanted = fold(host);
    if wanted.is_empty() {
        let mut free: Vec<&OpenRoomEntry> = rooms.iter().filter(|room| !room.full).collect();
        free.sort_by_key(|room| std::cmp::Reverse(room.listeners));
        return free.into_iter().next();
    }
    rooms
        .iter()
        .find(|room| fold(&room.host_name) == wanted)
        .or_else(|| {
            rooms.iter().find(|room| {
                let name = fold(&room.host_name);
                name.contains(&wanted) || wanted.contains(&name)
            })
        })
}

pub fn show_rooms(rooms: &[OpenRoomEntry]) -> Vec<OpenRoomShown> {
    let mut ordered: Vec<&OpenRoomEntry> = rooms.iter().collect();
    ordered.sort_by(|a, b| {
        a.full
            .cmp(&b.full)
            .then_with(|| b.listeners.cmp(&a.listeners))
    });
    ordered
        .into_iter()
        .take(ROOMS_SHOWN)
        .map(|room| {
            let track = room.track.as_ref().map(|t| {
                let parts: Vec<&str> = [t.title.as_str(), t.artist.as_deref().unwrap_or("")]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect();
                parts.join(" - ")
            });
            OpenRoomShown {
                host: room.host_name.clone(),
                track,
                listeners: room.listeners,
                capacity: room.capacity,
                full: room.full,
            }
        })
        .collect()
}
