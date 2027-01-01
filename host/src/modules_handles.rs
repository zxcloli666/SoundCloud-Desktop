use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use sc_app_icon::AppIcon;
use sc_diag_app::DiagHandle;
use sc_net::HealthHandle;
use scd_app_icon::SystemDriver;
use scd_autostart::AutostartHandle;
use scd_badge::BadgeHandle;
use scd_boot::BootHandle;
use scd_call::CallHandle;
use scd_chat::DockHandle;
use scd_discord::DiscordHandle;
use scd_hotkeys::HotkeysHandle;
use scd_instance::InstanceHandle;
use scd_lyrics_align::LyricsAlignHandle;
use scd_media_keys::MediaKeysHandle;
use scd_notify::NotifyHandle;
use scd_obs::ObsHandle;
use scd_themes::ThemesHandle;
use scd_tray::TrayHandle;
use scd_updater::UpdaterHandle;
use scd_voice_agent::VoiceHandle;
use scd_wallpaper::WallpaperHandle;
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::miniplayer::MiniPlayerHandle;

pub struct Handles {
    pub health: Option<HealthHandle>,
    pub diag: DiagHandle,
    pub autostart: Option<AutostartHandle>,
    pub app_icon: AppIcon,
    pub window_icon: Option<Arc<SystemDriver>>,
    pub badge: BadgeHandle,
    pub boot: BootHandle,
    pub call: Option<CallHandle>,
    pub discord: Option<DiscordHandle>,
    pub instance: InstanceHandle,
    pub dock: DockHandle,
    pub title: watch::Receiver<String>,
    pub hotkeys: Option<HotkeysHandle>,
    pub lyrics_align: LyricsAlignHandle,
    pub media_keys: MediaKeysHandle,
    pub miniplayer: Option<MiniPlayerHandle>,
    pub(crate) mobile_sync: Option<crate::mobile_sync::Registered>,
    pub notify: NotifyHandle,
    pub obs: Option<ObsHandle>,
    pub themes: ThemesHandle,
    pub tasks: Vec<AbortHandle>,
    pub started_hidden: Arc<AtomicBool>,
    pub tray: Option<TrayHandle>,
    pub updater: Option<UpdaterHandle>,
    pub voice: Option<VoiceHandle>,
    pub wallpaper: Option<WallpaperHandle>,
}
