#[cfg(any(target_os = "windows", test))]
mod button;
#[cfg(any(target_os = "windows", test))]
mod glyph;
#[cfg(target_os = "windows")]
mod toolbar;

use sc_i18n::Lang;

use crate::menu::MenuState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TaskbarState {
    pub(crate) lang: Lang,
    pub(crate) has_track: bool,
    pub(crate) playing: bool,
}

impl From<&MenuState> for TaskbarState {
    fn from(menu: &MenuState) -> Self {
        Self {
            lang: menu.lang,
            has_track: menu.has_track,
            playing: menu.playing,
        }
    }
}

#[cfg(target_os = "windows")]
pub(crate) use self::toolbar::TaskbarHandle;

#[cfg(not(target_os = "windows"))]
use crate::manager::ActionCallback;
#[cfg(not(target_os = "windows"))]
use crate::platform::MainThread;

#[cfg(not(target_os = "windows"))]
pub(crate) struct TaskbarHandle;

#[cfg(not(target_os = "windows"))]
impl TaskbarHandle {
    pub(crate) fn attach(
        _hwnd: isize,
        _dispatch: Option<MainThread>,
        _on_action: ActionCallback,
        _initial: TaskbarState,
    ) -> Option<Self> {
        None
    }

    pub(crate) fn sync(&self, _next: TaskbarState) {}

    pub(crate) fn shutdown(&self) {}
}

#[cfg(all(test, not(target_os = "windows")))]
mod tests {
    use std::sync::Arc;

    use sc_i18n::Lang;

    use super::{TaskbarHandle, TaskbarState};

    #[test]
    fn non_windows_taskbar_attach_returns_none() {
        let initial = TaskbarState {
            lang: Lang::En,
            has_track: true,
            playing: false,
        };
        let handle = TaskbarHandle::attach(0x1234, None, Arc::new(|_| {}), initial);
        assert!(handle.is_none());
    }
}
