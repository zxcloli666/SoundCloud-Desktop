mod controller;
mod play;
mod save;
mod types;
mod view;

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

use self::controller::RecapController;
pub use self::types::{
    RecapCardAspect, RecapCardTemplate, RecapExplorerTab, RecapExplorerTabArgs, RecapGotoArgs,
    RecapHeldArgs, RecapMode, RecapModeArgs, RecapMountArgs, RecapMutedArgs, RecapPlayTrackArgs,
    RecapQuizKind, RecapQuizPickArgs, RecapQuizState, RecapSavePngArgs, RecapShareArgs,
    RecapStepArgs, RecapStudioArgs, RecapView, RecapYearArgs, UI_RECAP_KEY,
};

pub fn register(app: &mut Builder) -> Slice<RecapView> {
    let slice = app.slice(UI_RECAP_KEY, RecapView::default());
    app.provide(RecapController::new());
    app.method(
        "ui.recap_mount",
        |app: App, args: RecapMountArgs| async move {
            app.state::<RecapController>()
                .set_mounted(&app, args.mounted, args.year);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_set_mode",
        |app: App, args: RecapModeArgs| async move {
            app.state::<RecapController>().set_mode(&app, args.mode);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_set_explorer_tab",
        |app: App, args: RecapExplorerTabArgs| async move {
            app.state::<RecapController>()
                .set_explorer_tab(&app, args.tab);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_select_year",
        |app: App, args: RecapYearArgs| async move {
            app.state::<RecapController>().select_year(&app, args.year);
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
    app.method(
        "ui.recap_set_muted",
        |app: App, args: RecapMutedArgs| async move {
            app.state::<RecapController>().set_muted(&app, args.muted);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_quiz_pick",
        |app: App, args: RecapQuizPickArgs| async move {
            app.state::<RecapController>()
                .quiz_pick(&app, args.kind, args.choice);
            Ok::<_, RpcError>(())
        },
    );
    app.method(
        "ui.recap_set_studio",
        |app: App, args: RecapStudioArgs| async move {
            app.state::<RecapController>()
                .set_studio(&app, args.template, args.aspect);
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
    app.method("ui.recap_save_png", save::save_png);
    app.method("ui.recap_play_track", play::play_track);
    app.method(
        "ui.recap_set_twin_visibility",
        |app: App, args: sc_recap::RecapTwinVisibilityArgs| async move {
            let visible = app
                .state::<sc_recap::RecapHandle>()
                .set_twin_visibility(args.visible)
                .await
                .map_err(|e| RpcError::internal(e.to_string()))?;
            app.state::<RecapController>().sync(&app);
            Ok::<_, RpcError>(sc_recap::RecapTwinVisibilityResponse { visible })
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
            let hit = match &batch {
                Batch::All => true,
                Batch::Keys(keys) => keys
                    .iter()
                    .any(|k| k == sc_auth::SLICE_KEY || k == sc_recap::SLICE_KEY),
            };
            if hit {
                controller.sync(&app);
            }
        })
        .await;
    })
    .abort_handle()
}
