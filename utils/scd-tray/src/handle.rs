use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Slice;
use tokio::sync::broadcast;
use tokio::task::AbortHandle;

use crate::action::{
    CloseDecision, ClosePreference, ClosePromptAction, LeftClickAction, PopoverTrigger, TrayAction,
    TrayAnchor, TrayShellEvent,
};
use crate::icon::TrayIconImage;
use crate::manager::{Manager, TrayStatus};
use crate::menu::MenuState;
use crate::menu_panel::{MenuPanelHandle, VisibilityCallback};
use crate::platform::{EventPump, MainThread};
use crate::popover::{Point, Screen, ToggleDecision};
use crate::taskbar::TaskbarHandle;

pub(crate) struct Running {
    pub(crate) _pump: Option<EventPump>,
    pub(crate) task: Option<AbortHandle>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

#[derive(Clone)]
pub struct TrayHandle {
    pub(crate) manager: Arc<Manager>,
    pub(crate) slice: Slice<TrayStatus>,
    pub(crate) shell_tx: broadcast::Sender<TrayShellEvent>,
    pub(crate) main_thread: Option<MainThread>,
    pub(crate) running: Arc<Mutex<Option<Running>>>,
}

impl TrayHandle {
    pub fn status(&self) -> TrayStatus {
        self.manager.status()
    }

    pub fn is_available(&self) -> bool {
        self.manager.status().available
    }

    pub fn close_decision(&self) -> CloseDecision {
        self.manager.close_decision()
    }

    pub fn request_close(&self) -> CloseDecision {
        self.manager.request_close()
    }

    pub fn dismiss_close_prompt(&self) {
        self.manager.dismiss_close_prompt();
    }

    pub async fn choose_close_prompt(&self, action: ClosePromptAction, remember: bool) {
        self.manager.choose_close_prompt(action, remember).await;
    }

    pub fn sync_menu(&self, menu: MenuState) {
        self.manager.sync_menu(menu);
    }

    pub fn set_close_preference(&self, preference: ClosePreference) -> TrayStatus {
        self.manager.set_close_preference(preference)
    }

    pub fn set_left_click(&self, action: LeftClickAction) {
        self.manager.set_left_click(action);
    }

    pub fn set_popover_open(&self, open: bool) {
        self.manager.set_popover_open(open);
    }

    pub fn set_unread(&self, unread: bool) {
        self.manager.set_unread(unread);
    }

    pub fn set_icon(&self, icon: TrayIconImage) {
        self.manager.set_icon(icon);
    }

    pub fn set_tooltip(&self, tooltip: &str) {
        self.manager.set_tooltip(tooltip);
    }

    pub fn set_bar_title(&self, title: Option<&str>) {
        self.manager.set_bar_title(title);
    }

    pub fn show_window(&self) {
        self.manager.show_window();
    }

    pub fn hide_window(&self) {
        self.manager.hide_window();
    }

    pub fn toggle_popover(&self) {
        self.manager.toggle_popover();
    }

    pub fn hide_popover(&self) {
        self.manager.hide_popover();
    }

    pub fn hide_menu(&self) {
        self.manager.hide_menu();
    }

    pub fn open_route(&self, route: String) {
        self.manager.open_route(&route);
    }

    pub fn set_on_open_route(&self, callback: impl Fn(&str) + Send + Sync + 'static) {
        self.manager.set_on_open_route(Arc::new(callback));
    }

    pub fn quit(&self) {
        self.manager.quit();
    }

    pub fn start_popover_drag(&self) {
        self.manager.start_popover_drag();
    }

    pub fn report_popover_dpr(&self, dpr: f64) {
        self.manager.report_popover_dpr(dpr);
    }

    pub fn attach_menu_window(&self, raw_handle: isize, on_visibility: Option<VisibilityCallback>) {
        let panel = MenuPanelHandle::attach(
            raw_handle,
            self.main_thread.clone(),
            self.manager.menu_dark(),
            on_visibility,
        );
        self.manager.attach_menu_panel(panel);
    }

    pub fn toggle_menu_window(&self, anchor: TrayAnchor) {
        self.manager.toggle_menu_panel(anchor);
    }

    pub fn hide_menu_window(&self) {
        self.manager.hide_menu_panel();
    }

    pub fn set_menu_height(&self, height: f64) {
        self.manager.set_menu_height(height);
    }

    pub fn set_menu_dark(&self, dark: bool) {
        self.manager.set_menu_dark(dark);
    }

    pub fn decide_popover_toggle(
        &self,
        visible: bool,
        anchor: &TrayAnchor,
        trigger: PopoverTrigger,
        screens: &[Screen],
        primary_index: Option<usize>,
    ) -> ToggleDecision {
        self.manager
            .decide_popover_toggle(visible, anchor, trigger, screens, primary_index)
    }

    pub fn place_popover(
        &self,
        anchor: &TrayAnchor,
        screens: &[Screen],
        primary_index: Option<usize>,
    ) -> Option<Point> {
        self.manager.place_popover(anchor, screens, primary_index)
    }

    pub fn mark_popover_hidden(&self) {
        self.manager.mark_popover_hidden();
    }

    pub fn record_popover_move(&self, x: i32, y: i32) {
        self.manager.record_popover_move(Point { x, y });
    }

    pub fn persist_popover_position(&self) {
        self.manager.persist_popover_position();
    }

    pub fn trigger_action(&self, action: TrayAction) {
        self.manager.trigger_action(action, None);
    }

    pub fn shell_events(&self) -> broadcast::Receiver<TrayShellEvent> {
        self.shell_tx.subscribe()
    }

    pub fn attach_taskbar(&self, hwnd: isize) {
        let taskbar = TaskbarHandle::attach(
            hwnd,
            self.main_thread.clone(),
            self.manager.action_callback(),
            self.manager.taskbar_state(),
        );
        self.manager.attach_taskbar(taskbar);
    }

    pub fn slice(&self) -> &Slice<TrayStatus> {
        &self.slice
    }

    pub fn shutdown(&self) {
        let running = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        drop(running);
        self.manager.shutdown();
    }
}
