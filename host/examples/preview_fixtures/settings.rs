use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::OnceLock;

use sc_api::testing::{Hit, Reply};
use sc_app::{App, PortError, Window, WindowState};
use scd_autostart::AutostartConfig;
use scd_discord::{Activity, DiscordConfig, DriverError, PresenceDriver};
use scd_hotkeys::{HotKey, HotkeyBackend, HotkeysConfig, RegisterError, Registrar};
use scd_tray::{MenuChange, TrayBackend, TrayConfig, TrayDriver, TrayIconImage};
use serde_json::{Value, json};

pub struct PreviewWindow {
    app: OnceLock<App>,
}

impl PreviewWindow {
    pub fn new() -> Self {
        Self {
            app: OnceLock::new(),
        }
    }

    pub fn bind(&self, app: App) {
        app.window().set(WindowState {
            visible: true,
            focused: true,
            fullscreen: false,
        });
        let _ = self.app.set(app);
    }
}

impl Window for PreviewWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        if let Some(app) = self.app.get() {
            let tray = app.state::<scd_tray::TrayHandle>();
            let _ = tray.request_close();
        }
        Ok(())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct PreviewRegistrar;

impl Registrar for PreviewRegistrar {
    fn backend(&self) -> HotkeyBackend {
        if std::env::var("SCD_PREVIEW_HOTKEYS").ok().as_deref() == Some("wayland") {
            HotkeyBackend::Wayland
        } else {
            HotkeyBackend::Native
        }
    }

    fn register(&self, _hotkey: HotKey) -> Result<(), RegisterError> {
        if self.backend() == HotkeyBackend::Wayland {
            Err(RegisterError::Unsupported)
        } else {
            Ok(())
        }
    }

    fn unregister(&self, _hotkey: HotKey) -> Result<(), RegisterError> {
        Ok(())
    }
}

struct PreviewTray;

impl TrayDriver for PreviewTray {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        true
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn set_icon(&self, _icon: &TrayIconImage) {}

    fn set_tooltip(&self, _tooltip: &str) {}
}

struct PreviewDiscord;

impl PresenceDriver for PreviewDiscord {
    fn connect(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    fn set(&mut self, _activity: &Activity) -> Result<(), DriverError> {
        Ok(())
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    fn close(&mut self) {}
}

pub fn hotkeys_config() -> HotkeysConfig {
    HotkeysConfig::custom(Box::new(PreviewRegistrar), None)
}

pub fn tray_config(data_dir: PathBuf) -> TrayConfig {
    TrayConfig::custom(Box::new(PreviewTray), None).with_data_dir(data_dir)
}

pub fn autostart_config() -> AutostartConfig {
    match std::env::var("SCD_PREVIEW_AUTOSTART").ok().as_deref() {
        Some("failing") => AutostartConfig::failing(),
        Some("denied") => AutostartConfig::denied(),
        _ => AutostartConfig::system(),
    }
}

pub fn discord_config() -> DiscordConfig {
    DiscordConfig::custom(Box::new(PreviewDiscord))
}

pub fn free_obs_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(48555)
}

pub fn answer_scrobble(hit: &Hit) -> Reply {
    let (path, _) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    if path.ends_with("/validate-token") {
        return Reply::json(200, r#"{"valid":true,"user_name":"loli"}"#);
    }
    if path.ends_with("/listen-count") {
        return Reply::json(200, r#"{"payload":{"count":14280}}"#);
    }
    if path.ends_with("/submit-listens") {
        return Reply::json(200, r#"{"status":"ok"}"#);
    }
    Reply::json(200, r#"{"status":"ok"}"#)
}

pub fn seed_rpcs(obs_port: u16) -> Vec<(&'static str, Value)> {
    let mut calls = vec![
        (
            "settings.patch",
            json!({
                "crossfadeSec": 4,
                "crossfadeCurve": "equal_power",
                "scrobbleEnabled": true,
                "scrobbleNowPlaying": true,
                "blockedKeywords": ["nightcore", "sped up", "8d audio", "type beat"]
            }),
        ),
        (
            "settings.desktop_patch",
            json!({
                "globalHotkeysEnabled": true,
                "discordRpcEnabled": true,
                "discordRpcLyrics": true,
                "obsEnabled": true,
                "obsServer": true,
                "obsPort": obs_port,
                "obsTheme": "card",
                "obsProgress": true,
                "customCss": "[data-ui=\"card\"] {\n  border-radius: 16px;\n}\n"
            }),
        ),
        (
            "scrobble.listenbrainz_connect",
            json!({ "token": "preview-token" }),
        ),
        ("sound.set_eq_enabled", json!({ "on": true })),
        ("sound.apply_eq_preset", json!({ "id": "bassBoost" })),
        ("sound.save_eq_preset", json!({ "name": "Late Night" })),
    ];

    for i in 1..=25 {
        calls.push((
            "library.block",
            json!({
                "entry": {
                    "kind": "user",
                    "id": format!("{}", 7000 + i),
                    "name": format!("Blocked Artist #{i}"),
                    "avatarUrl": "https://i1.sndcdn.com/artworks-acid-rain-t200x200.png",
                    "scUserIds": [format!("{}", 7000 + i)]
                }
            }),
        ));
    }
    calls
}
