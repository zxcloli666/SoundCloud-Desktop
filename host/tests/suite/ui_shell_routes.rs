use crate::common;

use std::collections::HashSet;
use std::net::Ipv4Addr;
use std::sync::Arc;

use common::eventually;
use reqwest::{Client, StatusCode};
use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct NoWindow;

impl Window for NoWindow {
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

async fn start_html_shell() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let html = b"<!doctype html><html lang=\"en\"><head></head><body></body></html>";
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf).await;
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    html.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(html).await;
            });
        }
    });
    (format!("http://127.0.0.1:{port}"), task)
}

async fn start_host(
    fill: impl FnOnce(&std::path::Path),
) -> (
    tempfile::TempDir,
    Server,
    Host,
    String,
    Client,
    String,
    tokio::task::JoinHandle<()>,
) {
    let dir = tempfile::tempdir().unwrap();
    fill(dir.path());
    let api = Server::start(common::answer).await;
    let status = Server::closed().await;
    let (ui_url, ui_task) = start_html_shell().await;
    let mut setup = Setup::in_dir(dir.path());
    setup.api = endpoints(&api.base, &api.base, &status);
    setup.bases = common::bases(&api.base);
    setup.images_upstream = status.clone();
    setup.news.raw_base = status.clone();
    setup.pay.base = status.clone();
    setup.silent = true;
    setup.scrobble = sc_scrobble::Endpoints {
        lastfm_api: status.clone(),
        lastfm_auth_page: status.clone(),
        listenbrainz_api: status.clone(),
        listenbrainz_site: status,
    };
    let host = Host::start(setup, Arc::new(NoWindow), Some(&ui_url))
        .await
        .unwrap();
    let url = host.issue_url();
    let (base, token) = url.split_once("/#t=").unwrap();
    let client = Client::new();
    let login = client
        .post(format!("{base}/auth"))
        .json(&json!({ "token": token }))
        .send()
        .await
        .unwrap();
    assert_eq!(login.status(), StatusCode::NO_CONTENT);
    let cookie = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (dir, api, host, base.to_owned(), client, cookie, ui_task)
}

async fn rpc(client: &Client, base: &str, cookie: &str, method: &str, args: Value) -> Value {
    let response = client
        .post(format!("{base}/rpc/{method}"))
        .header("cookie", cookie)
        .json(&args)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{method}");
    response.json().await.unwrap()
}

async fn boot_keys(client: &Client, base: &str, cookie: &str, path: &str) -> HashSet<String> {
    let response = client
        .get(format!("{base}{path}"))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    let body = response.text().await.unwrap();
    let marker = "<script id=\"scd-boot\" type=\"application/json\">";
    let start = body
        .find(marker)
        .unwrap_or_else(|| panic!("no boot script in {path}"));
    let rest = &body[start + marker.len()..];
    let end = rest.find("</script>").unwrap();
    let raw = rest[..end]
        .replace("\\u003c", "<")
        .replace("\\u003e", ">")
        .replace("\\u0026", "&");
    let snap: Value = serde_json::from_str(&raw).unwrap();
    snap["slices"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["key"].as_str().map(ToOwned::to_owned))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn offline_only_shell_gates_boot_routes_to_offline_and_settings() {
    let (_dir, _api, host, base, client, cookie, ui_task) = start_host(|_| {}).await;

    eventually("auth session starts signed out", || {
        let store = host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|s| s.value["logged_in"] == false)
        }
    })
    .await;

    rpc(
        &client,
        &base,
        &cookie,
        "api.set_offline_bypass",
        json!({ "enabled": true }),
    )
    .await;
    eventually("offline bypass active", || {
        let store = host.app().store().clone();
        async move {
            store
                .get(sc_api::HOSTS_KEY)
                .is_some_and(|s| s.value["offline_bypass"] == true)
        }
    })
    .await;

    for blocked in ["/", "/home", "/search", "/library", "/unknown-route"] {
        let keys = boot_keys(&client, &base, &cookie, blocked).await;
        assert!(keys.contains("ui.offline_head"), "{blocked}: {keys:?}");
        assert!(keys.contains("ui.offline_list"), "{blocked}: {keys:?}");
        assert!(!keys.contains("ui.home_wave"), "{blocked}: {keys:?}");
        assert!(!keys.contains("ui.search_header"), "{blocked}: {keys:?}");
    }

    let offline_keys = boot_keys(&client, &base, &cookie, "/offline/cached").await;
    assert!(offline_keys.contains("ui.offline_head"));
    assert!(offline_keys.contains("ui.offline_list"));

    let settings_keys = boot_keys(&client, &base, &cookie, "/settings").await;
    assert!(settings_keys.contains("ui.settings_search"));
    assert!(settings_keys.contains("ui.settings_storage"));
    assert!(!settings_keys.contains("ui.offline_head"));
    ui_task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn index_route_boot_resolves_startup_page_setting() {
    let (_dir, _api, host, base, client, cookie, ui_task) = start_host(common::legacy_files).await;

    eventually("auth validated", || {
        let store = host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|s| s.value["logged_in"] == true)
        }
    })
    .await;

    let cases = [
        ("home", "ui.home_wave", "ui.search_header"),
        ("search", "ui.search_header", "ui.home_wave"),
        ("library", "ui.library_hub", "ui.home_wave"),
        ("settings", "ui.settings_search", "ui.home_wave"),
    ];

    for (page, expected_key, absent_key) in cases {
        rpc(
            &client,
            &base,
            &cookie,
            "settings.desktop_patch",
            json!({ "startup_page": page }),
        )
        .await;
        eventually("startupPage applied", || {
            let store = host.app().store().clone();
            async move {
                store
                    .get(scd_settings::SLICE_KEY)
                    .is_some_and(|s| s.value["startup_page"] == page)
            }
        })
        .await;

        let keys = boot_keys(&client, &base, &cookie, "/").await;
        assert!(
            keys.contains(expected_key),
            "startupPage={page} missing {expected_key}: {keys:?}"
        );
        assert!(
            !keys.contains(absent_key),
            "startupPage={page} had {absent_key}: {keys:?}"
        );
    }
    ui_task.abort();
}
