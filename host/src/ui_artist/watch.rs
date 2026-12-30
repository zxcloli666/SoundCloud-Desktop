use sc_library::{BLOCKED_KEY, ListKey, RATING_FAMILY, TRACK_FAMILY};

#[derive(Debug, Clone, Copy, Default)]
pub struct Dirty {
    pub hero: bool,
    pub play: bool,
    pub wave: bool,
    pub tabs: bool,
    pub tracks: bool,
    pub snippets: bool,
    pub covers: bool,
    pub albums: bool,
    pub related: bool,
}

impl Dirty {
    pub fn all() -> Self {
        Self {
            hero: true,
            play: true,
            wave: true,
            tabs: true,
            tracks: true,
            snippets: true,
            covers: true,
            albums: true,
            related: true,
        }
    }

    pub fn any(self) -> bool {
        self.hero
            || self.play
            || self.wave
            || self.tabs
            || self.tracks
            || self.snippets
            || self.covers
            || self.albums
            || self.related
    }
}

pub fn classify(keys: &[String], id: &str) -> Dirty {
    let mut dirty = Dirty::default();
    let artist_key = ListKey::Artist { id: id.to_owned() }.family_key();
    let star_key = ListKey::ArtistStar { id: id.to_owned() }.family_key();
    let wave_key = ListKey::ArtistWave { id: id.to_owned() }.family_key();
    let covers_key = ListKey::ArtistCovers { id: id.to_owned() }.family_key();
    let albums_key = ListKey::ArtistAlbums { id: id.to_owned() }.family_key();
    let tracks_prefix = format!("list:artist_tracks:{id}:");
    let snippets_prefix = format!("list:artist_snippets:{id}:");

    for key in keys {
        if *key == artist_key {
            dirty.hero = true;
            dirty.tabs = true;
            dirty.related = true;
            dirty.play = true;
        } else if *key == star_key
            || *key == BLOCKED_KEY
            || *key == sc_pay::VIEWER_AURA_KEY
            || key.starts_with("reaction:")
        {
            dirty.hero = true;
        } else if *key == scd_settings::SLICE_KEY {
            dirty.hero = true;
            dirty.wave = true;
        } else if *key == wave_key {
            dirty.wave = true;
            dirty.play = true;
        } else if *key == covers_key {
            dirty.covers = true;
            dirty.tabs = true;
            dirty.play = true;
        } else if *key == albums_key {
            dirty.albums = true;
        } else if key.starts_with(&tracks_prefix) {
            dirty.tracks = true;
            dirty.play = true;
        } else if key.starts_with(&snippets_prefix) {
            dirty.snippets = true;
            dirty.play = true;
        } else if *key == sc_player::NOW_KEY || *key == sc_player::QUEUE_KEY {
            dirty.play = true;
        } else if key.starts_with(TRACK_FAMILY) || key.starts_with(RATING_FAMILY) {
            dirty.tracks = true;
            dirty.snippets = true;
            dirty.covers = true;
        }
    }
    dirty
}
