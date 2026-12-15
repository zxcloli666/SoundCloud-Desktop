use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::json;

use super::*;
use crate::backend::{AckRequest, AckResponse, BackendError, ClaimItem, ClaimResponse, ClientAuth};
use crate::guard::FetchResponse;
use crate::rules::WindowEvent;
use crate::window::WindowError;

const LIKE_LUA: &str = include_str!("../examples/like_sync.lua");

struct FakeBackend {
    claims: Mutex<VecDeque<ClaimResponse>>,
    acks: Mutex<Vec<AckRequest>>,
}

#[async_trait]
impl BackendPort for FakeBackend {
    async fn fetch_bundle(
        &self,
        _contract: i64,
        _app_version: &str,
    ) -> Result<Option<crate::bundle::Bundle>, BackendError> {
        Ok(None)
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
        let count = req.results.len() as u32;
        self.acks.lock().unwrap().push(req);
        Ok(AckResponse { accepted: count })
    }
}

struct FakeWebView {
    opened: Mutex<Vec<WindowOpenOptions>>,
    navigated: Mutex<Vec<String>>,
    fetches: Mutex<Vec<FetchRequest>>,
    responses: Mutex<VecDeque<FetchResponse>>,
    events: Mutex<VecDeque<WindowEvent>>,
    closed: Mutex<u32>,
}

#[async_trait]
impl WebViewPort for FakeWebView {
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
        url: String,
        _close_on: Option<CloseRules>,
    ) -> Result<(), WindowError> {
        self.navigated.lock().unwrap().push(url);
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
                status: 200,
                headers: Vec::new(),
                body: "{}".to_owned(),
                error: None,
            }))
    }

    async fn manual_done(&self) -> Result<(), WindowError> {
        Ok(())
    }

    async fn close(&self) -> Result<(), WindowError> {
        *self.closed.lock().unwrap() += 1;
        Ok(())
    }
}

#[test]
fn describe_triggers_only_when_mobile_linked_and_pending() {
    let snap_off = SyncSnapshot {
        mobile_linked: false,
        pending_total: 5,
        pending_by_action: json!({ "like_track": 5 }),
        last_run_at: None,
    };
    let out_off = eval_describe(
        LIKE_LUA,
        DescribeInput {
            app_version: "9.1.0",
            snapshot: &snap_off,
        },
    )
    .unwrap();
    assert!(!out_off.should_prompt);

    let snap_on = SyncSnapshot {
        mobile_linked: true,
        pending_total: 3,
        pending_by_action: json!({ "like_track": 3 }),
        last_run_at: None,
    };
    let out_on = eval_describe(
        LIKE_LUA,
        DescribeInput {
            app_version: "9.1.0",
            snapshot: &snap_on,
        },
    )
    .unwrap();
    assert!(out_on.should_prompt);
    assert_eq!(
        out_on.supported_actions,
        vec!["like_track".to_owned(), "unlike_track".to_owned()]
    );

    let snap_unlike = SyncSnapshot {
        mobile_linked: true,
        pending_total: 2,
        pending_by_action: json!({ "unlike_track": 2 }),
        last_run_at: None,
    };
    let out_unlike = eval_describe(
        LIKE_LUA,
        DescribeInput {
            app_version: "9.1.0",
            snapshot: &snap_unlike,
        },
    )
    .unwrap();
    assert!(out_unlike.should_prompt);
}

#[tokio::test]
async fn like_sync_lua_handles_challenge_then_sends_and_acks() {
    let backend = Arc::new(FakeBackend {
        claims: Mutex::new(VecDeque::from([ClaimResponse {
            lease_id: Some("lease-1".to_owned()),
            items: vec![
                ClaimItem {
                    id: "item-1".to_owned(),
                    generation: 10,
                    action_type: "like_track".to_owned(),
                    target_urn: "soundcloud:tracks:100".to_owned(),
                    payload: json!({}),
                },
                ClaimItem {
                    id: "item-2".to_owned(),
                    generation: 11,
                    action_type: "like_track".to_owned(),
                    target_urn: "soundcloud:tracks:200".to_owned(),
                    payload: json!({}),
                },
            ],
            auth: Some(ClientAuth {
                access_token: "tok-secret-123".to_owned(),
                device_id: "dev-1".to_owned(),
                client_id: "cid-1".to_owned(),
                app_version: "380040".to_owned(),
            }),
            retry_after_sec: None,
        }])),
        acks: Mutex::new(Vec::new()),
    });

    let webview = Arc::new(FakeWebView {
        opened: Mutex::new(Vec::new()),
        navigated: Mutex::new(Vec::new()),
        fetches: Mutex::new(Vec::new()),
        responses: Mutex::new(VecDeque::from([
            FetchResponse {
                status: 403,
                headers: Vec::new(),
                body: r#"{"url":"https://geo.captcha-delivery.com/captcha/?initialCid=abc&t=fe"}"#
                    .to_owned(),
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
        ])),
        events: Mutex::new(VecDeque::from([
            WindowEvent::new(
                "page_loaded",
                Some("https://api-mobile.soundcloud.com/me".to_owned()),
            ),
            WindowEvent::new(
                "left_host",
                Some("https://api-mobile.soundcloud.com/me".to_owned()),
            ),
            WindowEvent::new(
                "page_loaded",
                Some("https://api-mobile.soundcloud.com/me".to_owned()),
            ),
        ])),
        closed: Mutex::new(0),
    });

    let progress = Arc::new(Mutex::new(Vec::new()));
    let progress_cb = Arc::clone(&progress);
    let rt = Handle::current();
    let backend_dyn: Arc<dyn BackendPort> = backend.clone();
    let webview_dyn: Arc<dyn WebViewPort> = webview.clone();

    let result = tokio::task::spawn_blocking(move || {
        eval_run(RunEnv {
            script: LIKE_LUA,
            app_version: "9.1.0",
            locale: "ru",
            allowed_hosts: &["api-mobile.soundcloud.com".to_owned()],
            page_hosts: &[
                "api-mobile.soundcloud.com".to_owned(),
                "captcha-delivery.com".to_owned(),
            ],
            consent_granted: true,
            limits: Limits::default(),
            runtime: rt,
            cancel: Arc::new(AtomicBool::new(false)),
            backend: backend_dyn,
            webview: webview_dyn,
            on_progress: Arc::new(move |u| progress_cb.lock().unwrap().push(u)),
        })
    })
    .await
    .unwrap()
    .unwrap();

    assert_eq!(result.status, "done");
    assert_eq!(result.synced, 2);
    assert_eq!(result.failed, 0);
    assert_eq!(webview.opened.lock().unwrap().len(), 1);
    assert_eq!(webview.fetches.lock().unwrap().len(), 3);
    assert!(*webview.closed.lock().unwrap() >= 1);

    let acks = backend.acks.lock().unwrap();
    let written: Vec<String> = acks
        .iter()
        .flat_map(|a| a.results.iter())
        .filter(|r| r.status == "written")
        .map(|r| r.id.clone())
        .collect();
    assert_eq!(written, vec!["item-1".to_owned(), "item-2".to_owned()]);
}

#[tokio::test]
async fn denies_visible_window_open_without_consent_and_defers_unacked_items() {
    let script = r#"
        function run(ctx)
            local batch = backend.claim({ actions = { "like_track" }, limit = 5 })
            wv.open({ url = "https://api-mobile.soundcloud.com/robots.txt", visible = true })
            return { status = "done", synced = 0, failed = 0 }
        end
    "#;
    let backend = Arc::new(FakeBackend {
        claims: Mutex::new(VecDeque::from([ClaimResponse {
            lease_id: Some("lease-2".to_owned()),
            items: vec![ClaimItem {
                id: "item-9".to_owned(),
                generation: 1,
                action_type: "like_track".to_owned(),
                target_urn: "soundcloud:tracks:9".to_owned(),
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
    let webview = Arc::new(FakeWebView {
        opened: Mutex::new(Vec::new()),
        navigated: Mutex::new(Vec::new()),
        fetches: Mutex::new(Vec::new()),
        responses: Mutex::new(VecDeque::new()),
        events: Mutex::new(VecDeque::new()),
        closed: Mutex::new(0),
    });

    let rt = Handle::current();
    let backend_dyn: Arc<dyn BackendPort> = backend.clone();
    let webview_dyn: Arc<dyn WebViewPort> = webview.clone();

    let err = tokio::task::spawn_blocking(move || {
        eval_run(RunEnv {
            script,
            app_version: "9.1.0",
            locale: "ru",
            allowed_hosts: &["api-mobile.soundcloud.com".to_owned()],
            page_hosts: &["api-mobile.soundcloud.com".to_owned()],
            consent_granted: false,
            limits: Limits::default(),
            runtime: rt,
            cancel: Arc::new(AtomicBool::new(false)),
            backend: backend_dyn,
            webview: webview_dyn,
            on_progress: Arc::new(|_| {}),
        })
    })
    .await
    .unwrap()
    .unwrap_err();

    assert_eq!(err, RunError::Denied(Denied::NoConsent));
    assert!(webview.opened.lock().unwrap().is_empty());
    let acks = backend.acks.lock().unwrap();
    assert_eq!(acks.len(), 1);
    assert_eq!(acks[0].results[0].status, "deferred");
    assert_eq!(acks[0].results[0].id, "item-9");
}

#[tokio::test]
async fn like_sync_lua_silent_mode_opens_hidden_window_and_defers_on_challenge() {
    let backend = Arc::new(FakeBackend {
        claims: Mutex::new(VecDeque::from([ClaimResponse {
            lease_id: Some("lease-silent".to_owned()),
            items: vec![ClaimItem {
                id: "item-s1".to_owned(),
                generation: 3,
                action_type: "like_track".to_owned(),
                target_urn: "soundcloud:tracks:333".to_owned(),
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
    let webview = Arc::new(FakeWebView {
        opened: Mutex::new(Vec::new()),
        navigated: Mutex::new(Vec::new()),
        fetches: Mutex::new(Vec::new()),
        responses: Mutex::new(VecDeque::from([FetchResponse {
            status: 403,
            headers: Vec::new(),
            body: r#"{"url":"https://geo.captcha-delivery.com/captcha/?t=fe"}"#.to_owned(),
            error: None,
        }])),
        events: Mutex::new(VecDeque::from([WindowEvent::new(
            "page_loaded",
            Some("https://api-mobile.soundcloud.com/robots.txt".to_owned()),
        )])),
        closed: Mutex::new(0),
    });

    let rt = Handle::current();
    let backend_dyn: Arc<dyn BackendPort> = backend.clone();
    let webview_dyn: Arc<dyn WebViewPort> = webview.clone();

    let result = tokio::task::spawn_blocking(move || {
        eval_run(RunEnv {
            script: LIKE_LUA,
            app_version: "9.1.0",
            locale: "ru",
            allowed_hosts: &["api-mobile.soundcloud.com".to_owned()],
            page_hosts: &[
                "api-mobile.soundcloud.com".to_owned(),
                "captcha-delivery.com".to_owned(),
            ],
            consent_granted: false,
            limits: Limits::default(),
            runtime: rt,
            cancel: Arc::new(AtomicBool::new(false)),
            backend: backend_dyn,
            webview: webview_dyn,
            on_progress: Arc::new(|_| {}),
        })
    })
    .await
    .unwrap()
    .unwrap();

    assert_eq!(result.status, "challenge_required");
    assert_eq!(result.synced, 0);
    let opened = webview.opened.lock().unwrap();
    assert_eq!(opened.len(), 1);
    assert!(!opened[0].visible);
    assert!(webview.navigated.lock().unwrap().is_empty());
    assert!(*webview.closed.lock().unwrap() >= 1);
    let acks = backend.acks.lock().unwrap();
    assert_eq!(acks.len(), 1);
    assert_eq!(acks[0].results[0].status, "deferred");
    assert_eq!(acks[0].results[0].id, "item-s1");
}

#[test]
fn sandbox_blocks_unsafe_globals() {
    let script = r#"
        function describe(ctx)
            if os ~= nil or io ~= nil or require ~= nil or load ~= nil or string.dump ~= nil then
                error("escaped")
            end
            return { should_prompt = false }
        end
    "#;
    let out = eval_describe(
        script,
        DescribeInput {
            app_version: "9.1.0",
            snapshot: &SyncSnapshot::default(),
        },
    )
    .unwrap();
    assert!(!out.should_prompt);
}

#[tokio::test]
async fn like_sync_lua_sends_unlike_track_to_delete_endpoint_and_retries_after_challenge() {
    let backend = Arc::new(FakeBackend {
        claims: Mutex::new(VecDeque::from([ClaimResponse {
            lease_id: Some("lease-unlike".to_owned()),
            items: vec![
                ClaimItem {
                    id: "item-u1".to_owned(),
                    generation: 20,
                    action_type: "unlike_track".to_owned(),
                    target_urn: "soundcloud:tracks:555".to_owned(),
                    payload: json!({}),
                },
                ClaimItem {
                    id: "item-l1".to_owned(),
                    generation: 21,
                    action_type: "like_track".to_owned(),
                    target_urn: "soundcloud:tracks:666".to_owned(),
                    payload: json!({}),
                },
            ],
            auth: Some(ClientAuth {
                access_token: "tok-secret-456".to_owned(),
                device_id: "dev-2".to_owned(),
                client_id: "cid-2".to_owned(),
                app_version: "380040".to_owned(),
            }),
            retry_after_sec: None,
        }])),
        acks: Mutex::new(Vec::new()),
    });

    let webview = Arc::new(FakeWebView {
        opened: Mutex::new(Vec::new()),
        navigated: Mutex::new(Vec::new()),
        fetches: Mutex::new(Vec::new()),
        responses: Mutex::new(VecDeque::from([
            FetchResponse {
                status: 403,
                headers: Vec::new(),
                body: r#"{"url":"https://geo.captcha-delivery.com/captcha/?t=fe"}"#.to_owned(),
                error: None,
            },
            FetchResponse {
                status: 204,
                headers: Vec::new(),
                body: String::new(),
                error: None,
            },
            FetchResponse {
                status: 201,
                headers: Vec::new(),
                body: "{}".to_owned(),
                error: None,
            },
        ])),
        events: Mutex::new(VecDeque::from([
            WindowEvent::new(
                "page_loaded",
                Some("https://api-mobile.soundcloud.com/robots.txt".to_owned()),
            ),
            WindowEvent::new(
                "left_host",
                Some("https://api-mobile.soundcloud.com/robots.txt".to_owned()),
            ),
            WindowEvent::new(
                "page_loaded",
                Some("https://api-mobile.soundcloud.com/robots.txt".to_owned()),
            ),
        ])),
        closed: Mutex::new(0),
    });

    let rt = Handle::current();
    let backend_dyn: Arc<dyn BackendPort> = backend.clone();
    let webview_dyn: Arc<dyn WebViewPort> = webview.clone();

    let result = tokio::task::spawn_blocking(move || {
        eval_run(RunEnv {
            script: LIKE_LUA,
            app_version: "9.1.0",
            locale: "ru",
            allowed_hosts: &["api-mobile.soundcloud.com".to_owned()],
            page_hosts: &[
                "api-mobile.soundcloud.com".to_owned(),
                "captcha-delivery.com".to_owned(),
            ],
            consent_granted: true,
            limits: Limits::default(),
            runtime: rt,
            cancel: Arc::new(AtomicBool::new(false)),
            backend: backend_dyn,
            webview: webview_dyn,
            on_progress: Arc::new(|_| {}),
        })
    })
    .await
    .unwrap()
    .unwrap();

    assert_eq!(result.status, "done");
    assert_eq!(result.synced, 2);
    assert_eq!(result.failed, 0);

    let fetches = webview.fetches.lock().unwrap();
    assert_eq!(fetches.len(), 3);
    assert_eq!(
        fetches[0].url,
        "https://api-mobile.soundcloud.com/likes/tracks/delete?client_id=cid-2"
    );
    assert_eq!(
        fetches[1].url,
        "https://api-mobile.soundcloud.com/likes/tracks/delete?client_id=cid-2"
    );
    assert_eq!(
        fetches[2].url,
        "https://api-mobile.soundcloud.com/likes/tracks/create?client_id=cid-2"
    );
    let unlike_body: serde_json::Value =
        serde_json::from_str(fetches[1].body.as_deref().unwrap()).unwrap();
    assert_eq!(
        unlike_body,
        json!({ "likes": [{ "target_urn": "soundcloud:tracks:555" }] })
    );

    let acks = backend.acks.lock().unwrap();
    let written: Vec<String> = acks
        .iter()
        .flat_map(|a| a.results.iter())
        .filter(|r| r.status == "written")
        .map(|r| r.id.clone())
        .collect();
    assert_eq!(written, vec!["item-u1".to_owned(), "item-l1".to_owned()]);
}
