use std::sync::Arc;

use scd_surface::{
    SurfaceConfig, SurfaceError, SurfaceEvent, SurfaceWindow, WindowMaterial, WindowMode,
};
use tao::event_loop::EventLoopWindowTarget;

pub fn create_dialog_surface<T: 'static>(
    event_loop: &EventLoopWindowTarget<T>,
    on_event: impl Fn(SurfaceEvent) -> bool + Send + Sync + 'static,
    title: String,
    width: f64,
    height: f64,
    corner_radius: f64,
    material: WindowMaterial,
) -> Result<SurfaceWindow, SurfaceError> {
    let config = SurfaceConfig {
        title,
        width,
        height,
        position: None,
        mode: WindowMode::Normal,
        material,
        skip_taskbar: false,
        resizable: false,
        visible: true,
        dark: true,
        corner_radius,
        ..SurfaceConfig::default()
    };
    let mut surface = SurfaceWindow::new_with_sink(event_loop, Arc::new(on_event), config)?;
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
