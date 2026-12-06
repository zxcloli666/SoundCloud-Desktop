use sc_app::{App, Builder};
use sc_rpc::RpcError;
use scd_voice_agent::tools::pages::page_name;
use scd_voice_agent::{
    ACCESS_KEY, CONFIG_KEY, STATE_KEY, Slices, Voice, VoiceIsland, VoiceIslandView, VoiceSource,
    VoiceSourceArgs,
};
use serde_json::{Value, json};

use super::VoiceUiController;
use super::build::{fix_for, is_model_ready, missing_needed_models};
use super::types::{
    UiRoute, UiRouteArgs, VoiceErrorFix, VoiceFixArgs, VoiceFixOutcome, VoiceSearchArgs,
};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.set_route", set_route)
        .method("ui.voice_toggle_mic", toggle_mic)
        .method("ui.voice_fix_error", fix_error)
        .method("ui.voice_search", voice_search);
}

async fn set_route(app: App, args: UiRouteArgs) -> Result<UiRoute, RpcError> {
    let next = UiRoute {
        page: page_name(&args.pathname).to_owned(),
        pathname: args.pathname,
        settings_section: args.settings_section,
    };
    let ctrl = app.state::<VoiceUiController>();
    ctrl.set_route(&app, next.clone());
    Ok(next)
}

fn show_error(app: &App, code: &str) {
    if let Some(running) = app.state::<Voice>().0.clone() {
        running.link.island.failed(code);
        return;
    }
    app.state::<Slices>().island.set(VoiceIsland {
        view: VoiceIslandView::Error {
            code: code.to_owned(),
        },
        hide_at: None,
        held: false,
    });
}

async fn toggle_mic(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    let phase = app
        .store()
        .get(STATE_KEY)
        .and_then(|s| {
            s.value
                .get("phase")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "idle".to_owned());
    if phase == "listening" {
        let _ = app.dispatch("voice.stop", Value::Null).await;
        return Ok(());
    }
    let star = app
        .store()
        .get(ACCESS_KEY)
        .and_then(|s| s.value.get("star").and_then(Value::as_bool))
        .unwrap_or(false);
    if !star {
        show_error(&app, "not_star");
        return Ok(());
    }
    if !is_model_ready(app.store()) {
        show_error(&app, "no_models");
        return Ok(());
    }
    let enabled = app
        .store()
        .get(CONFIG_KEY)
        .and_then(|s| s.value.get("enabled").and_then(Value::as_bool))
        .unwrap_or(false);
    if !enabled {
        let _ = app
            .dispatch("voice.patch", json!({ "enabled": true }))
            .await;
    }
    if app
        .dispatch("voice.start", json!({ "source": args.source }))
        .await
        .is_err()
    {
        show_error(&app, "engine_missing");
    }
    Ok(())
}

async fn fix_error(app: App, args: VoiceFixArgs) -> Result<VoiceFixOutcome, RpcError> {
    match fix_for(&args.code) {
        VoiceErrorFix::Star => {
            close_island(&app).await;
            Ok(VoiceFixOutcome {
                open_star: true,
                ..VoiceFixOutcome::default()
            })
        }
        VoiceErrorFix::Privacy => {
            let _ = app.dispatch("voice.mic_access", Value::Null).await;
            Ok(VoiceFixOutcome::default())
        }
        VoiceErrorFix::Download => {
            for id in missing_needed_models(app.store()) {
                let _ = app
                    .dispatch("voice.model_download", json!({ "id": id }))
                    .await;
            }
            close_island(&app).await;
            Ok(VoiceFixOutcome::default())
        }
        VoiceErrorFix::RetryEngine | VoiceErrorFix::RetryListen => {
            toggle_mic(
                app,
                VoiceSourceArgs {
                    source: VoiceSource::Hud,
                },
            )
            .await?;
            Ok(VoiceFixOutcome::default())
        }
        VoiceErrorFix::PickMic | VoiceErrorFix::PickVoice | VoiceErrorFix::Settings => {
            close_island(&app).await;
            Ok(VoiceFixOutcome {
                navigate: Some("/settings".to_owned()),
                settings_section: Some("voice".to_owned()),
                open_star: false,
            })
        }
    }
}

async fn voice_search(app: App, args: VoiceSearchArgs) -> Result<(), RpcError> {
    let query = args.query.trim();
    if !query.is_empty() {
        let _ = app
            .dispatch("ui.search_pick_history", json!({ "query": query }))
            .await;
    }
    close_island(&app).await;
    Ok(())
}

async fn close_island(app: &App) {
    if app
        .dispatch("voice.island_close", Value::Null)
        .await
        .is_err()
    {
        app.state::<Slices>().island.set(VoiceIsland::default());
    }
}
