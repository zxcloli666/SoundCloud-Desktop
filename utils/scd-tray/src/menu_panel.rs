use crate::action::TrayAnchor;
use crate::platform::MainThread;

#[cfg(target_os = "macos")]
pub(crate) struct MenuPanelHandle(crate::macos_panel::MacPanelHandle);

#[cfg(target_os = "windows")]
pub(crate) struct MenuPanelHandle(crate::windows_flyout::WinFlyoutHandle);

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(crate) struct MenuPanelHandle;

impl MenuPanelHandle {
    pub(crate) fn attach(
        raw_handle: isize,
        dispatch: Option<MainThread>,
        dark: bool,
    ) -> Option<Self> {
        #[cfg(target_os = "macos")]
        {
            crate::macos_panel::MacPanelHandle::attach(raw_handle, dispatch, dark).map(Self)
        }
        #[cfg(target_os = "windows")]
        {
            crate::windows_flyout::WinFlyoutHandle::attach(raw_handle, dispatch, dark).map(Self)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let _ = (raw_handle, dispatch, dark);
            None
        }
    }

    pub(crate) fn toggle(&self, anchor: TrayAnchor) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        self.0.toggle(anchor);
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = anchor;
    }

    pub(crate) fn hide(&self) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        self.0.hide();
    }

    pub(crate) fn set_height(&self, height: f64) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        self.0.set_height(height);
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = height;
    }

    pub(crate) fn set_dark(&self, dark: bool) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        self.0.set_dark(dark);
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = dark;
    }

    pub(crate) fn shutdown(&self) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        self.0.shutdown();
    }
}
