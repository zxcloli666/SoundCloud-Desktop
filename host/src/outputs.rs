use sc_app::{App, Change, WINDOW_KEY};
use serde_json::Value;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub fn refresh_on_focus(app: &App) -> AbortHandle {
    let mut bus = app.store().bus().subscribe();
    let app = app.clone();
    let runtime = app.runtime().clone();
    runtime
        .spawn(async move {
            let mut focused = app.window().get().focused;
            loop {
                match bus.recv().await {
                    Ok(Change::Slice(slice)) if &*slice.key == WINDOW_KEY => {}
                    Ok(_) => continue,
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
                let now = app.window().get().focused;
                if now && !focused {
                    let _ = app.dispatch("output.list", Value::Null).await;
                }
                focused = now;
            }
        })
        .abort_handle()
}
