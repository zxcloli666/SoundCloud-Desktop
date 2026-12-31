use std::collections::HashSet;

use sc_app::{App, Store};
use sc_auth::Auth;
use sc_chat::Millis;
use sc_library::{ListKey, SearchMode};
use sc_model::Track;
use sc_model::display::{artist_display, track_display};
use sc_rooms::{RoomMemberRole, RoomRole, RoomState, STATE_KEY};
use serde_json::Value;

use crate::ui_chat::build::read_slice;
use crate::ui_collection::helpers::non_empty;
use crate::ui_together::{cover_accent_index, resolve_track_cover, valid_cover};

#[derive(Default)]
struct RoomListSnap {
    items: Vec<String>,
    loading: bool,
    error: bool,
}

fn read_list(store: &Store, key: &ListKey) -> RoomListSnap {
    let Some(slice) = store.get(&key.family_key()) else {
        return RoomListSnap::default();
    };
    let v = &slice.value;
    let items = v
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    RoomListSnap {
        items,
        loading: v.get("loading").and_then(Value::as_bool).unwrap_or(false),
        error: v.get("error").is_some_and(|e| !e.is_null()),
    }
}

use super::build::{in_room, left_s, pay_snap, star_state_of};
use super::state::RoomLocalState;
use super::types::{
    ChatRoomCoverView, ChatRoomSuggestView, RoomArtworkChoiceView, RoomArtworkKind,
    RoomSuggestTrackView,
};

const COVER_URL_MAX: usize = 512;
const SUGGEST_MIN_QUERY: usize = 2;
const SUGGEST_LIMIT: usize = 6;
const SIZE_SUFFIXES: &[&str] = &[
    "-large.",
    "-original.",
    "-crop.",
    "-small.",
    "-tiny.",
    "-badge.",
    "-mini.",
    "-t67x67.",
    "-t50x50.",
    "-t120x120.",
    "-t200x200.",
    "-t300x300.",
    "-t500x500.",
];

fn is_cover_url(url: &str) -> bool {
    if url.len() > COVER_URL_MAX {
        return false;
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("");
    let lower = host.to_ascii_lowercase();
    lower == "sndcdn.com"
        || lower.ends_with(".sndcdn.com")
        || lower == "storage.scnative.dev"
        || lower == "storage-star.scnative.dev"
}

fn sized_t500(url: &str) -> String {
    for suffix in SIZE_SUFFIXES {
        if let Some(pos) = url.rfind(suffix) {
            let ext = &url[pos + suffix.len()..];
            return format!("{}-t500x500.{ext}", &url[..pos]);
        }
    }
    url.to_owned()
}

fn push_choice(
    seen: &mut HashSet<String>,
    out: &mut Vec<RoomArtworkChoiceView>,
    raw_url: Option<&str>,
    kind: RoomArtworkKind,
    label: String,
) {
    let Some(raw) = raw_url else {
        return;
    };
    if raw.contains("default_avatar") {
        return;
    }
    let url = sized_t500(raw);
    if !is_cover_url(&url) || !seen.insert(url.clone()) {
        return;
    }
    out.push(RoomArtworkChoiceView { url, kind, label });
}

pub(crate) fn build_cover(app: &App, local: &RoomLocalState, now: Millis) -> ChatRoomCoverView {
    let store = app.store();
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    if !local.cover_open || !in_room(state.phase) {
        return ChatRoomCoverView::default();
    }
    let (own_premium, has_trial) = pay_snap(store);
    let star_state = star_state_of(state.perks.star_host, own_premium);
    let user = app.state::<Auth>().session().user;

    let playlists = read_list(store, &ListKey::MyPlaylists);
    let tracks_key = user.as_ref().map(|u| ListKey::UserTracks {
        urn: u.user.urn.clone(),
    });
    let user_tracks = tracks_key.as_ref().map(|k| read_list(store, k));

    let mut seen = HashSet::new();
    let mut choices = Vec::new();
    if let Some(u) = &user {
        push_choice(
            &mut seen,
            &mut choices,
            u.user.avatar_url.as_deref(),
            RoomArtworkKind::Avatar,
            u.user.username.clone(),
        );
    }
    for pl_urn in playlists.items.iter().take(30) {
        if let Some(slice) = store.get(&format!("playlist:{pl_urn}")) {
            let v = &slice.value;
            let url = v.get("artwork_url").and_then(Value::as_str);
            let title = non_empty(v.get("title").and_then(Value::as_str)).unwrap_or_default();
            push_choice(
                &mut seen,
                &mut choices,
                url,
                RoomArtworkKind::Playlist,
                title,
            );
        }
    }
    if let Some(ut) = &user_tracks {
        for tr_urn in ut.items.iter().take(40) {
            if let Some(slice) = store.get(&format!("track:{tr_urn}")) {
                let v = &slice.value;
                let url = v.get("artwork_url").and_then(Value::as_str);
                let title = non_empty(v.get("title").and_then(Value::as_str)).unwrap_or_default();
                push_choice(&mut seen, &mut choices, url, RoomArtworkKind::Track, title);
            }
        }
    }

    let pl_loading = playlists.loading && playlists.items.is_empty();
    let tr_loading = user_tracks
        .as_ref()
        .is_some_and(|l| l.loading && l.items.is_empty());
    let pl_err = playlists.error;
    let tr_err = user_tracks.as_ref().is_some_and(|l| l.error);
    let pending = pl_loading || tr_loading;
    let loading = pending && choices.len() <= 1;
    let failed = !pending && pl_err && tr_err && choices.is_empty();
    let partial = !pending && (pl_err || tr_err);

    let valid = valid_cover(state.cover.as_ref(), true);
    let track_cover_raw = state
        .playback
        .as_ref()
        .and_then(|pb| pb.track.as_ref())
        .and_then(resolve_track_cover);

    ChatRoomCoverView {
        open: true,
        loading,
        failed,
        partial,
        choices,
        current_url: valid.map(|c| c.url.clone()),
        current_accent: valid.map_or(0, |c| cover_accent_index(c.accent)),
        track_cover_raw,
        saving: local.cover_saving,
        error_code: local.cover_error.clone(),
        error_attempt: local.cover_error_attempt,
        wait_s: left_s(local.cover_wait_until, now),
        star_state,
        has_trial,
    }
}

pub(crate) fn build_suggest(
    store: &Store,
    local: &mut RoomLocalState,
    now: Millis,
) -> ChatRoomSuggestView {
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    if !in_room(state.phase) {
        return ChatRoomSuggestView::default();
    }
    let is_host = state.role == Some(RoomRole::Host);
    let self_id = state.self_id.as_deref();
    let is_moderator = self_id.is_some_and(|id| {
        state
            .members
            .iter()
            .any(|m| m.user_id == id && m.role == RoomMemberRole::Moderator)
    });
    let playing_urn = state.playback.and_then(|pb| pb.track_urn);
    let queued_urns: Vec<String> = state
        .suggestions
        .into_iter()
        .filter(|s| s.queued)
        .map(|s| s.urn)
        .collect();
    let mut queuing_urns: Vec<String> = local.queuing_urns.iter().cloned().collect();
    queuing_urns.sort();

    local.suggest_cache.clear();
    let trimmed = local.suggest_query.trim().to_owned();
    let ready = local.suggest_open && trimmed.chars().count() >= SUGGEST_MIN_QUERY;
    let mut searching = false;
    let mut results = Vec::new();
    if ready {
        let key = ListKey::SearchTracks {
            mode: SearchMode::Catalog,
            q: trimmed,
            user: None,
        };
        let list = read_list(store, &key);
        searching = list.loading;
        for urn in list.items.iter().take(SUGGEST_LIMIT) {
            if let Some(slice) = store.get(&format!("track:{urn}"))
                && let Ok(track) = serde_json::from_value::<Track>((*slice.value).clone())
            {
                let disp = track_display(&track);
                let artist = artist_display(&track);
                let title = if disp.title.trim().is_empty() {
                    track.title.clone()
                } else {
                    disp.title
                };
                let artist_name = if artist.primary.trim().is_empty() {
                    track.user.username.clone()
                } else {
                    artist.primary
                };
                let cover_raw = resolve_track_cover(&track);
                let has_video = track.videos.as_ref().is_some_and(|v| !v.is_empty());
                let explicit = slice
                    .value
                    .pointer("/publisher_metadata/explicit")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                local.suggest_cache.insert(track.urn.clone(), track);
                results.push(RoomSuggestTrackView {
                    urn: urn.clone(),
                    title,
                    artist: artist_name,
                    cover_raw,
                    has_video,
                    explicit,
                });
            }
        }
    }

    ChatRoomSuggestView {
        open: local.suggest_open,
        query: local.suggest_query.clone(),
        searching,
        results,
        wait_s: left_s(local.suggest_wait_until, now),
        queuing_urns,
        queued_urns,
        playing_urn,
        is_host,
        is_moderator,
    }
}

#[cfg(test)]
mod tests {
    use super::is_cover_url;

    #[test]
    fn is_cover_url_allows_sndcdn_and_storage_hosts() {
        assert!(is_cover_url(
            "https://storage.scnative.dev/user-media/avatars/scd_123.webp"
        ));
        assert!(is_cover_url(
            "https://storage-star.scnative.dev/user-media/avatars/scd_123.webp"
        ));
        assert!(is_cover_url(
            "https://i1.sndcdn.com/avatars-0001-t500x500.jpg"
        ));
        assert!(!is_cover_url(
            "http://storage.scnative.dev/user-media/avatars/scd_123.webp"
        ));
        assert!(!is_cover_url("https://evil.example.com/avatar.webp"));
        assert!(!is_cover_url(
            "https://storage.scnative.dev.evil.com/avatar.webp"
        ));
    }
}
