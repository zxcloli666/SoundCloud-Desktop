use sc_app::{Change, Store};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

pub(crate) enum Batch {
    Keys(Vec<String>),
    All,
}

pub(crate) async fn run_projection(
    store: Store,
    mut drawing: watch::Receiver<bool>,
    mut on_batch: impl FnMut(Batch),
) {
    let mut bus = (*drawing.borrow()).then(|| store.bus().subscribe());
    let mut dirty = bus.is_none();
    if bus.is_some() {
        on_batch(Batch::All);
    }
    loop {
        if let Some(rx) = bus.as_mut() {
            tokio::select! {
                biased;
                changed = drawing.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    if !*drawing.borrow_and_update() {
                        bus = None;
                        dirty = true;
                    }
                }
                msg = rx.recv() => {
                    let first = match msg {
                        Ok(Change::Slice(changed)) => Some(changed.key.to_string()),
                        Ok(Change::Event(_)) => continue,
                        Err(RecvError::Closed) => return,
                        Err(RecvError::Lagged(_)) => None,
                    };
                    let mut all = first.is_none();
                    let mut keys = Vec::new();
                    if let Some(key) = first {
                        keys.push(key);
                    }
                    while let Ok(next) = rx.try_recv() {
                        if let Change::Slice(changed) = next {
                            keys.push(changed.key.to_string());
                        }
                    }
                    if keys.len() > 256 {
                        all = true;
                    }
                    if !*drawing.borrow_and_update() {
                        bus = None;
                        dirty = true;
                        continue;
                    }
                    if all {
                        on_batch(Batch::All);
                    } else if !keys.is_empty() {
                        on_batch(Batch::Keys(keys));
                    }
                }
            }
        } else {
            if drawing.changed().await.is_err() {
                return;
            }
            if *drawing.borrow_and_update() {
                bus = Some(store.bus().subscribe());
                if dirty {
                    dirty = false;
                    on_batch(Batch::All);
                }
            }
        }
    }
}
