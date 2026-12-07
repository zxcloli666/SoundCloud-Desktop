use std::io;
use std::net::Ipv4Addr;

use axum::Router;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use sc_app::{App, Scope};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::state::{Shared, State};
use crate::ui::{self, Ui};
use crate::{auth, guard, route, rpc, ws};

pub struct Server {
    shared: Shared,
    task: JoinHandle<()>,
}

impl Server {
    pub async fn start(app: App, ui: Ui) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let port = listener.local_addr()?.port();
        let shared = State::new(app, ui, port);
        let router = Router::new()
            .route("/auth", post(auth::login))
            .route("/rpc/{method}", post(rpc::call))
            .route("/ws", get(ws::upgrade))
            .route("/m/{*rest}", get(route::serve))
            .fallback(ui::serve)
            .layer(from_fn_with_state(shared.clone(), guard::guard))
            .with_state(shared.clone());
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        Ok(Self { shared, task })
    }

    pub fn port(&self) -> u16 {
        self.shared.port
    }

    pub fn issue_url(&self) -> String {
        self.issue_url_for("/", Scope::Main)
    }

    pub fn issue_url_for(&self, path: &str, scope: Scope) -> String {
        let token = self.issue_token(scope);
        let clean = path.trim_start_matches('/');
        format!("http://127.0.0.1:{}/{clean}#t={token}", self.shared.port)
    }

    pub fn issue_boot_url(&self, path: &str, scope: Scope) -> (String, String) {
        let token = self.issue_token(scope);
        let clean = path.trim_start_matches('/');
        (
            format!("http://127.0.0.1:{}/{clean}", self.shared.port),
            token,
        )
    }

    pub fn issue_token(&self, scope: Scope) -> String {
        self.shared.pending.issue(scope)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
