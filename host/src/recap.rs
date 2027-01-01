use sc_api::Api;
use sc_app::{App, Builder, Change};
use sc_pay::Pay;
use sc_recap::{RecapDeps, RecapHandle, RecapState};
use tokio::task::AbortHandle;

pub fn register(app: &mut Builder, api: Api) -> RecapHandle {
    sc_recap::register(app, RecapDeps { api })
}

pub fn bind(app: &App, payments: bool) -> Option<AbortHandle> {
    sc_recap::bind(app);
    if !payments {
        return None;
    }
    let app = app.clone();
    let rt = app.runtime().clone();
    Some(
        rt.spawn(async move {
            let mut last = sync_pay_window(&app);
            let mut rx = app.store().bus().subscribe();
            loop {
                match rx.recv().await {
                    Ok(Change::Slice(slice)) if slice.key.as_ref() == sc_recap::SLICE_KEY => {
                        let next = read_window_year(&app);
                        if next != last {
                            last = next;
                            app.state::<Pay>().set_recap_window(next);
                        }
                    }
                    Ok(_) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        let next = read_window_year(&app);
                        if next != last {
                            last = next;
                            app.state::<Pay>().set_recap_window(next);
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        })
        .abort_handle(),
    )
}

fn sync_pay_window(app: &App) -> Option<i32> {
    let year = read_window_year(app);
    app.state::<Pay>().set_recap_window(year);
    year
}

fn read_window_year(app: &App) -> Option<i32> {
    let slice = app.store().get(sc_recap::SLICE_KEY)?;
    serde_json::from_value::<RecapState>((*slice.value).clone())
        .ok()
        .and_then(|s| s.window_year)
}
