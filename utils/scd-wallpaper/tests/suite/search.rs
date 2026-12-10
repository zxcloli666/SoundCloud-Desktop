use crate::common;

use std::collections::HashMap;

use common::{FakeRelay, Harness, RED_PNG};
use scd_wallpaper::{
    SEARCH_FAMILY, SearchStatus, WallpaperCategory, WallpaperConfig, WallpaperSearchQuery,
    WallpaperSource,
};
use serde_json::{Value, json};

#[tokio::test]
async fn search_each_source_and_paging_and_download_through_fake_relay() {
    let relay = FakeRelay::start(|req| {
        let parsed = url::Url::parse(&req.target_url).unwrap();
        let params: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
        match parsed.host_str().unwrap_or("") {
            "wallhaven.cc" => {
                let page = params.get("page").map(String::as_str).unwrap_or("1");
                let body = if page == "1" {
                    json!({
                        "data": [
                            {
                                "id": "wh1",
                                "path": "https://w.wallhaven.cc/full/wh1.png",
                                "resolution": "1920x1080",
                                "thumbs": { "small": "https://th.wallhaven.cc/small/wh1.jpg" }
                            }
                        ],
                        "meta": { "last_page": 2 }
                    })
                } else {
                    json!({
                        "data": [
                            {
                                "id": "wh2",
                                "path": "https://w.wallhaven.cc/full/wh2.png",
                                "resolution": "2560x1440",
                                "thumbs": { "large": "https://th.wallhaven.cc/large/wh2.jpg" }
                            }
                        ],
                        "meta": { "last_page": 2 }
                    })
                };
                (
                    200,
                    "application/json".to_owned(),
                    body.to_string().into_bytes(),
                )
            }
            "konachan.com" => {
                let page = params.get("page").map(String::as_str).unwrap_or("1");
                let arr: Vec<Value> = if page == "1" {
                    (0..24)
                        .map(|i| {
                            json!({
                                "id": i + 1,
                                "file_url": format!("https://konachan.com/image/{i}.png"),
                                "preview_url": format!("https://konachan.com/preview/{i}.jpg"),
                                "width": 1920,
                                "height": 1080
                            })
                        })
                        .collect()
                } else {
                    vec![json!({
                        "id": 99,
                        "sample_url": "https://konachan.com/sample/99.jpg",
                        "width": 1280,
                        "height": 720
                    })]
                };
                (
                    200,
                    "application/json".to_owned(),
                    Value::Array(arr).to_string().into_bytes(),
                )
            }
            "safebooru.org" => {
                let pid = params.get("pid").map(String::as_str).unwrap_or("0");
                let body = if pid == "0" {
                    let arr: Vec<Value> = (0..24)
                        .map(|i| {
                            json!({
                                "id": 100 + i,
                                "file_url": format!("https://safebooru.org/img/{i}.png"),
                                "preview_url": format!("https://safebooru.org/th/{i}.jpg"),
                                "width": 1920,
                                "height": 1080
                            })
                        })
                        .collect();
                    json!({ "post": arr }).to_string().into_bytes()
                } else {
                    b"   ".to_vec()
                };
                (200, "application/json".to_owned(), body)
            }
            "www.pinterest.com" => {
                let data: Value = serde_json::from_str(params.get("data").unwrap()).unwrap();
                let has_bm = data["options"].get("bookmarks").is_some();
                let body = if !has_bm {
                    json!({
                        "resource_response": {
                            "bookmark": "bm-page-2",
                            "data": {
                                "results": [
                                    {
                                        "id": "pin1",
                                        "images": {
                                            "orig": { "url": "https://i.pinimg.com/orig/1.png", "width": 1920, "height": 1080 },
                                            "474x": { "url": "https://i.pinimg.com/474x/1.jpg" }
                                        }
                                    }
                                ]
                            }
                        }
                    })
                } else {
                    json!({
                        "resource_response": {
                            "bookmark": "-end-",
                            "data": [
                                {
                                    "id": "pin2",
                                    "images": {
                                        "orig": { "url": "https://i.pinimg.com/orig/2.png", "width": 2560, "height": 1440 },
                                        "236x": { "url": "https://i.pinimg.com/236x/2.jpg" }
                                    }
                                }
                            ]
                        }
                    })
                };
                (
                    200,
                    "application/json".to_owned(),
                    body.to_string().into_bytes(),
                )
            }
            "w.wallhaven.cc" => (200, "image/png".to_owned(), RED_PNG.to_vec()),
            "bad.example" => (
                200,
                "text/html".to_owned(),
                b"<html>blocked</html>".to_vec(),
            ),
            _ => (404, "text/plain".to_owned(), b"not found".to_vec()),
        }
    })
    .await;

    let harness = Harness::with_upstream(WallpaperConfig::disabled(), relay.url.clone());

    let wh_query = WallpaperSearchQuery {
        source: WallpaperSource::Wallhaven,
        query: "neon".to_owned(),
        category: Some(WallpaperCategory::General),
        color: Some("#0066cc".to_owned()),
        adult: true,
    };
    let page1 = harness
        .wallpaper
        .search(wh_query.clone(), None, false)
        .await
        .unwrap();
    assert_eq!(page1.status, SearchStatus::Ready);
    assert_eq!(page1.items.len(), 1);
    assert_eq!(page1.items[0].id, "wh1");
    assert_eq!(
        page1.items[0].thumb_url,
        scd_wallpaper::proxied_thumb_url(&page1.items[0].thumb, &relay.url)
    );
    assert_eq!(page1.cursor.as_deref(), Some("2"));
    assert!(page1.adult_needs_key);
    assert!(!page1.adult_active);

    let stored_family = harness
        .app
        .store()
        .get(&format!("{SEARCH_FAMILY}{}", wh_query.key()))
        .unwrap()
        .value;
    assert_eq!(stored_family["status"], json!("ready"));

    let page2 = harness
        .wallpaper
        .search(wh_query.clone(), page1.cursor.clone(), true)
        .await
        .unwrap();
    assert_eq!(page2.items.len(), 2);
    assert_eq!(page2.items[1].id, "wh2");
    assert_eq!(page2.cursor, None);

    let kc_query = WallpaperSearchQuery {
        source: WallpaperSource::Konachan,
        query: String::new(),
        category: None,
        color: None,
        adult: false,
    };
    let kc1 = harness
        .wallpaper
        .search(kc_query.clone(), None, false)
        .await
        .unwrap();
    assert_eq!(kc1.items.len(), 24);
    assert_eq!(kc1.cursor.as_deref(), Some("2"));
    let kc2 = harness
        .wallpaper
        .search(kc_query, kc1.cursor, true)
        .await
        .unwrap();
    assert_eq!(kc2.items.len(), 25);
    assert_eq!(kc2.cursor, None);

    let sb_query = WallpaperSearchQuery {
        source: WallpaperSource::Safebooru,
        query: String::new(),
        category: None,
        color: None,
        adult: false,
    };
    let sb1 = harness
        .wallpaper
        .search(sb_query.clone(), None, false)
        .await
        .unwrap();
    assert_eq!(sb1.items.len(), 24);
    assert_eq!(sb1.cursor.as_deref(), Some("2"));
    let sb2 = harness
        .wallpaper
        .search(sb_query, sb1.cursor, false)
        .await
        .unwrap();
    assert!(sb2.items.is_empty());
    assert_eq!(sb2.cursor, None);

    let pin_query = WallpaperSearchQuery {
        source: WallpaperSource::Pinterest,
        query: "cyberpunk".to_owned(),
        category: None,
        color: None,
        adult: false,
    };
    let pin1 = harness
        .wallpaper
        .search(pin_query.clone(), None, false)
        .await
        .unwrap();
    assert_eq!(pin1.items.len(), 1);
    assert_eq!(pin1.items[0].id, "pin1");
    assert_eq!(pin1.cursor.as_deref(), Some("bm-page-2"));
    let pin2 = harness
        .wallpaper
        .search(pin_query, pin1.cursor, true)
        .await
        .unwrap();
    assert_eq!(pin2.items.len(), 2);
    assert_eq!(pin2.items[1].id, "pin2");
    assert_eq!(pin2.cursor, None);

    let reqs = relay.requests();
    assert!(reqs[0].target_url.contains("categories=100"));
    assert!(reqs[0].target_url.contains("purity=100"));
    assert!(reqs[0].target_url.contains("colors=0066cc"));
    assert!(reqs[0].target_url.contains("sorting=relevance"));
    assert!(reqs[0].headers["user-agent"].contains("Chrome/124.0"));
    assert!(reqs.iter().any(|r| {
        r.target_url.contains("konachan.com/post.json")
            && r.target_url.contains("rating%3Asafe")
            && r.target_url.contains("order%3Ascore")
    }));
    assert!(reqs.iter().any(|r| {
        r.target_url.contains("safebooru.org/index.php")
            && r.target_url.contains("pid=0")
            && r.target_url.contains("sort%3Ascore%3Adesc")
    }));
    assert!(reqs.iter().any(|r| {
        r.target_url.contains("pinterest.com")
            && r.headers.get("x-pinterest-pws-handler").map(String::as_str)
                == Some("www/search/[scope].js")
    }));

    let downloaded = harness
        .wallpaper
        .download(&page1.items[0].full)
        .await
        .unwrap();
    assert!(downloaded.name.ends_with(".png"));
    assert_eq!(
        harness.wallpaper.state().name.as_deref(),
        Some(downloaded.name.as_str())
    );
    assert!(
        harness
            .wallpaper
            .download("https://bad.example/not-image")
            .await
            .is_err()
    );
}
