use sc_app::Store;
use serde_json::Value;

use super::non_empty;

fn non_empty_str(value: Option<&str>) -> Option<String> {
    value.and_then(|raw| {
        let trimmed = raw.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

pub(super) fn track_value_for_presence(
    store: &Store,
    now_track: Option<&str>,
    current: Option<&sc_model::Track>,
) -> Option<Value> {
    let urn = now_track.map(str::trim).filter(|s| !s.is_empty())?;
    if sc_local::is_local_urn(urn) {
        return Some(serde_json::json!({
            "urn": urn,
            "is_local": true,
            "title": "",
            "artist": "",
            "cover_raw": null,
        }));
    }
    if let Some(slice) = store.get(&format!("track:{urn}")) {
        let v = &slice.value;
        let title = non_empty_str(v.pointer("/display/title").and_then(Value::as_str))
            .or_else(|| non_empty_str(v.get("title").and_then(Value::as_str)))
            .unwrap_or_default();
        let artist = non_empty_str(v.pointer("/display/artist_line").and_then(Value::as_str))
            .or_else(|| non_empty_str(v.pointer("/user/username").and_then(Value::as_str)))
            .unwrap_or_default();
        let cover_raw = non_empty_str(v.get("artwork_url").and_then(Value::as_str))
            .or_else(|| non_empty_str(v.pointer("/user/avatar_url").and_then(Value::as_str)));
        if !title.is_empty() {
            return Some(serde_json::json!({
                "urn": urn,
                "is_local": false,
                "title": title,
                "artist": artist,
                "cover_raw": cover_raw,
            }));
        }
    }
    if let Some(track) = current
        && track.urn.trim() == urn
    {
        let title = track.title.trim().to_owned();
        let artist = track.user.username.trim().to_owned();
        let cover_raw = non_empty(track.artwork_url.clone())
            .or_else(|| non_empty(track.user.avatar_url.clone()));
        return Some(serde_json::json!({
            "urn": urn,
            "is_local": false,
            "title": title,
            "artist": artist,
            "cover_raw": cover_raw,
        }));
    }
    store
        .get(crate::ui_player::UI_PLAYER_TRACK_KEY)
        .map(|m| (*m.value).clone())
}
