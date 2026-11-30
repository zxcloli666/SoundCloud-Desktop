mod common;

use serde_json::{Value, json};

use common::{FAKE_TOKEN, eventually, legacy_files, next_slice, slice, subscribe};

#[tokio::test]
async fn url_logs_in_and_calls_app_info() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let info = fixture.rpc(&cookie, "app.info", Value::Null).await;
    assert_eq!(info["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(info["os"], std::env::consts::OS);
    assert!(!fixture.dir.path().join("health_identity.json").exists());
}

#[tokio::test]
async fn legacy_settings_load_and_patches_reach_the_socket() {
    let fixture = common::start_with(legacy_files).await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;

    let snapshot = subscribe(&mut socket, &[sc_settings::SLICE_KEY]).await;
    let core = slice(&snapshot, sc_settings::SLICE_KEY);
    assert_eq!(core["language"], "ru");
    assert_eq!(core["crossfadeSec"], 4);

    let patched = fixture
        .rpc(&cookie, "settings.patch", json!({ "crossfadeSec": 6 }))
        .await;
    assert_eq!(patched["crossfadeSec"], 6);
    assert_eq!(patched["language"], "ru");
    let pushed = next_slice(&mut socket, sc_settings::SLICE_KEY).await;
    assert_eq!(pushed, patched);

    let desktop = fixture
        .rpc(&cookie, "settings.desktop_patch", json!({ "uiScale": 120 }))
        .await;
    assert_eq!(desktop["uiScale"], 120);
    assert_eq!(desktop["accentColor"], "#112233");

    let state = fixture.dir.path().join("state");
    eventually("settings docs on disk", async || {
        state.join("settings.json").exists() && state.join("desktop-settings.json").exists()
    })
    .await;
}

#[tokio::test]
async fn session_hosts_netcheck_and_scrobble_answer() {
    let fixture = common::start_with(legacy_files).await;
    let cookie = fixture.login().await;

    let status = fixture.rpc(&cookie, "auth.status", Value::Null).await;
    assert_eq!(status["loggedIn"], true);
    eventually("the imported session reads the user", async || {
        let status = fixture.rpc(&cookie, "auth.status", Value::Null).await;
        status["user"]["username"] == "fixture"
    })
    .await;
    let me = fixture.api.hits().into_iter().find(|hit| hit.path == "/me");
    let session = me
        .expect("/me was asked")
        .header("x-session-id")
        .map(str::to_owned);
    assert_eq!(session.as_deref(), Some(FAKE_TOKEN));

    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[sc_api::HOSTS_KEY]).await;
    assert!(slice(&snapshot, sc_api::HOSTS_KEY)["main"].is_string());
    assert!(fixture.api.count("/health") > 0);

    let last = fixture.rpc(&cookie, "netcheck.last", Value::Null).await;
    assert_eq!(last, Value::Null);

    let scrobble = fixture.rpc(&cookie, "scrobble.status", Value::Null).await;
    assert_eq!(scrobble["listenbrainz"]["available"], true);
    assert_eq!(scrobble["listenbrainz"]["profile"]["name"], "fixture");
    assert_eq!(scrobble["listenbrainz"]["pending"], 0);
    assert_eq!(scrobble["lastfmAuth"]["phase"], "idle");
    assert_eq!(scrobble["lastError"], Value::Null);
}

#[tokio::test]
async fn autostart_rpc_and_slice_round_trip() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;

    let snapshot = subscribe(&mut socket, &[scd_autostart::SLICE_KEY]).await;
    let initial = slice(&snapshot, scd_autostart::SLICE_KEY);
    assert_eq!(initial["enabled"], false);
    assert_eq!(initial["startMinimized"], false);
    assert_eq!(initial["trayAvailable"], false);

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let enabled = fixture
            .rpc(
                &cookie,
                "autostart.set_enabled",
                json!({ "enabled": true, "reason": "Start at login" }),
            )
            .await;
        assert_eq!(enabled["enabled"], true);
        let pushed = next_slice(&mut socket, scd_autostart::SLICE_KEY).await;
        assert_eq!(pushed, enabled);

        let fetched = fixture.rpc(&cookie, "autostart.get", Value::Null).await;
        assert_eq!(fetched, enabled);
    }
}

#[tokio::test]
async fn old_files_are_only_read() {
    let fixture = common::start_with(legacy_files).await;
    let before = old_files(fixture.dir.path());
    let cookie = fixture.login().await;
    fixture
        .rpc(&cookie, "settings.patch", json!({ "language": "fr" }))
        .await;
    fixture
        .rpc(&cookie, "settings.desktop_patch", json!({ "uiScale": 90 }))
        .await;
    fixture.rpc(&cookie, "auth.logout", Value::Null).await;
    let state = fixture.dir.path().join("state");
    eventually("the new docs are written", async || {
        state.join("auth.json").exists() && state.join("settings.json").exists()
    })
    .await;
    assert_eq!(old_files(fixture.dir.path()), before);
}

#[tokio::test]
async fn second_instance_forwards_link_over_host_socket_and_requests_focus() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let mut focus = fixture.host.focus_requests();

    let snapshot = subscribe(
        &mut socket,
        &[scd_instance::SLICE_KEY, scd_instance::LINK_EVENT],
    )
    .await;
    assert_eq!(slice(&snapshot, scd_instance::SLICE_KEY)["safeMode"], false);

    let data_dir = fixture.dir.path().to_path_buf();
    let args = vec!["app".into(), "sc://auth?code=hostc&state=hosts".into()];
    let handed = tokio::task::spawn_blocking(move || scd_instance::acquire(&data_dir, &args))
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(handed, scd_instance::Acquire::Secondary));

    let mut saw_link = false;
    while !saw_link {
        let msg = common::next(&mut socket).await;
        if msg["type"] == "event" && msg["name"] == scd_instance::LINK_EVENT {
            assert_eq!(
                msg["payload"],
                json!({ "kind": "auth", "code": "hostc", "state": "hosts" })
            );
            saw_link = true;
        }
    }
    focus.try_recv().unwrap();

    let pending = fixture
        .rpc(&cookie, "instance.take_pending", Value::Null)
        .await;
    assert_eq!(
        pending,
        json!({ "kind": "auth", "code": "hostc", "state": "hosts" })
    );
}

#[tokio::test]
async fn opener_offer_slice_and_root_checks_work_over_host() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;

    let snapshot = subscribe(&mut socket, &[scd_opener::SLICE_KEY]).await;
    assert_eq!(
        slice(&snapshot, scd_opener::SLICE_KEY),
        &json!({ "url": null })
    );

    let opener = fixture.host.opener();
    let policy = fixture.host.navigation_policy();
    assert!(opener.handle_navigation(&policy, &format!("{}/home", fixture.base)));
    assert!(!opener.handle_navigation(&policy, "https://example.com/out"));
    let offered = next_slice(&mut socket, scd_opener::SLICE_KEY).await;
    assert_eq!(offered, json!({ "url": "https://example.com/out" }));

    fixture
        .rpc(&cookie, "opener.answer", json!({ "open": true }))
        .await;
    let cleared = next_slice(&mut socket, scd_opener::SLICE_KEY).await;
    assert_eq!(cleared, json!({ "url": null }));
    assert_eq!(
        *fixture.opened.lock().unwrap(),
        vec![scd_opener::OpenAction::OpenUrl(
            "https://example.com/out".to_owned()
        )]
    );

    let log_dir = fixture.dir.path().join("logs");
    std::fs::create_dir_all(&log_dir).unwrap();
    let log_file = log_dir.join("desktop.log");
    std::fs::write(&log_file, "ok").unwrap();
    fixture
        .rpc(
            &cookie,
            "opener.reveal",
            json!({ "path": log_file.to_string_lossy() }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "opener.open_dir",
            json!({ "path": log_dir.to_string_lossy() }),
        )
        .await;
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        fixture
            .rpc(
                &cookie,
                "opener.open_settings",
                json!({ "page": "microphone" }),
            )
            .await;
        assert_eq!(fixture.opened.lock().unwrap().len(), 4);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    assert_eq!(fixture.opened.lock().unwrap().len(), 3);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn headless_host_rejects_dialogs_without_hanging() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let response = fixture
        .client
        .post(format!("{}/rpc/dialogs.pick", fixture.base))
        .header("cookie", cookie)
        .json(&json!({ "purpose": "exportFolder" }))
        .send()
        .await
        .unwrap();
    assert!(!response.status().is_success());
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["code"], scd_dialogs::UNAVAILABLE);
}

fn old_files(dir: &std::path::Path) -> Vec<Vec<u8>> {
    ["sc-settings.json", "sc-auth.json", "scrobble_accounts.json"]
        .into_iter()
        .map(|name| std::fs::read(dir.join(name)).unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pinned_playlists_follow_library_renames_and_deletes() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let kept = "soundcloud:playlists:1";
    let gone = "soundcloud:playlists:2";
    for urn in [gone, kept] {
        let playlist = json!({ "urn": urn, "title": "old", "artworkUrl": null });
        fixture
            .rpc(
                &cookie,
                "settings.desktop_pin_playlist",
                json!({ "playlist": playlist }),
            )
            .await;
    }
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["settings.desktop"]).await;
    let mut pins = slice(&snapshot, "settings.desktop")["pinnedPlaylists"].clone();
    assert_eq!(pins.as_array().map(Vec::len), Some(2));

    fixture
        .rpc(
            &cookie,
            "library.playlist_details",
            json!({ "playlist": kept, "title": "new" }),
        )
        .await;
    fixture
        .rpc(&cookie, "library.playlist_delete", json!({ "urn": gone }))
        .await;
    let want = json!([{ "urn": kept, "title": "new", "artworkUrl": null }]);
    while pins != want {
        pins = next_slice(&mut socket, "settings.desktop").await["pinnedPlaylists"].clone();
    }
}

#[tokio::test]
async fn keychain_slice_and_wallhaven_secret_round_trip_over_host() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[scd_keychain::SLICE_KEY, "settings.desktop"]).await;
    assert_eq!(
        slice(&snapshot, scd_keychain::SLICE_KEY),
        &json!({ "storage": "os", "denied": false })
    );
    assert_eq!(
        slice(&snapshot, "settings.desktop")["wallhavenApiKeySet"],
        false
    );

    let patched = fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "wallhavenApiKey": "host-wh-secret" }),
        )
        .await;
    assert_eq!(patched["wallhavenApiKeySet"], true);
    assert!(patched.get("wallhavenApiKey").is_none());
    let pushed = next_slice(&mut socket, "settings.desktop").await;
    assert_eq!(pushed["wallhavenApiKeySet"], true);
    assert!(pushed.get("wallhavenApiKey").is_none());
    assert_eq!(
        fixture
            .host
            .keychain()
            .get_secret(scd_settings::WALLHAVEN_API_KEY)
            .unwrap()
            .unwrap()
            .as_slice(),
        b"host-wh-secret"
    );

    let retried = fixture.rpc(&cookie, "keychain.retry", Value::Null).await;
    assert_eq!(retried, json!({ "storage": "os", "denied": false }));
}
