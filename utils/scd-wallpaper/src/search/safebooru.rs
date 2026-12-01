use serde_json::Value;

use crate::error::WallpaperError;
use crate::search::{
    BOORU_LIMIT, RelayClient, SearchPage, dims, field, first_nonempty, id_of, next_booru_cursor,
    page_from_cursor, tags_from_query,
};
use crate::types::WallpaperSearchQuery;

const SAFEBOORU_URL: &str = "https://safebooru.org/index.php";

pub(crate) async fn search(
    relay: &RelayClient,
    q: &WallpaperSearchQuery,
    cursor: Option<&str>,
) -> Result<SearchPage, WallpaperError> {
    let page = page_from_cursor(cursor);
    let mut tags = tags_from_query(&q.query);
    if tags.is_empty() {
        tags.push("sort:score:desc".to_owned());
    }
    let params = [
        ("page", "dapi".to_owned()),
        ("s", "post".to_owned()),
        ("q", "index".to_owned()),
        ("json", "1".to_owned()),
        ("limit", BOORU_LIMIT.to_string()),
        ("pid", (page - 1).to_string()),
        ("tags", tags.join(" ")),
    ];
    let json = relay.get_json(SAFEBOORU_URL, &params, &[]).await?;
    let empty: Vec<Value> = Vec::new();
    let arr = json
        .as_array()
        .or_else(|| json.get("post").and_then(Value::as_array))
        .unwrap_or(&empty);
    let mut items = Vec::new();
    for d in arr {
        let full = first_nonempty(&[field(d, "file_url"), field(d, "sample_url")]);
        if full.is_empty() {
            continue;
        }
        let thumb = first_nonempty(&[
            field(d, "preview_url"),
            field(d, "sample_url"),
            full.clone(),
        ]);
        items.push(relay.make_hit(id_of(d, &full), thumb, full, dims(d)));
    }
    let next = next_booru_cursor(items.len(), page);
    Ok(SearchPage {
        items,
        cursor: next,
    })
}
