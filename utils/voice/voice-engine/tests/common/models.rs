use std::path::PathBuf;
use std::sync::Arc;

use voice_models::{Fetch, FetchError, Response, Store};

struct NoFetch;

impl Fetch for NoFetch {
    fn get(&self, _: &str, _: u64) -> Result<Response, FetchError> {
        Err(FetchError::Network("no network in tests".into()))
    }
}

pub fn models_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.cache/store")
}

pub fn store(root: PathBuf) -> Arc<Store> {
    Arc::new(Store::new(root, Arc::new(NoFetch)))
}

pub fn models_ready() -> bool {
    let store = store(models_root());
    let ok = [voice_engine::VAD, voice_engine::ASR_RU]
        .iter()
        .all(|id| matches!(store.status(id), Ok(voice_models::Status::Ready)));
    if !ok {
        if std::env::var_os("CI").is_some_and(|v| !v.is_empty()) {
            panic!("models are not in {}", models_root().display());
        }
        eprintln!("models are not in {}, skipped", models_root().display());
    }
    ok
}
