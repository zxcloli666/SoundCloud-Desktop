#[path = "preview_fixtures/mod.rs"]
mod fixtures;

use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, StatusCode};
use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use serde_json::{Value, json};

struct PreviewWindow;

impl Window for PreviewWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

#[tokio::main]
async fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dir = tempfile::tempdir().expect("temp dir");
    fixtures::seed_profile(dir.path());

    let api = Server::start(fixtures::answer).await;
    let closed = Server::closed().await;
    let theme_catalog = fixtures::themes::start_shipped_catalog().await;
    fixtures::search::set_video_base(theme_catalog.base.clone());
    fixtures::track::set_video_base(theme_catalog.base.clone());
    fixtures::discover::set_video_base(theme_catalog.base.clone());
    let mut setup = Setup::in_dir(dir.path());
    setup.video_source = sc_video::SourceRule::Origin(theme_catalog.base.clone());
    setup.api = endpoints(&api.base, &api.base, &closed);
    setup.bases = sc_cache::Bases {
        api: api.base.clone(),
        api_star: api.base.clone(),
        stream: api.base.clone(),
        stream_star: api.base.clone(),
        storage: api.base.clone(),
        storage_star: api.base.clone(),
    };
    setup.images_upstream = api.base.clone();
    setup.pay.base = api.base.clone();
    setup.news.raw_base = closed.clone();
    setup.themes = scd_themes::ThemesConfig::system()
        .with_raw_base(theme_catalog.base.clone())
        .with_background_sync(false);
    setup.silent = true;
    setup.scrobble = sc_scrobble::Endpoints {
        lastfm_api: closed.clone(),
        lastfm_auth_page: closed.clone(),
        listenbrainz_api: closed.clone(),
        listenbrainz_site: closed,
    };

    let dev_ui = std::env::var("SCD_DEV_UI").ok();
    let host = Host::start(setup, Arc::new(PreviewWindow), dev_ui.as_deref())
        .await
        .expect("start preview host");

    seed_live_state(&host).await;

    println!("MAIN: {}", host.issue_url());
    println!("TRAY: {}", host.issue_tray_url());
    println!("TRAY_MENU: {}", host.issue_tray_menu_url());

    let _ = tokio::signal::ctrl_c().await;
    drop(host);
    drop(theme_catalog);
    drop(api);
    drop(dir);
}

async fn seed_live_state(host: &Host) {
    let client = Client::new();
    let main_url = host.issue_url();
    let (base, token) = main_url.split_once("/#t=").expect("main url token");
    let cookie = login(&client, base, token).await;
    for _ in 0..40 {
        let auth = rpc(&client, base, &cookie, "auth.status", json!(null)).await;
        if auth["validated"] == true {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let _ = rpc(
        &client,
        base,
        &cookie,
        "themes.refresh",
        json!({ "manual": true }),
    )
    .await;
    if let Ok(theme_id) = std::env::var("SCD_PREVIEW_THEME")
        && !theme_id.trim().is_empty()
    {
        let id = theme_id.trim();
        let _ = rpc(
            &client,
            base,
            &cookie,
            "themes.install",
            json!({ "id": id }),
        )
        .await;
        let _ = rpc(
            &client,
            base,
            &cookie,
            "themes.activate",
            json!({ "id": id }),
        )
        .await;
    }
    if let Ok(lang) = std::env::var("SCD_PREVIEW_LANG")
        && !lang.trim().is_empty()
    {
        let _ = rpc(
            &client,
            base,
            &cookie,
            "settings.patch",
            json!({ "language": lang.trim() }),
        )
        .await;
    }

    let _ = rpc(
        &client,
        base,
        &cookie,
        "settings.desktop_pin_playlist",
        json!({
            "playlist": {
                "urn": "soundcloud:playlists:501",
                "title": "Night Drive",
                "artworkUrl": "https://i1.sndcdn.com/artworks-nightcall-t200x200.png"
            }
        }),
    )
    .await;
    let _ = rpc(
        &client,
        base,
        &cookie,
        "settings.desktop_pin_artist",
        json!({
            "artist": {
                "id": "11",
                "name": "Kavinsky",
                "avatarUrl": "https://i1.sndcdn.com/artworks-resonance-t200x200.png",
                "path": "/artist/11"
            }
        }),
    )
    .await;

    let _ = rpc(
        &client,
        base,
        &cookie,
        "pay.refresh_subscription",
        json!(null),
    )
    .await;
    let _ = rpc(&client, base, &cookie, "link.mobile_refresh", json!(null)).await;
    let _ = rpc(
        &client,
        base,
        &cookie,
        "library.open",
        json!({ "key": { "list": "likes" } }),
    )
    .await;

    let tracks = fixtures::tracks();
    let first = tracks[0].clone();
    let first_urn = first["urn"].as_str().unwrap().to_owned();
    let _ = rpc(
        &client,
        base,
        &cookie,
        "library.like",
        json!({ "urn": first_urn, "on": true }),
    )
    .await;
    let _ = rpc(
        &client,
        base,
        &cookie,
        "player.set_volume",
        json!({ "volume": 72 }),
    )
    .await;
    if let Ok(mode) = std::env::var("SCD_PREVIEW_REPEAT")
        && !mode.trim().is_empty()
    {
        let _ = rpc(
            &client,
            base,
            &cookie,
            "player.set_repeat",
            json!({ "mode": mode.trim() }),
        )
        .await;
    }
    let _ = rpc(
        &client,
        base,
        &cookie,
        "player.play",
        json!({ "track": first, "queue": tracks }),
    )
    .await;
    let _ = rpc(
        &client,
        base,
        &cookie,
        "cache.bulk_start",
        json!({ "scope": "preview", "entries": fixtures::bulk_entries() }),
    )
    .await;

    tokio::time::sleep(Duration::from_millis(450)).await;
    let _ = rpc(
        &client,
        base,
        &cookie,
        "player.seek",
        json!({ "pos": 68.0 }),
    )
    .await;
    for (method, args) in fixtures::search::seed_rpcs() {
        let _ = rpc(&client, base, &cookie, method, args).await;
    }
    for (method, args) in fixtures::settings::seed_rpcs() {
        let _ = rpc(&client, base, &cookie, method, args).await;
    }
    tokio::time::sleep(Duration::from_millis(150)).await;
}

async fn login(client: &Client, base: &str, token: &str) -> String {
    let res = client
        .post(format!("{base}/auth"))
        .json(&json!({ "token": token }))
        .send()
        .await
        .expect("auth request");
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()["set-cookie"]
        .to_str()
        .expect("cookie header")
        .split(';')
        .next()
        .expect("cookie value")
        .to_owned()
}

async fn rpc(client: &Client, base: &str, cookie: &str, method: &str, args: Value) -> Value {
    let res = client
        .post(format!("{base}/rpc/{method}"))
        .header("cookie", cookie)
        .json(&args)
        .send()
        .await
        .expect("rpc request");
    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().await.unwrap_or_default();
        eprintln!("preview seed {method}: {status} {body}");
        return Value::Null;
    }
    res.json().await.unwrap_or(Value::Null)
}
