use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sc_app::Builder;
use sc_link::LinkIntent;
use sc_notify::Notifier;
use sc_store::Store;
use scd_opener::SystemOpener;
use scd_storage::StorageLocation;

use crate::capabilities::CAPABILITIES_KEY;
use crate::chat::{self, Wiring};
use crate::chat_follow::{self, Follow};
use crate::error::StartError;
use crate::miniplayer;
pub use crate::modules_handles::Handles;
use crate::playback::{self, Playback};
use crate::setup::Setup;
use crate::ui_star::ColdRefLink;
use crate::{boot, diag, import, integrations, network, pay, pins, tray, voice};

const STATE_DIR: &str = "state";

pub fn register(
    app: &mut Builder,
    setup: Setup,
    opener: Arc<SystemOpener>,
    storage_location: Arc<StorageLocation>,
) -> Result<Handles, StartError> {
    let capabilities = setup.capabilities;
    app.provide(capabilities);
    app.slice(CAPABILITIES_KEY, capabilities);
    let store = Store::new(app.config().data_dir.join(STATE_DIR), app.runtime().clone());
    let keychain = scd_keychain::register(app, setup.keychain);
    let settings = sc_settings::register(app, &store, setup.locale.as_deref())?;
    let desktop = scd_settings::register_with_features(
        app,
        &store,
        &keychain,
        scd_settings::DesktopSettingsFeatures {
            desktop_layout: capabilities.desktop_layout,
            hotkeys: capabilities.hotkeys,
        },
    )?;
    let booted = boot::register(app, setup.boot, desktop.clone());
    let mut tasks = vec![pins::follow(app, desktop.clone())];
    let drivers = setup.app_icon.build(app.config().data_dir.clone());
    let app_icon = sc_app_icon::register(
        app,
        sc_app_icon::Deps {
            settings: settings.clone(),
            driver: drivers.driver,
        },
    );
    let autostart = if capabilities.autostart {
        Some(scd_autostart::register(app, &store, setup.autostart)?)
    } else {
        None
    };
    if autostart
        .as_ref()
        .is_some_and(|handle| handle.starts_hidden())
    {
        app.window().set(sc_app::WindowState {
            visible: false,
            focused: false,
            fullscreen: false,
        });
    }
    let badge = if capabilities.app_badge {
        scd_badge::register(app, setup.badge)
    } else {
        let handle =
            scd_badge::BadgeHandle::new(scd_badge::BadgeConfig::disabled(), app.runtime().clone());
        app.provide(handle.clone());
        handle
    };
    let notify = if capabilities.notifications {
        scd_notify::register(app, setup.notify)
    } else {
        let handle = scd_notify::NotifyHandle::new(
            scd_notify::NotifyConfig::disabled(),
            app.runtime().clone(),
        );
        app.provide(handle.clone());
        handle
    };
    let opener_handle = scd_opener::register(app, opener);
    scd_storage::register(app, storage_location.clone(), opener_handle.clone());
    let origins = setup.chat.origins(&setup.api);
    let net = network::register(
        app,
        network::Wiring {
            store: store.clone(),
            settings: settings.clone(),
            desktop: desktop.clone(),
            images_upstream: setup.images_upstream,
            health: setup.health,
            updater: setup.updater,
            wallpaper: setup.wallpaper,
            api: setup.api,
            call: setup.call,
            scrobble: setup.scrobble,
            install: setup.diag.install.clone(),
            wallpaper_enabled: capabilities.wallpaper,
            updater_enabled: capabilities.updater,
            call_proxy_enabled: capabilities.call_proxy,
        },
    )?;
    let notifier: Arc<dyn Notifier> = Arc::new(notify.clone());
    crate::news::register(app, &store, &net, &settings, setup.news)?;
    crate::promos::register(app, net.net.clone());
    crate::recap::register(app, net.api.clone());
    let storage = setup.bases.storage.clone();
    let playback = playback::register(
        app,
        Playback {
            net: net.net.clone(),
            api: net.api.clone(),
            auth: net.auth.clone(),
            store: store.clone(),
            settings: settings.clone(),
            scrobbler: net.scrobbler,
            bases: setup.bases,
            ffmpeg: setup.ffmpeg,
            silent: setup.silent,
            video_source: setup.video_source,
            storage: storage_location,
            notifier: notifier.clone(),
            library_timing: setup.library_timing,
        },
    )?;
    if capabilities.recognize {
        crate::recognize::register(
            app,
            &store,
            crate::recognize::Wiring {
                api: net.api.clone(),
                auth: net.auth.clone(),
                player: playback.player.clone(),
                settings: settings.clone(),
                opener: opener_handle,
            },
        )?;
    } else {
        drop(opener_handle);
    }
    let diag = diag::register(
        app,
        diag::Wiring {
            log_dir: setup.log_dir,
            setup: setup.diag,
            net: net.net.clone(),
            api: net.api.clone(),
            auth: net.auth.clone(),
            settings: settings.clone(),
            netcheck: net.netcheck,
            cache: playback.cache.clone(),
            audio: playback.audio.clone(),
        },
    )?;
    import::register(
        app,
        import::Wiring {
            store: store.clone(),
            net: net.net.clone(),
            api: net.api.clone(),
            auth: net.auth.clone(),
            library: playback.library.clone(),
            settings: settings.clone(),
            notifier: notifier.clone(),
            keychain: keychain.clone(),
        },
    )?;
    if capabilities.payments {
        tasks.push(pay::register(
            app,
            pay::Wiring {
                setup: setup.pay,
                device_id: net.device_id,
                net: net.net.clone(),
                auth: net.auth.clone(),
                api: net.api.clone(),
                notifier: notifier.clone(),
            },
        ));
    } else {
        drop(setup.pay);
        drop(net.device_id);
    }
    let mobile_sync = if capabilities.mobile_sync {
        Some(crate::mobile_sync::register(
            app,
            crate::mobile_sync::Wiring {
                setup: setup.mobile_sync,
                api: net.api.clone(),
                data_dir: app.config().data_dir.clone(),
                locale: setup.locale.clone().unwrap_or_else(|| "en".to_owned()),
            },
        ))
    } else {
        None
    };
    let started_hidden = Arc::new(AtomicBool::new(false));
    let (tray, tray_task) = if capabilities.tray {
        let (tray, task) = tray::register(
            app,
            setup.tray,
            settings.clone(),
            desktop.clone(),
            autostart.clone(),
            app_icon.clone(),
            playback.player.clone(),
            playback.library.clone(),
            playback.cache.clone(),
            Arc::clone(&started_hidden),
        );
        crate::raise::on_click(&notify, tray.clone());
        (Some(tray), Some(task))
    } else {
        (None, None)
    };
    tray::register_playlist_picker(app, tray.clone());
    let version = app.config().version.clone();
    let chats = chat::register(
        app,
        Wiring {
            setup: setup.chat,
            origins,
            version,
            store: store.clone(),
            api: net.api.clone(),
            auth: net.auth.clone(),
            net: net.net.clone(),
            library: playback.library.clone(),
            keychain: keychain.clone(),
            notifier,
            badge: badge.clone(),
        },
    )?;
    let title = chat_follow::title_channel();
    tasks.push(chat_follow::follow(
        app,
        Follow {
            chat: chats.chat.clone(),
            dock: chats.dock.clone(),
            desktop: desktop.clone(),
            tray: tray.clone(),
            title: title.clone(),
        },
    ));
    let voice_api = net.api.clone();
    let mut room_deps = sc_rooms::Deps::new(
        net.api.clone(),
        net.auth.clone(),
        playback.player.clone(),
        settings.clone(),
    );
    room_deps.chat = Some(chats.chat);
    let rooms = sc_rooms::register(app, room_deps);
    let cold_ref = ColdRefLink::default();
    app.provide(cold_ref.clone());
    let capturing_cold = Arc::new(AtomicBool::new(true));
    let instance = scd_instance::register(app, setup.instance, setup.lock, {
        let link = chats.link;
        let cold_ref = cold_ref.clone();
        let capturing_cold = Arc::clone(&capturing_cold);
        Arc::new(move |raw| match link.incoming(raw) {
            Ok(Some(LinkIntent::Ref { slug, choice })) => {
                if capturing_cold.load(Ordering::Relaxed) {
                    cold_ref.store(slug, choice);
                }
                true
            }
            Ok(intent) => intent.is_some(),
            Err(error) => {
                tracing::warn!(%error, "ignored an invalid app link");
                false
            }
        })
    })?;
    capturing_cold.store(false, Ordering::Relaxed);
    let voice_net = net.net.clone();
    let (lyrics_align, align_tasks) = if capabilities.lyrics_align {
        scd_lyrics_align::register(
            app,
            scd_lyrics_align::Deps {
                net: net.net.clone(),
                auth: net.auth.clone(),
                cache: playback.cache.clone(),
                local: playback.local.clone(),
                lyrics: playback.lyrics.clone(),
                desktop: desktop.clone(),
                storage_base: storage.clone(),
                models_root: None,
            },
        )
    } else {
        scd_lyrics_align::register_disabled(app)
    };
    tasks.extend(align_tasks);
    let miniplayer = if capabilities.miniplayer {
        let (miniplayer, task) = miniplayer::register(app, desktop.clone());
        tasks.push(task);
        Some(miniplayer)
    } else {
        None
    };
    let integrated = integrations::register(
        app,
        integrations::Wiring {
            store: store.clone(),
            net: net.net,
            settings: settings.clone(),
            desktop: desktop.clone(),
            autostart: autostart.clone(),
            player: playback.player,
            library: playback.library,
            cache: playback.cache.clone(),
            lyrics: playback.lyrics,
            local: playback.local,
            rooms,
            instance: instance.clone(),
            updater: net.updater.clone(),
            boot: booted.boot.clone(),
            tray: tray.clone(),
            miniplayer: miniplayer.clone(),
            themes: setup.themes,
            hotkeys: setup.hotkeys,
            discord: setup.discord,
            obs: setup.obs,
            media_keys: setup.media_keys,
        },
    )?;
    tasks.extend(integrated.tasks);
    let voice = if capabilities.voice {
        Some(voice::register(
            app,
            voice::Wiring {
                setup: setup.voice,
                api: voice_api,
                net: voice_net,
                audio: playback.audio,
                hotkeys: integrated
                    .hotkeys
                    .clone()
                    .expect("voice capability requires hotkeys capability"),
                media_keys: integrated.media_keys.clone(),
                keychain,
                storage,
                store,
                settings,
                desktop,
            },
        )?)
    } else {
        None
    };
    if let Some(task) = tray_task {
        tasks.push(task);
    }
    if let Some(fd_monitor) = booted.fd_monitor {
        tasks.push(fd_monitor);
    }
    Ok(Handles {
        health: net.health,
        diag,
        autostart,
        app_icon,
        window_icon: drivers.window,
        badge,
        boot: booted.boot,
        call: net.call,
        discord: integrated.discord,
        instance,
        dock: chats.dock,
        title: title.subscribe(),
        hotkeys: integrated.hotkeys,
        lyrics_align,
        media_keys: integrated.media_keys,
        miniplayer,
        mobile_sync,
        notify,
        obs: integrated.obs,
        themes: integrated.themes,
        tasks,
        started_hidden,
        tray,
        updater: net.updater,
        voice,
        wallpaper: net.wallpaper,
    })
}
