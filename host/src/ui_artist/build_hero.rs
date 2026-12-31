use sc_app::Store;
use sc_library::{
    Artist, ArtistStar, BLOCKED_KEY, BlockKind, BlockedArtist, ListKey, resolve_aura,
};
use scd_settings::DesktopSettings;
use serde::Deserialize;
use serde_json::Value;

use super::types::{ArtistHeroView, ArtistScAccountItem, ArtistSocialItem};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::{ListSnap, read_list, read_slice};
use crate::ui_track::rich_text::parse_rich_text;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "snake_case", default)]
struct ViewerAuraSnap {
    orbs: Vec<String>,
}

pub fn read_artist(list: &ListSnap) -> Option<Artist> {
    let page = list.page.as_ref()?;
    if page.get("page").and_then(Value::as_str) != Some("artist") {
        return None;
    }
    serde_json::from_value(page.get("artist")?.clone()).ok()
}

fn read_star(store: &Store, id: &str) -> Option<ArtistStar> {
    let list = read_list(store, &ListKey::ArtistStar { id: id.to_owned() });
    let page = list.page.as_ref()?;
    if page.get("page").and_then(Value::as_str) != Some("star") {
        return None;
    }
    serde_json::from_value(page.get("star")?.clone()).ok()
}

pub fn social_label(kind: &str) -> String {
    let k = kind.trim().to_ascii_lowercase();
    match k.as_str() {
        "apple_music" => "Apple Music".to_owned(),
        "lastfm" => "Last.fm".to_owned(),
        "twitter" | "x" => "Twitter".to_owned(),
        "musicbrainz" => "MusicBrainz".to_owned(),
        "soundcloud" => "SoundCloud".to_owned(),
        "youtube" => "YouTube".to_owned(),
        "tiktok" => "TikTok".to_owned(),
        "" => "Link".to_owned(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => "Link".to_owned(),
            }
        }
    }
}

pub fn sc_user_urn(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains(':') {
        trimmed.to_owned()
    } else if trimmed.starts_with("scd_") {
        format!("scd:users:{trimmed}")
    } else {
        format!("soundcloud:users:{trimmed}")
    }
}

pub fn build_hero(store: &Store, id: &str, artist_list: &ListSnap) -> ArtistHeroView {
    let Some(artist) = read_artist(artist_list) else {
        let not_found = artist_list
            .error
            .as_ref()
            .and_then(|e| e.get("status").and_then(Value::as_u64))
            .is_some_and(|code| code == 404);
        return ArtistHeroView {
            id: id.to_owned(),
            loaded: false,
            loading: artist_list.loading || artist_list.error.is_none(),
            fetching: artist_list.fetching,
            error: artist_list.error_message(),
            not_found,
            ..Default::default()
        };
    };

    let star = read_star(store, &artist.id);
    let has_star = star.as_ref().is_some_and(|s| s.premium);
    let aura = has_star.then(|| {
        let s = star.as_ref();
        resolve_aura(
            s.and_then(|v| v.aura_id.as_deref()),
            s.and_then(|v| v.custom_hex.as_deref()),
        )
    });
    let glow = if let Some(ref palette) = aura {
        palette.orbs.to_vec()
    } else {
        read_slice::<ViewerAuraSnap>(store, sc_pay::VIEWER_AURA_KEY).orbs
    };

    let desktop = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    let pin_id = format!("artist:{}", artist.id);
    let is_pinned = desktop
        .pinned_artists
        .iter()
        .any(|item| item.id == pin_id || item.id == artist.id);

    let blocked = read_slice::<Vec<BlockedArtist>>(store, BLOCKED_KEY);
    let is_blocked = blocked
        .iter()
        .any(|entry| entry.kind == BlockKind::Artist && entry.id == artist.id);

    let covers_count = read_list(store, &ListKey::ArtistCovers { id: id.to_owned() })
        .items
        .len();
    let bio = non_empty(artist.bio.as_deref());
    let bio_parts = bio
        .as_deref()
        .map(|text| parse_rich_text(text, 0.0))
        .unwrap_or_default();

    let socials = artist
        .socials
        .iter()
        .filter(|s| !s.url.trim().is_empty())
        .map(|s| ArtistSocialItem {
            kind: s.kind.clone(),
            label: social_label(&s.kind),
            url: s.url.clone(),
            source: s.source.clone(),
            verified: s.verified,
        })
        .collect();

    let sc_accounts: Vec<ArtistScAccountItem> = artist
        .sc_accounts
        .iter()
        .filter(|a| !a.sc_user_id.trim().is_empty())
        .map(|a| ArtistScAccountItem {
            sc_user_id: a.sc_user_id.clone(),
            urn: sc_user_urn(&a.sc_user_id),
            role: a.role.clone(),
            verified: a.verified,
        })
        .collect();

    let primary_sc_user_urn = primary_account_urn(&sc_accounts);
    let is_followed = primary_sc_user_urn
        .as_deref()
        .and_then(|urn| store.get(&format!("reaction:{urn}")))
        .and_then(|s| s.value.get("followed").and_then(Value::as_bool))
        .unwrap_or(false);

    ArtistHeroView {
        id: artist.id,
        loaded: true,
        loading: false,
        fetching: false,
        error: None,
        not_found: false,
        name: artist.name,
        country: non_empty(artist.country.as_deref()),
        bio,
        bio_parts,
        avatar_raw: non_empty(artist.avatar_url.as_deref()),
        verified: artist.confidence >= 0.7,
        confidence: artist.confidence,
        has_star,
        aura,
        glow,
        is_pinned,
        is_blocked,
        primary_sc_user_urn,
        is_followed,
        track_count_primary: artist.track_count_primary,
        track_count_featured: artist.track_count_featured,
        snippet_count: artist.snippet_count,
        album_count: artist.album_count,
        related_count: artist.related_artists.len(),
        covers_count,
        socials,
        sc_accounts,
    }
}

pub fn primary_account_urn(accounts: &[ArtistScAccountItem]) -> Option<String> {
    accounts
        .iter()
        .find(|a| a.verified || a.role.eq_ignore_ascii_case("primary"))
        .or_else(|| accounts.first())
        .map(|a| a.urn.clone())
}
