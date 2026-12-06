mod controller;
mod types;

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

use self::controller::RecapController;
pub use self::types::{
    RecapGotoArgs, RecapHeldArgs, RecapMountArgs, RecapShareArgs, RecapStepArgs, RecapView,
    UI_RECAP_KEY,
};

pub fn register(app: &mut Builder) -> Slice<RecapView> {
    let slice = app.slice(UI_RECAP_KEY, RecapView::default());
    app.provide(RecapController::new());
    app.method(
        "ui.recap_mount",
        |app: App, args: RecapMountArgs| async move {
            app.state::<RecapController>()
                .set_mounted(&app, args.mounted);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_step",
        |app: App, args: RecapStepArgs| async move {
            app.state::<RecapController>().step(&app, args.delta);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_goto",
        |app: App, args: RecapGotoArgs| async move {
            app.state::<RecapController>().goto(&app, args.index);
            Ok::<_, RpcError>(())
        },
    );
    app.method("ui.recap_restart", |app: App, _: ()| async move {
        app.state::<RecapController>().restart(&app);
        Ok::<_, RpcError>(())
    });
    app.method(
        "ui.recap_set_held",
        |app: App, args: RecapHeldArgs| async move {
            app.state::<RecapController>().set_held(&app, args.held);
            Ok::<_, RpcError>(())
        },
    );
    app.method("ui.recap_retry", |app: App, _: ()| async move {
        app.state::<RecapController>().retry(&app);
        Ok::<_, RpcError>(())
    });
    app.method(
        "ui.recap_mark_shared",
        |app: App, args: RecapShareArgs| async move {
            app.state::<RecapController>()
                .set_share_copied(&app, args.copied);
            Ok::<_, RpcError>(())
        },
    );
    slice
}

pub fn bind(app: &App, slice: Slice<RecapView>) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<RecapController>().clone();
    controller.attach(slice);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            if !controller.is_mounted() {
                return;
            }
            let hit = match &batch {
                Batch::All => true,
                Batch::Keys(keys) => keys
                    .iter()
                    .any(|k| k == sc_auth::SLICE_KEY || k.starts_with("list:stats:year:")),
            };
            if hit {
                controller.sync(&app);
            }
        })
        .await;
    })
    .abort_handle()
}
