use sc_app::App;
use sc_cache::Cache;
use sc_chat::embeds::validate;
use sc_chat::{Embed, EmbedKind, EmbedTrack};
use sc_model::display::track_display;
use sc_model::{Access, Playlist, Track, User, UserProfile};

use crate::ui_selection::read_track_entity;

use super::build_live::non_empty;

fn parse_numeric_id(urn: &str) -> i64 {
    urn.rsplit(':')
        .next()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
}

fn parse_access(raw: Option<&str>) -> Option<Access> {
    match raw? {
        "playable" => Some(Access::Playable),
        "preview" => Some(Access::Preview),
        "blocked" => Some(Access::Blocked),
        _ => None,
    }
}

fn access_to_str(access: Option<Access>) -> Option<String> {
    match access? {
        Access::Playable => Some("playable".to_owned()),
        Access::Preview => Some("preview".to_owned()),
        Access::Blocked => Some("blocked".to_owned()),
        Access::Unknown => None,
    }
}

pub(crate) fn stub_track(
    urn: String,
    title: String,
    artist: String,
    duration_ms: u64,
    artwork_url: Option<String>,
    permalink_url: Option<String>,
    access: Option<&str>,
) -> Track {
    let dur = duration_ms.min(u64::from(u32::MAX)) as u32;
    let id = parse_numeric_id(&urn);
    Track {
        id,
        urn,
        title,
        duration: dur,
        full_duration: (dur > 0).then_some(dur),
        artwork_url,
        permalink_url,
        waveform_url: None,
        genre: None,
        tag_list: None,
        description: None,
        language: None,
        release_year: None,
        release_date: None,
        created_at: None,
        last_modified: None,
        sharing: None,
        comment_count: None,
        playback_count: None,
        likes_count: None,
        favoritings_count: None,
        reposts_count: None,
        user_favorite: None,
        user_superlike: None,
        access: parse_access(access),
        policy: None,
        publisher_metadata: None,
        user: User {
            id: 0,
            urn: String::new(),
            username: artist,
            avatar_url: None,
            banner_url: None,
            permalink_url: None,
            verified: None,
            country_code: None,
            city: None,
            description: None,
            followers_count: None,
            followings_count: None,
            track_count: None,
            playlist_count: None,
            public_favorites_count: None,
            likes_count: None,
        },
        enrichment: None,
        highlight: None,
        videos: None,
        scd_meta: None,
    }
}

pub(crate) fn snapshot_track(embed: &Embed) -> Track {
    stub_track(
        embed.urn.clone(),
        embed.title.clone(),
        embed.artist.clone().unwrap_or_default(),
        embed.duration_ms.unwrap_or(0),
        embed.artwork_url.clone(),
        (!embed.permalink.is_empty()).then(|| embed.permalink.clone()),
        embed.access.as_deref(),
    )
}

pub(crate) fn resolve_track(app: &App, embed: &Embed) -> Track {
    read_track_entity(app.store(), app.state::<Cache>(), &embed.urn)
        .unwrap_or_else(|| snapshot_track(embed))
}

pub(crate) fn track_to_embed(track: &Track, at_ms: Option<u64>) -> Option<Embed> {
    let disp = track_display(track);
    let title = if disp.title.is_empty() {
        track.title.clone()
    } else {
        disp.title
    };
    let artist = if disp.artist_line.is_empty() {
        Some(track.user.username.clone())
    } else {
        Some(disp.artist_line)
    };
    let dur = u64::from(track.full_duration.unwrap_or(track.duration));
    let embed = Embed {
        kind: EmbedKind::Track,
        urn: track.urn.clone(),
        permalink: track.permalink_url.clone().unwrap_or_default(),
        secret_token: None,
        title,
        artist,
        artwork_url: track
            .artwork_url
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| track.user.avatar_url.clone().filter(|s| !s.is_empty())),
        duration_ms: (dur > 0).then_some(dur),
        access: access_to_str(track.access),
        at_ms: at_ms.filter(|&ms| ms > 0 && (dur == 0 || ms < dur)),
        tracks: Vec::new(),
        room: None,
    };
    validate(&embed).ok()
}

pub(crate) fn playlist_to_embed(app: &App, urn: &str) -> Option<Embed> {
    if let Some(slice) = app.store().get(&format!("playlist:{urn}"))
        && let Ok(pl) = serde_json::from_value::<Playlist>((*slice.value).clone())
    {
        let tracks: Vec<EmbedTrack> = pl
            .tracks
            .iter()
            .take(5)
            .map(|t| EmbedTrack {
                urn: t.urn.clone(),
                title: t.title.clone(),
                artist: t.user.username.clone(),
                duration_ms: u64::from(t.full_duration.unwrap_or(t.duration)),
                artwork_url: t.artwork_url.clone(),
            })
            .collect();
        let art = pl
            .artwork_url
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| tracks.iter().find_map(|t| t.artwork_url.clone()));
        let dur: u64 = if pl.duration > 0 {
            u64::from(pl.duration)
        } else {
            tracks.iter().map(|t| t.duration_ms).sum()
        };
        let embed = Embed {
            kind: EmbedKind::Playlist,
            urn: pl.urn,
            permalink: pl.permalink_url.unwrap_or_default(),
            secret_token: None,
            title: pl.title,
            artist: Some(pl.user.username),
            artwork_url: art,
            duration_ms: (dur > 0).then_some(dur),
            access: None,
            at_ms: None,
            tracks,
            room: None,
        };
        return validate(&embed).ok();
    }
    let hero = app.store().get("ui.playlist_hero")?;
    if hero.value.get("urn").and_then(|v| v.as_str()) != Some(urn) {
        return None;
    }
    let embed = Embed {
        kind: EmbedKind::Playlist,
        urn: urn.to_owned(),
        permalink: non_empty(&hero.value, "permalinkUrl").unwrap_or_default(),
        secret_token: None,
        title: non_empty(&hero.value, "title").unwrap_or_default(),
        artist: non_empty(&hero.value, "author"),
        artwork_url: non_empty(&hero.value, "coverRaw"),
        duration_ms: None,
        access: None,
        at_ms: None,
        tracks: Vec::new(),
        room: None,
    };
    validate(&embed).ok()
}

pub(crate) fn user_to_embed(app: &App, urn: &str) -> Option<Embed> {
    if let Some(slice) = app.store().get(&format!("user:{urn}")) {
        if let Ok(profile) = serde_json::from_value::<UserProfile>((*slice.value).clone()) {
            let embed = Embed {
                kind: EmbedKind::User,
                urn: profile.user.urn,
                permalink: profile.user.permalink_url.unwrap_or_default(),
                secret_token: None,
                title: profile.user.username.clone(),
                artist: profile
                    .full_name
                    .filter(|f| !f.trim().is_empty() && f != &profile.user.username),
                artwork_url: profile.user.avatar_url,
                duration_ms: None,
                access: None,
                at_ms: None,
                tracks: Vec::new(),
                room: None,
            };
            return validate(&embed).ok();
        }
        if let Ok(user) = serde_json::from_value::<User>((*slice.value).clone()) {
            let embed = Embed {
                kind: EmbedKind::User,
                urn: user.urn,
                permalink: user.permalink_url.unwrap_or_default(),
                secret_token: None,
                title: user.username,
                artist: None,
                artwork_url: user.avatar_url,
                duration_ms: None,
                access: None,
                at_ms: None,
                tracks: Vec::new(),
                room: None,
            };
            return validate(&embed).ok();
        }
    }
    let hero = app.store().get("ui.user_hero")?;
    if hero.value.get("urn").and_then(|v| v.as_str()) != Some(urn) {
        return None;
    }
    let embed = Embed {
        kind: EmbedKind::User,
        urn: urn.to_owned(),
        permalink: non_empty(&hero.value, "permalinkUrl").unwrap_or_default(),
        secret_token: None,
        title: non_empty(&hero.value, "username").unwrap_or_default(),
        artist: non_empty(&hero.value, "fullName"),
        artwork_url: non_empty(&hero.value, "avatarRaw"),
        duration_ms: None,
        access: None,
        at_ms: None,
        tracks: Vec::new(),
        room: None,
    };
    validate(&embed).ok()
}
