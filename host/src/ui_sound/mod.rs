mod view;

use sc_app::{App, Builder, Slice};
use sc_player::{AbBound, Player};
use sc_rpc::RpcError;
use sc_sound_app::Sound;
use serde::Deserialize;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_settings::SoundSection;
use crate::ui_shell::{
    ShellOpenArgs, ShellState, SoundSectionArgs, UI_SHELL_KEY, sound_open, update_rpc,
};

pub use self::view::{SoundFxTexts, SoundKnob, SoundPanelView, UI_SOUND_KEY};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SoundMarkArgs {
    pub bound: AbBound,
}

pub fn register(app: &mut Builder) -> Slice<SoundPanelView> {
    let slice = app.slice(UI_SOUND_KEY, SoundPanelView::default());
    app.method(
        "ui.set_sound_open",
        |app: App, args: ShellOpenArgs| async move {
            update_rpc(&app, |s| open_sound(s, args.open))
        },
    );
    app.method("ui.toggle_sound", |app: App, _: ()| async move {
        update_rpc(&app, |s| open_sound(s, !s.sound_open))
    });
    app.method(
        "ui.open_sound_section",
        |app: App, args: SoundSectionArgs| async move {
            update_rpc(&app, |s| {
                s.sound_open = true;
                s.sound_section = args.section;
            })
        },
    );
    app.method(
        "ui.toggle_sound_section",
        |app: App, args: SoundSectionArgs| async move {
            update_rpc(&app, |s| {
                s.sound_section = if s.sound_section == args.section {
                    SoundSection::Main
                } else {
                    args.section
                };
            })
        },
    );
    app.method(
        "ui.sound_mark_loop",
        |app: App, args: SoundMarkArgs| async move {
            mark_loop(app.state::<Player>(), args.bound);
            Ok::<_, RpcError>(())
        },
    );
    slice
}

pub fn bind(app: &App, slice: Slice<SoundPanelView>) -> AbortHandle {
    let app = app.clone();
    slice.set_if_changed(panel(&app));
    let drawing = app.watch_drawing();
    app.runtime()
        .clone()
        .spawn(async move {
            let store = app.store().clone();
            run_projection(store, drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|key| is_relevant(key)),
                };
                if hit && sound_open(&app) {
                    slice.set_if_changed(panel(&app));
                }
            })
            .await;
        })
        .abort_handle()
}

fn open_sound(state: &mut ShellState, open: bool) {
    if open && !state.sound_open {
        state.sound_section = SoundSection::Main;
    }
    state.sound_open = open;
}

fn is_relevant(key: &str) -> bool {
    key == UI_SHELL_KEY
        || key == sc_sound_app::EQ_KEY
        || key == sc_sound_app::EFFECTS_KEY
        || key == sc_player::NOW_KEY
}

fn panel(app: &App) -> SoundPanelView {
    let sound = app.state::<Sound>();
    view::build(&sound.eq(), &sound.fx(), &app.state::<Player>().now())
}

fn mark_loop(player: &Player, bound: AbBound) {
    let pos = player.position();
    match (bound, player.now().ab_loop) {
        (AbBound::A, None) => player.ab_cycle(pos),
        (AbBound::A, Some(_)) => player.ab_nudge(AbBound::A, pos),
        (AbBound::B, Some(ab)) if ab.b.is_none() => player.ab_cycle(pos),
        (AbBound::B, Some(_)) => player.ab_nudge(AbBound::B, pos),
        (AbBound::B, None) => {}
    }
}
