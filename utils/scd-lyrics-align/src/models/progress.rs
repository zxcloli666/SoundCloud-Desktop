use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use sc_app::Slice;
use voice_models::{Cancel, Error, Progress, Status, Store};

use crate::types::{LyricsAlignModelError, LyricsAlignModelState, LyricsAlignModelView};

#[derive(Default)]
pub struct DownloadSlot {
    pub cancel: Option<Cancel>,
    pub auto_start_urn: Option<String>,
    pub last_error: Option<LyricsAlignModelError>,
}

pub fn build_snapshot(
    store: &Store,
    id: &str,
    slot: &DownloadSlot,
    slice: &Slice<LyricsAlignModelView>,
) -> LyricsAlignModelView {
    let size = store
        .manifest()
        .get(id)
        .map(|m| m.unpacked_size)
        .unwrap_or(0);
    let (state, done) = if slot.cancel.is_some() {
        (
            LyricsAlignModelState::Downloading,
            slice.get().done_bytes.min(size),
        )
    } else {
        match store.status(id) {
            Ok(Status::Ready) => (LyricsAlignModelState::Ready, size),
            Ok(Status::Partial(done)) => (LyricsAlignModelState::Partial, done.min(size)),
            Ok(Status::Corrupted) => (LyricsAlignModelState::Corrupt, 0),
            Ok(Status::Missing) | Err(_) => (LyricsAlignModelState::Missing, 0),
        }
    };
    LyricsAlignModelView {
        id: id.to_owned(),
        state,
        size_bytes: size,
        done_bytes: done,
        percent: calc_percent(done, size),
        error: slot.last_error,
        pending_urn: slot.auto_start_urn.clone(),
    }
}

pub fn forward_progress(
    rx: Receiver<Progress>,
    slice: Slice<LyricsAlignModelView>,
    slot: Arc<Mutex<DownloadSlot>>,
    id: String,
    total: u64,
) {
    let mut last_pct = u8::MAX;
    let mut last_urn: Option<String> = None;
    let mut last_at = Instant::now() - Duration::from_secs(1);
    for progress in rx {
        let model_total = progress.model_total.max(total);
        let pct = calc_percent(progress.model_done, model_total);
        let done = progress.model_done >= model_total;
        let pending_urn = slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .auto_start_urn
            .clone();
        let urn_changed = pending_urn != last_urn;
        if pct == last_pct
            && !done
            && !urn_changed
            && last_at.elapsed() < Duration::from_millis(500)
        {
            continue;
        }
        last_pct = pct;
        last_urn = pending_urn.clone();
        last_at = Instant::now();
        slice.set_if_changed(LyricsAlignModelView {
            id: id.clone(),
            state: LyricsAlignModelState::Downloading,
            size_bytes: model_total,
            done_bytes: progress.model_done,
            percent: pct,
            error: None,
            pending_urn,
        });
    }
}

pub fn map_model_error(err: &Error) -> LyricsAlignModelError {
    match err {
        Error::Sha256Mismatch { .. } => LyricsAlignModelError::Corrupt,
        Error::Io(_) => LyricsAlignModelError::Io,
        _ => LyricsAlignModelError::Network,
    }
}

pub fn calc_percent(done: u64, total: u64) -> u8 {
    if total == 0 {
        return 0;
    }
    ((done.saturating_mul(100)) / total).min(100) as u8
}
