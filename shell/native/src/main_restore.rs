use std::sync::Arc;
use std::time::Instant;

use scd_host::Host;
use tao::event_loop::EventLoopProxy;
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tokio::runtime::Handle;
use wry::WebContext;

#[cfg(target_os = "linux")]
use gtk::prelude::*;

use crate::UserEvent;
use crate::main_window::MainWindowHost;
use crate::minimize::RestoreDecision;
use crate::snapshot;
use crate::webview::MainWebViewOpts;

impl MainWindowHost {
    pub fn show(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        self.hidden_to_tray = false;
        self.stop_occlusion_poll();
        if self.load_error.is_active() {
            self.raise_window();
            self.load_error
                .on_resized(&self.window, &mut self.snapshot, host, &self.bg_hex);
            return;
        }
        self.restore_if_minimized(web_context, host, proxy, runtime, true);
    }

    pub fn on_first_paint(&mut self, host: &Host) {
        self.load_error.disarm_watchdog();
        let first_paint_ms = self.paint.on_first_paint();
        if self.minimize.on_webview_painted() {
            self.cancel_swap_timer();
            let started = Instant::now();
            if let Some(view) = &self.webview {
                self.snapshot.swap_to_live(&self.window, view);
            } else {
                self.snapshot.clear_and_hide(&self.window);
            }
            let swap_ms = started.elapsed().as_secs_f64() * 1000.0;
            self.paint.log_snapshot_swap(first_paint_ms, swap_ms);
            self.report(host);
        }
        self.sync_intercept_flag();
    }

    pub(crate) fn restore_if_minimized(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        bring_to_front: bool,
    ) {
        match self.minimize.on_restore(self.webview.is_some()) {
            RestoreDecision::CancelPending | RestoreDecision::CancelQuick => {
                self.cancel_all_minimize_timers();
                snapshot::drop_pending_snapshot();
                self.snapshot.clear_and_hide(&self.window);
                if bring_to_front {
                    self.raise_window();
                }
                self.visibility
                    .set_main_visible(self.webview.as_ref(), host, true);
                if let Some(view) = &self.webview
                    && (bring_to_front || self.window.is_focused())
                {
                    let _ = view.focus();
                }
                self.report(host);
                self.sync_intercept_flag();
                tracing::info!("[MainWindow] restored before unload delay, kept live webview");
            }
            RestoreDecision::SwapAlreadyPainted => {
                self.cancel_all_minimize_timers();
                if bring_to_front {
                    self.raise_window();
                }
                if let Some(view) = &self.webview {
                    self.snapshot.swap_to_live(&self.window, view);
                }
                self.visibility
                    .set_main_visible(self.webview.as_ref(), host, true);
                self.report(host);
                self.sync_intercept_flag();
            }
            RestoreDecision::ResumeRestoring(seq) => {
                self.cancel_unload_timer();
                self.cancel_capture_timer();
                if bring_to_front {
                    self.raise_window();
                }
                self.arm_swap_fallback(seq, proxy, runtime);
                self.visibility
                    .set_main_visible(self.webview.as_ref(), host, true);
                self.report(host);
            }
            RestoreDecision::RecreateUnderSnapshot(seq) => {
                self.recreate_under_snapshot(
                    seq,
                    web_context,
                    host,
                    proxy,
                    runtime,
                    bring_to_front,
                );
            }
            RestoreDecision::AlreadyRestoring => {
                if bring_to_front {
                    self.raise_window();
                }
                self.report(host);
            }
            RestoreDecision::NormalShow => {
                if bring_to_front {
                    self.show_normal(web_context, host, proxy, runtime);
                }
            }
        }
    }

    fn recreate_under_snapshot(
        &mut self,
        seq: u64,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        bring_to_front: bool,
    ) {
        self.load_error.disarm_watchdog();
        self.cancel_all_minimize_timers();
        let started = self.paint.begin();
        let latest_bg = host.themes().look().bg;
        self.apply_background(&latest_bg);
        if bring_to_front {
            self.raise_window();
        }
        let native_ms = started.elapsed().as_secs_f64() * 1000.0;
        self.snapshot.begin_atomic_create();
        let opts = MainWebViewOpts {
            focused: false,
            offscreen_restore: true,
        };
        let created = self.ensure_webview_with_opts(web_context, host, proxy, opts);
        if created.is_ok() {
            self.apply_initial_zoom(host);
            self.snapshot.keep_on_top_after_webview_create(&self.window);
        }
        self.snapshot.commit_atomic_create();
        if let Err(error) = created {
            tracing::error!(%error, "failed to recreate main webview on minimize restore");
            self.snapshot.clear_and_hide(&self.window);
            #[cfg(windows)]
            crate::webview2::exit_with_runtime_error();
        } else {
            self.arm_swap_fallback(seq, proxy, runtime);
            self.visibility
                .set_main_visible(self.webview.as_ref(), host, true);
            self.report(host);
            self.paint.log_recreated(started, native_ms);
        }
        self.sync_intercept_flag();
    }

    fn show_normal(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        let started = self.paint.begin();
        let latest_bg = host.themes().look().bg;
        self.apply_background(&latest_bg);
        self.raise_window();
        let native_ms = started.elapsed().as_secs_f64() * 1000.0;
        let recreated = self.webview.is_none();
        if recreated {
            let opts = MainWebViewOpts {
                focused: true,
                offscreen_restore: false,
            };
            if let Err(error) = self.ensure_webview_with_opts(web_context, host, proxy, opts) {
                tracing::error!(%error, "failed to recreate main webview");
                #[cfg(windows)]
                crate::webview2::exit_with_runtime_error();
                #[cfg(not(windows))]
                {
                    self.show_load_error(
                        host,
                        proxy,
                        runtime,
                        crate::load_error_scene::LoadErrorKind::CreateFailed { detail: error },
                    );
                    return;
                }
            }
            self.apply_initial_zoom(host);
            self.load_error.arm_watchdog(proxy, runtime);
        }
        self.visibility
            .set_main_visible(self.webview.as_ref(), host, true);
        if let Some(view) = &self.webview {
            let _ = view.focus();
        }
        self.report(host);
        self.sync_intercept_flag();
        if recreated {
            self.paint.log_recreated(started, native_ms);
        }
    }

    fn raise_window(&self) {
        #[cfg(target_os = "linux")]
        {
            let gtk_win = self.window.gtk_window();
            if let Some(vbox) = self.window.default_vbox() {
                vbox.show();
            }
            gtk_win.show();
            if self.window.is_minimized() {
                gtk_win.deiconify();
            }
            gtk_win.present();
        }
        #[cfg(not(target_os = "linux"))]
        {
            if self.window.is_minimized() {
                self.window.set_minimized(false);
            }
            self.window.set_visible(true);
            self.window.set_focus();
        }
    }
}
