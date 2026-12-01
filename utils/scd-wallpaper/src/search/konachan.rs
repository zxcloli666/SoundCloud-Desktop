use crate::error::WallpaperError;
use crate::search::{
    BOORU_LIMIT, RelayClient, SearchPage, dims, field, first_nonempty, id_of, next_booru_cursor,
    page_from_cursor, tags_from_query,
};
use crate::types::WallpaperSearchQuery;

const KONACHAN_URL: &str = "https://konachan.com/post.json";

pub(crate) async fn search(
    relay: &RelayClient,
    q: &WallpaperSearchQuery,
    cursor: Option<&str>,
) -> Result<SearchPage, WallpaperError> {
    let page = page_from_cursor(cursor);
    let mut tags = tags_from_query(&q.query);
    if !q.adult {
        tags.push("rating:safe".to_owned());
    }
    if tags.is_empty() || (tags.len() == 1 && tags[0] == "rating:safe") {
        tags.push("order:score".to_owned());
    }
    let params = [
        ("limit", BOORU_LIMIT.to_string()),
        ("page", page.to_string()),
        ("tags", tags.join(" ")),
    ];
    let json = relay.get_json(KONACHAN_URL, &params, &[]).await?;
    let mut items = Vec::new();
    if let Some(arr) = json.as_array() {
        for d in arr {
            let full = first_nonempty(&[
                field(d, "file_url"),
                field(d, "jpeg_url"),
                field(d, "sample_url"),
            ]);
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
    }
    let next = next_booru_cursor(items.len(), page);
    Ok(SearchPage {
        items,
        cursor: next,
    })
}
