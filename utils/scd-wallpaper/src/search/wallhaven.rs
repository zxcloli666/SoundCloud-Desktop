use serde_json::Value;

use crate::error::WallpaperError;
use crate::search::{RelayClient, SearchPage, field, first_nonempty, id_of, page_from_cursor};
use crate::types::{WallpaperCategory, WallpaperSearchQuery};

const WALLHAVEN_URL: &str = "https://wallhaven.cc/api/v1/search";

pub(crate) async fn search(
    relay: &RelayClient,
    q: &WallpaperSearchQuery,
    cursor: Option<&str>,
    api_key: Option<&str>,
) -> Result<SearchPage, WallpaperError> {
    let page = page_from_cursor(cursor);
    let cat = match q.category {
        Some(WallpaperCategory::General) => "100",
        Some(WallpaperCategory::People) => "001",
        _ => "010",
    };
    let key = api_key.map(str::trim).filter(|k| !k.is_empty());
    let purity = if q.adult && key.is_some() {
        "111"
    } else {
        "100"
    };
    let text = q.query.trim();
    let color = q
        .color
        .as_deref()
        .map(|c| c.trim().trim_start_matches('#'))
        .filter(|c| !c.is_empty());
    let sorting = if !text.is_empty() || color.is_some() {
        "relevance"
    } else {
        "toplist"
    };

    let mut params = vec![
        ("categories", cat.to_owned()),
        ("purity", purity.to_owned()),
        ("atleast", "1920x1080".to_owned()),
        ("sorting", sorting.to_owned()),
        ("page", page.to_string()),
    ];
    if !text.is_empty() {
        params.push(("q", text.to_owned()));
    }
    if let Some(k) = key {
        params.push(("apikey", k.to_owned()));
    }
    if let Some(c) = color {
        params.push(("colors", c.to_owned()));
    }

    let json = relay.get_json(WALLHAVEN_URL, &params, &[]).await?;
    let mut items = Vec::new();
    if let Some(data) = json.get("data").and_then(Value::as_array) {
        for d in data {
            let full = field(d, "path");
            if full.is_empty() {
                continue;
            }
            let thumb = match d.get("thumbs") {
                Some(t) => first_nonempty(&[field(t, "small"), field(t, "large"), full.clone()]),
                None => full.clone(),
            };
            items.push(relay.make_hit(id_of(d, &full), thumb, full, field(d, "resolution")));
        }
    }
    let last = json
        .get("meta")
        .and_then(|m| m.get("last_page"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let next = if u64::from(page) < last {
        Some((page + 1).to_string())
    } else {
        None
    };
    Ok(SearchPage {
        items,
        cursor: next,
    })
}
