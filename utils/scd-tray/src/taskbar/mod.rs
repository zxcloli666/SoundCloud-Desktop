#[cfg(any(target_os = "windows", test))]
mod button;
#[cfg(any(target_os = "windows", test))]
mod glyph;
#[cfg(target_os = "windows")]
mod toolbar;

#[cfg(target_os = "windows")]
pub(crate) use self::toolbar::TaskbarHandle;

#[cfg(not(target_os = "windows"))]
use crate::manager::ActionCallback;
#[cfg(not(target_os = "windows"))]
use crate::menu::MenuState;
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
        _initial: MenuState,
    ) -> Option<Self> {
        None
    }

    pub(crate) fn sync(&self, _next: MenuState) {}

    pub(crate) fn shutdown(&self) {}
}
