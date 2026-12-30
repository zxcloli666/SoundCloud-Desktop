use sc_app::{Builder, Change, Slice};
use sc_lyrics::Lyrics;
use scd_discord::DiscordHandle;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, DiscordRpcMode};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub const MINIPLAYER_LYRIC_KEY: &str = "miniplayer.lyric";

pub fn follow(
    app: &mut Builder,
    lyrics: Lyrics,
    discord: DiscordHandle,
    desktop: DesktopSettingsHandle,
) -> AbortHandle {
    let lyric_slice: Slice<Option<String>> = app.slice(MINIPLAYER_LYRIC_KEY, None);
    lyrics.set_discord(desktop.read(wants_any_line));
    let mut line = lyrics.discord_line();
    let initial = line.borrow_and_update().clone();
    publish_line(&desktop, &discord, &lyric_slice, initial);
    let mut bus = app.store().bus().subscribe();
    app.runtime()
        .spawn(async move {
            loop {
                tokio::select! {
                    change = bus.recv() => match change {
                        Ok(Change::Slice(changed)) if &*changed.key == scd_settings::SLICE_KEY => {
                            lyrics.set_discord(desktop.read(wants_any_line));
                            let current = line.borrow().clone();
                            publish_line(&desktop, &discord, &lyric_slice, current);
                        }
                        Err(RecvError::Lagged(_)) => {
                            lyrics.set_discord(desktop.read(wants_any_line));
                            let current = line.borrow().clone();
                            publish_line(&desktop, &discord, &lyric_slice, current);
                        }
                        Ok(_) => {}
                        Err(RecvError::Closed) => return,
                    },
                    changed = line.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        let current = line.borrow_and_update().clone();
                        publish_line(&desktop, &discord, &lyric_slice, current);
                    }
                }
            }
        })
        .abort_handle()
}

fn publish_line(
    desktop: &DesktopSettingsHandle,
    discord: &DiscordHandle,
    lyric_slice: &Slice<Option<String>>,
    line: Option<String>,
) {
    let (for_discord, for_miniplayer) =
        desktop.read(|s| (wants_discord_line(s), s.mini_player_karaoke));
    discord.set_lyric(if for_discord { line.clone() } else { None });
    lyric_slice.set_if_changed(if for_miniplayer { line } else { None });
}

fn wants_any_line(settings: &DesktopSettings) -> bool {
    wants_discord_line(settings) || settings.mini_player_karaoke
}

fn wants_discord_line(settings: &DesktopSettings) -> bool {
    settings.discord_rpc_enabled
        && settings.discord_rpc_lyrics
        && settings.discord_rpc_mode != DiscordRpcMode::Activity
}
