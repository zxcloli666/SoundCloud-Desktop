use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use ed25519_dalek::SigningKey;
use sc_app::{App, Config as AppConfig, NoPicker, Opener, PortError, Ports, Window};
use serde_json::json;
use tempfile::tempdir;

use super::*;
use crate::backend::{
    AckRequest, AckResponse, BackendError, ClaimItem, ClaimRequest, ClaimResponse, ClientAuth,
};
use crate::bundle::{CONTRACT, SERIAL_FLOOR};
use crate::guard::{FetchRequest, FetchResponse};
use crate::rules::{CloseRules, WindowEvent, WindowOpenOptions};
use crate::window::WindowError;

const LIKE_LUA: &str = include_str!("../examples/like_sync.lua");

struct DummyWindow;

impl Window for DummyWindow {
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
    fn set_fullscreen(&self, _fullscreen: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct DummyOpener;

impl Opener for DummyOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _path: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

struct MockBackend {
    bundle: Mutex<Option<Bundle>>,
    claims: Mutex<VecDeque<ClaimResponse>>,
    acks: Mutex<Vec<AckRequest>>,
}

#[async_trait]
impl BackendPort for MockBackend {
    async fn fetch_bundle(
        &self,
        _contract: i64,
        _app_version: &str,
    ) -> Result<Option<Bundle>, BackendError> {
        Ok(self.bundle.lock().unwrap().clone())
    }

    async fn claim(&self, _req: ClaimRequest) -> Result<ClaimResponse, BackendError> {
        Ok(self
            .claims
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(ClaimResponse {
                lease_id: None,
                items: Vec::new(),
                auth: None,
                retry_after_sec: None,
            }))
    }

    async fn ack(&self, req: AckRequest) -> Result<AckResponse, BackendError> {
        let accepted = req.results.len() as u32;
        self.acks.lock().unwrap().push(req);
        Ok(AckResponse { accepted })
    }
}

struct MockWebView;

#[async_trait]
impl WebViewPort for MockWebView {
    async fn open(
        &self,
        _opts: WindowOpenOptions,
        _allowed_hosts: Vec<String>,
        _page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        Ok(())
    }

    async fn navigate(
        &self,
        _url: String,
        _close_on: Option<CloseRules>,
    ) -> Result<(), WindowError> {
        Ok(())
    }

    async fn wait_event(
        &self,
        _close_on: Option<CloseRules>,
        _timeout_ms: u64,
    ) -> Result<WindowEvent, WindowError> {
        Ok(WindowEvent::new("page_loaded", None))
    }

    async fn fetch(&self, _req: FetchRequest) -> Result<FetchResponse, WindowError> {
        Ok(FetchResponse {
            status: 201,
            headers: Vec::new(),
            body: "{}".to_owned(),
            error: None,
        })
    }

    async fn manual_done(&self) -> Result<(), WindowError> {
        Ok(())
    }

    async fn close(&self) -> Result<(), WindowError> {
        Ok(())
    }
}

fn signed_bundle(key: &SigningKey, serial: i64) -> Bundle {
    let mut b = Bundle {
        contract: CONTRACT,
        serial,
        not_after: unix_now() + 3600,
        kid: "k1".to_owned(),
        min_app_version: Some("9.1.0".to_owned()),
        allowed_hosts: vec!["api-mobile.soundcloud.com".to_owned()],
        page_hosts: vec![
            "api-mobile.soundcloud.com".to_owned(),
            "captcha-delivery.com".to_owned(),
        ],
        script: LIKE_LUA.to_owned(),
        sig: String::new(),
    };
    b.sign(key);
    b
}

#[tokio::test]
async fn controller_prompts_respects_dismiss_and_completes_on_start() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[9u8; 32]);
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = signed_bundle(&key, SERIAL_FLOOR + 5);

    let backend = Arc::new(MockBackend {
        bundle: Mutex::new(Some(bundle)),
        claims: Mutex::new(VecDeque::from([ClaimResponse {
            lease_id: Some("l-1".to_owned()),
            items: vec![ClaimItem {
                id: "i-1".to_owned(),
                generation: 2,
                action_type: "like_track".to_owned(),
                target_urn: "soundcloud:tracks:77".to_owned(),
                payload: json!({}),
            }],
            auth: Some(ClientAuth {
                access_token: "tok".to_owned(),
                device_id: "dev".to_owned(),
                client_id: "cid".to_owned(),
                app_version: "380040".to_owned(),
            }),
            retry_after_sec: None,
        }])),
        acks: Mutex::new(Vec::new()),
    });

    let mut builder = App::builder(
        AppConfig {
            version: "9.1.0".to_owned(),
            data_dir: dir.path().to_path_buf(),
            cache_dir: dir.path().to_path_buf(),
        },
        tokio::runtime::Handle::current(),
        Ports {
            window: Arc::new(DummyWindow),
            opener: Arc::new(DummyOpener),
            picker: Arc::new(NoPicker),
        },
    );
    let controller = register(
        &mut builder,
        Config {
            app_version: "9.1.0".to_owned(),
            locale: "ru".to_owned(),
            keys,
            serial_store: SerialStore::new(dir.path().join("mobile-sync-serial.json")),
            limits: Limits::default(),
            on_finish: None,
        },
        backend.clone(),
        Arc::new(MockWebView),
    );
    let _app = builder.build();

    let snap = SyncSnapshot {
        mobile_linked: true,
        pending_total: 1,
        pending_by_action: json!({ "like_track": 1 }),
        last_run_at: None,
    };
    let prompted = controller.evaluate_snapshot(snap.clone()).await;
    assert_eq!(prompted.phase, Phase::NeedsConsent);
    assert!(prompted.can_start);
    assert_eq!(prompted.pending, 1);

    let dismissed = controller.dismiss().await;
    assert_eq!(dismissed.phase, Phase::Idle);
    assert!(dismissed.can_start);
    assert_eq!(dismissed.pending, 1);

    let suppressed = controller.evaluate_snapshot(snap).await;
    assert_eq!(suppressed.phase, Phase::Idle);
    assert!(suppressed.can_start);

    let started = controller.start().await.unwrap();
    assert_eq!(started.phase, Phase::Syncing);
    assert!(!started.can_start);

    for _ in 0..40 {
        if controller.current().phase == Phase::Done {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let done = controller.current();
    assert_eq!(done.phase, Phase::Done);
    assert_eq!(done.synced, 1);
    assert_eq!(done.failed, 0);
    assert_eq!(backend.acks.lock().unwrap().len(), 1);
    assert_eq!(
        SerialStore::new(dir.path().join("mobile-sync-serial.json")).highest_serial(),
        SERIAL_FLOOR + 5
    );
}
