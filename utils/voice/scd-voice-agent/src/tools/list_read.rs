use serde_json::{Value, json};

use crate::exec::port::{Listed, Port, invoke};

pub(crate) fn load_list_items(port: &dyn Port, key: Value, want: usize) -> Option<Vec<String>> {
    let slice_key = invoke(port, "library.open", json!({ "key": key }))
        .ok()?
        .as_str()?
        .to_owned();
    let mut view = port.wait_slice(&slice_key, &|value| {
        let loading = value
            .get("loading")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let has_err = value.get("error").is_some_and(|e| !e.is_null());
        let updated = value.get("updated_at").and_then(Value::as_u64).unwrap_or(0) > 0;
        let has_items = value
            .get("items")
            .and_then(Value::as_array)
            .is_some_and(|items| !items.is_empty());
        !loading && (updated || has_items || has_err)
    });
    while let Some(current) = &view {
        let len = current
            .get("items")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        let more = current
            .get("more")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let has_err = current.get("error").is_some_and(|e| !e.is_null());
        if len >= want || !more || has_err {
            break;
        }
        if invoke(port, "library.more", json!({ "key": key })).is_err() {
            break;
        }
        let next = port.wait_slice(&slice_key, &|value| {
            let loading_more = value
                .get("loading_more")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let now_len = value
                .get("items")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let now_more = value.get("more").and_then(Value::as_bool).unwrap_or(false);
            let now_err = value.get("error").is_some_and(|e| !e.is_null());
            !loading_more && (now_len > len || !now_more || now_err)
        });
        let next_len = next
            .as_ref()
            .and_then(|v| v.get("items"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        view = next;
        if next_len <= len {
            break;
        }
    }
    view.and_then(|v| v.get("items").and_then(Value::as_array).cloned())
        .map(|arr| {
            arr.into_iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
}

pub(crate) fn track_entry(port: &dyn Port, urn: &str, n: usize) -> Listed {
    let slice = port.slice(&format!("track:{urn}"));
    let title = slice
        .as_ref()
        .and_then(|t| t.get("title"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let artist = slice
        .as_ref()
        .and_then(|t| t.get("user"))
        .and_then(|u| u.get("username"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Listed {
        n,
        title,
        artist,
        id: urn.to_owned(),
    }
}

pub(crate) fn history_entry(port: &dyn Port, id: &str, n: usize) -> Option<(String, Listed)> {
    let slice = port.slice(&format!("history:{id}"))?;
    let urn = slice
        .get("track_urn")
        .and_then(Value::as_str)
        .filter(|urn| !urn.is_empty())?
        .to_owned();
    let title = slice
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let artist = slice
        .get("artist_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Some((
        id.to_owned(),
        Listed {
            n,
            title,
            artist,
            id: urn,
        },
    ))
}

pub(crate) fn read_all(port: &dyn Port, list: &str, want: usize) -> Vec<Listed> {
    match list {
        "queue" => port
            .up_next(want)
            .into_iter()
            .enumerate()
            .map(|(at, track)| Listed {
                n: at + 1,
                title: track.title,
                artist: track.artist,
                id: track.urn,
            })
            .collect(),
        "likes" | "superlikes" => {
            if let Some(owned) = port.owned_tracks(list) {
                return owned.into_iter().take(want).collect();
            }
            let key = json!({ "list": list });
            let items = load_list_items(port, key.clone(), want).unwrap_or_default();
            let _ = invoke(port, "library.close", json!({ "key": key }));
            items
                .into_iter()
                .take(want)
                .enumerate()
                .map(|(at, urn)| track_entry(port, &urn, at + 1))
                .collect()
        }
        "history" => {
            let key = json!({ "list": "history" });
            let items = load_list_items(port, key.clone(), want).unwrap_or_default();
            let _ = invoke(port, "library.close", json!({ "key": key }));
            let mut out = Vec::new();
            for id in items {
                if out.len() >= want {
                    break;
                }
                if let Some((_, row)) = history_entry(port, &id, out.len() + 1) {
                    out.push(row);
                }
            }
            out
        }
        _ => Vec::new(),
    }
}
