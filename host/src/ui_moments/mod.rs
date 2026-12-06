mod actions;
mod args;
mod build;
mod controller;
mod effects;
mod state;
mod types;

use sc_app::{App, Builder, Change, Slice};
use sc_library::TRACK_FAMILY;
use sc_player::PREVIEW_ENDED_EVENT;
use serde_json::Value;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use self::args::{MomentsMountArgs, MomentsSeekArgs, MomentsStepArgs, MomentsUrnArgs};
use self::controller::MomentsController;
pub use self::types::{
    MomentCardView, MomentPeekView, MomentRailDot, MomentRailState, MomentsStatus, MomentsView,
    UI_MOMENTS_KEY,
};

pub fn register(app: &mut Builder) -> Slice<MomentsView> {
    let slice = app.slice(UI_MOMENTS_KEY, MomentsView::default());
    app.provide(MomentsController::new());
    app.method("ui.moments_mount", actions::mount);
    app.method("ui.moments_step", actions::step);
    app.method("ui.moments_toggle", actions::toggle);
    app.method("ui.moments_seek", actions::seek);
    app.method("ui.moments_listen_full", actions::listen_full);
    app.method("ui.moments_reload", actions::reload);
    slice
}

pub fn bind(app: &App, slice: Slice<MomentsView>) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<MomentsController>().clone();
    controller.attach(slice);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        let proj_app = app.clone();
        let proj_ctrl = controller.clone();
        let projection = run_projection(store.clone(), drawing, move |batch| {
            if !proj_ctrl.is_mounted() {
                return;
            }
            let hit = match &batch {
                Batch::All => true,
                Batch::Keys(keys) => keys.iter().any(|k| {
                    k == sc_auth::SLICE_KEY
                        || k.starts_with("list:moments")
                        || k.starts_with(TRACK_FAMILY)
                }),
            };
            if hit {
                proj_ctrl.sync(&proj_app, 450);
            }
        });
        let mut events = store.bus().subscribe();
        let preview_end = async move {
            loop {
                match events.recv().await {
                    Ok(Change::Event(ev))
                        if ev.name.as_ref() == PREVIEW_ENDED_EVENT
                            && ev.payload.get("kind").and_then(Value::as_str) == Some("moment") =>
                    {
                        if controller.is_mounted()
                            && let Some(urn) = ev.payload.get("urn").and_then(Value::as_str)
                        {
                            controller.on_preview_ended(&app, urn);
                        }
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        };
        tokio::join!(projection, preview_end);
    })
    .abort_handle()
}
