mod fetch;
mod progress;

use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{Event, Slice};
use sc_net::Net;
use tokio::runtime::Handle;
use voice_models::{Cancel, Error, Options, Progress, Status, Store};

use crate::manifest::{ModelSpec, embedded_manifest};
use crate::ort_bridge::SessionCache;
use crate::types::{
    LyricsAlignModelError, LyricsAlignModelState, LyricsAlignModelView, LyricsAlignNotice,
};

use fetch::NetFetch;
use progress::{DownloadSlot, build_snapshot, calc_percent, forward_progress, map_model_error};

const BUSY_WAIT: Duration = Duration::from_millis(100);
const BUSY_TRIES: u32 = 50;

type ReadyCallback = Arc<dyn Fn(String) + Send + Sync>;

pub struct ModelManager {
    store: Arc<Store>,
    spec: ModelSpec,
    slice: Slice<LyricsAlignModelView>,
    notice: Event<LyricsAlignNotice>,
    sessions: Arc<SessionCache>,
    slot: Arc<Mutex<DownloadSlot>>,
    on_ready: Mutex<Option<ReadyCallback>>,
}

impl ModelManager {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        root: PathBuf,
        storage_base: &str,
        net: Net,
        rt: Handle,
        spec: ModelSpec,
        slice: Slice<LyricsAlignModelView>,
        notice: Event<LyricsAlignNotice>,
        sessions: Arc<SessionCache>,
    ) -> Arc<Self> {
        let fetch = Arc::new(NetFetch {
            net,
            rt: rt.clone(),
        });
        let manifest = embedded_manifest(storage_base);
        let store = Arc::new(Store::with_manifest(
            root,
            manifest,
            fetch,
            Options::default(),
        ));
        let retired = store.clone();
        rt.spawn_blocking(move || retired.drop_retired());
        let mgr = Arc::new(Self {
            store,
            spec,
            slice,
            notice,
            sessions,
            slot: Arc::new(Mutex::new(DownloadSlot::default())),
            on_ready: Mutex::new(None),
        });
        mgr.publish_snapshot();
        mgr
    }

    pub fn set_on_ready(&self, cb: ReadyCallback) {
        *self.on_ready.lock().unwrap_or_else(PoisonError::into_inner) = Some(cb);
    }

    pub fn spec(&self) -> &ModelSpec {
        &self.spec
    }

    pub fn is_ready(&self) -> bool {
        matches!(self.store.status(self.spec.id), Ok(Status::Ready))
    }

    pub fn model_dir(&self) -> Option<PathBuf> {
        self.is_ready()
            .then(|| self.store.model_dir(self.spec.id).ok())
            .flatten()
    }

    pub fn pending_auto_start_urn(&self) -> Option<String> {
        self.slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .auto_start_urn
            .clone()
    }

    pub fn start_download(self: &Arc<Self>, auto_start_urn: Option<String>) -> Result<(), String> {
        let model = self
            .store
            .manifest()
            .get(self.spec.id)
            .map_err(|e| e.to_string())?;
        if self.is_ready() {
            if let Some(urn) = auto_start_urn {
                self.fire_ready(urn);
            }
            self.publish_snapshot();
            return Ok(());
        }
        let initial_done = match self.store.status(self.spec.id) {
            Ok(Status::Partial(done)) => done.min(model.unpacked_size),
            _ => 0,
        };
        let cancel = {
            let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
            if slot.cancel.is_some() {
                if auto_start_urn.is_some() {
                    slot.auto_start_urn = auto_start_urn;
                    drop(slot);
                    self.publish_snapshot();
                }
                return Ok(());
            }
            let cancel = Cancel::new();
            slot.cancel = Some(cancel.clone());
            slot.auto_start_urn = auto_start_urn.clone();
            slot.last_error = None;
            cancel
        };
        let total = model.unpacked_size;
        self.slice.set_if_changed(LyricsAlignModelView {
            id: self.spec.id.to_owned(),
            state: LyricsAlignModelState::Downloading,
            size_bytes: total,
            done_bytes: initial_done,
            percent: calc_percent(initial_done, total),
            error: None,
            pending_urn: auto_start_urn,
        });
        let mgr = self.clone();
        if let Err(err) = std::thread::Builder::new()
            .name("lyrics-align-model".into())
            .spawn(move || mgr.run_download(&cancel, total))
        {
            let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
            slot.cancel = None;
            slot.auto_start_urn = None;
            drop(slot);
            self.publish_snapshot();
            return Err(err.to_string());
        }
        Ok(())
    }

    pub fn cancel_download(&self) {
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        slot.auto_start_urn = None;
        if let Some(cancel) = &slot.cancel {
            cancel.cancel();
        }
        drop(slot);
        self.publish_snapshot();
    }

    pub fn delete_model(&self) -> Result<(), String> {
        self.cancel_download();
        self.sessions.clear();
        let mut tries = 0;
        let result = loop {
            match self.store.delete(self.spec.id) {
                Err(Error::Busy(_)) if tries < BUSY_TRIES => {
                    tries += 1;
                    std::thread::sleep(BUSY_WAIT);
                }
                other => break other,
            }
        };
        if let Err(err) = result {
            self.notice.emit(&LyricsAlignNotice::ModelDeleteFailed);
            self.publish_snapshot();
            return Err(err.to_string());
        }
        self.slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .last_error = None;
        self.publish_snapshot();
        Ok(())
    }

    fn run_download(&self, cancel: &Cancel, total: u64) {
        let (tx, rx) = channel::<Progress>();
        let slice = self.slice.clone();
        let slot = self.slot.clone();
        let id = self.spec.id.to_owned();
        let reporter = std::thread::Builder::new()
            .name("lyrics-align-progress".into())
            .spawn(move || forward_progress(rx, slice, slot, id, total));
        let result = self.store.install(self.spec.id, cancel, Some(&tx));
        drop(tx);
        if let Ok(reporter) = reporter {
            let _ = reporter.join();
        }
        let (auto_start, error_kind) = {
            let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
            slot.cancel = None;
            let urn = slot.auto_start_urn.take();
            let err_kind = match &result {
                Ok(()) | Err(Error::Cancelled) => None,
                Err(err) => Some(map_model_error(err)),
            };
            slot.last_error = err_kind;
            (urn, err_kind)
        };
        self.publish_snapshot();
        match result {
            Ok(()) => {
                if let Some(urn) = auto_start {
                    self.fire_ready(urn);
                }
            }
            Err(Error::Cancelled) => {}
            Err(error) => {
                let kind = error_kind.unwrap_or(LyricsAlignModelError::Network);
                tracing::warn!(model = self.spec.id, %error, "lyrics align model download failed");
                self.notice
                    .emit(&LyricsAlignNotice::ModelDownloadFailed { error: kind });
            }
        }
    }

    fn fire_ready(&self, urn: String) {
        if let Some(cb) = self
            .on_ready
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
        {
            cb(urn);
        }
    }

    pub fn publish_snapshot(&self) {
        let view = {
            let slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
            build_snapshot(&self.store, self.spec.id, &slot, &self.slice)
        };
        self.slice.set_if_changed(view);
    }
}
