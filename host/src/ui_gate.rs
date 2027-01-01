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
    drawing: watch::Receiver<bool>,
    on_batch: impl FnMut(Batch),
) {
    run_projection_with_pause(store, drawing, on_batch, || {}).await;
}

pub(crate) async fn run_projection_with_pause(
    store: Store,
    mut drawing: watch::Receiver<bool>,
    mut on_batch: impl FnMut(Batch),
    mut on_pause: impl FnMut(),
) {
    let visible = *drawing.borrow();
    let mut bus = visible.then(|| store.bus().subscribe());
    let mut dirty = !visible;
    if visible {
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
                        on_pause();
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
                        on_pause();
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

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

    #[tokio::test]
    async fn pause_hook_runs_when_drawing_stops() {
        let store = Store::new(16);
        let (tx, rx) = watch::channel(true);
        let paused = Arc::new(AtomicBool::new(false));
        let reopened = Arc::new(AtomicBool::new(false));
        let paused_hook = Arc::clone(&paused);
        let reopened_hook = Arc::clone(&reopened);

        let task = tokio::spawn(async move {
            run_projection_with_pause(
                store,
                rx,
                move |batch| {
                    if matches!(batch, Batch::All) {
                        reopened_hook.store(true, Ordering::Relaxed);
                    }
                },
                move || {
                    paused_hook.store(true, Ordering::Relaxed);
                },
            )
            .await;
        });

        tokio::task::yield_now().await;
        tx.send(false).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        assert!(paused.load(Ordering::Relaxed));

        tx.send(true).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        assert!(reopened.load(Ordering::Relaxed));
        task.abort();
    }

    #[tokio::test]
    async fn projection_started_visible_refreshes_immediately() {
        let store = Store::new(16);
        let (_tx, rx) = watch::channel(true);
        let refreshed = Arc::new(AtomicBool::new(false));
        let hook = Arc::clone(&refreshed);

        let task = tokio::spawn(async move {
            run_projection(store, rx, move |batch| {
                if matches!(batch, Batch::All) {
                    hook.store(true, Ordering::Relaxed);
                }
            })
            .await;
        });

        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        assert!(refreshed.load(Ordering::Relaxed));
        task.abort();
    }

    #[tokio::test]
    async fn projection_started_hidden_refreshes_when_shown() {
        let store = Store::new(16);
        let (tx, rx) = watch::channel(false);
        let refreshed = Arc::new(AtomicBool::new(false));
        let hook = Arc::clone(&refreshed);

        let task = tokio::spawn(async move {
            run_projection(store, rx, move |batch| {
                if matches!(batch, Batch::All) {
                    hook.store(true, Ordering::Relaxed);
                }
            })
            .await;
        });

        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        tx.send(true).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        assert!(refreshed.load(Ordering::Relaxed));
        task.abort();
    }
}
