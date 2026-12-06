use sc_library::{ListKey, MOMENTS_FAMILY};

#[derive(Debug, Clone, Copy, Default)]
pub struct Dirty {
    pub hero: bool,
    pub play: bool,
    pub like: bool,
    pub waveform: bool,
    pub liner: bool,
    pub lyrics: bool,
    pub similar: bool,
    pub comments: bool,
    pub sleeve: bool,
}

impl Dirty {
    pub fn all() -> Self {
        Self {
            hero: true,
            play: true,
            like: true,
            waveform: true,
            liner: true,
            lyrics: true,
            similar: true,
            comments: true,
            sleeve: true,
        }
    }

    pub fn any(self) -> bool {
        self.hero
            || self.play
            || self.like
            || self.waveform
            || self.liner
            || self.lyrics
            || self.similar
            || self.comments
            || self.sleeve
    }
}

pub fn classify(keys: &[String], urn: &str, uploader_urn: Option<&str>) -> Dirty {
    let mut dirty = Dirty::default();
    let track_entity = format!("track:{urn}");
    let track_rating = format!("rating:{urn}");
    let track_reaction = format!("reaction:{urn}");
    let track_moments = format!("{MOMENTS_FAMILY}{urn}");
    let track_lyrics = format!("{}{urn}", sc_lyrics::FAMILY);
    let track_list = ListKey::Track {
        urn: urn.to_owned(),
    }
    .family_key();
    let comments_list = ListKey::Comments {
        urn: urn.to_owned(),
    }
    .family_key();
    let timed_list = ListKey::TimedComments {
        urn: urn.to_owned(),
    }
    .family_key();
    let favoriters_list = ListKey::Favoriters {
        urn: urn.to_owned(),
    }
    .family_key();
    let related_list = ListKey::Related {
        urn: urn.to_owned(),
        limit: 10,
    }
    .family_key();
    let similar_list = ListKey::SimilarWave {
        urn: urn.to_owned(),
    }
    .family_key();
    let holders_list = ListKey::PlaylistsWith {
        urn: urn.to_owned(),
    }
    .family_key();
    let uploader_key = uploader_urn.map(|u| format!("user:{u}"));

    for key in keys {
        if key == sc_player::NOW_KEY || key == sc_player::QUEUE_KEY {
            dirty.play = true;
            dirty.similar = true;
        } else if key == &track_reaction {
            dirty.like = true;
        } else if key == &track_entity {
            dirty.hero = true;
            dirty.play = true;
            dirty.like = true;
            dirty.waveform = true;
            dirty.liner = true;
            dirty.sleeve = true;
        } else if key == &track_list {
            dirty.hero = true;
            dirty.play = true;
            dirty.like = true;
            dirty.waveform = true;
            dirty.liner = true;
            dirty.comments = true;
            dirty.sleeve = true;
        } else if key == &track_rating {
            dirty.hero = true;
        } else if key == &track_moments || key == &timed_list {
            dirty.waveform = true;
        } else if key == &track_lyrics {
            dirty.lyrics = true;
        } else if key == &comments_list {
            dirty.comments = true;
            dirty.waveform = true;
        } else if key == &similar_list {
            dirty.similar = true;
        } else if key == &favoriters_list || key == &related_list {
            dirty.sleeve = true;
        } else if key == &holders_list || key == sc_cache::SAVED_KEY {
            dirty.like = true;
        } else if key == sc_auth::SLICE_KEY {
            dirty.hero = true;
            dirty.comments = true;
        } else if key == sc_link::MOBILE_KEY {
            dirty.waveform = true;
            dirty.comments = true;
        } else if key == sc_settings::SLICE_KEY {
            dirty.waveform = true;
            dirty.similar = true;
        } else if uploader_key.as_deref() == Some(key.as_str()) {
            dirty.sleeve = true;
        } else if key.starts_with("track:") || key.starts_with("rating:") {
            dirty.similar = true;
            dirty.sleeve = true;
        } else if key.starts_with("user:") {
            dirty.sleeve = true;
        }
    }
    dirty
}
