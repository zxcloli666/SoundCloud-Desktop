use scd_dialogs::RawParent;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use scd_surface::SurfaceEvent;
use scd_tray::{PopoverTrigger, TrayAnchor};

use crate::minimize::MinimizeEvent;
use crate::pay_visit::OpenPayRequest;
use crate::window_port::WindowCmd;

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
    MainPageLoaded,
    MainFirstPaint,
    BlurSettle(u64),
    TogglePopover {
        anchor: TrayAnchor,
        trigger: PopoverTrigger,
    },
    HidePopover,
    StartPopoverDrag,
    PopoverDpr(f64),
    ToggleMenu {
        anchor: TrayAnchor,
    },
    HideMenu,
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    TrayMenu(TrayMenuEvent),
    OpenPayPage(OpenPayRequest),
    ClosePayPage(Option<u64>),
    #[cfg(target_os = "linux")]
    SetIcon(sc_app_icon::IconRgba),
    Quit,
}
