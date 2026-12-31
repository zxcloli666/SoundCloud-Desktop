use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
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

struct MockWebView {
    opened: Mutex<Vec<WindowOpenOptions>>,
    fetches: Mutex<Vec<FetchRequest>>,
    responses: Mutex<VecDeque<FetchResponse>>,
    events: Mutex<VecDeque<WindowEvent>>,
}

impl MockWebView {
    fn new(responses: Vec<FetchResponse>, events: Vec<WindowEvent>) -> Self {
        Self {
            opened: Mutex::new(Vec::new()),
            fetches: Mutex::new(Vec::new()),
            responses: Mutex::new(VecDeque::from(responses)),
            events: Mutex::new(VecDeque::from(events)),
        }
    }
}

#[async_trait]
impl WebViewPort for MockWebView {
    async fn open(
        &self,
        opts: WindowOpenOptions,
        _allowed_hosts: Vec<String>,
        _page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        self.opened.lock().unwrap().push(opts);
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
        Ok(self
            .events
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| WindowEvent::new("page_loaded", None)))
    }

    async fn fetch(&self, req: FetchRequest) -> Result<FetchResponse, WindowError> {
        self.fetches.lock().unwrap().push(req);
        Ok(self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| FetchResponse {
                status: 201,
                headers: Vec::new(),
                body: "{}".to_owned(),
                error: None,
            }))
    }

    async fn manual_done(&self) -> Result<(), WindowError> {
        Ok(())
    }

    async fn close(&self) -> Result<(), WindowError> {
        Ok(())
    }
}

fn signed_bundle_with_script(key: &SigningKey, serial: i64, script: &str) -> Bundle {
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
        script: script.to_owned(),
        sig: String::new(),
    };
    b.sign(key);
    b
}

fn signed_bundle(key: &SigningKey, serial: i64) -> Bundle {
    signed_bundle_with_script(key, serial, LIKE_LUA)
}

fn like_claim(lease_id: &str, item_id: &str, track_id: u64) -> ClaimResponse {
    ClaimResponse {
        lease_id: Some(lease_id.to_owned()),
        items: vec![ClaimItem {
            id: item_id.to_owned(),
            generation: 2,
            action_type: "like_track".to_owned(),
            target_urn: format!("soundcloud:tracks:{track_id}"),
            payload: json!({}),
        }],
        auth: Some(ClientAuth {
            access_token: "tok".to_owned(),
            device_id: "dev".to_owned(),
            client_id: "cid".to_owned(),
            app_version: "380040".to_owned(),
        }),
        retry_after_sec: None,
    }
}

fn make_controller(
    dir: &Path,
    keys: Keys,
    backend: Arc<MockBackend>,
    webview: Arc<MockWebView>,
) -> (App, Controller, Arc<AtomicUsize>) {
    let finished = Arc::new(AtomicUsize::new(0));
    let on_finish_count = Arc::clone(&finished);
    let mut builder = App::builder(
        AppConfig {
            version: "9.1.0".to_owned(),
            data_dir: dir.to_path_buf(),
            cache_dir: dir.to_path_buf(),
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
            serial_store: SerialStore::new(dir.join("mobile-sync-serial.json")),
            limits: Limits::default(),
            on_finish: Some(Arc::new(move || {
                on_finish_count.fetch_add(1, Ordering::SeqCst);
            })),
        },
        backend,
        webview,
    );
    let app = builder.build();
    (app, controller, finished)
}

async fn wait_for<F>(what: &str, mut predicate: F)
where
    F: FnMut() -> bool,
{
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while !predicate() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn controller_auto_syncs_silently_without_prompt_when_no_challenge() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[9u8; 32]);
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = signed_bundle(&key, SERIAL_FLOOR + 5);

    let backend = Arc::new(MockBackend {
        bundle: Mutex::new(Some(bundle)),
        claims: Mutex::new(VecDeque::from([like_claim("l-1", "i-1", 77)])),
        acks: Mutex::new(Vec::new()),
    });
    let webview = Arc::new(MockWebView::new(
        vec![FetchResponse {
            status: 201,
            headers: Vec::new(),
            body: "{}".to_owned(),
            error: None,
        }],
        Vec::new(),
    ));
    let (_app, controller, finished) =
        make_controller(dir.path(), keys, backend.clone(), webview.clone());

    let snap = SyncSnapshot {
        mobile_linked: true,
        pending_total: 1,
        pending_by_action: json!({ "like_track": 1 }),
        last_run_at: None,
    };
    controller.evaluate_snapshot(snap).await;

    wait_for("silent sync completes", || {
        finished.load(Ordering::SeqCst) >= 1
    })
    .await;

    let opened = webview.opened.lock().unwrap();
    assert_eq!(opened.len(), 1);
    assert!(!opened[0].visible);
    let acks = backend.acks.lock().unwrap();
    assert_eq!(acks.len(), 1);
    assert_eq!(acks[0].results[0].status, "written");
    let state = controller.current();
    assert_eq!(state.phase, Phase::Idle);
    assert!(!state.can_start);
    assert_eq!(
        SerialStore::new(dir.path().join("mobile-sync-serial.json")).highest_serial(),
        SERIAL_FLOOR + 5
    );
}

#[tokio::test]
async fn controller_prompts_on_challenge_respects_dismiss_and_resumes_silent_after_solve() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[9u8; 32]);
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = signed_bundle(&key, SERIAL_FLOOR + 6);

    let backend = Arc::new(MockBackend {
        bundle: Mutex::new(Some(bundle)),
        claims: Mutex::new(VecDeque::from([
            like_claim("l-1", "i-1", 77),
            like_claim("l-2", "i-1", 77),
            ClaimResponse {
                lease_id: None,
                items: Vec::new(),
                auth: None,
                retry_after_sec: None,
            },
            like_claim("l-3", "i-2", 88),
        ])),
        acks: Mutex::new(Vec::new()),
    });
    let webview = Arc::new(MockWebView::new(
        vec![
            FetchResponse {
                status: 403,
                headers: Vec::new(),
                body: r#"{"url":"https://geo.captcha-delivery.com/captcha/?t=fe"}"#.to_owned(),
                error: None,
            },
            FetchResponse {
                status: 403,
                headers: Vec::new(),
                body: r#"{"url":"https://geo.captcha-delivery.com/captcha/?t=fe"}"#.to_owned(),
                error: None,
            },
            FetchResponse {
                status: 201,
                headers: Vec::new(),
                body: "{}".to_owned(),
                error: None,
            },
            FetchResponse {
                status: 201,
                headers: Vec::new(),
                body: "{}".to_owned(),
                error: None,
            },
        ],
        vec![
            WindowEvent::new("page_loaded", None),
            WindowEvent::new("page_loaded", None),
            WindowEvent::new("left_host", None),
            WindowEvent::new("page_loaded", None),
            WindowEvent::new("page_loaded", None),
        ],
    ));
    let (_app, controller, finished) =
        make_controller(dir.path(), keys, backend.clone(), webview.clone());

    let snap = SyncSnapshot {
        mobile_linked: true,
        pending_total: 1,
        pending_by_action: json!({ "like_track": 1 }),
        last_run_at: None,
    };
    controller.evaluate_snapshot(snap.clone()).await;

    wait_for("challenge prompt", || {
        controller.current().phase == Phase::NeedsConsent
    })
    .await;
    let prompted = controller.current();
    assert_eq!(prompted.phase, Phase::NeedsConsent);
    assert!(prompted.can_start);
    assert_eq!(prompted.pending, 1);
    assert_eq!(webview.opened.lock().unwrap().len(), 1);
    assert!(!webview.opened.lock().unwrap()[0].visible);
    assert_eq!(
        backend.acks.lock().unwrap()[0].results[0].status,
        "deferred"
    );

    let dismissed = controller.dismiss().await;
    assert_eq!(dismissed.phase, Phase::Idle);
    assert!(dismissed.can_start);
    assert_eq!(dismissed.pending, 1);

    let suppressed = controller.evaluate_snapshot(snap).await;
    assert_eq!(suppressed.phase, Phase::Idle);
    assert!(suppressed.can_start);
    assert_eq!(webview.opened.lock().unwrap().len(), 1);

    let started = controller.start().await.unwrap();
    assert_eq!(started.phase, Phase::Syncing);
    assert!(!started.can_start);

    wait_for("interactive sync finishes", || {
        controller.current().phase == Phase::Done && finished.load(Ordering::SeqCst) >= 1
    })
    .await;
    let done = controller.current();
    assert_eq!(done.phase, Phase::Done);
    assert_eq!(done.synced, 1);
    assert_eq!(done.failed, 0);
    assert!(webview.opened.lock().unwrap()[1].visible);

    let next_snap = SyncSnapshot {
        mobile_linked: true,
        pending_total: 1,
        pending_by_action: json!({ "like_track": 1 }),
        last_run_at: None,
    };
    controller.evaluate_snapshot(next_snap).await;

    wait_for("resumed silent sync completes", || {
        finished.load(Ordering::SeqCst) >= 2 && backend.acks.lock().unwrap().len() >= 3
    })
    .await;

    let opened = webview.opened.lock().unwrap();
    assert_eq!(opened.len(), 3);
    assert!(!opened[2].visible);
    let acks = backend.acks.lock().unwrap();
    assert_eq!(acks[2].results[0].id, "i-2");
    assert_eq!(acks[2].results[0].status, "written");
    assert_eq!(controller.current().phase, Phase::Idle);
}

#[tokio::test]
async fn controller_prompts_when_legacy_script_requests_visible_window_in_silent_mode() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[7u8; 32]);
    let keys = Keys::from_pair("k1", key.verifying_key());
    let legacy_script = r#"
        function describe(ctx)
            return { should_prompt = true, supported_actions = { "like_track" }, batch_size = 10, cooldown_sec = 900 }
        end
        function run(ctx)
            wv.open({ url = "https://api-mobile.soundcloud.com/robots.txt" })
            return { status = "done", synced = 0, failed = 0 }
        end
    "#;
    let bundle = signed_bundle_with_script(&key, SERIAL_FLOOR + 7, legacy_script);

    let backend = Arc::new(MockBackend {
        bundle: Mutex::new(Some(bundle)),
        claims: Mutex::new(VecDeque::new()),
        acks: Mutex::new(Vec::new()),
    });
    let webview = Arc::new(MockWebView::new(Vec::new(), Vec::new()));
    let (_app, controller, _finished) = make_controller(dir.path(), keys, backend, webview.clone());

    controller
        .evaluate_snapshot(SyncSnapshot {
            mobile_linked: true,
            pending_total: 1,
            pending_by_action: json!({ "like_track": 1 }),
            last_run_at: None,
        })
        .await;

    wait_for("legacy script needs consent", || {
        controller.current().phase == Phase::NeedsConsent
    })
    .await;
    let state = controller.current();
    assert_eq!(state.phase, Phase::NeedsConsent);
    assert!(state.can_start);
    assert!(webview.opened.lock().unwrap().is_empty());

    controller.dismiss().await;
    controller.reset_session().await;
    let cleared = controller.current();
    assert_eq!(cleared.phase, Phase::Idle);
    assert!(!cleared.can_start);
    assert_eq!(cleared.pending, 0);
    let inner = controller.inner.lock().await;
    assert!(!inner.challenge_required);
    assert!(inner.trigger.is_none());
    assert_eq!(inner.dismissed_until, 0);
    assert_eq!(inner.silent_backoff_until, 0);
}

#[tokio::test]
async fn controller_auto_syncs_unlike_track_silently() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[9u8; 32]);
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = signed_bundle(&key, SERIAL_FLOOR + 8);

    let unlike_claim = ClaimResponse {
        lease_id: Some("l-u1".to_owned()),
        items: vec![ClaimItem {
            id: "i-u1".to_owned(),
            generation: 5,
            action_type: "unlike_track".to_owned(),
            target_urn: "soundcloud:tracks:909".to_owned(),
            payload: json!({}),
        }],
        auth: Some(ClientAuth {
            access_token: "tok".to_owned(),
            device_id: "dev".to_owned(),
            client_id: "cid".to_owned(),
            app_version: "380040".to_owned(),
        }),
        retry_after_sec: None,
    };

    let backend = Arc::new(MockBackend {
        bundle: Mutex::new(Some(bundle)),
        claims: Mutex::new(VecDeque::from([unlike_claim])),
        acks: Mutex::new(Vec::new()),
    });
    let webview = Arc::new(MockWebView::new(
        vec![FetchResponse {
            status: 204,
            headers: Vec::new(),
            body: String::new(),
            error: None,
        }],
        Vec::new(),
    ));
    let (_app, controller, finished) =
        make_controller(dir.path(), keys, backend.clone(), webview.clone());

    controller
        .evaluate_snapshot(SyncSnapshot {
            mobile_linked: true,
            pending_total: 1,
            pending_by_action: json!({ "unlike_track": 1 }),
            last_run_at: None,
        })
        .await;

    wait_for("unlike silent sync completes", || {
        finished.load(Ordering::SeqCst) >= 1
    })
    .await;

    let opened = webview.opened.lock().unwrap();
    assert_eq!(opened.len(), 1);
    assert!(!opened[0].visible);
    let fetches = webview.fetches.lock().unwrap();
    assert_eq!(fetches.len(), 1);
    assert!(fetches[0].url.contains("/likes/tracks/delete?"));
    let acks = backend.acks.lock().unwrap();
    assert_eq!(acks.len(), 1);
    assert_eq!(acks[0].results[0].id, "i-u1");
    assert_eq!(acks[0].results[0].status, "written");
    let state = controller.current();
    assert_eq!(state.phase, Phase::Idle);
    assert!(!state.can_start);
}

#[tokio::test]
async fn controller_exposes_can_start_for_pending_items_before_challenge() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[9u8; 32]);
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = signed_bundle(&key, SERIAL_FLOOR + 9);

    let backend = Arc::new(MockBackend {
        bundle: Mutex::new(Some(bundle)),
        claims: Mutex::new(VecDeque::new()),
        acks: Mutex::new(Vec::new()),
    });
    let webview = Arc::new(MockWebView::new(Vec::new(), Vec::new()));
    let (_app, controller, _finished) =
        make_controller(dir.path(), keys, backend.clone(), webview.clone());

    let state = controller
        .evaluate_snapshot(SyncSnapshot {
            mobile_linked: true,
            pending_total: 4,
            pending_by_action: json!({ "like_track": 4 }),
            last_run_at: None,
        })
        .await;
    assert_eq!(state.phase, Phase::Idle);
    assert!(state.can_start);
    assert_eq!(state.pending, 4);

    wait_for(
        "silent empty run finishes while keeping manual sync available",
        || {
            let cur = controller.current();
            cur.can_start && cur.pending == 4
        },
    )
    .await;
    let after = controller.current();
    assert_eq!(after.phase, Phase::Idle);
    assert!(after.can_start);
    assert_eq!(after.pending, 4);
}
