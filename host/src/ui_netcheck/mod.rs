mod build;
mod types;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{App, Builder, Slice};
use sc_i18n::Lang;
use sc_netcheck::model::NetCheckState;
use sc_netcheck::{NetCheck, Os, is_stale};
use sc_rpc::RpcError;
use sc_settings::{Language, SettingsHandle};
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use build::build_view;
pub use types::{
    NetCheckChip, NetCheckChipKind, NetCheckChipTone, NetCheckManual, NetCheckRow, NetCheckUi,
};

pub const UI_NETCHECK_KEY: &str = "ui.netcheck";

#[derive(Default)]
struct State {
    open: bool,
    failed: bool,
}

#[derive(Clone)]
struct Controller {
    state: Arc<Mutex<State>>,
    slice: Slice<NetCheckUi>,
}

pub fn register(app: &mut Builder) -> Slice<NetCheckUi> {
    let slice = app.slice(UI_NETCHECK_KEY, NetCheckUi::default());
    let controller = Controller {
        state: Arc::new(Mutex::new(State::default())),
        slice: slice.clone(),
    };
    app.provide(controller);
    app.method("ui.netcheck_open", open);
    app.method("ui.netcheck_close", close);
    app.method("ui.netcheck_run", run);
    slice
}

pub fn bind(app: &App) -> AbortHandle {
    let drawing = app.watch_drawing();
    if *drawing.borrow() {
        refresh(app);
    }
    let store = app.store().clone();
    let runtime = app.runtime().clone();
    let app = app.clone();
    runtime
        .spawn(async move {
            run_projection(store, drawing, move |batch| {
                let dirty = match batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys
                        .iter()
                        .any(|k| k == sc_netcheck::SLICE_KEY || k == sc_settings::SLICE_KEY),
                };
                if dirty {
                    refresh(&app);
                }
            })
            .await;
        })
        .abort_handle()
}

async fn open(app: App, _: ()) -> Result<NetCheckUi, RpcError> {
    let controller = app.state::<Controller>().clone();
    {
        let mut guard = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        guard.open = true;
    }
    let state = app.state::<NetCheck>().state();
    let should_run = !state.running && is_stale(state.report.as_ref(), now_ms());
    let view = refresh(&app);
    if should_run {
        spawn_run(app);
    }
    Ok(view)
}

async fn close(app: App, _: ()) -> Result<NetCheckUi, RpcError> {
    let controller = app.state::<Controller>().clone();
    {
        let mut guard = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        guard.open = false;
    }
    Ok(refresh(&app))
}

async fn run(app: App, _: ()) -> Result<NetCheckUi, RpcError> {
    let controller = app.state::<Controller>().clone();
    {
        let mut guard = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        guard.failed = false;
    }
    let view = refresh(&app);
    spawn_run(app);
    Ok(view)
}

fn spawn_run(app: App) {
    let runtime = app.runtime().clone();
    runtime.spawn(async move {
        let result = app.state::<NetCheck>().run().await;
        let controller = app.state::<Controller>().clone();
        {
            let mut guard = controller
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            guard.failed = result.is_err();
        }
        if app.drawing() {
            refresh(&app);
        }
    });
}

fn refresh(app: &App) -> NetCheckUi {
    let controller = app.state::<Controller>();
    let (open, failed) = {
        let guard = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (guard.open, guard.failed)
    };
    let netcheck: NetCheckState = app.state::<NetCheck>().state();
    let lang = to_lang(app.state::<SettingsHandle>().read(|s| s.language));
    let view = build_view(
        open,
        netcheck.running,
        failed,
        netcheck.report.as_ref(),
        lang,
        Os::current(),
    );
    controller.slice.set_if_changed(view.clone());
    view
}

fn to_lang(language: Language) -> Lang {
    match language {
        Language::En => Lang::En,
        Language::Ru => Lang::Ru,
        Language::Tr => Lang::Tr,
        Language::Ko => Lang::Ko,
        Language::Pt => Lang::Pt,
        Language::Es => Lang::Es,
        Language::Fr => Lang::Fr,
        Language::Uk => Lang::Uk,
        Language::De => Lang::De,
        Language::Ar => Lang::Ar,
        Language::Zh => Lang::Zh,
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
