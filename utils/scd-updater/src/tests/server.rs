use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[derive(Debug, Clone)]
pub(crate) enum Reply {
    Body(Vec<u8>),
    Status(u16),
    Stall { sent: Vec<u8>, total: usize },
    Cut { sent: Vec<u8>, total: usize },
}

type Routes = Arc<Mutex<HashMap<String, Reply>>>;
type Hits = Arc<Mutex<Vec<String>>>;

pub(crate) struct Server {
    pub base: String,
    routes: Routes,
    hits: Hits,
}

impl Server {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let routes = Routes::default();
        let hits = Hits::default();
        tokio::spawn(accept(listener, routes.clone(), hits.clone()));
        Self { base, routes, hits }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub fn serve(&self, path: &str, reply: Reply) {
        self.routes.lock().unwrap().insert(path.to_owned(), reply);
    }

    pub fn hits(&self, path: &str) -> usize {
        self.hits
            .lock()
            .unwrap()
            .iter()
            .filter(|hit| *hit == path)
            .count()
    }
}

async fn accept(listener: TcpListener, routes: Routes, hits: Hits) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(answer(stream, routes.clone(), hits.clone()));
    }
}

async fn answer(mut stream: TcpStream, routes: Routes, hits: Hits) {
    let mut request = Vec::new();
    let mut buffer = [0u8; 4096];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return,
            Ok(read) => request.extend_from_slice(&buffer[..read]),
        }
    }
    let text = String::from_utf8_lossy(&request);
    let path = text.split_whitespace().nth(1).unwrap_or("/").to_owned();
    hits.lock().unwrap().push(path.clone());
    let reply = routes.lock().unwrap().get(&path).cloned();
    let (status, body, total, stall) = match reply.unwrap_or(Reply::Status(404)) {
        Reply::Body(body) => (200, body.clone(), body.len(), false),
        Reply::Status(status) => (status, Vec::new(), 0, false),
        Reply::Stall { sent, total } => (200, sent, total, true),
        Reply::Cut { sent, total } => (200, sent, total, false),
    };
    let head = format!(
        "HTTP/1.1 {status} X\r\ncontent-length: {total}\r\ncontent-type: application/octet-stream\r\nconnection: close\r\n\r\n"
    );
    if stream.write_all(head.as_bytes()).await.is_err() || stream.write_all(&body).await.is_err() {
        return;
    }
    let _ = stream.flush().await;
    if stall {
        let mut rest = [0u8; 1];
        let _ = stream.read(&mut rest).await;
    }
}
