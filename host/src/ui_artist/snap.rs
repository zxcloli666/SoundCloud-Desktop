use sc_library::{Artist, ArtistAlbum, ArtistScAccount, ArtistSocial, RelatedArtist};
use serde::Deserialize;
use serde_json::Value;

use crate::ui_library::layout::ListSnap;

pub fn read_artist_albums(list: &ListSnap) -> Vec<ArtistAlbum> {
    list.page
        .as_ref()
        .filter(|p| p.get("page").and_then(Value::as_str) == Some("artistAlbums"))
        .and_then(|p| p.get("albums"))
        .and_then(|v| serde_json::from_value::<Vec<ArtistAlbumSnap>>(v.clone()).ok())
        .map(|items| items.into_iter().map(ArtistAlbum::from).collect())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct ArtistScAccountSnap {
    sc_user_id: String,
    role: String,
    source: String,
    verified: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RelatedArtistSnap {
    id: String,
    name: String,
    country: Option<String>,
    avatar_url: Option<String>,
    weight: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistSnap {
    id: String,
    name: String,
    country: Option<String>,
    bio: Option<String>,
    avatar_url: Option<String>,
    confidence: f64,
    socials: Vec<ArtistSocial>,
    sc_accounts: Vec<ArtistScAccountSnap>,
    track_count: u32,
    track_count_primary: u32,
    track_count_featured: u32,
    snippet_count: u32,
    album_count: u32,
    related_artists: Vec<RelatedArtistSnap>,
}

impl From<ArtistSnap> for Artist {
    fn from(s: ArtistSnap) -> Self {
        Self {
            id: s.id,
            name: s.name,
            country: s.country,
            bio: s.bio,
            avatar_url: s.avatar_url,
            confidence: s.confidence,
            socials: s.socials,
            sc_accounts: s
                .sc_accounts
                .into_iter()
                .map(|a| ArtistScAccount {
                    sc_user_id: a.sc_user_id,
                    role: a.role,
                    source: a.source,
                    verified: a.verified,
                })
                .collect(),
            track_count: s.track_count,
            track_count_primary: s.track_count_primary,
            track_count_featured: s.track_count_featured,
            snippet_count: s.snippet_count,
            album_count: s.album_count,
            related_artists: s
                .related_artists
                .into_iter()
                .map(|r| RelatedArtist {
                    id: r.id,
                    name: r.name,
                    country: r.country,
                    avatar_url: r.avatar_url,
                    weight: r.weight,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistAlbumSnap {
    id: String,
    title: String,
    kind: String,
    release_year: Option<u32>,
    cover_url: Option<String>,
    role: String,
}

impl From<ArtistAlbumSnap> for ArtistAlbum {
    fn from(s: ArtistAlbumSnap) -> Self {
        Self {
            id: s.id,
            title: s.title,
            kind: s.kind,
            release_year: s.release_year,
            cover_url: s.cover_url,
            role: s.role,
        }
    }
}
