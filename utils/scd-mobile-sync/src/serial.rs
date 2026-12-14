use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::bundle::Bundle;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct StoredState {
    highest_serial: i64,
    #[serde(default)]
    bundle: Option<Bundle>,
}

#[derive(Clone, Debug)]
pub struct SerialStore {
    path: PathBuf,
}

impl SerialStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn highest_serial(&self) -> i64 {
        self.load().map(|s| s.highest_serial).unwrap_or(0)
    }

    pub fn cached_bundle(&self) -> Option<Bundle> {
        self.load().and_then(|s| s.bundle)
    }

    pub fn record(&self, bundle: &Bundle) -> io::Result<()> {
        let mut state = self.load().unwrap_or_default();
        if bundle.serial > state.highest_serial {
            state.highest_serial = bundle.serial;
        }
        state.bundle = Some(bundle.clone());
        self.save(&state)
    }

    fn load(&self) -> Option<StoredState> {
        let bytes = fs::read(&self.path).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    fn save(&self, state: &StoredState) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(state)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, &self.path)
    }
}
