use std::convert::Infallible;
use std::sync::Arc;

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::{self, Stream};
use tokio::sync::watch;

use crate::snapshot::Snapshot;
use crate::view;

pub(crate) fn stream(
    snapshots: watch::Receiver<Arc<Snapshot>>,
    stop: watch::Receiver<bool>,
    origin: Arc<str>,
    lang: Option<String>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let updates = stream::unfold(
        (snapshots, stop, true),
        move |(mut snapshots, mut stop, first)| {
            let origin = origin.clone();
            let lang = lang.clone();
            async move {
                if !first {
                    tokio::select! {
                        changed = snapshots.changed() => changed.ok()?,
                        _ = stop.wait_for(|stopped| *stopped) => return None,
                    }
                }
                let snapshot = snapshots.borrow_and_update().clone();
                let data = view::json(&snapshot, &origin, lang.as_deref());
                Some((Ok(Event::default().data(data)), (snapshots, stop, false)))
            }
        },
    );
    Sse::new(updates).keep_alive(KeepAlive::default())
}
