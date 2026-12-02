use std::collections::HashMap;

use sc_model::{Track, User};

pub const KEPT_ARTISTS: usize = 200;

pub fn artist_of(track: &Track) -> Option<String> {
    let named = track
        .enrichment
        .as_ref()
        .and_then(|e| e.primary_artist.as_ref())
        .map(|artist| artist.name.as_str())
        .unwrap_or(track.user.username.as_str());
    let named = named.trim();
    (!named.is_empty()).then(|| named.to_owned())
}

pub fn liked_artists(liked: &[Track], followed: &[User]) -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    let mut likes: HashMap<String, usize> = HashMap::new();
    for track in liked {
        if let Some(name) = artist_of(track) {
            let count = likes.entry(name.clone()).or_insert(0);
            if *count == 0 {
                order.push(name);
            }
            *count += 1;
        }
    }
    order.sort_by_key(|name| std::cmp::Reverse(likes[name]));
    let mut names = order;
    for user in followed {
        let name = user.username.trim();
        if !name.is_empty() && !names.iter().any(|seen| seen == name) {
            names.push(name.to_owned());
        }
    }
    names.truncate(KEPT_ARTISTS);
    names
}
