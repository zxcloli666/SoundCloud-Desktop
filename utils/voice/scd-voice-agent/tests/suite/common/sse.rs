use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

pub const SSE_HEAD: &str =
    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";

#[derive(Clone)]
pub enum Step {
    Send(String),
    Sent(Arc<Notify>),
    Wait(Duration),
    Gate(Arc<Notify>),
    Hold(Arc<Notify>),
}

impl Step {
    pub fn send(text: impl Into<String>) -> Self {
        Self::Send(text.into())
    }

    pub fn sse(event: &str, data: &Value) -> Self {
        Self::Send(format!("event: {event}\ndata: {data}\n\n"))
    }
}

#[derive(Clone, Debug)]
pub struct SeenRequest {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl SeenRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

pub struct FakeChat {
    pub base: String,
    hits: Arc<Mutex<Vec<SeenRequest>>>,
    hit_notify: Arc<Notify>,
}

impl FakeChat {
    pub async fn start(rounds: Vec<Vec<Step>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let queue = Arc::new(Mutex::new(VecDeque::from(rounds)));
        let hits = Arc::new(Mutex::new(Vec::new()));
        let hit_notify = Arc::new(Notify::new());
        let seen = hits.clone();
        let notified = hit_notify.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let steps = queue.lock().unwrap().pop_front().unwrap_or_else(|| {
                    vec![
                        Step::send(SSE_HEAD),
                        Step::sse("done", &Value::Object(Default::default())),
                    ]
                });
                tokio::spawn(serve_conn(socket, steps, seen.clone(), notified.clone()));
            }
        });
        Self {
            base,
            hits,
            hit_notify,
        }
    }

    pub fn hits(&self) -> Vec<SeenRequest> {
        self.hits.lock().unwrap().clone()
    }

    pub fn count(&self) -> usize {
        self.hits.lock().unwrap().len()
    }

    pub async fn wait_hit(&self, want: usize) {
        let waiting = async {
            loop {
                let hit = self.hit_notify.notified();
                tokio::pin!(hit);
                hit.as_mut().enable();
                if self.count() >= want {
                    return;
                }
                hit.await;
            }
        };
        tokio::time::timeout(Duration::from_secs(60), waiting)
            .await
            .expect("the fake chat was never hit");
    }
}

pub fn http_reply(status: &str, content_type: &str, body: &str) -> Vec<Step> {
    let reply = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    vec![Step::Send(reply)]
}

async fn serve_conn(
    mut socket: TcpStream,
    steps: Vec<Step>,
    hits: Arc<Mutex<Vec<SeenRequest>>>,
    notify: Arc<Notify>,
) {
    let Some(req) = read_request(&mut socket).await else {
        return;
    };
    hits.lock().unwrap().push(req);
    notify.notify_waiters();
    let mut iter = steps.into_iter();
    while let Some(step) = iter.next() {
        match step {
            Step::Send(text) => {
                if socket.write_all(text.as_bytes()).await.is_err() {
                    notify_pending_holds(iter);
                    return;
                }
                let _ = socket.flush().await;
            }
            Step::Sent(ready) => ready.notify_one(),
            Step::Wait(duration) => tokio::time::sleep(duration).await,
            Step::Gate(gate) => gate.notified().await,
            Step::Hold(closed) => {
                let mut buf = [0u8; 64];
                while socket.read(&mut buf).await.is_ok_and(|n| n > 0) {}
                closed.notify_one();
                return;
            }
        }
    }
    let _ = socket.shutdown().await;
}

fn notify_pending_holds(steps: impl IntoIterator<Item = Step>) {
    for step in steps {
        match step {
            Step::Sent(ready) => ready.notify_one(),
            Step::Hold(closed) => closed.notify_one(),
            _ => {}
        }
    }
}

async fn read_request(socket: &mut TcpStream) -> Option<SeenRequest> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let end = loop {
        if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        let read = socket.read(&mut buf).await.ok()?;
        if read == 0 {
            return None;
        }
        raw.extend_from_slice(&buf[..read]);
    };
    let head = String::from_utf8_lossy(&raw[..end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_owned();
    let path = first.next()?.to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_lowercase(), value.trim().to_owned()))
        .collect();
    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = raw[end + 4..].to_vec();
    while body.len() < length {
        let read = socket.read(&mut buf).await.ok()?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&buf[..read]);
    }
    Some(SeenRequest {
        method,
        path,
        headers,
        body,
    })
}
