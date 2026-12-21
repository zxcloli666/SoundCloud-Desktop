use sc_library::ArtistAlbum;
use serde_json::Value;

use crate::ui_library::layout::ListSnap;

pub fn read_artist_albums(list: &ListSnap) -> Vec<ArtistAlbum> {
    list.page
        .as_ref()
        .filter(|p| p.get("page").and_then(Value::as_str) == Some("artist_albums"))
        .and_then(|p| p.get("albums"))
        .and_then(|v| serde_json::from_value::<Vec<ArtistAlbum>>(v.clone()).ok())
        .unwrap_or_default()
}
