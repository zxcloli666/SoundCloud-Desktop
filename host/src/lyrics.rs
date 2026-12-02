use sc_app::{Builder, Change};
use sc_lyrics::Lyrics;
use scd_discord::DiscordHandle;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, DiscordRpcMode};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub fn follow(
    app: &Builder,
    lyrics: Lyrics,
    discord: DiscordHandle,
    desktop: DesktopSettingsHandle,
) -> AbortHandle {
    lyrics.set_discord(desktop.read(wants_line));
    let mut line = lyrics.discord_line();
    discord.set_lyric(line.borrow_and_update().clone());
    let mut bus = app.store().bus().subscribe();
    app.runtime()
        .spawn(async move {
            loop {
                tokio::select! {
                    change = bus.recv() => match change {
                        Ok(Change::Slice(changed)) if &*changed.key == scd_settings::SLICE_KEY => {
                            lyrics.set_discord(desktop.read(wants_line));
                        }
                        Err(RecvError::Lagged(_)) => lyrics.set_discord(desktop.read(wants_line)),
                        Ok(_) => {}
                        Err(RecvError::Closed) => return,
                    },
                    changed = line.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        discord.set_lyric(line.borrow_and_update().clone());
                    }
                }
            }
        })
        .abort_handle()
}

fn wants_line(settings: &DesktopSettings) -> bool {
    settings.discord_rpc_enabled
        && settings.discord_rpc_lyrics
        && settings.discord_rpc_mode != DiscordRpcMode::Activity
}
