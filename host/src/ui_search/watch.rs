use std::collections::HashMap;

use sc_app::Store;
use sc_library::{
    CATALOG_ALBUM_FAMILY, CATALOG_ARTIST_FAMILY, LIST_FAMILY, ListKey, PLAYLIST_FAMILY,
    RATING_FAMILY, SEARCH_KEY, TRACK_FAMILY, Trouble, USER_FAMILY,
};
use serde_json::Value;

#[derive(Default)]
pub struct ListSnap {
    pub items: Vec<String>,
    pub loading: bool,
    pub loading_more: bool,
    pub more: bool,
    pub loaded: bool,
    pub error: bool,
    pub trouble: Option<Trouble>,
    pub vibe_preparing: bool,
    pub vibe_slow: bool,
    pub lyrics_lines: HashMap<String, String>,
}

pub fn is_search_key(key: &str) -> bool {
    if key == SEARCH_KEY {
        return true;
    }
    if let Some(rest) = key.strip_prefix(LIST_FAMILY) {
        return rest.starts_with("search_");
    }
    key.starts_with(TRACK_FAMILY)
        || key.starts_with(USER_FAMILY)
        || key.starts_with(PLAYLIST_FAMILY)
        || key.starts_with(CATALOG_ARTIST_FAMILY)
        || key.starts_with(CATALOG_ALBUM_FAMILY)
        || key.starts_with(RATING_FAMILY)
}

pub fn read_list_snap(store: &Store, key: &ListKey) -> ListSnap {
    let Some(slice) = store.get(&key.family_key()) else {
        return ListSnap::default();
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
    let loading = v.get("loading").and_then(Value::as_bool).unwrap_or(false);
    let loading_more = v
        .get("loading_more")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let more = v.get("more").and_then(Value::as_bool).unwrap_or(false);
    let loaded = v.get("updated_at").and_then(Value::as_u64).unwrap_or(0) > 0;
    let err = v.get("error").filter(|e| !e.is_null());
    let error = err.is_some();
    let trouble = err
        .and_then(|e| e.get("trouble"))
        .and_then(Value::as_str)
        .map(parse_trouble);
    let page = v.get("page");
    let page_tag = page.and_then(|p| p.get("page")).and_then(Value::as_str);
    let (vibe_preparing, vibe_slow) = if page_tag == Some("vibe") {
        let preparing = page
            .and_then(|p| p.get("preparing"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let slow = page
            .and_then(|p| p.get("slow"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        (preparing && !slow, slow)
    } else {
        (false, false)
    };
    let lyrics_lines = if page_tag == Some("lyrics") {
        page.and_then(|p| p.get("lines"))
            .and_then(Value::as_object)
            .map(|obj| {
                obj.iter()
                    .filter_map(|(k, val)| Some((k.clone(), val.as_str()?.to_owned())))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        HashMap::new()
    };
    ListSnap {
        items,
        loading,
        loading_more,
        more,
        loaded,
        error,
        trouble,
        vibe_preparing,
        vibe_slow,
        lyrics_lines,
    }
}

fn parse_trouble(raw: &str) -> Trouble {
    match raw {
        "timeout" => Trouble::Timeout,
        "busy" => Trouble::Busy,
        "soundcloud" => Trouble::Soundcloud,
        "sc_busy" => Trouble::ScBusy,
        "vibe" => Trouble::Vibe,
        "offline" => Trouble::Offline,
        _ => Trouble::Failed,
    }
}
