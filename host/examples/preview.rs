#[path = "preview_fixtures/mod.rs"]
mod fixtures;

use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, StatusCode};
use sc_api::testing::{Server, endpoints};
use sc_app::Window;
use scd_host::{Host, Setup};
use serde_json::{Value, json};

use fixtures::settings::PreviewWindow;

#[tokio::main]
async fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    fixtures::login::init_env();
    let dir = tempfile::tempdir().expect("temp dir");
    fixtures::seed_profile(dir.path());

    let api = Server::start(fixtures::answer).await;
    let main_api = Server::start(fixtures::login::answer_main).await;
    let scrobble_api = Server::start(fixtures::settings::answer_scrobble).await;
    let theme_catalog = fixtures::themes::start_shipped_catalog().await;
    let news_server = fixtures::news::start_news_server().await;
    let chat_origin = fixtures::chat::start_origin().await;
    let updater = fixtures::login::start_updater().await;
    fixtures::search::set_video_base(theme_catalog.base.clone());
    fixtures::track::set_video_base(theme_catalog.base.clone());
    fixtures::discover::set_video_base(theme_catalog.base.clone());
    let mut setup = Setup::in_dir(dir.path());
    setup.video_source = sc_video::SourceRule::Origin(theme_catalog.base.clone());
    setup.api = endpoints(&main_api.base, &api.base, &api.base);
    setup.opener = setup.opener.with_runner(Arc::new(|_| Ok(())));
    setup.updater = updater.config(dir.path());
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
    setup.pay.keys = fixtures::star::PREVIEW_CARD_KEY.to_owned();
    setup.pay.window = Some(Arc::new(fixtures::star::PreviewPayWindow));
    setup.news.raw_base = news_server.base.clone();
    setup.chat.origin = Some(chat_origin.base.clone());
    setup.chat.pin = Some(chat_origin.pin());
    setup.themes = scd_themes::ThemesConfig::system()
        .with_raw_base(theme_catalog.base.clone())
        .with_background_sync(false);
    setup.wallpaper = fixtures::appearance::wallpaper_config(dir.path());
    setup.dialogs = fixtures::import::dialogs_config(dir.path());
    setup.hotkeys = fixtures::settings::hotkeys_config();
    setup.tray = fixtures::settings::tray_config(dir.path().to_path_buf());
    setup.autostart = fixtures::settings::autostart_config();
    setup.discord = fixtures::settings::discord_config();
    setup.obs = scd_obs::ObsConfig::system();
    let real_audio = std::env::var("SCD_PREVIEW_REAL_AUDIO").ok().as_deref() == Some("1");
    setup.silent = !real_audio;
    setup.scrobble = sc_scrobble::Endpoints {
        lastfm_api: scrobble_api.base.clone(),
        lastfm_auth_page: scrobble_api.base.clone(),
        listenbrainz_api: scrobble_api.base.clone(),
        listenbrainz_site: scrobble_api.base.clone(),
    };

    let obs_port = fixtures::settings::free_obs_port();
    let window = Arc::new(PreviewWindow::new());
    let dev_ui = std::env::var("SCD_DEV_UI").ok();
    let host = Arc::new(
        Host::start(
            setup,
            Arc::clone(&window) as Arc<dyn Window>,
            dev_ui.as_deref(),
        )
        .await
        .expect("start preview host"),
    );
    window.bind(host.app().clone());

    fixtures::chat::bind(chat_origin.clone(), host.clone());
    fixtures::voice::bind_app(host.app().clone());
    seed_live_state(&host, obs_port).await;

    println!("MAIN: {}", host.issue_url());
    println!("TRAY: {}", host.issue_tray_url());
    println!("TRAY_MENU: {}", host.issue_tray_menu_url());
    println!("PREVIEW_API: {}", api.base);

    let _ = tokio::signal::ctrl_c().await;
    drop((
        host,
        chat_origin,
        updater,
        news_server,
        theme_catalog,
        scrobble_api,
        main_api,
        api,
        dir,
    ));
}

async fn seed_live_state(host: &Host, obs_port: u16) {
    let main_url = host.issue_url();
    let (base, token) = main_url.split_once("/#t=").expect("main url token");
    let rpc = Rpc::connect(base, token).await;
    for _ in 0..40 {
        if rpc.call("auth.status", json!(null)).await["validated"] == true {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    rpc.call("themes.refresh", json!({ "manual": true })).await;
    if let Ok(theme_id) = std::env::var("SCD_PREVIEW_THEME")
        && !theme_id.trim().is_empty()
    {
        let id = theme_id.trim();
        rpc.call("themes.install", json!({ "id": id })).await;
        rpc.call("themes.activate", json!({ "id": id })).await;
    }
    if let Ok(lang) = std::env::var("SCD_PREVIEW_LANG")
        && !lang.trim().is_empty()
    {
        rpc.call("settings.patch", json!({ "language": lang.trim() }))
            .await;
    }
    if fixtures::login::logged_out() {
        return;
    }

    for playlist in [
        json!({
            "urn": "soundcloud:playlists:502",
            "title": "Late Synthwave",
            "artworkUrl": "https://i1.sndcdn.com/artworks-resonance-t200x200.png"
        }),
        json!({
            "urn": "soundcloud:playlists:501",
            "title": "Night Drive",
            "artworkUrl": "https://i1.sndcdn.com/artworks-nightcall-t200x200.png"
        }),
    ] {
        rpc.call(
            "settings.desktop_pin_playlist",
            json!({ "playlist": playlist }),
        )
        .await;
    }
    for artist in [
        json!({
            "id": "12",
            "name": "Lorn",
            "avatarUrl": "https://i1.sndcdn.com/artworks-acid-rain-t200x200.png",
            "path": "/artist/12"
        }),
        json!({
            "id": "11",
            "name": "Kavinsky",
            "avatarUrl": "https://i1.sndcdn.com/artworks-resonance-t200x200.png",
            "path": "/artist/11"
        }),
    ] {
        rpc.call("settings.desktop_pin_artist", json!({ "artist": artist }))
            .await;
    }
    for (method, args) in fixtures::star::seed_rpcs() {
        rpc.call(method, args).await;
    }
    rpc.call("link.mobile_refresh", json!(null)).await;
    rpc.call("library.open", json!({ "key": { "list": "likes" } }))
        .await;

    let tracks = fixtures::tracks();
    let first = tracks[0].clone();
    let first_urn = first["urn"].as_str().unwrap().to_owned();
    rpc.call("library.like", json!({ "urn": first_urn, "on": true }))
        .await;
    let real_audio = std::env::var("SCD_PREVIEW_REAL_AUDIO").ok().as_deref() == Some("1");
    let volume: u32 = std::env::var("SCD_PREVIEW_VOLUME")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if real_audio { 0 } else { 72 });
    rpc.call("player.set_volume", json!({ "volume": volume }))
        .await;
    if let Ok(mode) = std::env::var("SCD_PREVIEW_REPEAT")
        && !mode.trim().is_empty()
    {
        rpc.call("player.set_repeat", json!({ "mode": mode.trim() }))
            .await;
    }
    rpc.call("player.play", json!({ "track": first, "queue": tracks }))
        .await;
    let bulk = json!({ "scope": "preview", "entries": fixtures::bulk_entries() });
    rpc.call("cache.bulk_start", bulk).await;

    tokio::time::sleep(Duration::from_millis(450)).await;
    rpc.call("player.seek", json!({ "pos": 68.0 })).await;
    for (method, args) in fixtures::search::seed_rpcs() {
        rpc.call(method, args).await;
    }
    for (method, args) in fixtures::settings::seed_rpcs(obs_port) {
        rpc.call(method, args).await;
    }
    if fixtures::login::auto_update() {
        rpc.call("updater.check", json!(null)).await;
    }
    if fixtures::login::auto_outage() {
        rpc.call("api.probe", json!({ "force": true })).await;
    }
    if std::env::var("SCD_PREVIEW_NEWS").ok().as_deref() == Some("1")
        || std::env::var("SCD_PREVIEW_CHAT").is_ok()
    {
        rpc.call("news.refresh", json!({ "manual": true })).await;
    }
    fixtures::chat::seed_mode(host.app()).await;
    rpc.call("voice.patch", json!({ "enabled": true })).await;
    fixtures::voice::seed_base(host.app());
    if let Ok(mode) = std::env::var("SCD_PREVIEW_VOICE")
        && !mode.trim().is_empty()
    {
        fixtures::voice::apply_state(host.app(), mode.trim());
    }
    if let Ok(mode) = std::env::var("SCD_PREVIEW_TOGETHER") {
        let pair = match mode.trim() {
            "start" => Some(("rooms.open_list", json!(null), "start")),
            "rooms" => Some(("rooms.open_list", json!(null), "openRooms")),
            "live" => Some((
                "rooms.create",
                json!({ "public": true, "title": null }),
                "live",
            )),
            "guest" => Some(("rooms.join_open", json!({ "hostId": "200" }), "live")),
            _ => None,
        };
        if let Some((method, args, view)) = pair {
            rpc.call(method, args).await;
            rpc.call(
                "ui.together_set_open",
                json!({ "open": true, "view": view }),
            )
            .await;
        }
    }
    fixtures::queue::apply_env(host.app(), &tracks).await;
    if std::env::var("SCD_PREVIEW_CLOSE_ASK").ok().as_deref() == Some("1") {
        host.app()
            .state::<scd_tray::TrayHandle>()
            .set_close_preference(scd_tray::ClosePreference::Ask);
    }
    tokio::time::sleep(Duration::from_millis(150)).await;
}

struct Rpc {
    client: Client,
    base: String,
    cookie: String,
}

impl Rpc {
    async fn connect(base: &str, token: &str) -> Self {
        let client = Client::new();
        let res = client
            .post(format!("{base}/auth"))
            .json(&json!({ "token": token }))
            .send()
            .await
            .expect("auth request");
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let cookie = res.headers()["set-cookie"]
            .to_str()
            .expect("cookie header")
            .split(';')
            .next()
            .expect("cookie value")
            .to_owned();
        Self {
            client,
            base: base.to_owned(),
            cookie,
        }
    }

    async fn call(&self, method: &str, args: Value) -> Value {
        let res = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", &self.cookie)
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
}
