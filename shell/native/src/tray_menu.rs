use scd_host::Host;
use scd_tray::TrayAnchor;
use tao::event::WindowEvent;
use tao::event_loop::EventLoopWindowTarget;
use tao::window::WindowId;
use wry::WebContext;

#[cfg(any(target_os = "macos", target_os = "windows"))]
use scd_tray::{TRAY_MENU_INITIAL_HEIGHT, TRAY_MENU_LABEL, tray_menu_width};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use url::Url;

#[cfg(target_os = "macos")]
use tao::platform::macos::WindowExtMacOS;
#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;

use crate::UserEvent;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::flyout::{self, FlyoutSpec, FlyoutWindow};

#[cfg(any(target_os = "macos", target_os = "windows"))]
const SPEC: FlyoutSpec<'static> = FlyoutSpec {
    label: TRAY_MENU_LABEL,
    title: "Tray Menu",
    width: tray_menu_width(),
    height: TRAY_MENU_INITIAL_HEIGHT,
    always_on_top: true,
};

#[derive(Default)]
pub struct TrayMenuState {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    flyout: Option<FlyoutWindow>,
}

impl TrayMenuState {
    pub fn owns(&self, id: WindowId) -> bool {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        {
            self.flyout.as_ref().is_some_and(|f| f.id() == id)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let _ = id;
            false
        }
    }

    pub fn toggle(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        web_context: &mut WebContext,
        host: &Host,
        anchor: TrayAnchor,
    ) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        {
            if self.ensure_attached(target, web_context, host) {
                host.tray().toggle_menu_window(anchor);
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = (target, web_context, host, anchor);
    }

    pub fn hide(&self, host: &Host) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        {
            host.tray().hide_menu_window();
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = host;
    }

    pub fn close(&mut self) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        {
            self.flyout = None;
        }
    }

    pub fn handle_window_event(&mut self, host: &Host, event: &WindowEvent<'_>) {
        match event {
            WindowEvent::CloseRequested => self.hide(host),
            WindowEvent::Destroyed => {
                #[cfg(any(target_os = "macos", target_os = "windows"))]
                {
                    self.flyout = None;
                }
                host.drop_surface("tray-menu");
            }
            _ => {}
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn ensure_attached(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        web_context: &mut WebContext,
        host: &Host,
    ) -> bool {
        if self.flyout.is_some() {
            return true;
        }
        let Ok(mut url) = host.issue_tray_menu_url().parse::<Url>() else {
            return false;
        };
        url.set_query(Some("surface=tray-menu"));
        host.set_surface("tray-menu", false);
        let Some(flyout) = flyout::create(
            target,
            web_context,
            SPEC,
            url.as_str(),
            host.opener(),
            host.navigation_policy(),
        ) else {
            return false;
        };
        attach_handle(&flyout, host);
        self.flyout = Some(flyout);
        true
    }
}

#[cfg(target_os = "macos")]
fn attach_handle(flyout: &FlyoutWindow, host: &Host) {
    let ns_window = flyout.window.ns_window();
    if !ns_window.is_null() {
        host.attach_tray_menu(ns_window as isize);
    }
}

#[cfg(windows)]
fn attach_handle(flyout: &FlyoutWindow, host: &Host) {
    let hwnd = flyout.window.hwnd();
    if hwnd != 0 {
        host.attach_tray_menu(hwnd);
    }
}
