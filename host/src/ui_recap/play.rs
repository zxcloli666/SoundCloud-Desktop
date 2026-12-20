use sc_app::App;
use sc_cache::Cache;
use sc_model::{Track, User};
use sc_player::{Player, PlayerPreviewKind, PlayerPreviewStop};
use sc_recap::{RecapState, RecapTrack};
use sc_rpc::RpcError;

use super::types::RecapPlayTrackArgs;
use crate::ui_collection::helpers::current_track_urn;
use crate::ui_selection::read_track_entity;

pub(crate) async fn play_track(app: App, args: RecapPlayTrackArgs) -> Result<bool, RpcError> {
    if current_track_urn(app.store()).as_deref() == Some(args.urn.as_str()) {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    let state = app
        .store()
        .get(sc_recap::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<RecapState>((*s.value).clone()).ok())
        .unwrap_or_default();
    let Some(data) = state.data else {
        return Ok(false);
    };

    let cache = app.state::<Cache>();
    let queue: Vec<Track> = data
        .top_tracks
        .iter()
        .map(|tr| resolve_recap_track(&app, cache, tr))
        .collect();
    let target = queue
        .iter()
        .find(|t| t.urn == args.urn)
        .cloned()
        .or_else(|| read_track_entity(app.store(), cache, &args.urn));

    let Some(track) = target else {
        return Ok(false);
    };

    let _ = app
        .dispatch_args(
            "preview.stop",
            PlayerPreviewStop {
                fade_ms: 220,
                kind: Some(PlayerPreviewKind::Moment),
            },
        )
        .await;

    let player = app.state::<Player>();
    let list = if queue.iter().any(|t| t.urn == track.urn) {
        queue
    } else {
        vec![track.clone()]
    };
    player.play(track, Some(list), None);
    Ok(true)
}

fn resolve_recap_track(app: &App, cache: &Cache, item: &RecapTrack) -> Track {
    read_track_entity(app.store(), cache, &item.urn).unwrap_or_else(|| Track {
        id: item.sc_track_id.parse::<i64>().unwrap_or(0),
        urn: item.urn.clone(),
        title: item.title.clone(),
        duration: item.duration_ms,
        full_duration: (item.duration_ms > 0).then_some(item.duration_ms),
        artwork_url: item.artwork_url.clone(),
        permalink_url: None,
        waveform_url: None,
        genre: item.genre.clone(),
        tag_list: None,
        description: None,
        language: item.language.clone(),
        release_year: item.release_year.and_then(|y| u32::try_from(y).ok()),
        release_date: None,
        created_at: None,
        last_modified: None,
        sharing: None,
        comment_count: None,
        playback_count: item
            .sc_play_count
            .map(|c| c.min(u64::from(u32::MAX)) as u32),
        likes_count: None,
        favoritings_count: None,
        reposts_count: None,
        user_favorite: Some(item.is_liked),
        user_superlike: Some(item.is_superliked),
        publisher_metadata: None,
        user: User {
            id: 0,
            urn: item.artist_urn.clone().unwrap_or_default(),
            username: item.artist_name.clone(),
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
    })
}
