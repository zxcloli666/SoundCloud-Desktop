use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::cover::CoverCache;
use crate::events;
use crate::snapshot::Snapshot;
use crate::view;

const OVERLAY: &str = include_str!("overlay.html");
const STOP_WAIT: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub(crate) struct Shared {
    pub snapshots: watch::Receiver<Arc<Snapshot>>,
    pub covers: Arc<CoverCache>,
}

#[derive(Clone)]
struct Served {
    shared: Shared,
    stop: watch::Receiver<bool>,
    origin: Arc<str>,
}

#[derive(Deserialize)]
struct Params {
    lang: Option<String>,
}

#[derive(Deserialize)]
struct CoverParams {
    v: Option<String>,
}

pub(crate) struct Listener {
    port: u16,
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl Listener {
    pub(crate) fn port(&self) -> u16 {
        self.port
    }

    pub(crate) async fn stop(self) {
        self.stop.send_replace(true);
        let mut task = self.task;
        if tokio::time::timeout(STOP_WAIT, &mut task).await.is_err() {
            task.abort();
        }
    }
}

pub(crate) async fn start(port: u16, shared: Shared) -> io::Result<Listener> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let port = listener.local_addr()?.port();
    let (stop, stopped) = watch::channel(false);
    let mut graceful = stopped.clone();
    let served = Served {
        shared,
        stop: stopped,
        origin: format!("http://127.0.0.1:{port}").into(),
    };
    let router = Router::new()
        .route("/", get(overlay))
        .route("/overlay", get(overlay))
        .route("/np.json", get(now_json))
        .route("/np.txt", get(now_text))
        .route("/cover", get(cover))
        .route("/events", get(sse))
        .with_state(served);
    let task = tokio::spawn(async move {
        let shutdown = async move {
            let _ = graceful.wait_for(|stopped| *stopped).await;
        };
        if let Err(error) = axum::serve(listener, router)
            .with_graceful_shutdown(shutdown)
            .await
        {
            tracing::warn!(%error, "obs server stopped with an error");
        }
    });
    Ok(Listener { port, stop, task })
}

fn reply(content_type: &'static str, body: impl IntoResponse) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    response
}

fn current(served: &Served) -> Arc<Snapshot> {
    served.shared.snapshots.borrow().clone()
}

async fn overlay() -> Response {
    reply("text/html; charset=utf-8", OVERLAY)
}

async fn now_json(State(served): State<Served>, Query(params): Query<Params>) -> Response {
    let body = view::json(&current(&served), &served.origin, params.lang.as_deref());
    reply("application/json", body)
}

async fn now_text(State(served): State<Served>) -> Response {
    reply("text/plain; charset=utf-8", current(&served).text())
}

async fn cover(State(served): State<Served>, Query(params): Query<CoverParams>) -> Response {
    let Some(url) = current(&served).artwork().map(str::to_owned) else {
        return reply("text/plain", StatusCode::NOT_FOUND);
    };
    let key = view::cover_key(&url);
    if params.v.as_deref().is_some_and(|asked| asked != key) {
        return reply("text/plain", StatusCode::NOT_FOUND);
    }
    let cache = if params.v.is_some() {
        "public, max-age=86400"
    } else {
        "no-store"
    };
    let still_current = || current(&served).artwork() == Some(url.as_str());
    match served.shared.covers.load(&url, still_current).await {
        Some(cover) => {
            let mut response = reply("image/*", cover.data.clone());
            let headers = response.headers_mut();
            if let Ok(kind) = HeaderValue::from_str(&cover.content_type) {
                headers.insert(header::CONTENT_TYPE, kind);
            }
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
            response
        }
        None => reply("text/plain", StatusCode::BAD_GATEWAY),
    }
}

async fn sse(State(served): State<Served>, Query(params): Query<Params>) -> Response {
    let stream = events::stream(
        served.shared.snapshots.clone(),
        served.stop.clone(),
        served.origin.clone(),
        params.lang,
    );
    let mut response = stream.into_response();
    response.headers_mut().insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    response
}
