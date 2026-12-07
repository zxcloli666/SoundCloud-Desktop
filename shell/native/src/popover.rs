use scd_host::Host;
use scd_tray::{POPOVER_H, POPOVER_LABEL, POPOVER_W, PopoverTrigger, ToggleDecision, TrayAnchor};
use tao::event::WindowEvent;
use tao::event_loop::EventLoopWindowTarget;
use tao::window::{Window, WindowId};
use url::Url;
use wry::WebContext;

use crate::UserEvent;
use crate::flyout::{self, FlyoutSpec, FlyoutWindow};

const SPEC: FlyoutSpec<'static> = FlyoutSpec {
    label: POPOVER_LABEL,
    title: "Mini Player",
    width: POPOVER_W,
    height: POPOVER_H,
    always_on_top: true,
};

#[derive(Default)]
pub struct PopoverState {
    flyout: Option<FlyoutWindow>,
    last_dpr: Option<f64>,
}

impl PopoverState {
    pub fn owns(&self, id: WindowId) -> bool {
        self.flyout.as_ref().is_some_and(|f| f.id() == id)
    }

    pub fn toggle(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        web_context: &mut WebContext,
        host: &Host,
        main_window: &Window,
        anchor: TrayAnchor,
        trigger: PopoverTrigger,
    ) {
        let visible = self.flyout.as_ref().is_some_and(|f| f.window.is_visible());
        let ref_win = self
            .flyout
            .as_ref()
            .map(|f| &f.window)
            .unwrap_or(main_window);
        let (screens, primary) = flyout::screens(ref_win);

        match host
            .tray()
            .decide_popover_toggle(visible, &anchor, trigger, &screens, primary)
        {
            ToggleDecision::Hide => {
                if let Some(flyout) = &self.flyout
                    && flyout::hide_if_visible(flyout, host)
                {
                    host.tray().mark_popover_hidden();
                }
            }
            ToggleDecision::Debounced => {
                host.tray().set_popover_open(visible);
            }
            ToggleDecision::Show(mut point) => {
                if self.flyout.is_none() {
                    let Ok(mut url) = host.issue_tray_url().parse::<Url>() else {
                        return;
                    };
                    url.set_query(Some("surface=popover"));
                    let Some(created) = flyout::create(
                        target,
                        web_context,
                        SPEC,
                        url.as_str(),
                        host.opener(),
                        host.navigation_policy(),
                    ) else {
                        return;
                    };
                    self.flyout = Some(created);
                }
                let Some(flyout) = &self.flyout else {
                    return;
                };
                if point.is_none() {
                    let (fresh_screens, fresh_primary) = flyout::screens(&flyout.window);
                    point = host
                        .tray()
                        .place_popover(&anchor, &fresh_screens, fresh_primary);
                }
                flyout::show_at(flyout, host, point, SPEC.always_on_top);
                host.tray().set_popover_open(true);
                if let Some(dpr) = self.last_dpr {
                    flyout::apply_dpr_zoom(flyout, dpr);
                }
            }
        }
    }

    pub fn hide(&mut self, host: &Host) {
        if let Some(flyout) = &self.flyout
            && flyout::hide_if_visible(flyout, host)
        {
            host.tray().mark_popover_hidden();
        }
    }

    pub fn close(&mut self) {
        self.flyout = None;
    }

    pub fn start_drag(&self) {
        if let Some(flyout) = &self.flyout {
            flyout::start_drag(flyout);
        }
    }

    pub fn report_dpr(&mut self, dpr: f64) {
        if !dpr.is_finite() || dpr <= 0.0 {
            return;
        }
        self.last_dpr = Some(dpr);
        if let Some(flyout) = &self.flyout {
            flyout::apply_dpr_zoom(flyout, dpr);
        }
    }

    pub fn handle_window_event(&mut self, host: &Host, event: &WindowEvent<'_>) {
        match event {
            WindowEvent::CloseRequested => {
                self.hide(host);
            }
            WindowEvent::Moved(pos) => {
                if self.flyout.as_ref().is_some_and(|f| f.window.is_visible()) {
                    host.tray().record_popover_move(pos.x, pos.y);
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if let (Some(dpr), Some(flyout)) = (self.last_dpr, &self.flyout) {
                    flyout::apply_dpr_zoom(flyout, dpr);
                }
            }
            WindowEvent::Destroyed => {
                self.flyout = None;
                host.drop_surface("popover");
            }
            _ => {}
        }
    }
}
