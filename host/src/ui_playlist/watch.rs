use sc_library::{COVER_FAMILY, EXPORT_KEY, ListKey};

#[derive(Debug, Clone, Copy, Default)]
pub struct Dirty {
    pub play: bool,
    pub like: bool,
    pub hero: bool,
    pub curator: bool,
    pub tracks: bool,
    pub more: bool,
    pub save: bool,
    pub forge: bool,
}

impl Dirty {
    pub fn all() -> Self {
        Self {
            play: true,
            like: true,
            hero: true,
            curator: true,
            tracks: true,
            more: true,
            save: true,
            forge: false,
        }
    }

    pub fn any(self) -> bool {
        self.play || self.like || self.hero || self.curator || self.tracks || self.more || self.save
    }
}

pub fn classify(keys: &[String], urn: &str, curator_urn: Option<&str>) -> Dirty {
    let mut dirty = Dirty::default();
    let pl_entity = format!("playlist:{urn}");
    let pl_list = ListKey::Playlist {
        urn: urn.to_owned(),
    }
    .family_key();
    let tracks_list = ListKey::PlaylistTracks {
        urn: urn.to_owned(),
    }
    .family_key();
    let pl_reaction = format!("reaction:{urn}");
    let cover_key = format!("{COVER_FAMILY}{urn}");
    let curator_entity = curator_urn.map(|u| format!("user:{u}"));
    let curator_reaction = curator_urn.map(|u| format!("reaction:{u}"));
    let curator_lists =
        curator_urn.map(|u| ListKey::UserPlaylists { urn: u.to_owned() }.family_key());

    for key in keys {
        if key == sc_player::NOW_KEY {
            dirty.play = true;
        } else if key == &pl_reaction {
            dirty.like = true;
        } else if key == &pl_entity {
            dirty.hero = true;
            dirty.like = true;
            dirty.curator = true;
            dirty.save = true;
        } else if key == &pl_list {
            dirty.hero = true;
            dirty.curator = true;
            dirty.tracks = true;
            dirty.save = true;
        } else if key == &tracks_list {
            dirty.tracks = true;
            dirty.hero = true;
            dirty.play = true;
            dirty.save = true;
        } else if key == &cover_key {
            dirty.hero = true;
        } else if key == sc_auth::SLICE_KEY || key == scd_settings::SLICE_KEY {
            dirty.hero = true;
            dirty.curator = true;
            dirty.tracks = true;
            dirty.save = true;
        } else if key == sc_settings::SLICE_KEY {
            dirty.tracks = true;
            dirty.hero = true;
            dirty.save = true;
        } else if key == sc_cache::OFFLINE_KEY {
            dirty.save = true;
            dirty.hero = true;
        } else if key == sc_cache::BULK_KEY || key == sc_cache::SAVED_KEY || key == EXPORT_KEY {
            dirty.save = true;
        } else if key == sc_cache::FORGE_KEY {
            dirty.forge = true;
        } else if curator_entity.as_deref() == Some(key.as_str())
            || curator_reaction.as_deref() == Some(key.as_str())
        {
            dirty.curator = true;
        } else if curator_lists.as_deref() == Some(key.as_str()) || key.starts_with("playlist:") {
            dirty.more = true;
        }
    }
    dirty
}
