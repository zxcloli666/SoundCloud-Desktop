use sc_app::{App, Change, Store};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

pub(crate) enum Batch {
    Keys(Vec<String>),
    All,
}

pub(crate) fn main_visible(app: &App) -> bool {
    app.drawing() && app.window().read(|window| window.visible)
}

impl Batch {
    pub(crate) fn main_reopened(&self, app: &App, visible: &mut bool) -> bool {
        if matches!(self, Self::Keys(keys) if !keys.iter().any(|key| key == sc_app::WINDOW_KEY)) {
            return false;
        }
        let was_visible = *visible;
        *visible = main_visible(app);
        *visible && !was_visible
    }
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
                    let batch = match msg {
                        Ok(Change::Slice(changed)) => collect_batch(changed.key.to_string(), rx),
                        Ok(Change::Event(_)) => continue,
                        Err(RecvError::Closed) => return,
                        Err(RecvError::Lagged(_)) => Batch::All,
                    };
                    if !*drawing.borrow_and_update() {
                        bus = None;
                        dirty = true;
                        continue;
                    }
                    if matches!(batch, Batch::All) {
                        bus = Some(store.bus().subscribe());
                    }
                    on_batch(batch);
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

fn collect_batch(first: String, rx: &mut tokio::sync::broadcast::Receiver<Change>) -> Batch {
    use tokio::sync::broadcast::error::TryRecvError;
    let mut keys = vec![first];
    for _ in 1..=256 {
        match rx.try_recv() {
            Ok(Change::Slice(slice)) => keys.push(slice.key.to_string()),
            Ok(Change::Event(_)) => {}
            Err(TryRecvError::Lagged(_)) => return Batch::All,
            Err(TryRecvError::Empty | TryRecvError::Closed) => return Batch::Keys(keys),
        }
    }
    Batch::All
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lost_changes_during_drain_force_a_full_refresh() {
        let (tx, mut rx) = tokio::sync::broadcast::channel(1);
        assert!(matches!(collect_batch("a".into(), &mut rx), Batch::Keys(keys) if keys == ["a"]));
        for _ in 0..2 {
            assert!(
                tx.send(Change::Event(sc_rpc::EventMsg {
                    name: "test".into(),
                    payload: serde_json::Value::Null.into(),
                }))
                .is_ok()
            );
        }
        assert!(matches!(collect_batch("a".into(), &mut rx), Batch::All));
    }
}
