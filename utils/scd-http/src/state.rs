use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use axum::http::HeaderValue;
use sc_app::{App, Scope};

use crate::token::Pending;
use crate::ui::Ui;

pub type Shared = Arc<State>;

pub struct State {
    pub app: App,
    pub ui: Ui,
    pub port: u16,
    pub pending: Pending,
    pub cookie_name: String,
    pub sessions: Mutex<HashMap<String, Scope>>,
    pub next_conn: AtomicU64,
    pub csp: HeaderValue,
}

impl State {
    pub fn new(app: App, ui: Ui, port: u16) -> Shared {
        let scripts = if ui.is_dev() {
            "'self' 'unsafe-inline'"
        } else {
            "'self'"
        };
        let csp = format!(
            "default-src 'self'; script-src {scripts}; style-src 'self' 'unsafe-inline'; \
             connect-src 'self' ws://127.0.0.1:{port} ws://localhost:{port}; \
             img-src 'self' data: blob: https://images.scnative.dev https://images.scnative.space; media-src 'self' blob:; font-src 'self' data:; \
             frame-src 'self' http://127.0.0.1:*; \
             object-src 'none'; base-uri 'none'; frame-ancestors 'none'"
        );
        Arc::new(Self {
            app,
            ui,
            port,
            pending: Pending::default(),
            cookie_name: format!("scd_session_{port}"),
            sessions: Mutex::default(),
            next_conn: AtomicU64::new(1),
            csp: HeaderValue::from_str(&csp).expect("csp is ascii"),
        })
    }
}
