use std::sync::Arc;

use sc_api::Api;
use sc_app::Builder;
use sc_audio::{Engine, EngineConfig};
use sc_auth::Auth;
use sc_cache::{Bases, Cache, Deps, Transcoder};
use sc_library::Library;
use sc_lyrics::Lyrics;
use sc_net::Net;
use sc_notify::Notifier;
use sc_player::{Pace, Parts, Player, Timing};
use sc_scrobble::Scrobbler;
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_storage::StorageLocation;
use scd_transcode::FfmpegTranscoder;

use crate::decrypt::Decrypt;
use crate::error::StartError;
use crate::prefs;

const FFMPEG_DIR: &str = "ffmpeg";
const ANALYSIS_DIR: &str = "audio-normalization";

pub struct Playback {
    pub net: Net,
    pub api: Api,
    pub auth: Auth,
    pub store: Store,
    pub settings: SettingsHandle,
    pub scrobbler: Scrobbler,
    pub bases: Bases,
    pub ffmpeg: bool,
    pub silent: bool,
    pub video_source: sc_video::SourceRule,
    pub storage: Arc<StorageLocation>,
    pub notifier: Arc<dyn Notifier>,
    pub library_timing: sc_library::Timing,
}

pub struct Registered {
    pub player: Player,
    pub cache: Cache,
    pub library: Library,
    pub lyrics: Lyrics,
    pub local: sc_local::Local,
    pub audio: Engine,
}

pub fn register(app: &mut Builder, playback: Playback) -> Result<Registered, StartError> {
    let cache_dir = app.config().cache_dir.clone();
    let player = sc_player::register(app, &playback.store, &playback.api, Timing::default())?;
    #[cfg(target_os = "android")]
    pin_mobile_volume(&player, app);
    let transcoder = Arc::new(FfmpegTranscoder::new(cache_dir.join(FFMPEG_DIR)));
    #[cfg(not(target_os = "android"))]
    if playback.ffmpeg {
        let ffmpeg = transcoder.clone();
        app.runtime().spawn(async move { ffmpeg.acquire().await });
    }
    #[cfg(target_os = "android")]
    let _ = playback.ffmpeg;
    let cache = sc_cache::register(
        app,
        Deps {
            net: playback.net.clone(),
            api: playback.api.clone(),
            auth: playback.auth.clone(),
            store: playback.store.clone(),
            bases: playback.bases,
            roots: Some(playback.storage.roots()),
            transcoder: Some(transcoder as Arc<dyn Transcoder>),
            decryptor: Some(Arc::new(Decrypt)),
            prefs: prefs::follow(app, playback.settings.clone()),
            playing: player.playing(),
        },
    )?;
    let sweeper = playback.storage;
    let saved_cache = cache.clone();
    app.runtime().spawn_blocking(move || {
        if sweeper.sweep_stale_roots() {
            saved_cache.refresh_saved();
        }
    });
    let local = sc_local::register(
        app,
        &playback.store,
        sc_local::Deps {
            player: Some(player.clone()),
            ..sc_local::Deps::default()
        },
    )?;
    let engine = Engine::start(EngineConfig {
        cache_dir: Some(cache_dir.join(ANALYSIS_DIR)),
        silent: playback.silent,
    });
    app.provide(engine.clone());
    sc_player::bind(
        app,
        &player,
        Parts {
            engine: engine.clone(),
            cache: cache.clone(),
            auth: playback.auth.clone(),
            scrobbler: Some(playback.scrobbler),
            pace: Pace::default(),
            local: Some(Arc::new(local.clone())),
        },
    );
    let mut video = sc_video::Deps::new(
        playback.net.clone(),
        player.clone(),
        playback.settings.clone(),
    );
    video.source = playback.video_source;
    sc_video::register(app, video);
    sc_waveform::register(app, playback.net.clone());
    sc_sound_app::register(
        app,
        &playback.store,
        sc_sound_app::Parts {
            player: player.clone(),
            settings: playback.settings.clone(),
            engine: engine.clone(),
            auth: playback.auth.clone(),
        },
    )?;
    let library = sc_library::register(
        app,
        sc_library::Deps {
            store: playback.store.clone(),
            api: playback.api.clone(),
            auth: playback.auth.clone(),
            player: player.clone(),
            settings: playback.settings.clone(),
            cache: cache.clone(),
            timing: playback.library_timing,
            notifier: Some(playback.notifier),
        },
    )?;
    let lyrics = sc_lyrics::register(
        app,
        &playback.store,
        sc_lyrics::Parts {
            api: playback.api,
            auth: playback.auth,
            player: player.clone(),
            settings: playback.settings,
            library: library.clone(),
            timing: sc_lyrics::Timing::default(),
        },
    )?;
    Ok(Registered {
        player,
        cache,
        library,
        lyrics,
        local,
        audio: engine,
    })
}

#[cfg(target_os = "android")]
fn pin_mobile_volume(player: &Player, app: &mut Builder) {
    const MOBILE_VOLUME: f64 = 100.0;
    player.set_volume(MOBILE_VOLUME);
    let watched = player.clone();
    let mut events = player.subscribe();
    app.runtime().spawn(async move {
        loop {
            match events.recv().await {
                Ok(sc_player::PlayerEvent::Volume(volume))
                    if f64::from(volume) != MOBILE_VOLUME =>
                {
                    watched.set_volume(MOBILE_VOLUME);
                }
                Ok(_) => {}
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });
}
