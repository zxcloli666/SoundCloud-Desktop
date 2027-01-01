use sc_app::{App, Builder};
use sc_rpc::RpcError;
use scd_voice_agent::{
    Slices, Voice, VoiceErrorCode, VoiceHandle, VoiceIsland, VoiceIslandView, VoicePatch,
    VoicePhase, VoiceSource, VoiceSourceArgs,
};

use super::VoiceUiController;
use super::build::{fix_for, is_model_ready, missing_needed_models};
use super::settings_rpc::register_settings_methods;
use super::types::{
    UiRoute, UiRouteArgs, UiSettingsSectionArgs, VoiceErrorFix, VoiceFixArgs, VoiceFixOutcome,
    VoiceSearchArgs,
};

pub(crate) fn register_methods(app: &mut Builder, voice_enabled: bool) {
    app.method("ui.set_route", set_route)
        .method("ui.set_settings_section", set_settings_section);
    if voice_enabled {
        app.method("ui.voice_toggle_mic", toggle_mic)
            .method("ui.voice_fix_error", fix_error)
            .method("ui.voice_search", voice_search);
        register_settings_methods(app);
    }
}

async fn set_route(app: App, args: UiRouteArgs) -> Result<UiRoute, RpcError> {
    Ok(app
        .state::<VoiceUiController>()
        .set_route(&app, args.pathname))
}

async fn set_settings_section(app: App, args: UiSettingsSectionArgs) -> Result<UiRoute, RpcError> {
    Ok(app
        .state::<VoiceUiController>()
        .set_settings_section(&app, args.section))
}

fn show_error(app: &App, code: VoiceErrorCode) {
    if let Some(running) = app.state::<Voice>().0.clone() {
        running.link.island.failed(code);
        return;
    }
    app.state::<Slices>().island.set(VoiceIsland {
        view: VoiceIslandView::Error { code },
        hide_at: None,
        held: false,
    });
}

async fn toggle_mic(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    let slices = app.state::<Slices>();
    if slices.state.get().phase == VoicePhase::Listening {
        return scd_voice_agent::stop_listening(&app);
    }
    if !slices.access.get().star {
        show_error(&app, VoiceErrorCode::NotStar);
        return Ok(());
    }
    if !is_model_ready(app.store()) {
        show_error(&app, VoiceErrorCode::NoModels);
        return Ok(());
    }
    let handle = app.state::<VoiceHandle>();
    if !handle.config().enabled {
        handle.patch(VoicePatch {
            enabled: Some(true),
            ..VoicePatch::default()
        })?;
    }
    match scd_voice_agent::start_listening(&app, args.source).await {
        Ok(()) => Ok(()),
        Err(error) if error.code == "voice_unavailable" => {
            show_error(&app, VoiceErrorCode::EngineMissing);
            Ok(())
        }
        Err(error) => Err(error),
    }
}

async fn fix_error(app: App, args: VoiceFixArgs) -> Result<VoiceFixOutcome, RpcError> {
    match fix_for(args.code) {
        VoiceErrorFix::Star => {
            scd_voice_agent::close_island(&app)?;
            Ok(VoiceFixOutcome {
                open_star: true,
                ..VoiceFixOutcome::default()
            })
        }
        VoiceErrorFix::Privacy => {
            scd_voice_agent::open_mic_access(&app)?;
            Ok(VoiceFixOutcome::default())
        }
        VoiceErrorFix::Download => {
            for id in missing_needed_models(app.store()) {
                scd_voice_agent::download_model(&app, id)?;
            }
            scd_voice_agent::close_island(&app)?;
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
        VoiceErrorFix::PickMic | VoiceErrorFix::PickVoice => {
            scd_voice_agent::close_island(&app)?;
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
        crate::ui_search::run_query(&app, query);
    }
    scd_voice_agent::close_island(&app)
}
