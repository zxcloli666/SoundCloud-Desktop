use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Platform feature switches used by the host composition and exposed to the UI.
///
/// Capabilities are intentionally runtime flags (rather than scattered
/// `target_os = "android"` checks) so tests, preview hosts and the Android
/// shell can all compose the same subset of modules deterministically.
pub const CAPABILITIES_KEY: &str = "app.capabilities";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct Capabilities {
    // Native tray icon, tray menu and close-to-tray behavior.
    pub tray: bool,
    // Separate desktop mini-player window.
    pub miniplayer: bool,
    // System-wide keyboard shortcuts.
    pub hotkeys: bool,
    // Desktop wallpaper reader, picker and slideshow.
    pub wallpaper: bool,
    // Discord Rich Presence.
    pub discord: bool,
    // OBS overlay HTTP server and text export.
    pub obs: bool,
    // Desktop self-updater.
    pub updater: bool,
    // OS login autostart integration.
    pub autostart: bool,
    // Native app icon presets (window/taskbar on desktop, launcher on Android).
    pub app_icon: bool,
    // Desktop window layout: sidebar, pinned items and UI scale.
    pub desktop_layout: bool,
    // Native desktop notifications backend.
    pub notifications: bool,
    // Native desktop app badge integration.
    pub app_badge: bool,
    // Desktop call-proxy mesh client.
    pub call_proxy: bool,
    // Local voice assistant engine.
    pub voice: bool,
    // Shazam-style track recognition (microphone/system audio capture).
    pub recognize: bool,
    // Local lyrics alignment and ONNX Runtime model downloads.
    pub lyrics_align: bool,
    // Reveal files in the desktop file manager.
    pub file_reveal: bool,
    // Desktop-hosted mobile companion action sync.
    pub mobile_sync: bool,
    // Chat and social client.
    pub chats: bool,
    // Listening rooms (Together).
    pub rooms: bool,
    // Star subscriptions, checkout and in-app Boosty/card WebView payments.
    pub payments: bool,
}

impl Capabilities {
    // Full desktop build: every integration is available.
    pub const fn desktop() -> Self {
        Self {
            tray: true,
            miniplayer: true,
            hotkeys: true,
            wallpaper: true,
            discord: true,
            obs: true,
            updater: true,
            autostart: true,
            app_icon: true,
            desktop_layout: true,
            notifications: true,
            app_badge: true,
            call_proxy: true,
            voice: true,
            recognize: true,
            lyrics_align: true,
            file_reveal: true,
            mobile_sync: true,
            chats: true,
            rooms: true,
            payments: true,
        }
    }

    // Android is a first-class mobile client with a trimmed host:
    // desktop shell integrations, microphone features (voice + track
    // recognition), local ONNX lyrics alignment, desktop-side mobile sync and
    // file manager reveal are off; chats, rooms, native notifications and
    // payments (through the native Android pay WebView) stay enabled.
    pub const fn android() -> Self {
        Self {
            tray: false,
            miniplayer: false,
            hotkeys: false,
            wallpaper: false,
            discord: false,
            obs: false,
            updater: false,
            autostart: false,
            app_icon: true,
            desktop_layout: false,
            notifications: true,
            app_badge: false,
            call_proxy: false,
            voice: false,
            recognize: false,
            lyrics_align: false,
            file_reveal: false,
            mobile_sync: false,
            chats: true,
            rooms: true,
            payments: true,
        }
    }
}

impl Default for Capabilities {
    fn default() -> Self {
        Self::desktop()
    }
}
