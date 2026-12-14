use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use sc_net::wreq;
use tokio::runtime::Handle;
use tokio::sync::Mutex as AsyncMutex;
use tokio_util::sync::CancellationToken;
use voice_models::{Status, Store};

use crate::hw::{VoiceGpuBackend, detect_hardware};

const IDLE_UNLOAD: Duration = Duration::from_secs(300);
const IDLE_CHECK: Duration = Duration::from_secs(30);
const HEALTH_WAIT: Duration = Duration::from_secs(60);
const HEALTH_POLL: Duration = Duration::from_millis(200);
const CTX_SIZE: &str = "8192";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlamaEndpoint {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlamaState {
    pub running: bool,
    pub model: Option<String>,
    pub engine_available: bool,
}

pub struct LlamaLease {
    runner: Arc<LlamaRunner>,
}

impl Drop for LlamaLease {
    fn drop(&mut self) {
        self.runner.active_streams.fetch_sub(1, Ordering::AcqRel);
        let mut slot = self
            .runner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(running) = slot.as_mut() {
            running.last_used = Instant::now();
        }
    }
}

struct RunningLlama {
    child: Child,
    model_id: String,
    endpoint: LlamaEndpoint,
    last_used: Instant,
}

pub struct LlamaRunner {
    store: Arc<Store>,
    http: wreq::Client,
    state: Mutex<Option<RunningLlama>>,
    start_lock: AsyncMutex<()>,
    shutdown_flag: AtomicBool,
    active_streams: AtomicUsize,
    on_change: Arc<dyn Fn(LlamaState) + Send + Sync>,
    watchdog: Mutex<Option<tokio::task::AbortHandle>>,
}

impl LlamaRunner {
    pub fn new(
        store: Arc<Store>,
        http: wreq::Client,
        rt: &Handle,
        on_change: Arc<dyn Fn(LlamaState) + Send + Sync>,
    ) -> Arc<Self> {
        let runner = Arc::new(Self {
            store,
            http,
            state: Mutex::new(None),
            start_lock: AsyncMutex::new(()),
            shutdown_flag: AtomicBool::new(false),
            active_streams: AtomicUsize::new(0),
            on_change,
            watchdog: Mutex::new(None),
        });
        let weak = Arc::downgrade(&runner);
        let handle = rt
            .spawn(async move {
                loop {
                    tokio::time::sleep(IDLE_CHECK).await;
                    let Some(this) = weak.upgrade() else {
                        return;
                    };
                    this.unload_if_idle();
                }
            })
            .abort_handle();
        *runner
            .watchdog
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(handle);
        runner
    }

    pub fn snapshot(&self) -> LlamaState {
        let mut slot = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(running) = slot.as_mut()
            && running.child.try_wait().ok().flatten().is_some()
        {
            *slot = None;
        }
        LlamaState {
            running: slot.is_some(),
            model: slot.as_ref().map(|r| r.model_id.clone()),
            engine_available: find_binary(&self.store).is_some(),
        }
    }

    pub fn stop(&self) {
        let prev = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(mut running) = prev {
            kill_child(&mut running.child);
            (self.on_change)(self.snapshot());
        }
    }

    pub fn stop_if_model(&self, model_id: &str) {
        let prev = {
            let mut slot = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if slot.as_ref().is_some_and(|r| r.model_id == model_id) {
                slot.take()
            } else {
                None
            }
        };
        if let Some(mut running) = prev {
            kill_child(&mut running.child);
            (self.on_change)(self.snapshot());
        }
    }

    pub fn shutdown(&self) {
        self.shutdown_flag.store(true, Ordering::Release);
        if let Some(handle) = self
            .watchdog
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            handle.abort();
        }
        self.stop();
    }

    pub async fn ensure_running(
        self: &Arc<Self>,
        model_id: &str,
        cancel: &CancellationToken,
    ) -> Result<(LlamaEndpoint, LlamaLease), &'static str> {
        let _guard = tokio::select! {
            () = cancel.cancelled() => return Err("cancelled"),
            guard = self.start_lock.lock() => guard,
        };
        if self.shutdown_flag.load(Ordering::Acquire) {
            return Err("cancelled");
        }
        let stopped_old = {
            let mut slot = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(running) = slot.as_mut() {
                if running.child.try_wait().ok().flatten().is_some() {
                    *slot = None;
                    true
                } else if running.model_id == model_id {
                    running.last_used = Instant::now();
                    self.active_streams.fetch_add(1, Ordering::AcqRel);
                    return Ok((
                        running.endpoint.clone(),
                        LlamaLease {
                            runner: Arc::clone(self),
                        },
                    ));
                } else if let Some(mut old) = slot.take() {
                    kill_child(&mut old.child);
                    true
                } else {
                    false
                }
            } else {
                false
            }
        };
        if stopped_old {
            (self.on_change)(self.snapshot());
        }
        let binary = find_binary(&self.store).ok_or("llama_engine_missing")?;
        let gguf = find_gguf(&self.store, model_id).ok_or("model_not_ready")?;
        let port = pick_port().ok_or("unavailable")?;
        let api_key = random_token();
        let gpu_layers = match detect_hardware().backend {
            VoiceGpuBackend::Metal | VoiceGpuBackend::Cuda | VoiceGpuBackend::Vulkan => "99",
            VoiceGpuBackend::Cpu => "0",
        };
        let mut cmd = Command::new(&binary);
        cmd.args([
            "--model",
            &gguf.to_string_lossy(),
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--ctx-size",
            CTX_SIZE,
            "--jinja",
            "--reasoning-budget",
            "0",
            "--n-gpu-layers",
            gpu_layers,
        ])
        .env("LLAMA_API_KEY", &api_key)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        if let Some(dir) = binary.parent() {
            cmd.current_dir(dir);
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|_| "llama_start_failed")?;
        let endpoint = LlamaEndpoint {
            base_url: format!("http://127.0.0.1:{port}/v1"),
            api_key: api_key.clone(),
            model: model_id.to_owned(),
        };
        let health_url = format!("http://127.0.0.1:{port}/health");
        if let Err(code) = wait_healthy(&self.http, &health_url, &mut child, cancel).await {
            kill_child(&mut child);
            return Err(code);
        }
        {
            let mut slot = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if self.shutdown_flag.load(Ordering::Acquire) {
                kill_child(&mut child);
                return Err("cancelled");
            }
            if let Some(mut old) = slot.replace(RunningLlama {
                child,
                model_id: model_id.to_owned(),
                endpoint: endpoint.clone(),
                last_used: Instant::now(),
            }) {
                kill_child(&mut old.child);
            }
            self.active_streams.fetch_add(1, Ordering::AcqRel);
        }
        (self.on_change)(self.snapshot());
        Ok((
            endpoint,
            LlamaLease {
                runner: Arc::clone(self),
            },
        ))
    }

    fn unload_if_idle(&self) {
        let mut changed = false;
        {
            let mut slot = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(running) = slot.as_mut() {
                if running.child.try_wait().ok().flatten().is_some() {
                    *slot = None;
                    changed = true;
                } else if self.active_streams.load(Ordering::Acquire) == 0
                    && running.last_used.elapsed() >= IDLE_UNLOAD
                    && let Some(mut dead) = slot.take()
                {
                    kill_child(&mut dead.child);
                    changed = true;
                }
            }
        }
        if changed {
            (self.on_change)(self.snapshot());
        }
    }
}

impl Drop for LlamaRunner {
    fn drop(&mut self) {
        if let Some(handle) = self
            .watchdog
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            handle.abort();
        }
        if let Some(mut running) = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            kill_child(&mut running.child);
        }
    }
}

fn kill_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

async fn wait_healthy(
    http: &wreq::Client,
    url: &str,
    child: &mut Child,
    cancel: &CancellationToken,
) -> Result<(), &'static str> {
    let deadline = tokio::time::Instant::now() + HEALTH_WAIT;
    loop {
        if cancel.is_cancelled() {
            return Err("cancelled");
        }
        if child.try_wait().ok().flatten().is_some() {
            return Err("llama_start_failed");
        }
        if let Ok(resp) = http.get(url).timeout(Duration::from_secs(2)).send().await
            && resp.status().is_success()
        {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err("llama_start_timeout");
        }
        tokio::select! {
            () = cancel.cancelled() => return Err("cancelled"),
            () = tokio::time::sleep(HEALTH_POLL) => {}
        }
    }
}

pub fn find_binary(store: &Store) -> Option<PathBuf> {
    if let Ok(raw) = std::env::var("SCD_LLAMA_SERVER") {
        let path = PathBuf::from(raw);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = binary_name();
    if let Some(engine_id) = voice_engine::llm_engine(store)
        && matches!(store.status(engine_id), Ok(Status::Ready))
        && let Ok(dir) = store.model_dir(engine_id)
    {
        let candidate = dir.join(exe);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    find_on_path(exe)
}

fn find_gguf(store: &Store, model_id: &str) -> Option<PathBuf> {
    if !matches!(store.status(model_id), Ok(Status::Ready)) {
        return None;
    }
    let dir = store.model_dir(model_id).ok()?;
    first_gguf(&dir)
}

fn first_gguf(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
        {
            return Some(path);
        }
    }
    None
}

fn binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let full = dir.join(name);
        if full.is_file() {
            return Some(full);
        }
    }
    None
}

fn pick_port() -> Option<u16> {
    TcpListener::bind("127.0.0.1:0")
        .ok()
        .and_then(|l| l.local_addr().ok())
        .map(|a| a.port())
}

fn random_token() -> String {
    let mut bytes = [0u8; 16];
    let _ = getrandom::fill(&mut bytes);
    let mut out = String::with_capacity(32);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}
