use std::collections::HashMap;
use std::net::{Ipv4Addr, TcpListener as StdTcpListener};
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

type FileMap = Arc<Mutex<HashMap<String, Vec<u8>>>>;

pub struct CatalogServer {
    pub base: String,
    files: FileMap,
    task: JoinHandle<()>,
}

impl CatalogServer {
    pub async fn start() -> Self {
        let files = Arc::new(Mutex::new(HashMap::new()));
        let app = Router::new()
            .route("/{*path}", get(serve_path))
            .with_state(Arc::clone(&files));
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Self {
            base: format!("http://127.0.0.1:{port}"),
            files,
            task,
        }
    }

    pub fn put(&self, path: &str, bytes: impl Into<Vec<u8>>) {
        let key = path.trim_start_matches('/').to_owned();
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, bytes.into());
    }

    pub fn set_index(&self, value: &Value) {
        self.put(
            "refs/heads/themes-dist/v1/index.json",
            serde_json::to_vec(value).unwrap(),
        );
    }
}

impl Drop for CatalogServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve_path(
    State(files): State<FileMap>,
    AxumPath(path): AxumPath<String>,
) -> impl IntoResponse {
    match files
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&path)
        .cloned()
    {
        Some(bytes) => (StatusCode::OK, bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Clone)]
struct MirrorState {
    targets: FileMap,
    requests: Arc<Mutex<Vec<String>>>,
}

pub struct MirrorServer {
    pub base: String,
    state: MirrorState,
    task: JoinHandle<()>,
}

impl MirrorServer {
    pub async fn start() -> Self {
        let state = MirrorState {
            targets: Arc::new(Mutex::new(HashMap::new())),
            requests: Arc::new(Mutex::new(Vec::new())),
        };
        let app = Router::new()
            .route("/{*path}", get(serve_mirror))
            .with_state(state.clone());
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Self {
            base: format!("http://127.0.0.1:{port}"),
            state,
            task,
        }
    }

    pub fn put_target(&self, original_url: &str, bytes: impl Into<Vec<u8>>) {
        self.state
            .targets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(original_url.to_owned(), bytes.into());
    }

    pub fn requests(&self) -> Vec<String> {
        self.state
            .requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for MirrorServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve_mirror(
    State(state): State<MirrorState>,
    AxumPath(path): AxumPath<String>,
) -> impl IntoResponse {
    state
        .requests
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(format!("/{path}"));
    let Some(encoded) = path.strip_prefix("x-target/") else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(decoded) = BASE64.decode(encoded.as_bytes()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Ok(target_url) = String::from_utf8(decoded) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    match state
        .targets
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&target_url)
        .cloned()
    {
        Some(bytes) => (StatusCode::OK, bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub fn closed_base() -> String {
    let listener = StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn make_theme_entry(
    id: &str,
    rev: &str,
    version: &str,
    css: &[u8],
    svg: &[u8],
    hash: &str,
) -> Value {
    let css_sha = sha256_hex(css);
    let svg_sha = sha256_hex(svg);
    json!({
        "id": id,
        "rev": rev,
        "name": format!("Theme {id}"),
        "description": { "en": "Test theme", "ru": "Тестовая тема" },
        "version": version,
        "author": { "name": "Tester", "github": "tester" },
        "license": "MIT",
        "accent": "#7aa2ff",
        "background": "#070a12",
        "font": "onest",
        "scheme": "dark",
        "updated": "2026-10-17T11:58:00Z",
        "hash": hash,
        "size": css.len() + svg.len(),
        "preview": {
            "path": "preview.webp",
            "sha256": sha256_hex(b"preview"),
            "size": 7,
            "width": 1280,
            "height": 800
        },
        "css": { "path": "theme.css", "sha256": css_sha, "size": css.len() },
        "assets": [{ "path": "assets/stars.svg", "sha256": svg_sha, "size": svg.len() }]
    })
}
