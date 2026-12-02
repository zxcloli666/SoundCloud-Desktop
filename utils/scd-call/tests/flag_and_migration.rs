use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sc_api::Api;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::{App, Config, NoPicker, PortError, Ports, Window};
use sc_auth::Auth;
use sc_net::{Net, NetConfig};
use sc_store::Store;
use scd_call::{CallConfig, CallHandle, CallStatus, SetEnabledError};
use tempfile::TempDir;
use tokio::runtime::Handle;

const DEADLINE: Duration = Duration::from_secs(30);
const FAKE_TOKEN: &str = "call-test-session-token";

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

struct Rig {
    _app: App,
    auth: Auth,
    call: CallHandle,
    _api: Server,
    premium: Arc<AtomicBool>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.call.shutdown();
    }
}

async fn boot(root: &Path, premium_flag: bool, config: CallConfig) -> Rig {
    let premium = Arc::new(AtomicBool::new(premium_flag));
    let sub_flag = Arc::clone(&premium);
    let api_server = Server::start(move |hit: &Hit| match hit.path.split('?').next() {
        Some("/me") => Reply::json(200, r#"{"id":7,"urn":"soundcloud:users:7","username":"u"}"#),
        Some("/me/subscription") => {
            let body = if sub_flag.load(Ordering::Relaxed) {
                r#"{"premium":true}"#
            } else {
                r#"{"premium":false}"#
            };
            Reply::json(200, body)
        }
        _ => Reply::json(200, "{}"),
    })
    .await;
    let status = Server::closed().await;
    let app_config = Config {
        version: "9.1.0".to_owned(),
        data_dir: root.to_path_buf(),
        cache_dir: root.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoWindow),
        opener: Arc::new(NoOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(app_config, Handle::current(), ports);
    let store = Store::new(root.join("state"), Handle::current());
    let net = Net::new(NetConfig::new(root, root.join("cache"))).unwrap();
    let api = Api::new(
        net.clone(),
        endpoints(&api_server.base, &api_server.base, &status),
    );
    sc_api::register(&mut builder, &store, &api).unwrap();
    let auth = sc_auth::register(&mut builder, &store, &api).unwrap();
    let call = scd_call::register(
        &mut builder,
        &store,
        net,
        auth.clone(),
        "dev-1".to_owned(),
        config,
    )
    .unwrap();
    let app = builder.build();
    Rig {
        _app: app,
        auth,
        call,
        _api: api_server,
        premium,
    }
}

struct NoOpener;

impl sc_app::Opener for NoOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

async fn eventually(what: &str, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while start.elapsed() < DEADLINE {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{what} never happened");
}

#[tokio::test]
async fn fresh_dir_defaults_to_enabled() {
    let dir = TempDir::new().unwrap();
    let rig = boot(dir.path(), false, CallConfig::disabled()).await;
    let state = rig.call.state();
    assert!(state.enabled);
    assert!(state.available);
    assert_eq!(state.device_id, "dev-1");
    assert_eq!(state.status, CallStatus::Disabled);
    assert_eq!(rig.call.state_label(), "starting");
}

#[tokio::test]
async fn legacy_call_enabled_imported_once_and_left_untouched() {
    let dir = TempDir::new().unwrap();
    let legacy = dir.path().join("call_enabled.json");
    let raw = br#"{"enabled":false}"#;
    fs::write(&legacy, raw).unwrap();

    let rig = boot(dir.path(), false, CallConfig::disabled()).await;
    assert!(!rig.call.state().enabled);
    assert_eq!(rig.call.state_label(), "off");
    rig.call.flush().await.unwrap();
    drop(rig);

    assert_eq!(fs::read(&legacy).unwrap(), raw);
    assert!(dir.path().join("state/call.json").exists());

    fs::write(&legacy, br#"{"enabled":true}"#).unwrap();
    let reopened = boot(dir.path(), false, CallConfig::disabled()).await;
    assert!(!reopened.call.state().enabled);
    drop(reopened);

    fs::remove_file(&legacy).unwrap();
    let after_delete = boot(dir.path(), false, CallConfig::disabled()).await;
    assert!(!after_delete.call.state().enabled);
}

#[tokio::test]
async fn corrupt_legacy_flag_defaults_to_enabled() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("call_enabled.json"), b"not json").unwrap();
    let rig = boot(dir.path(), false, CallConfig::disabled()).await;
    assert!(rig.call.state().enabled);
}

#[tokio::test]
async fn star_gate_guards_disable_and_saved_false_is_honored_without_star() {
    let dir = TempDir::new().unwrap();
    let rig = boot(dir.path(), false, CallConfig::disabled()).await;
    rig.auth.set_session(FAKE_TOKEN).await.unwrap();
    assert!(!rig.auth.refresh_premium().await);

    let denied = rig.call.set_enabled(false).await;
    assert_eq!(denied, Err(SetEnabledError::StarRequired));
    assert!(rig.call.state().enabled);

    rig.premium.store(true, Ordering::Relaxed);
    assert!(rig.auth.refresh_premium().await);

    let off = rig.call.set_enabled(false).await.unwrap();
    assert!(!off.enabled);
    assert_eq!(off.status, CallStatus::Disabled);
    assert_eq!(rig.call.state_label(), "off");
    drop(rig);

    let reopened = boot(dir.path(), false, CallConfig::disabled()).await;
    assert!(!reopened.auth.refresh_premium().await);
    assert!(!reopened.call.state().enabled);

    let on = reopened.call.set_enabled(true).await.unwrap();
    assert!(on.enabled);
    assert_eq!(
        reopened.call.set_enabled(false).await,
        Err(SetEnabledError::StarRequired)
    );
    assert!(reopened.call.state().enabled);
}

#[tokio::test]
async fn autostart_with_mock_client_marks_unavailable_cleanly() {
    let dir = TempDir::new().unwrap();
    let rig = boot(dir.path(), false, CallConfig::system()).await;
    eventually(
        "mock client reports unavailable without failed loop",
        || {
            let state = rig.call.state();
            !state.available && state.status == CallStatus::Disabled
        },
    )
    .await;
    assert!(rig.call.state().enabled);
}
