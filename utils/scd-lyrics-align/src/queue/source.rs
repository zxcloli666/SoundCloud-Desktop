use sc_app::Store;
use sc_lyrics::Lyrics;
use serde_json::Value;

pub(super) struct AlignSource {
    pub text: String,
    pub was_synced: bool,
}

pub(super) fn read_align_lyrics(store: &Store, lyrics: &Lyrics, urn: &str) -> Option<AlignSource> {
    let key = format!("{}{urn}", sc_lyrics::FAMILY);
    let slice = store.get(&key);
    let was_synced = slice
        .as_ref()
        .and_then(|s| s.value.get("status").and_then(Value::as_str))
        == Some("synced");
    if was_synced {
        let edited = lyrics.edit_text(urn);
        if !edited.trim().is_empty() {
            return Some(AlignSource {
                text: edited,
                was_synced,
            });
        }
    }
    if let Some(plain) = slice
        .and_then(|s| {
            s.value
                .get("plain")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|t| !t.trim().is_empty())
    {
        return Some(AlignSource {
            text: plain,
            was_synced,
        });
    }
    let edited = lyrics.edit_text(urn);
    (!edited.trim().is_empty()).then_some(AlignSource {
        text: edited,
        was_synced,
    })
}

pub(super) fn read_track_title(store: &Store, urn: &str) -> Option<String> {
    if let Some(title) = store
        .get("ui.player_track")
        .filter(|s| s.value.get("urn").and_then(Value::as_str) == Some(urn))
        .and_then(|s| {
            s.value
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|t| !t.trim().is_empty())
    {
        return Some(title);
    }
    store
        .get("ui.track_hero")
        .filter(|s| s.value.get("urn").and_then(Value::as_str) == Some(urn))
        .and_then(|s| {
            s.value
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|t| !t.trim().is_empty())
}
