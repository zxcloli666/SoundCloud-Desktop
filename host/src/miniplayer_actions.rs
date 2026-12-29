use sc_app::{App, Builder};
use sc_library::Library;
use sc_player::Player;
use sc_rpc::RpcError;
use sc_waveform::Waveform;
use scd_miniplayer::{MiniPlayerAction, WAVEFORM_BAR_COUNT};
use scd_settings::MiniPlayerMode;
use serde::Deserialize;
use ts_rs::TS;

use crate::host::Host;
use crate::miniplayer::{MiniPlayerHandle, MiniPlayerStatus};
use crate::tray::trigger_playlist_picker;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct MiniPlayerModeArgs {
    pub mode: MiniPlayerMode,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct MiniPlayerClickThroughArgs {
    pub enabled: bool,
}

pub(crate) fn register_rpcs(app: &mut Builder) {
    app.method("miniplayer.status", rpc_status);
    app.method("miniplayer.open", rpc_open);
    app.method("miniplayer.close", rpc_close);
    app.method("miniplayer.toggle", rpc_toggle);
    app.method("miniplayer.set_mode", rpc_set_mode);
    app.method("miniplayer.toggle_mode", rpc_toggle_mode);
    app.method("miniplayer.set_click_through", rpc_set_click_through);
    app.method("miniplayer.toggle_click_through", rpc_toggle_click_through);
}

async fn rpc_status(app: App, _: ()) -> Result<MiniPlayerStatus, RpcError> {
    Ok(app.state::<MiniPlayerHandle>().status())
}

fn enabled_player(app: &App) -> Result<&MiniPlayerHandle, RpcError> {
    let player = app.state::<MiniPlayerHandle>();
    if !player.enabled() {
        return Err(RpcError::new(
            "mini_player_disabled",
            "Mini player disabled",
        ));
    }
    Ok(player)
}

async fn rpc_open(app: App, _: ()) -> Result<MiniPlayerStatus, RpcError> {
    let mp = enabled_player(&app)?;
    mp.open();
    Ok(mp.status())
}

async fn rpc_close(app: App, _: ()) -> Result<MiniPlayerStatus, RpcError> {
    let mp = app.state::<MiniPlayerHandle>();
    mp.close();
    Ok(mp.status())
}

async fn rpc_toggle(app: App, _: ()) -> Result<MiniPlayerStatus, RpcError> {
    let mp = enabled_player(&app)?;
    mp.toggle();
    Ok(mp.status())
}

async fn rpc_set_mode(app: App, args: MiniPlayerModeArgs) -> Result<MiniPlayerStatus, RpcError> {
    Ok(enabled_player(&app)?.set_mode(args.mode))
}

async fn rpc_toggle_mode(app: App, _: ()) -> Result<MiniPlayerStatus, RpcError> {
    Ok(enabled_player(&app)?.toggle_mode())
}

async fn rpc_set_click_through(
    app: App,
    args: MiniPlayerClickThroughArgs,
) -> Result<MiniPlayerStatus, RpcError> {
    enabled_player(&app)?
        .set_click_through(args.enabled)
        .map_err(|msg| RpcError::new(RpcError::BAD_ARGS, msg))
}

async fn rpc_toggle_click_through(app: App, _: ()) -> Result<MiniPlayerStatus, RpcError> {
    enabled_player(&app)?
        .toggle_click_through()
        .map_err(|msg| RpcError::new(RpcError::BAD_ARGS, msg))
}

impl Host {
    pub fn execute_miniplayer_action(&self, action: MiniPlayerAction) {
        let app = &self.app;
        let rt = app.runtime();
        match action {
            MiniPlayerAction::TogglePlay => app.state::<Player>().toggle(),
            MiniPlayerAction::Prev => app.state::<Player>().prev(),
            MiniPlayerAction::Next => app.state::<Player>().next(),
            MiniPlayerAction::Seek(pos) => app.state::<Player>().seek(pos),
            MiniPlayerAction::ToggleShuffle => app.state::<Player>().toggle_shuffle(),
            MiniPlayerAction::ToggleRepeat => app.state::<Player>().toggle_repeat(),
            MiniPlayerAction::SetVolume(vol) => app.state::<Player>().set_volume(f64::from(vol)),
            MiniPlayerAction::ToggleMute => app.state::<Player>().toggle_mute(),
            MiniPlayerAction::ResetVolume => app.state::<Player>().reset_volume(),
            MiniPlayerAction::ToggleLike { urn, on } => {
                let library = app.state::<Library>().clone();
                rt.spawn(async move {
                    library.like(&urn, on).await;
                });
            }
            MiniPlayerAction::ToggleSuperlike { urn, on } => {
                let library = app.state::<Library>().clone();
                rt.spawn(async move {
                    library.superlike(&urn, on).await;
                });
            }
            MiniPlayerAction::ToggleDislike { urn, on } => {
                let library = app.state::<Library>().clone();
                rt.spawn(async move {
                    if on {
                        let _ = library.dislike(&urn).await;
                    } else {
                        let _ = library.set_disliked(&urn, false).await;
                    }
                });
            }
            MiniPlayerAction::OpenPlaylistPicker { urn } => {
                trigger_playlist_picker(app, &urn);
            }
            MiniPlayerAction::PlayUpNext { is_loop } => {
                if is_loop {
                    app.state::<Player>().seek(0.0);
                } else {
                    app.state::<Player>().next();
                }
            }
            MiniPlayerAction::PlayMyWave => {
                let library = app.state::<Library>().clone();
                rt.spawn(async move {
                    let _ = library.play_featured().await;
                });
            }
            MiniPlayerAction::OpenMainWindow => self.tray.show_window(),
            MiniPlayerAction::Close => self.miniplayer.close(),
            MiniPlayerAction::ToggleGameMode => {
                let _ = self.miniplayer.toggle_mode();
            }
            MiniPlayerAction::EnableClickThrough => {
                let _ = self.miniplayer.set_click_through(true);
            }
            MiniPlayerAction::StartWindowDrag => {}
        }
    }

    pub fn spawn_miniplayer_waveform(
        &self,
        urn: String,
        waveform_url: String,
        on_done: impl FnOnce(String, Vec<f32>) + Send + 'static,
    ) -> tokio::task::AbortHandle {
        let waveform = self.app.state::<Waveform>().clone();
        self.app
            .runtime()
            .spawn(async move {
                let bars = waveform
                    .bars(&waveform_url, WAVEFORM_BAR_COUNT)
                    .await
                    .map(|w| w.bars.into_iter().map(|v| v as f32).collect())
                    .unwrap_or_default();
                on_done(urn, bars);
            })
            .abort_handle()
    }
}
