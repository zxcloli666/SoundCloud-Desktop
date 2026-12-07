mod controller;
mod editor;
mod editor_types;
mod types;

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_shell::UI_SHELL_KEY;

pub(crate) use self::controller::{LyricsPanelController, sync_follow_comments};
pub(crate) use self::editor::LyricsEditorController;
pub use self::editor_types::{
    LyricsEditorApplyArgs, LyricsEditorBusy, LyricsEditorFailure, LyricsEditorOpenArgs,
    LyricsEditorPasteArgs, LyricsEditorResetArgs, LyricsEditorTab, LyricsEditorTabArgs,
    LyricsEditorView, UI_LYRICS_EDITOR_KEY,
};
pub use self::types::{
    LYRICS_SPLIT_DEFAULT, LYRICS_SPLIT_MAX, LYRICS_SPLIT_MIN, LyricsPanelOpenArgs,
    LyricsPanelRightArgs, LyricsPanelSplitArgs, LyricsPanelTab, LyricsPanelTabArgs,
    LyricsPanelView, UI_LYRICS_PANEL_KEY,
};

const PLAYER_NOW_KEY: &str = "player.now";

pub struct LyricsSlices {
    pub panel: Slice<LyricsPanelView>,
    pub editor: Slice<LyricsEditorView>,
}

pub fn register(app: &mut Builder) -> LyricsSlices {
    let panel = app.slice(UI_LYRICS_PANEL_KEY, LyricsPanelView::default());
    let editor = app.slice(UI_LYRICS_EDITOR_KEY, LyricsEditorView::default());
    app.provide(LyricsPanelController::new());
    app.provide(LyricsEditorController::new());
    app.method("ui.lyrics_open_panel", open_panel);
    app.method("ui.lyrics_set_tab", set_tab);
    app.method("ui.lyrics_set_right_open", set_right_open);
    app.method("ui.lyrics_toggle_right", toggle_right);
    app.method("ui.lyrics_set_split", set_split);
    app.method("ui.lyrics_editor_open", editor_open);
    app.method("ui.lyrics_editor_set_tab", editor_set_tab);
    app.method("ui.lyrics_editor_close", editor_close);
    app.method("ui.lyrics_editor_reset", editor_reset);
    app.method("ui.lyrics_editor_paste", editor_paste);
    app.method("ui.lyrics_editor_apply", editor_apply);
    LyricsSlices { panel, editor }
}

pub fn bind(app: &App, slices: LyricsSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<LyricsPanelController>().clone();
    let editor = app.state::<LyricsEditorController>().clone();
    controller.attach(slices.panel);
    editor.attach(slices.editor);
    controller.sync(&app);
    editor.republish(&app);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            let show_all = matches!(&batch, Batch::All);
            let hit = show_all
                || match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| {
                        k == UI_SHELL_KEY
                            || k == PLAYER_NOW_KEY
                            || k == sc_settings::SLICE_KEY
                            || k == sc_video::NOW_KEY
                    }),
                };
            if hit {
                controller.sync(&app);
            }
            if show_all {
                editor.republish(&app);
            }
        })
        .await;
    })
    .abort_handle()
}

pub(crate) fn on_track_lyrics_closed(app: &App, urn: &str) {
    app.state::<sc_lyrics::Lyrics>().close(urn);
    app.state::<LyricsEditorController>()
        .close_for_urn(app, urn);
    sync_follow_comments(app);
}

async fn open_panel(app: App, args: LyricsPanelOpenArgs) -> Result<LyricsPanelView, RpcError> {
    Ok(app
        .state::<LyricsPanelController>()
        .open_panel(&app, args.tab, args.right_panel_open))
}

async fn set_tab(app: App, args: LyricsPanelTabArgs) -> Result<LyricsPanelView, RpcError> {
    Ok(app.state::<LyricsPanelController>().set_tab(&app, args.tab))
}

async fn set_right_open(app: App, args: LyricsPanelRightArgs) -> Result<LyricsPanelView, RpcError> {
    Ok(app
        .state::<LyricsPanelController>()
        .set_right_open(&app, args.open))
}

async fn toggle_right(app: App, _: ()) -> Result<LyricsPanelView, RpcError> {
    Ok(app.state::<LyricsPanelController>().toggle_right(&app))
}

async fn set_split(app: App, args: LyricsPanelSplitArgs) -> Result<LyricsPanelView, RpcError> {
    Ok(app
        .state::<LyricsPanelController>()
        .set_split(&app, args.ratio))
}

async fn editor_open(app: App, args: LyricsEditorOpenArgs) -> Result<LyricsEditorView, RpcError> {
    Ok(app
        .state::<LyricsEditorController>()
        .open(&app, args.urn, args.tab))
}

async fn editor_set_tab(app: App, args: LyricsEditorTabArgs) -> Result<LyricsEditorView, RpcError> {
    Ok(app
        .state::<LyricsEditorController>()
        .set_tab(&app, args.urn, args.tab))
}

async fn editor_close(app: App, _: ()) -> Result<LyricsEditorView, RpcError> {
    Ok(app.state::<LyricsEditorController>().close(&app))
}

async fn editor_reset(app: App, args: LyricsEditorResetArgs) -> Result<LyricsEditorView, RpcError> {
    Ok(app
        .state::<LyricsEditorController>()
        .reset(&app, args.urn)
        .await)
}

async fn editor_paste(app: App, args: LyricsEditorPasteArgs) -> Result<LyricsEditorView, RpcError> {
    Ok(app
        .state::<LyricsEditorController>()
        .paste(&app, args.urn, args.text)
        .await)
}

async fn editor_apply(app: App, args: LyricsEditorApplyArgs) -> Result<LyricsEditorView, RpcError> {
    Ok(app
        .state::<LyricsEditorController>()
        .apply(&app, args.urn, args.lrclib_id)
        .await)
}
