use sc_app::App;
use sc_cache::Ask;
use sc_library::Library;
use sc_player::{
    PREVIEW_KEY, PlayerPreviewKind, PlayerPreviewPause, PlayerPreviewPlay, PlayerPreviewStop,
};
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::args::{MomentsMountArgs, MomentsSeekArgs, MomentsStepArgs, MomentsUrnArgs};
use super::controller::MomentsController;

pub(crate) async fn mount(app: App, args: MomentsMountArgs) -> Result<(), RpcError> {
    app.state::<MomentsController>()
        .set_mounted(&app, args.mounted, args.start_urn);
    Ok(())
}

pub(crate) async fn step(app: App, args: MomentsStepArgs) -> Result<bool, RpcError> {
    Ok(app
        .state::<MomentsController>()
        .step(&app, args.delta, false))
}

pub(crate) async fn toggle(app: App, _: ()) -> Result<(), RpcError> {
    let phase = app.store().get(PREVIEW_KEY).and_then(|s| {
        s.value
            .get("phase")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if matches!(phase.as_deref(), Some("playing" | "paused")) {
        let paused = phase.as_deref() == Some("playing");
        let _ = app
            .dispatch_args("preview.pause", PlayerPreviewPause { paused })
            .await;
        return Ok(());
    }
    if let Some(item) = app.state::<MomentsController>().current_moment(&app) {
        let play = PlayerPreviewPlay {
            urn: item.urn,
            kind: PlayerPreviewKind::Moment,
            start_ms: item.start_ms,
            end_ms: Some(item.start_ms + item.length_ms),
            fade_in_ms: Some(200),
            crossfade_ms: 0,
            ask: Ask {
                duration_ms: Some(item.duration_ms),
                storage_quality: None,
                quality: None,
            },
        };
        if app.dispatch_args("preview.play", play).await.is_err() {
            push_toast(&app, ToastTone::Bad, "moments.play_failed", None);
        }
    }
    Ok(())
}

pub(crate) async fn seek(app: App, args: MomentsSeekArgs) -> Result<(), RpcError> {
    let Some(item) = app.state::<MomentsController>().current_moment(&app) else {
        return Ok(());
    };
    let share = if args.share.is_finite() {
        args.share.clamp(0.0, 0.98)
    } else {
        0.0
    };
    let target_ms = item.start_ms + ((item.length_ms as f64) * share).round() as u64;
    let play = PlayerPreviewPlay {
        urn: item.urn,
        kind: PlayerPreviewKind::Moment,
        start_ms: target_ms,
        end_ms: Some(item.start_ms + item.length_ms),
        fade_in_ms: Some(60),
        crossfade_ms: 60,
        ask: Ask {
            duration_ms: Some(item.duration_ms),
            storage_quality: None,
            quality: None,
        },
    };
    if app.dispatch_args("preview.play", play).await.is_err() {
        push_toast(&app, ToastTone::Bad, "moments.play_failed", None);
    }
    Ok(())
}

pub(crate) async fn listen_full(app: App, args: MomentsUrnArgs) -> Result<bool, RpcError> {
    let controller = app.state::<MomentsController>();
    let start_ms = controller
        .current_moment(&app)
        .filter(|m| m.urn == args.urn)
        .map(|m| m.start_ms)
        .unwrap_or(0);
    let _ = app
        .dispatch_args(
            "preview.stop",
            PlayerPreviewStop {
                fade_ms: 300,
                kind: Some(PlayerPreviewKind::Moment),
            },
        )
        .await;
    let started = app
        .state::<Library>()
        .moment_listen_full(&args.urn, start_ms);
    if started {
        controller.mark_handed(&app, &args.urn);
    }
    Ok(started)
}

pub(crate) async fn reload(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<MomentsController>().reload(&app);
    Ok(())
}
