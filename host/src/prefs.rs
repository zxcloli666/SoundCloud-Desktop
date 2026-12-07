use sc_app::{App, Builder, Change};
use sc_cache::{PlaybackQuality, Prefs, StreamMode};
use sc_settings::{Settings, SettingsHandle, StreamQuality};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

use crate::ui_library::layout::{AuthSnap, read_slice};

pub fn follow(app: &Builder, settings: SettingsHandle) -> watch::Receiver<Prefs> {
    let (prefs, receiver) = watch::channel(prefs_of(&settings.get()));
    let mut bus = app.store().bus().subscribe();
    app.runtime().spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if &*slice.key != sc_settings::SLICE_KEY => continue,
                Ok(Change::Event(_)) => continue,
                Err(RecvError::Closed) => return,
                Ok(Change::Slice(_)) | Err(RecvError::Lagged(_)) => {}
            }
            let next = prefs_of(&settings.get());
            prefs.send_if_modified(|known| {
                let changed = *known != next;
                *known = next;
                changed
            });
            if prefs.is_closed() {
                return;
            }
        }
    });
    receiver
}

pub fn requested_quality(app: &App) -> PlaybackQuality {
    let auth = read_slice::<AuthSnap>(app.store(), sc_auth::SLICE_KEY);
    prefs_of(&app.state::<SettingsHandle>().get()).requested_quality(auth.premium)
}

fn prefs_of(settings: &Settings) -> Prefs {
    Prefs {
        audio_limit_mb: settings.audio_cache_limit_mb,
        image_limit_mb: settings.image_cache_limit_mb,
        stream_mode: match settings.stream_quality {
            StreamQuality::Auto => StreamMode::Auto,
            StreamQuality::Sq => StreamMode::Sq,
            StreamQuality::Hq => StreamMode::Hq,
            StreamQuality::Uq => StreamMode::Uq,
        },
        hover_preload: settings.hover_preload,
    }
}
