use crate::common;

use common::{next_slice, slice, subscribe};
use reqwest::StatusCode;
use sc_api::testing::{Reply, Server};
use sc_app::Scope;
use sc_video::SourceRule;
use serde_json::{Value, json};

const PAYLOAD: &str = "0123456789abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz";

fn track(url: &str) -> Value {
    json!({
        "id": 1,
        "urn": "soundcloud:tracks:1",
        "title": "fixture track",
        "duration": 2016,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
        "videos": [{ "kind": "clip", "url": url, "offsetMs": 0, "loop": false }],
    })
}

async fn video_server() -> Server {
    Server::start(|hit| match hit.path.split('?').next() {
        Some("/video/1-1.mp4") => Reply::json(200, PAYLOAD),
        _ => Reply::json(404, "{}"),
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn video_slices_exist_and_the_route_answers_only_the_main_scope() {
    let videos = video_server().await;
    let origin = videos.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| setup.video_source = SourceRule::Origin(origin),
    )
    .await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["video.now", "video.sync"]).await;
    assert_eq!(slice(&snapshot, "video.now")["status"], "none");
    assert_eq!(slice(&snapshot, "video.sync")["phase"], "idle");

    let url = format!("{}/video/1-1.mp4", videos.base);
    let src = fixture
        .rpc(&cookie, "video.fetch", json!({ "url": url }))
        .await;
    let src = src.as_str().unwrap();
    assert!(src.starts_with("/m/video/"));
    let route = format!("{}{src}", fixture.base);

    let whole = fixture
        .client
        .get(&route)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(whole.status(), StatusCode::OK);
    assert_eq!(whole.headers()["accept-ranges"], "bytes");
    assert_eq!(whole.headers()["x-content-type-options"], "nosniff");
    assert!(whole.headers().get("access-control-allow-origin").is_none());
    assert_eq!(whole.bytes().await.unwrap().as_ref(), PAYLOAD.as_bytes());

    let part = fixture
        .client
        .get(&route)
        .header("cookie", &cookie)
        .header("range", "bytes=10-19")
        .send()
        .await
        .unwrap();
    assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        part.bytes().await.unwrap().as_ref(),
        &PAYLOAD.as_bytes()[10..20]
    );

    let anonymous = fixture.client.get(&route).send().await.unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
    let unknown = fixture
        .client
        .get(format!("{}/m/video/{}.mp4", fixture.base, "f".repeat(64)))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);

    let app = fixture.host.app();
    assert!(app.allows(Scope::Main, sc_video::VIDEO_ROUTE));
    assert!(!app.allows(Scope::Shared, sc_video::VIDEO_ROUTE));
    assert!(!app.allows(Scope::Shared, "video.claim"));

    let cache = fixture.dir.path().join("cache").join("video");
    let committed = cache.join(sc_video::file_name(&url));
    common::eventually("the cache file is committed", async || committed.is_file()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_played_track_with_a_clip_gets_a_ready_video_and_an_audio_led_anchor() {
    let videos = video_server().await;
    let origin = videos.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| setup.video_source = SourceRule::Origin(origin),
    )
    .await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &["video.now", "video.sync"]).await;
    fixture
        .rpc(&cookie, "video.set_env", json!({ "h264": true }))
        .await;
    let url = format!("{}/video/1-1.mp4", videos.base);
    fixture
        .rpc(&cookie, "player.play", json!({ "track": track(&url) }))
        .await;
    let now = loop {
        let now = next_slice(&mut socket, "video.now").await;
        if now["status"] == "ready" {
            break now;
        }
    };
    assert_eq!(now["track"], "soundcloud:tracks:1");
    assert_eq!(now["kind"], "clip");
    assert!(now["src"].as_str().unwrap().starts_with("/m/video/"));
    loop {
        let sync = next_slice(&mut socket, "video.sync").await;
        if sync["phase"] == "active" && sync["playing"] == true {
            assert_eq!(sync["track"], "soundcloud:tracks:1");
            break;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn video_user_set_overrides_reduced_motion_freeze() {
    let videos = video_server().await;
    let origin = videos.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| setup.video_source = SourceRule::Origin(origin),
    )
    .await;
    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "video.set_env",
            json!({ "h264": true, "reduced_motion": true }),
        )
        .await;
    let url = format!("{}/video/1-1.mp4", videos.base);
    fixture
        .rpc(&cookie, "player.play", json!({ "track": track(&url) }))
        .await;

    common::eventually("video ready but frozen under reducedMotion", || {
        let store = fixture.host.app().store().clone();
        async move {
            let ready = store
                .get("video.now")
                .is_some_and(|v| v.value["status"] == "ready");
            let frozen = store
                .get("video.sync")
                .is_some_and(|v| v.value["playing"] == false && v.value["position_s"] == 0.0);
            ready && frozen
        }
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "video_enabled": true, "video_user_set": true }),
        )
        .await;

    common::eventually(
        "video resumes active playback when videoUserSet is true",
        || {
            let store = fixture.host.app().store().clone();
            async move {
                store
                    .get("video.sync")
                    .is_some_and(|v| v.value["phase"] == "active" && v.value["playing"] == true)
            }
        },
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn video_cache_limit_setting_automatically_trims_cached_files() {
    let old_name = "0000000000000000000000000000000000000000000000000000000000000001.mp4";
    let new_name = "0000000000000000000000000000000000000000000000000000000000000002.mp4";
    let fixture = common::start_with(move |dir| {
        let cache = dir.join("cache").join("video");
        std::fs::create_dir_all(&cache).unwrap();
        let old_file = std::fs::File::create(cache.join(old_name)).unwrap();
        old_file.set_len(180 * 1024 * 1024).unwrap();
        let older = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
        let times = std::fs::FileTimes::new()
            .set_accessed(older)
            .set_modified(older);
        old_file.set_times(times).unwrap();

        let new_file = std::fs::File::create(cache.join(new_name)).unwrap();
        new_file.set_len(180 * 1024 * 1024).unwrap();
    })
    .await;
    let cookie = fixture.login().await;
    let cache = fixture.dir.path().join("cache").join("video");
    assert!(cache.join(old_name).is_file());
    assert!(cache.join(new_name).is_file());

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "video_cache_limit_mb": 256 }),
        )
        .await;

    common::eventually(
        "oldest video file trimmed on videoCacheLimitMB patch",
        || {
            let old_path = cache.join(old_name);
            let new_path = cache.join(new_name);
            async move { !old_path.exists() && new_path.is_file() }
        },
    )
    .await;
}
