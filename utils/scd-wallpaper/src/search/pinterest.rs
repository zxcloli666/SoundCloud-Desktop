use serde_json::Value;

use crate::error::WallpaperError;
use crate::search::{RelayClient, SearchPage, dims, field, first_nonempty, id_of};
use crate::types::WallpaperSearchQuery;

const PINTEREST_URL: &str = "https://www.pinterest.com/resource/BaseSearchResource/get/";
const PINTEREST_PAGE: u32 = 25;

pub(crate) async fn search(
    relay: &RelayClient,
    q: &WallpaperSearchQuery,
    cursor: Option<&str>,
) -> Result<SearchPage, WallpaperError> {
    let trimmed = q.query.trim();
    let effective = if trimmed.is_empty() {
        "wallpaper"
    } else {
        trimmed
    };
    let mut options = serde_json::json!({
        "query": effective,
        "scope": "pins",
        "page_size": PINTEREST_PAGE,
    });
    if let Some(bm) = cursor.filter(|c| !c.is_empty()) {
        options["bookmarks"] = serde_json::json!([bm]);
    }
    let data = serde_json::json!({ "options": options, "context": {} }).to_string();
    let source = format!("/search/pins/?q={effective}");
    let json = relay
        .get_json(
            PINTEREST_URL,
            &[("source_url", source), ("data", data)],
            &[("x-pinterest-pws-handler", "www/search/[scope].js")],
        )
        .await?;
    let rr = json.get("resource_response");
    let data = rr.and_then(|r| r.get("data"));
    let results = data.and_then(Value::as_array).or_else(|| {
        data.and_then(|d| d.get("results"))
            .and_then(Value::as_array)
    });
    let mut items = Vec::new();
    if let Some(arr) = results {
        for r in arr {
            let imgs = r.get("images");
            let orig = imgs.and_then(|i| i.get("orig"));
            let full = orig.map(|o| field(o, "url")).unwrap_or_default();
            if full.is_empty() {
                continue;
            }
            let t474 = imgs
                .and_then(|i| i.get("474x"))
                .map(|o| field(o, "url"))
                .unwrap_or_default();
            let t236 = imgs
                .and_then(|i| i.get("236x"))
                .map(|o| field(o, "url"))
                .unwrap_or_default();
            let thumb = first_nonempty(&[t474, t236, full.clone()]);
            let resolution = orig.map(dims).unwrap_or_default();
            items.push(relay.make_hit(id_of(r, &full), thumb, full, resolution));
        }
    }
    let bm = rr.map(|r| field(r, "bookmark")).unwrap_or_default();
    let next = if !items.is_empty() && !bm.is_empty() && bm != "-end-" {
        Some(bm)
    } else {
        None
    };
    Ok(SearchPage {
        items,
        cursor: next,
    })
}
