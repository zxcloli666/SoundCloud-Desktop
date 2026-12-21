use crate::common;

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{slice, subscribe};
use futures_util::StreamExt;
use reqwest::{Client, StatusCode};
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::{PortError, Window};
use sc_net::Net;
use sc_netcheck::model::TargetId;
use sc_netcheck::targets;
use scd_host::{Host, Setup};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

const DEADLINE: Duration = Duration::from_secs(30);
const OLD_DEVICE: &str = "old-dev-9";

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

struct CallRig {
    host: Host,
    _api: Server,
    base: String,
    client: Client,
}

impl CallRig {
    async fn start(root: &Path, premium: bool) -> Self {
        let api = Server::start(move |hit: &Hit| match hit.path.split('?').next() {
            Some("/me") => Reply::json(200, common::USER),
            Some("/me/subscription") if premium => Reply::json(200, r#"{"premium":true}"#),
            Some("/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
            _ => Reply::json(200, "{}"),
        })
        .await;
        let status = Server::closed().await;
        let mut setup = Setup::in_dir(root);
        setup.api = endpoints(&api.base, &api.base, &status);
        setup.bases = common::bases(&api.base);
        setup.images_upstream = status.clone();
        setup.pay.base = status.clone();
        setup.silent = true;
        setup.scrobble = sc_scrobble::Endpoints {
            lastfm_api: status.clone(),
            lastfm_auth_page: status.clone(),
            listenbrainz_api: status.clone(),
            listenbrainz_site: status,
        };
        let host = Host::start(setup, Arc::new(NoWindow), None).await.unwrap();
        let url = host.issue_url();
        let base = url.split_once("/#t=").unwrap().0.to_owned();
        Self {
            host,
            _api: api,
            base,
            client: Client::new(),
        }
    }

    async fn login(&self) -> String {
        let url = self.host.issue_url();
        let token = url.split_once("/#t=").unwrap().1;
        let login = self
            .client
            .post(format!("{}/auth", self.base))
            .json(&json!({ "token": token }))
            .send()
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::NO_CONTENT);
        let cookie = login.headers()["set-cookie"].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }

    async fn rpc(&self, cookie: &str, method: &str, args: Value) -> (StatusCode, Value) {
        let response = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", cookie)
            .json(&args)
            .send()
            .await
            .unwrap();
        let status = response.status();
        let body = response.json().await.unwrap();
        (status, body)
    }

    async fn rpc_ok(&self, cookie: &str, method: &str, args: Value) -> Value {
        let (status, body) = self.rpc(cookie, method, args).await;
        assert_eq!(status, StatusCode::OK, "{method}: {body}");
        body
    }

    async fn socket(&self, cookie: &str) -> common::Socket {
        let url = self.base.replacen("http://", "ws://", 1);
        let mut request = format!("{url}/ws").into_client_request().unwrap();
        request
            .headers_mut()
            .insert("cookie", cookie.parse().unwrap());
        tokio_tungstenite::connect_async(request).await.unwrap().0
    }
}

fn with_runtime(run: impl FnOnce(&Path, &tokio::runtime::Runtime)) {
    let dir = TempDir::new().unwrap();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    run(dir.path(), &rt);
    rt.shutdown_timeout(DEADLINE);
    drop(dir);
}

async fn next_ws(socket: &mut common::Socket) -> Value {
    let message = tokio::time::timeout(DEADLINE, socket.next())
        .await
        .expect("no push message before deadline")
        .unwrap()
        .unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

async fn wait_slice(
    socket: &mut common::Socket,
    key: &str,
    mut pred: impl FnMut(&Value) -> bool,
) -> Value {
    let start = Instant::now();
    loop {
        assert!(start.elapsed() < DEADLINE, "timed out waiting for {key}");
        let message = next_ws(socket).await;
        if message["type"] == "slice" && message["key"] == key && pred(&message["value"]) {
            return message["value"].clone();
        }
    }
}

#[test]
fn legacy_profile_shares_device_id_migrates_flag_and_enforces_star() {
    with_runtime(|root, rt| {
        common::legacy_files(root);
        fs::write(
            root.join("call_device.json"),
            json!({ "device_id": OLD_DEVICE }).to_string(),
        )
        .unwrap();
        fs::write(
            root.join("call_enabled.json"),
            json!({ "enabled": false }).to_string(),
        )
        .unwrap();

        rt.block_on(async {
            let rig = CallRig::start(root, false).await;
            let cookie = rig.login().await;
            let mut socket = rig.socket(&cookie).await;
            let snapshot = subscribe(&mut socket, &[scd_call::SLICE_KEY]).await;
            let initial = slice(&snapshot, scd_call::SLICE_KEY);
            assert_eq!(initial["enabled"], false);
            assert_eq!(initial["available"], true);
            assert_eq!(initial["device_id"], OLD_DEVICE);
            assert_eq!(initial["status"], json!({ "kind": "disabled" }));

            let device_id = rig.rpc_ok(&cookie, "call.device_id", json!(null)).await;
            assert_eq!(device_id, OLD_DEVICE);
            assert_eq!(
                rig.host.app().state::<sc_pay::Pay>().client().device_id(),
                Some(OLD_DEVICE)
            );
            assert_eq!(rig.rpc_ok(&cookie, "call.get", json!(null)).await, *initial);

            let enabled = rig
                .rpc_ok(&cookie, "call.set_enabled", json!({ "enabled": true }))
                .await;
            assert_eq!(enabled["enabled"], true);

            let settled = wait_slice(&mut socket, scd_call::SLICE_KEY, |value| {
                value["enabled"] == true && value["available"] == false
            })
            .await;
            assert_eq!(settled["status"], json!({ "kind": "disabled" }));

            let stored: Value =
                serde_json::from_slice(&fs::read(root.join("state/call.json")).unwrap()).unwrap();
            assert_eq!(stored["version"], 1);
            assert_eq!(stored["value"]["enabled"], true);

            let (status, error) = rig
                .rpc(&cookie, "call.set_enabled", json!({ "enabled": false }))
                .await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(error["code"], scd_call::STAR_REQUIRED);
            assert_eq!(
                rig.rpc_ok(&cookie, "call.get", json!(null)).await["enabled"],
                true
            );
        });
    });
}

#[test]
fn star_user_toggles_call_and_netcheck_state_label_tracks_it() {
    with_runtime(|root, rt| {
        common::legacy_files(root);

        rt.block_on(async {
            let rig = CallRig::start(root, true).await;
            let cookie = rig.login().await;
            let refreshed = rig
                .rpc_ok(&cookie, "auth.refresh_premium", json!(null))
                .await;
            assert_eq!(refreshed, true);

            let net = rig.host.app().state::<Net>().clone();
            net.edge()
                .set_pool(vec!["eu1".to_owned()], vec![("call-1".to_owned(), 1.0)]);

            assert_eq!(rig.host.call().state_label(), "starting");
            let enabled_targets =
                targets::targets(net.edge(), rig.host.call().state_label() != "off");
            assert!(
                enabled_targets
                    .iter()
                    .any(|target| target.id == TargetId::Call
                        && target.host == "call-1.scnative.dev")
            );

            let mut socket = rig.socket(&cookie).await;
            let _ = subscribe(&mut socket, &[scd_call::SLICE_KEY]).await;

            let disabled = rig
                .rpc_ok(&cookie, "call.set_enabled", json!({ "enabled": false }))
                .await;
            assert_eq!(disabled["enabled"], false);
            assert_eq!(disabled["status"], json!({ "kind": "disabled" }));

            let pushed = wait_slice(&mut socket, scd_call::SLICE_KEY, |value| {
                value["enabled"] == false
            })
            .await;
            assert_eq!(pushed["status"], json!({ "kind": "disabled" }));

            assert_eq!(rig.host.call().state_label(), "off");
            let disabled_targets =
                targets::targets(net.edge(), rig.host.call().state_label() != "off");
            assert!(
                disabled_targets
                    .iter()
                    .all(|target| target.id != TargetId::Call)
            );
        });
    });
}
