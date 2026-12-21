use sc_library::{
    CATALOG_ALBUM_FAMILY, CATALOG_ARTIST_FAMILY, HOME_KEY, PLAYLIST_FAMILY, RATING_FAMILY,
    TRACK_FAMILY, USER_FAMILY,
};

#[derive(Default, Clone, Copy)]
pub(crate) struct Dirty {
    pub atlas: bool,
    pub territory: bool,
    pub featured: bool,
    pub stations: bool,
    pub catalog: bool,
    pub charts: bool,
}

impl Dirty {
    pub(crate) fn all() -> Self {
        Self {
            atlas: true,
            territory: true,
            featured: true,
            stations: true,
            catalog: true,
            charts: true,
        }
    }

    pub(crate) fn any(self) -> bool {
        self.atlas
            || self.territory
            || self.featured
            || self.stations
            || self.catalog
            || self.charts
    }

    pub(crate) fn atlas_only() -> Self {
        Self {
            atlas: true,
            ..Self::default()
        }
    }

    pub(crate) fn stations_only() -> Self {
        Self {
            stations: true,
            ..Self::default()
        }
    }

    pub(crate) fn catalog_only() -> Self {
        Self {
            catalog: true,
            ..Self::default()
        }
    }

    pub(crate) fn charts_only() -> Self {
        Self {
            charts: true,
            ..Self::default()
        }
    }
}

pub(crate) fn classify(key: &str) -> Dirty {
    let mut d = Dirty::default();
    if key == sc_auth::SLICE_KEY || key == "list:discover_summary" {
        d.atlas = true;
    } else if key == "list:featured" {
        d.featured = true;
    } else if key.starts_with("list:discover_spotlight") {
        d.stations = true;
    } else if key.starts_with("list:discover_charts") || key == sc_player::NOW_KEY {
        d.charts = true;
    } else if key == "list:home_wave" || key == HOME_KEY {
        d.atlas = true;
        d.stations = true;
    } else if key == "list:discover_feed" {
        d.atlas = true;
        d.territory = true;
    } else if key.starts_with("list:search_tracks:vibe:") {
        d.territory = true;
    } else if key.starts_with("list:discover_tags") {
        d.atlas = true;
        d.catalog = true;
    } else if key.starts_with("list:discover_album_feed")
        || key.starts_with("list:discover_years")
        || key.starts_with("list:discover_albums")
        || key.starts_with("list:discover_artists")
    {
        d.catalog = true;
    } else if key.starts_with("reaction:") {
        d.charts = true;
    } else if key.starts_with(TRACK_FAMILY) || key.starts_with(RATING_FAMILY) {
        d.territory = true;
        d.featured = true;
        d.stations = true;
    } else if key.starts_with(PLAYLIST_FAMILY) || key.starts_with(USER_FAMILY) {
        d.featured = true;
    } else if key.starts_with(CATALOG_ALBUM_FAMILY) || key.starts_with(CATALOG_ARTIST_FAMILY) {
        d.stations = true;
        d.catalog = true;
    }
    d
}
