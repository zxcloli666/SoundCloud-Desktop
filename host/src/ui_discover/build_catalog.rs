use sc_app::Store;
use sc_library::{
    AlbumKind, AlbumSort, ArtistSort, CATALOG_ALBUM_FAMILY, CATALOG_ARTIST_FAMILY, CatalogTag,
    ListKey, resolve_aura,
};
use serde_json::Value;

use super::types::{
    DiscoverAlbumCard, DiscoverAlbumKindFilter, DiscoverArtistCard, DiscoverCatalogView,
    DiscoverTab, DiscoverYearBucket,
};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::read_list;

pub(crate) const YEARS_LIMIT: u32 = 8;
pub(crate) const ALBUMS_PER_YEAR: u32 = 20;
pub(crate) const TAGS_LIMIT: u32 = 8;
const CATALOG_CAP: usize = 400;

pub(crate) struct CatalogParams<'a> {
    pub tab: DiscoverTab,
    pub query: &'a str,
    pub applied_query: Option<&'a str>,
    pub album_kind: DiscoverAlbumKindFilter,
    pub album_sort: AlbumSort,
    pub artist_sort: ArtistSort,
    pub artist_tag: &'a str,
}

pub(crate) fn catalog_list_key(params: &CatalogParams<'_>) -> ListKey {
    match params.tab {
        DiscoverTab::Albums => {
            if params.album_sort == AlbumSort::Recent && params.applied_query.is_none() {
                ListKey::DiscoverYears {
                    years: YEARS_LIMIT,
                    albums: ALBUMS_PER_YEAR,
                    kind: params.album_kind.as_kind(),
                }
            } else {
                ListKey::DiscoverAlbums {
                    sort: params.album_sort,
                    kind: params.album_kind.as_kind(),
                    q: params.applied_query.map(str::to_owned),
                }
                .normal()
            }
        }
        DiscoverTab::Artists => ListKey::DiscoverArtists {
            sort: params.artist_sort,
            tag: (params.artist_tag != "all").then(|| params.artist_tag.to_owned()),
            q: params.applied_query.map(str::to_owned),
        }
        .normal(),
    }
}

pub(crate) fn build_catalog(store: &Store, params: &CatalogParams<'_>) -> DiscoverCatalogView {
    let tags_list = read_list(store, &ListKey::DiscoverTags { limit: TAGS_LIMIT });
    let tags: Vec<CatalogTag> = tags_list
        .page
        .as_ref()
        .and_then(|p| p.get("tags"))
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();

    let key = catalog_list_key(params);
    let list = read_list(store, &key);
    let use_year_buckets = params.tab == DiscoverTab::Albums
        && params.album_sort == AlbumSort::Recent
        && params.applied_query.is_none();

    let mut year_buckets = Vec::new();
    let mut albums = Vec::new();
    let mut artists = Vec::new();

    match params.tab {
        DiscoverTab::Albums if use_year_buckets => {
            if let Some(arr) = list
                .page
                .as_ref()
                .and_then(|p| p.get("buckets"))
                .and_then(Value::as_array)
            {
                year_buckets = arr
                    .iter()
                    .filter_map(|b| {
                        let year = b.get("year").and_then(Value::as_i64)? as i32;
                        let items = b
                            .get("items")
                            .and_then(Value::as_array)
                            .map(|xs| xs.iter().filter_map(read_album_value).collect())
                            .unwrap_or_default();
                        Some(DiscoverYearBucket { year, items })
                    })
                    .collect();
            }
        }
        DiscoverTab::Albums => {
            for id in &list.items {
                if let Some(slice) = store.get(&format!("{CATALOG_ALBUM_FAMILY}{id}"))
                    && let Some(card) = read_album_value(&slice.value)
                {
                    albums.push(card);
                }
            }
        }
        DiscoverTab::Artists => {
            for id in &list.items {
                if let Some(slice) = store.get(&format!("{CATALOG_ARTIST_FAMILY}{id}"))
                    && let Some(card) = read_artist_value(&slice.value)
                {
                    artists.push(card);
                }
            }
        }
    }

    let empty = year_buckets.is_empty() && albums.is_empty() && artists.is_empty();
    let capped = !use_year_buckets && !list.more && list.items.len() >= CATALOG_CAP;
    let present = store.get(&key.family_key()).is_some();

    DiscoverCatalogView {
        tab: params.tab,
        query: params.query.to_owned(),
        album_kind: params.album_kind,
        album_sort: params.album_sort,
        artist_sort: params.artist_sort,
        artist_tag: params.artist_tag.to_owned(),
        tags,
        loading: (list.loading || !present) && empty && list.error.is_none(),
        fetching_more: list.loading_more,
        error: list.error.is_some() && empty,
        has_more: !use_year_buckets && list.more,
        capped,
        use_year_buckets,
        year_buckets,
        albums,
        artists,
    }
}

pub(crate) fn read_album_value(v: &Value) -> Option<DiscoverAlbumCard> {
    let id = non_empty(v.get("id").and_then(Value::as_str))?;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let kind = v
        .get("kind")
        .or_else(|| v.get("type"))
        .and_then(|k| serde_json::from_value::<AlbumKind>(k.clone()).ok())
        .unwrap_or(AlbumKind::Album);
    let artist_id =
        non_empty(v.pointer("/primaryArtist/id").and_then(Value::as_str)).unwrap_or_default();
    let artist_name =
        non_empty(v.pointer("/primaryArtist/name").and_then(Value::as_str)).unwrap_or_default();
    Some(DiscoverAlbumCard {
        id,
        title,
        kind,
        release_year: v
            .get("releaseYear")
            .and_then(Value::as_i64)
            .map(|y| y as i32),
        cover_raw: non_empty(v.get("coverUrl").and_then(Value::as_str)),
        artist_id,
        artist_name,
        track_count: v.get("trackCount").and_then(Value::as_u64).unwrap_or(0) as u32,
        total_duration_ms: v
            .get("totalDurationMs")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        star: v.get("star").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub(crate) fn read_artist_value(v: &Value) -> Option<DiscoverArtistCard> {
    let id = non_empty(v.get("id").and_then(Value::as_str))?;
    let name = non_empty(v.get("name").and_then(Value::as_str))?;
    let star = v.get("star").and_then(Value::as_bool).unwrap_or(false);
    let aura_id = non_empty(v.get("auraId").and_then(Value::as_str));
    let custom_hex = non_empty(v.get("customHex").and_then(Value::as_str));
    let aura_orbs = if star {
        aura_id
            .as_deref()
            .map(|aid| resolve_aura(Some(aid), custom_hex.as_deref()).orbs)
    } else {
        None
    };
    let confidence = v.get("confidence").and_then(Value::as_f64).unwrap_or(0.0);
    let popularity = v.get("popularity").and_then(Value::as_f64).unwrap_or(0.0);
    let tags = v
        .get("tags")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    Some(DiscoverArtistCard {
        id,
        name,
        country: non_empty(v.get("country").and_then(Value::as_str)),
        avatar_raw: non_empty(v.get("avatarUrl").and_then(Value::as_str)),
        verified: confidence >= 0.7,
        confidence,
        tracks_primary: v
            .get("trackCountPrimary")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        tracks_featured: v
            .get("trackCountFeatured")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        albums_count: v.get("albumCount").and_then(Value::as_u64).unwrap_or(0) as u32,
        monthly_listeners: v
            .get("monthlyListeners")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        trend_pct: (popularity * 100.0).round().clamp(0.0, 999.0) as u32,
        tags,
        star,
        aura_orbs,
    })
}

pub(crate) fn sanitize_query(q: &str) -> Option<String> {
    let trimmed = q.trim();
    (trimmed.chars().count() >= sc_library::MIN_QUERY).then(|| trimmed.to_owned())
}
