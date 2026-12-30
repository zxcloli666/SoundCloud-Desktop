use scd_dialogs::RawParent;
use scd_host::MiniPlayerCommand;
use scd_surface::SurfaceEvent;
use scd_tray::TrayAnchor;

use crate::load_error_scene::LoadDiagnosis;
use crate::minimize::MinimizeEvent;
use crate::pay_visit::OpenPayRequest;
#[cfg(not(windows))]
use crate::snapshot::OverlayInput;
use crate::window_port::WindowCmd;

pub(crate) enum MiniPlayerEvent {
    Command(MiniPlayerCommand),
    Surface(SurfaceEvent),
    SliceChanged,
    ClockTick,
    CoverReady,
    WaveformReady { urn: String, bars: Vec<f32> },
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) enum TrayMenuEvent {
    Surface(SurfaceEvent),
    Visibility(bool),
    SliceChanged,
    ClockTick,
    SleepTick,
    CoverReady,
}

pub(crate) enum UserEvent {
    MainThread(Box<dyn FnOnce() + Send>),
    DialogParent(Box<dyn FnOnce(Option<RawParent>) + Send>),
    WindowCmd(WindowCmd),
    Minimize(MinimizeEvent),
    ShowMain,
    HideMain,
    SetTitle(String),
    SetBackground(String),
    ApplyZoom,
    SyncKeepWebview,
    MainPageLoaded,
    MainFirstPaint,
    LoadWatchdog(u64),
    LoadDiagnosisReady(u64, LoadDiagnosis),
    #[cfg(target_os = "linux")]
    MainLoadFailed(String),
    #[cfg(target_os = "linux")]
    MainProcessTerminated(String),
    #[cfg(not(windows))]
    LoadErrorInput(OverlayInput),
    BlurSettle(u64),
    ToggleMiniPlayer {
        anchor: TrayAnchor,
    },
    ToggleMenu {
        anchor: TrayAnchor,
    },
    HideMenu,
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    TrayMenu(TrayMenuEvent),
    MiniPlayer(MiniPlayerEvent),
    OpenPayPage(OpenPayRequest),
    ClosePayPage(Option<u64>),
    MobileSync(scd_mobile_sync::WindowCommand),
    #[cfg(target_os = "linux")]
    SetIcon(sc_app_icon::IconRgba),
    Quit,
}
