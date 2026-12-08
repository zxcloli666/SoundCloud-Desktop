use std::sync::Arc;

use sc_i18n::Lang;
use scd_surface::{SurfaceConfig, SurfaceEvent, SurfaceWindow, WindowMaterial, WindowMode};
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};

use crate::INSTALLER_VERSION;
use crate::cli::CliOptions;
use crate::icons::window_icon;
use crate::install::{InstallError, InstallProgressEvent};
use crate::ui::SHELL_RADIUS;
use crate::ui::setup_loop::run_setup_loop;
use crate::ui::uninstall_loop::run_uninstall_loop;
use crate::uninstall::UninstallProgressEvent;

#[derive(Debug)]
pub(crate) enum WindowMsg {
    Surface(SurfaceEvent),
    Install(InstallProgressEvent),
    InstallError(InstallError),
    Uninstall(UninstallProgressEvent),
    UninstallError(String),
}

pub fn run_setup_gui(
    cli: CliOptions,
    lang: Lang,
    embedded_archive: &'static [u8],
    embedded_raw_bytes: u64,
) -> i32 {
    run_setup_loop(cli, lang, embedded_archive, embedded_raw_bytes)
}

pub fn run_uninstall_gui(cli: CliOptions, lang: Lang) -> i32 {
    run_uninstall_loop(cli, lang, INSTALLER_VERSION)
}

pub(crate) fn create_surface(
    event_loop: &EventLoopWindowTarget<WindowMsg>,
    proxy: &EventLoopProxy<WindowMsg>,
    width: f64,
    height: f64,
    title: &str,
) -> Result<SurfaceWindow, scd_surface::SurfaceError> {
    let proxy_clone = proxy.clone();
    let sink = Arc::new(move |ev| proxy_clone.send_event(WindowMsg::Surface(ev)).is_ok());
    let config = SurfaceConfig {
        title: title.to_owned(),
        width,
        height,
        position: None,
        mode: WindowMode::Normal,
        material: WindowMaterial::None,
        skip_taskbar: false,
        resizable: false,
        visible: true,
        dark: true,
        corner_radius: f64::from(SHELL_RADIUS),
        ..SurfaceConfig::default()
    };
    let mut surface = SurfaceWindow::new_with_sink(event_loop, sink, config)?;
    if let Some(icon) = window_icon() {
        surface.window().set_window_icon(Some(icon));
    }
    center_on_primary(&mut surface, width, height);
    Ok(surface)
}

fn center_on_primary(surface: &mut SurfaceWindow, width: f64, height: f64) {
    let monitors = surface.monitors();
    if let Some(mon) = monitors.iter().find(|m| m.is_primary).or(monitors.first()) {
        let scale = mon.scale_factor.max(1.0);
        let mw = f64::from(mon.width) / scale;
        let mh = f64::from(mon.height) / scale;
        let mx = f64::from(mon.x) / scale;
        let my = f64::from(mon.y) / scale;
        surface.set_position(mx + (mw - width) * 0.5, my + (mh - height) * 0.5);
    }
}
