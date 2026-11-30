use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader as AsyncBufReader};
use tokio::net::TcpListener as TokioTcpListener;

use crate::Inner;

const LOCK_FILE: &str = "instance.lock";
const ENDPOINT_FILE: &str = "instance.endpoint";
const MAX_FRAME_BYTES: usize = 64 * 1024;
const MAX_REPLY_BYTES: u64 = 1024;
const HANDOFF_DEADLINE: Duration = Duration::from_secs(3);
const RETRY_STEP: Duration = Duration::from_millis(25);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
const IO_TIMEOUT: Duration = Duration::from_secs(5);
const READ_TIMEOUT: Duration = Duration::from_secs(2);

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum InstanceError {
    AlreadyRunning,
    Io(io::Error),
    Unreachable(String),
}

impl fmt::Display for InstanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyRunning => f.write_str("another instance is already running"),
            Self::Io(error) => write!(f, "single instance io error: {error}"),
            Self::Unreachable(detail) => write!(f, "running instance did not respond: {detail}"),
        }
    }
}

impl std::error::Error for InstanceError {}

impl From<io::Error> for InstanceError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug)]
pub enum Acquire {
    Primary(InstanceLock),
    Secondary,
}

#[derive(Debug)]
pub struct InstanceLock {
    lock_file: File,
    endpoint_path: PathBuf,
    port: u16,
    token: String,
    listener: Option<TcpListener>,
}

impl InstanceLock {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn endpoint_path(&self) -> &Path {
        &self.endpoint_path
    }

    pub(crate) fn token(&self) -> &str {
        &self.token
    }

    pub(crate) fn take_listener(&mut self) -> Option<TcpListener> {
        self.listener.take()
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.endpoint_path);
        let _ = self.lock_file.unlock();
    }
}

#[derive(Serialize, Deserialize)]
struct Endpoint {
    port: u16,
    token: String,
}

#[derive(Serialize)]
struct HandoffRequest<'a> {
    token: &'a str,
    args: &'a [String],
}

#[derive(Deserialize)]
struct HandoffRequestOwned {
    token: String,
    args: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct HandoffResponse {
    ok: bool,
}

pub fn acquire(data_dir: &Path, args: &[String]) -> Result<Acquire, InstanceError> {
    std::fs::create_dir_all(data_dir)?;
    let lock_path = data_dir.join(LOCK_FILE);
    let endpoint_path = data_dir.join(ENDPOINT_FILE);
    let lock_file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)?;

    match lock_file.try_lock() {
        Ok(()) => return bind_primary(lock_file, endpoint_path).map(Acquire::Primary),
        Err(TryLockError::Error(error)) => return Err(InstanceError::Io(error)),
        Err(TryLockError::WouldBlock) => {}
    }

    let deadline = Instant::now() + HANDOFF_DEADLINE;
    loop {
        let last_error = match forward_to_endpoint(&endpoint_path, args) {
            Ok(()) => return Ok(Acquire::Secondary),
            Err(error) => error,
        };
        match lock_file.try_lock() {
            Ok(()) => return bind_primary(lock_file, endpoint_path).map(Acquire::Primary),
            Err(TryLockError::Error(error)) => return Err(InstanceError::Io(error)),
            Err(TryLockError::WouldBlock) => {}
        }
        if Instant::now() >= deadline {
            return Err(InstanceError::Unreachable(last_error));
        }
        std::thread::sleep(RETRY_STEP);
    }
}

fn bind_primary(lock_file: File, endpoint_path: PathBuf) -> Result<InstanceLock, InstanceError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let token = random_hex();
    let endpoint = Endpoint {
        port,
        token: token.clone(),
    };
    let bytes = serde_json::to_vec(&endpoint).expect("endpoint serializes");
    write_private_atomic(&endpoint_path, &bytes)?;
    Ok(InstanceLock {
        lock_file,
        endpoint_path,
        port,
        token,
        listener: Some(listener),
    })
}

fn write_private_atomic(path: &Path, content: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("endpoint path has no parent directory"))?;
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{ENDPOINT_FILE}.{pid}.{seq}.tmp"));

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let write_result = options.open(&tmp).and_then(|mut file| {
        file.write_all(content)?;
        file.flush()
    });
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&tmp);
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

fn forward_to_endpoint(endpoint_path: &Path, args: &[String]) -> Result<(), String> {
    let bytes = std::fs::read(endpoint_path).map_err(|e| e.to_string())?;
    let endpoint: Endpoint = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, endpoint.port));
    let mut stream =
        TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|e| e.to_string())?;

    let mut payload = serde_json::to_vec(&HandoffRequest {
        token: &endpoint.token,
        args,
    })
    .map_err(|e| e.to_string())?;
    payload.push(b'\n');
    stream.write_all(&payload).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;

    let mut reply = String::new();
    BufReader::new(stream.take(MAX_REPLY_BYTES))
        .read_line(&mut reply)
        .map_err(|e| e.to_string())?;
    let response: HandoffResponse =
        serde_json::from_str(reply.trim()).map_err(|e| e.to_string())?;
    if response.ok {
        Ok(())
    } else {
        Err("primary instance rejected the handoff".to_owned())
    }
}

pub(crate) async fn serve(listener: TokioTcpListener, token: String, inner: Arc<Inner>) {
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let token = token.clone();
                let inner = Arc::clone(&inner);
                tokio::spawn(async move {
                    handle_client(stream, token, inner).await;
                });
            }
            Err(error) => {
                tracing::warn!(%error, "single-instance accept failed");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

async fn handle_client(stream: tokio::net::TcpStream, expected: String, inner: Arc<Inner>) {
    let (reader, mut writer) = stream.into_split();
    let mut reader = AsyncBufReader::new(reader.take(MAX_FRAME_BYTES as u64));
    let mut line = String::new();
    let read = tokio::time::timeout(READ_TIMEOUT, reader.read_line(&mut line)).await;
    let Ok(Ok(count)) = read else {
        let _ = write_reply(&mut writer, false).await;
        return;
    };
    if count == 0 || !line.ends_with('\n') {
        let _ = write_reply(&mut writer, false).await;
        return;
    }
    let Ok(request) = serde_json::from_str::<HandoffRequestOwned>(line.trim_end()) else {
        let _ = write_reply(&mut writer, false).await;
        return;
    };
    if !same_token(&request.token, &expected) {
        tracing::warn!("rejected unauthenticated single-instance message");
        let _ = write_reply(&mut writer, false).await;
        return;
    }
    inner.handle_second_instance(&request.args);
    let _ = write_reply(&mut writer, true).await;
}

async fn write_reply(writer: &mut tokio::net::tcp::OwnedWriteHalf, ok: bool) -> io::Result<()> {
    let mut payload = serde_json::to_vec(&HandoffResponse { ok }).expect("reply serializes");
    payload.push(b'\n');
    writer.write_all(&payload).await?;
    writer.flush().await
}

fn same_token(left: &str, right: &str) -> bool {
    left.as_bytes().ct_eq(right.as_bytes()).into()
}

fn random_hex() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the os has no random source");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
