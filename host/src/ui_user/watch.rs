use sc_library::{
    BLOCKED_KEY, ListKey, PLAYLIST_FAMILY, RATING_FAMILY, REACTION_FAMILY, TRACK_FAMILY,
    USER_EXTRA_FAMILY, USER_FAMILY,
};

use super::types::UserTabId;

#[derive(Debug, Clone, Copy, Default)]
pub struct Dirty {
    pub hero: bool,
    pub follow: bool,
    pub play: bool,
    pub my_music: bool,
    pub tabs: bool,
    pub tracks: bool,
    pub playlists: bool,
    pub connections: bool,
}

impl Dirty {
    pub fn all() -> Self {
        Self {
            hero: true,
            follow: true,
            play: true,
            my_music: true,
            tabs: true,
            tracks: true,
            playlists: true,
            connections: true,
        }
    }

    pub fn any(self) -> bool {
        self.hero
            || self.follow
            || self.play
            || self.my_music
            || self.tabs
            || self.tracks
            || self.playlists
            || self.connections
    }
}

pub fn classify(keys: &[String], urn: &str, tab: UserTabId, is_own: bool) -> Dirty {
    let mut dirty = Dirty::default();
    let user_key = ListKey::User {
        urn: urn.to_owned(),
    }
    .family_key();
    let user_entity = format!("{USER_FAMILY}{urn}");
    let extra_entity = format!("{USER_EXTRA_FAMILY}{urn}");
    let extra_list = ListKey::UserExtra {
        urn: urn.to_owned(),
    }
    .family_key();
    let aura_key = ListKey::UserAura {
        urn: urn.to_owned(),
    }
    .family_key();
    let react_key = format!("{REACTION_FAMILY}{urn}");
    let popular_key = ListKey::UserPopular {
        urn: urn.to_owned(),
    }
    .family_key();
    let tracks_key = ListKey::UserTracks {
        urn: urn.to_owned(),
    }
    .family_key();
    let likes_key = ListKey::UserLikes {
        urn: urn.to_owned(),
    }
    .family_key();
    let playlists_key = ListKey::UserPlaylists {
        urn: urn.to_owned(),
    }
    .family_key();
    let followers_key = ListKey::UserFollowers {
        urn: urn.to_owned(),
    }
    .family_key();
    let followings_key = ListKey::UserFollowings {
        urn: urn.to_owned(),
    }
    .family_key();
    let own_likes = ListKey::Likes.family_key();

    for key in keys {
        if *key == user_key || *key == user_entity {
            dirty.hero = true;
            dirty.follow = true;
            dirty.tabs = true;
            dirty.my_music = is_own;
        } else if *key == react_key {
            dirty.follow = true;
        } else if *key == extra_entity
            || *key == extra_list
            || *key == aura_key
            || *key == BLOCKED_KEY
            || *key == sc_auth::SLICE_KEY
            || *key == sc_pay::SUBSCRIPTION_KEY
            || *key == sc_pay::VIEWER_AURA_KEY
            || *key == scd_settings::SLICE_KEY
        {
            dirty.hero = true;
            if *key == sc_auth::SLICE_KEY {
                dirty.my_music = true;
            }
        } else if *key == popular_key
            || *key == tracks_key
            || *key == likes_key
            || key.starts_with("list:search_tracks:")
        {
            dirty.tracks = true;
            dirty.play = true;
        } else if *key == playlists_key || key.starts_with("list:search_playlists:") {
            dirty.playlists = true;
        } else if *key == followers_key || *key == followings_key {
            dirty.connections = true;
        } else if *key == own_likes && is_own {
            dirty.my_music = true;
        } else if *key == sc_player::NOW_KEY {
            dirty.play = true;
        } else if key.starts_with(TRACK_FAMILY) || key.starts_with(RATING_FAMILY) {
            if matches!(
                tab,
                UserTabId::Popular | UserTabId::Tracks | UserTabId::Likes
            ) {
                dirty.tracks = true;
            }
            if is_own {
                dirty.my_music = true;
            }
        } else if key.starts_with(PLAYLIST_FAMILY) && tab == UserTabId::Playlists {
            dirty.playlists = true;
        } else if key.starts_with(USER_FAMILY)
            && matches!(tab, UserTabId::Followers | UserTabId::Following)
        {
            dirty.connections = true;
        }
    }
    dirty
}
