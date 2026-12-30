use std::sync::Arc;
use std::sync::atomic::Ordering;

use tokio::task;

use super::core::Core;
use crate::decode::{ActiveSource, AnalysisCache, ByteStream, Bytes, resolve_gain_checked};
use crate::silence;

pub(super) fn spawn_stream_completion(
    core: &Arc<Core>,
    generation: u64,
    stream: &dyn ByteStream,
    cache: Option<AnalysisCache>,
    needs_gain: bool,
) {
    let Some(mut rx) = stream.on_complete() else {
        return;
    };
    let weak = Arc::downgrade(core);
    tokio::spawn(async move {
        let final_path = loop {
            if let Some(result) = rx.borrow_and_update().clone() {
                match result {
                    Ok(path) => break path,
                    Err(_) => return,
                }
            }
            if rx.changed().await.is_err() {
                return;
            }
            if weak
                .upgrade()
                .is_none_or(|c| c.load_gen.load(Ordering::Relaxed) != generation)
            {
                return;
            }
        };

        let Some(core) = weak.upgrade() else {
            return;
        };
        if core.load_gen.load(Ordering::Relaxed) != generation {
            return;
        }

        let weak_blocking = Arc::downgrade(&core);
        let result = task::spawn_blocking(move || {
            let bytes: Bytes = std::fs::read(&final_path).ok()?.into();
            let still_current = || {
                weak_blocking
                    .upgrade()
                    .is_some_and(|c| c.load_gen.load(Ordering::Relaxed) == generation)
            };
            if !still_current() {
                return None;
            }
            let gain = if needs_gain {
                resolve_gain_checked(&bytes, cache.as_ref(), still_current).ok()
            } else {
                None
            };
            Some((bytes, gain))
        })
        .await
        .ok()
        .flatten();

        let Some((bytes, _gain)) = result else {
            return;
        };
        if core.load_gen.load(Ordering::Relaxed) != generation {
            return;
        }
        *core.active_source.lock().unwrap() = Some(ActiveSource::Bytes(bytes));
        // Keep the live player's gain unchanged: applying normalization here
        // made tracks suddenly get quieter a second after playback started.
        // The computed gain was persisted in the analysis cache and will be
        // applied from the start on the next load.
        silence::scan(&core);
    });
}
