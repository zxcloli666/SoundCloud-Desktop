use std::collections::VecDeque;
use std::env;
use std::fs;
use std::io::{self, BufRead};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use ed25519_dalek::SigningKey;
use scd_mobile_sync::{
    AckRequest, AckResponse, BackendError, BackendPort, Bundle, CONTRACT, ClaimItem, ClaimRequest,
    ClaimResponse, ClientAuth, CloseRules, FetchRequest, FetchResponse, Keys, Limits, RunEnv,
    SERIAL_FLOOR, TaoWindowPort, WebViewPort, WindowCommand, WindowError, WindowEvent as SyncEvent,
    WindowHost, WindowOpenOptions, check, eval_run,
};
use serde_json::json;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};

const DEFAULT_SCRIPT: &str = include_str!("like_sync.lua");

enum SpikeEvent {
    Window(WindowCommand),
    Finished(String),
}

struct SpikeBackend {
    claims: Mutex<VecDeque<ClaimResponse>>,
}

#[async_trait]
impl BackendPort for SpikeBackend {
    async fn fetch_bundle(
        &self,
        _contract: i64,
        _app_version: &str,
    ) -> Result<Option<Bundle>, BackendError> {
        Ok(None)
    }

    async fn claim(&self, req: ClaimRequest) -> Result<ClaimResponse, BackendError> {
        println!(
            "[spike] backend.claim actions={:?} limit={}",
            req.actions, req.limit
        );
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
        println!(
            "[spike] backend.ack lease={} results={:?}",
            req.lease_id, req.results
        );
        Ok(AckResponse {
            accepted: req.results.len() as u32,
        })
    }
}

struct LoggingWebView {
    inner: TaoWindowPort<SpikeEvent>,
}

#[async_trait]
impl WebViewPort for LoggingWebView {
    async fn open(
        &self,
        opts: WindowOpenOptions,
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        println!("[spike] wv.open url={}", opts.url);
        let res = self.inner.open(opts, allowed_hosts, page_hosts).await;
        println!("[spike] wv.open -> {res:?}");
        res
    }

    async fn navigate(&self, url: String, close_on: Option<CloseRules>) -> Result<(), WindowError> {
        println!("[spike] wv.navigate url={url}");
        let res = self.inner.navigate(url, close_on).await;
        println!("[spike] wv.navigate -> {res:?}");
        res
    }

    async fn wait_event(
        &self,
        close_on: Option<CloseRules>,
        timeout_ms: u64,
    ) -> Result<SyncEvent, WindowError> {
        println!("[spike] wv.wait_event timeout_ms={timeout_ms}");
        let res = self.inner.wait_event(close_on, timeout_ms).await;
        println!("[spike] wv.wait_event -> {res:?}");
        res
    }

    async fn fetch(&self, req: FetchRequest) -> Result<FetchResponse, WindowError> {
        println!("[spike] wv.fetch {} {}", req.method, req.url);
        let res = self.inner.fetch(req).await;
        match &res {
            Ok(r) => {
                let preview: String = r.body.chars().take(180).collect();
                println!(
                    "[spike] wv.fetch -> status={} err={:?} body={:?}",
                    r.status, r.error, preview
                );
            }
            Err(e) => println!("[spike] wv.fetch -> err={e:?}"),
        }
        res
    }

    async fn manual_done(&self) -> Result<(), WindowError> {
        println!("[spike] wv.manual_done");
        self.inner.manual_done().await
    }

    async fn close(&self) -> Result<(), WindowError> {
        println!("[spike] wv.close");
        self.inner.close().await
    }
}

fn arg(name: &str) -> Option<String> {
    let mut it = env::args().skip(1);
    while let Some(a) = it.next() {
        if a == name {
            return it.next();
        }
    }
    None
}

fn main() {
    let script = arg("--script")
        .map(|p| fs::read_to_string(p).expect("read --script"))
        .unwrap_or_else(|| DEFAULT_SCRIPT.to_owned());
    let track_urn = arg("--track-urn").unwrap_or_else(|| "soundcloud:tracks:1".to_owned());
    let token = arg("--token")
        .or_else(|| env::var("SC_MOBILE_TOKEN").ok())
        .unwrap_or_else(|| "probe-token".to_owned());
    let client_id = arg("--client-id").unwrap_or_else(|| "probe-client-id".to_owned());
    let device_id =
        arg("--device-id").unwrap_or_else(|| "00000000000000000000000000000001".to_owned());
    let app_version = arg("--app-version").unwrap_or_else(|| "380040".to_owned());
    let allowed_hosts: Vec<String> = arg("--allowed-hosts")
        .map(|s| {
            s.split(',')
                .map(|x| x.trim().to_owned())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_else(|| vec!["api-mobile.soundcloud.com".to_owned()]);
    let page_hosts: Vec<String> = arg("--page-hosts")
        .map(|s| {
            s.split(',')
                .map(|x| x.trim().to_owned())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_else(|| {
            vec![
                "api-mobile.soundcloud.com".to_owned(),
                "soundcloud.com".to_owned(),
                "captcha-delivery.com".to_owned(),
                "datadome.co".to_owned(),
            ]
        });

    let signing_key = SigningKey::from_bytes(&[42u8; 32]);
    let mut bundle = Bundle {
        contract: CONTRACT,
        serial: SERIAL_FLOOR + 1,
        not_after: i64::MAX / 2,
        kid: "spike".to_owned(),
        min_app_version: None,
        allowed_hosts,
        page_hosts,
        script,
        sig: String::new(),
    };
    bundle.sign(&signing_key);
    let keys = Keys::from_pair("spike", signing_key.verifying_key());
    check(&bundle, &keys, "9.1.0", 0, 0).expect("bundle check");

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio");
    let event_loop = EventLoopBuilder::<SpikeEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let webview: Arc<dyn WebViewPort> = Arc::new(LoggingWebView {
        inner: TaoWindowPort::new(proxy.clone(), SpikeEvent::Window),
    });
    let backend: Arc<dyn BackendPort> = Arc::new(SpikeBackend {
        claims: Mutex::new(VecDeque::from([ClaimResponse {
            lease_id: Some("spike-lease".to_owned()),
            items: vec![ClaimItem {
                id: "spike-item-1".to_owned(),
                generation: 1,
                action_type: "like_track".to_owned(),
                target_urn: track_urn,
                payload: json!({}),
            }],
            auth: Some(ClientAuth {
                access_token: token,
                device_id,
                client_id,
                app_version,
            }),
            retry_after_sec: None,
        }])),
    });

    let stdin_wv = Arc::clone(&webview);
    let stdin_rt = rt.handle().clone();
    std::thread::spawn(move || {
        println!("[spike] press Enter at any time to signal manual_done");
        let stdin = io::stdin();
        for _ in stdin.lock().lines() {
            let _ = stdin_rt.block_on(stdin_wv.manual_done());
        }
    });

    let handle = rt.handle().clone();
    let done_proxy = proxy.clone();
    rt.spawn(async move {
        let outcome = tokio::task::spawn_blocking(move || {
            eval_run(RunEnv {
                script: &bundle.script,
                app_version: "9.1.0",
                locale: "ru",
                allowed_hosts: &bundle.allowed_hosts,
                page_hosts: &bundle.page_hosts,
                consent_granted: true,
                limits: Limits::default(),
                runtime: handle,
                cancel: Arc::new(AtomicBool::new(false)),
                backend,
                webview,
                on_progress: Arc::new(|u| println!("[spike] ui.progress {:?}", u)),
            })
        })
        .await;
        let _ = done_proxy.send_event(SpikeEvent::Finished(format!("{outcome:?}")));
    });

    let mut host =
        WindowHost::new(None).with_trace(Arc::new(|msg| println!("[spike] host: {msg}")));
    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(SpikeEvent::Window(cmd)) => host.handle(target, cmd),
            Event::UserEvent(SpikeEvent::Finished(summary)) => {
                println!("[spike] finished: {summary}");
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                window_id,
                event: win_event,
                ..
            } if host.on_window_event(window_id, &win_event)
                && matches!(win_event, WindowEvent::CloseRequested) =>
            {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
