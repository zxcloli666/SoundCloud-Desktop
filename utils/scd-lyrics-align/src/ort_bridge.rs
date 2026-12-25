extern crate sherpa_onnx_sys as _;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;

const IDLE_UNLOAD: Duration = Duration::from_secs(150);

unsafe extern "system" {
    fn OrtGetApiBase() -> *const ort::sys::OrtApiBase;
}

static ORT_READY: OnceLock<Result<(), String>> = OnceLock::new();

pub fn init_ort() -> Result<(), String> {
    ORT_READY
        .get_or_init(|| unsafe {
            let base = OrtGetApiBase();
            if base.is_null() {
                return Err("OrtGetApiBase returned null".to_owned());
            }
            let get_api = (*base).GetApi;
            let api_ptr = get_api(ort::sys::ORT_API_VERSION);
            if api_ptr.is_null() {
                return Err(format!(
                    "linked ONNX Runtime does not support API version {}",
                    ort::sys::ORT_API_VERSION
                ));
            }
            ort::set_api(*api_ptr);
            Ok(())
        })
        .clone()
}

pub fn thread_cap() -> usize {
    let logical = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(2);
    (logical / 2).clamp(1, 4)
}

struct CachedSession {
    path: PathBuf,
    session: Session,
    last_used: Instant,
}

#[derive(Default)]
pub struct SessionCache {
    inner: Mutex<Option<CachedSession>>,
}

impl SessionCache {
    pub fn with_session<T>(
        &self,
        model_path: &Path,
        f: impl FnOnce(&mut Session) -> Result<T, String>,
    ) -> Result<T, String> {
        init_ort()?;
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let reload = match guard.as_ref() {
            Some(cached) => cached.path != model_path,
            None => true,
        };
        if reload {
            *guard = None;
            let threads = thread_cap();
            let session = Session::builder()
                .map_err(|e| format!("ort builder: {e}"))?
                .with_optimization_level(GraphOptimizationLevel::Level3)
                .map_err(|e| format!("ort opt: {e}"))?
                .with_intra_threads(threads)
                .map_err(|e| format!("ort intra threads: {e}"))?
                .with_inter_threads(1)
                .map_err(|e| format!("ort inter threads: {e}"))?
                .with_intra_op_spinning(false)
                .map_err(|e| format!("ort intra spin: {e}"))?
                .with_inter_op_spinning(false)
                .map_err(|e| format!("ort inter spin: {e}"))?
                .commit_from_file(model_path)
                .map_err(|e| format!("ort load model: {e}"))?;
            *guard = Some(CachedSession {
                path: model_path.to_path_buf(),
                session,
                last_used: Instant::now(),
            });
        }
        let cached = guard.as_mut().unwrap();
        let out = f(&mut cached.session);
        cached.last_used = Instant::now();
        out
    }

    pub fn unload_if_idle(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard
            .as_ref()
            .is_some_and(|cached| cached.last_used.elapsed() >= IDLE_UNLOAD)
        {
            *guard = None;
        }
    }

    pub fn clear(&self) {
        *self.inner.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_linked_sherpa_onnx_runtime_api() {
        init_ort().expect("OrtGetApiBase from sherpa-onnx-sys must resolve");
        assert!((1..=4).contains(&thread_cap()));
    }
}
