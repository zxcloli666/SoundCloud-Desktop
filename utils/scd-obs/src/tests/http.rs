use super::client::get;
use super::fixtures::{ARTWORK, Rig, serving};

async fn running() -> (Rig, u16) {
    let sample = serving();
    let mut rig = Rig::new(&sample);
    let status = rig.apply(&sample).await;
    assert!(status.running);
    (rig, status.port)
}

#[tokio::test]
async fn np_json_has_the_old_shape_plus_the_timeline() {
    let (rig, port) = running().await;
    let reply = get(port, "/np.json").await;
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.header("content-type").as_deref(),
        Some("application/json")
    );
    assert_eq!(
        reply.header("access-control-allow-origin").as_deref(),
        Some("*")
    );
    assert_eq!(reply.header("cache-control").as_deref(), Some("no-store"));
    let body = reply.json();
    assert_eq!(body["hasTrack"], true);
    assert_eq!(body["title"], "Midnight City");
    assert_eq!(body["artist"], "M83");
    assert_eq!(body["url"], "https://soundcloud.com/m83/midnight-city");
    assert_eq!(body["durationMs"], 243_000);
    assert_eq!(body["playing"], true);
    assert_eq!(body["running"], true);
    assert_eq!(body["rate"], 1.0);
    assert_eq!(body["accent"], "#ff5500");
    assert_eq!(body["theme"], "card");
    assert_eq!(body["progress"], true);
    assert_eq!(body["hidePaused"], false);
    assert_eq!(body["lang"], "en");
    assert!(body["seq"].is_u64());
    assert!(body["updatedAt"].as_u64().unwrap() > 0);
    assert!(body["positionMs"].as_u64().unwrap() <= 243_000);
    let cover = body["coverUrl"].as_str().unwrap();
    assert!(cover.starts_with(&format!("http://127.0.0.1:{port}/cover?v=")));
    assert!(body["labels"]["playing"].is_string());
    drop(rig);
}

#[tokio::test]
async fn np_json_without_a_track_is_empty_and_lang_is_a_query() {
    let mut sample = serving();
    sample.track = None;
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let body = get(port, "/np.json?lang=ru").await.json();
    assert_eq!(body["hasTrack"], false);
    assert_eq!(body["title"], "");
    assert_eq!(body["coverUrl"], serde_json::Value::Null);
    assert_eq!(body["lang"], "ru");
}

#[tokio::test]
async fn np_txt_is_the_rendered_line_and_empty_when_hidden() {
    let mut sample = serving();
    sample.prefs.hide_paused = true;
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let reply = get(port, "/np.txt").await;
    assert_eq!(
        reply.header("content-type").as_deref(),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(reply.text(), "M83 - Midnight City");
    sample.playing = false;
    rig.apply(&sample).await;
    assert_eq!(get(port, "/np.txt").await.text(), "");
}

#[tokio::test]
async fn cover_is_the_artwork_fetched_once_per_track() {
    let (rig, port) = running().await;
    let first = get(port, "/cover").await;
    assert_eq!(first.status, 200);
    assert_eq!(first.header("content-type").as_deref(), Some("image/jpeg"));
    assert_eq!(first.body, ARTWORK.as_bytes());
    get(port, "/cover").await;
    assert_eq!(rig.shelf.asked(), [ARTWORK]);
}

#[tokio::test]
async fn cover_is_dropped_when_the_track_changes() {
    let mut sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    get(port, "/cover").await;
    let next = "https://i1.sndcdn.com/artworks-y-t500x500.jpg";
    sample.track.as_mut().unwrap().artwork = Some(next.to_owned());
    rig.apply(&sample).await;
    assert_eq!(get(port, "/cover").await.body, next.as_bytes());
    assert_eq!(rig.shelf.asked(), [ARTWORK.to_owned(), next.to_owned()]);
}

#[tokio::test]
async fn a_cover_link_of_an_earlier_track_is_not_served_as_the_new_cover() {
    let mut sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let old = get(port, "/np.json").await.json()["coverUrl"]
        .as_str()
        .unwrap()
        .to_owned();
    let old_path = old.trim_start_matches(&format!("http://127.0.0.1:{port}"));
    let first = get(port, old_path).await;
    assert_eq!(first.status, 200);
    assert_eq!(
        first.header("cache-control").as_deref(),
        Some("public, max-age=86400")
    );
    let next = "https://i1.sndcdn.com/artworks-y-t500x500.jpg";
    sample.track.as_mut().unwrap().artwork = Some(next.to_owned());
    rig.apply(&sample).await;
    let stale = get(port, old_path).await;
    assert_eq!(stale.status, 404);
    assert_eq!(stale.header("cache-control").as_deref(), Some("no-store"));
    let fresh = get(port, "/np.json").await.json()["coverUrl"]
        .as_str()
        .unwrap()
        .to_owned();
    let fresh_path = fresh.trim_start_matches(&format!("http://127.0.0.1:{port}"));
    assert_eq!(get(port, fresh_path).await.body, next.as_bytes());
    assert_eq!(
        get(port, "/cover").await.header("cache-control").as_deref(),
        Some("no-store")
    );
}

#[tokio::test]
async fn cover_status_follows_what_exists() {
    let mut sample = serving();
    sample.track.as_mut().unwrap().artwork = None;
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    assert_eq!(get(port, "/cover").await.status, 404);
    sample.track.as_mut().unwrap().artwork = Some("https://x/broken.jpg".to_owned());
    rig.apply(&sample).await;
    assert_eq!(get(port, "/cover").await.status, 502);
}

#[tokio::test]
async fn overlay_is_html_on_both_paths_and_unknown_paths_are_404() {
    let (_rig, port) = running().await;
    for path in ["/", "/overlay", "/overlay?theme=vinyl&hide=paused"] {
        let reply = get(port, path).await;
        assert_eq!(reply.status, 200);
        assert_eq!(
            reply.header("content-type").as_deref(),
            Some("text/html; charset=utf-8")
        );
        assert!(reply.text().contains("/events"));
    }
    assert_eq!(get(port, "/secret").await.status, 404);
    assert_eq!(
        super::client::request(port, "POST", "/np.json")
            .await
            .status,
        405
    );
}
