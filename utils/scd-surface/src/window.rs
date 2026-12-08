#[cfg(target_os = "linux")]
use tao::dpi::PixelUnit;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopWindowTarget;
#[cfg(target_os = "linux")]
use tao::window::WindowSizeConstraints;
use tao::window::{Window, WindowBuilder};

use crate::types::{SurfaceConfig, SurfaceError, WindowMode};

#[cfg(target_os = "windows")]
pub(crate) type BuiltWindow = (Window, Option<crate::platform::DCompSeed>);

#[cfg(not(target_os = "windows"))]
pub(crate) type BuiltWindow = Window;

pub(crate) fn build_surface_window<E: 'static>(
    event_loop: &EventLoopWindowTarget<E>,
    config: &SurfaceConfig,
) -> Result<BuiltWindow, SurfaceError> {
    let initial_visible = cfg!(target_os = "linux");
    let focusable = config.mode != WindowMode::OverlayNoFocus;
    let mut builder = WindowBuilder::new()
        .with_title(&config.title)
        .with_inner_size(LogicalSize::new(config.width, config.height))
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(config.resizable)
        .with_focused(focusable)
        .with_visible(initial_visible);
    if let Some((x, y)) = config.position {
        builder = builder.with_position(LogicalPosition::new(x, y));
    }
    #[cfg(target_os = "windows")]
    let dcomp_seed = {
        use tao::platform::windows::WindowBuilderExtWindows;
        let seed = crate::platform::prepare_dcomp(config.present_mode);
        builder = builder
            .with_focusable(focusable)
            .with_skip_taskbar(config.skip_taskbar || config.mode == WindowMode::OverlayNoFocus)
            .with_undecorated_shadow(false)
            .with_no_redirection_bitmap(seed.is_some());
        seed
    };
    #[cfg(target_os = "linux")]
    {
        use tao::platform::unix::WindowBuilderExtUnix;
        if !config.resizable {
            builder = builder
                .with_inner_size_constraints(fixed_size_constraints(config.width, config.height));
        }
        builder = builder
            .with_skip_taskbar(config.skip_taskbar || config.mode == WindowMode::OverlayNoFocus)
            .with_transparent_draw(false)
            .with_double_buffered(false)
            .with_default_vbox(false);
    }
    let window = builder
        .build(event_loop)
        .map_err(|e| SurfaceError::WindowCreate(e.to_string()))?;
    #[cfg(target_os = "linux")]
    if !config.resizable {
        add_size_child(&window);
        pin_size(&window, config.width, config.height);
    }
    #[cfg(target_os = "windows")]
    {
        Ok((window, dcomp_seed))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(window)
    }
}

#[cfg(target_os = "linux")]
fn fixed_size_constraints(width: f64, height: f64) -> WindowSizeConstraints {
    let w = PixelUnit::Logical(width.into());
    let h = PixelUnit::Logical(height.into());
    WindowSizeConstraints::new(Some(w), Some(h), Some(w), Some(h))
}

#[cfg(target_os = "linux")]
fn add_size_child(window: &Window) {
    use gtk::prelude::*;
    use tao::platform::unix::WindowExtUnix;
    let child = gtk::Fixed::new();
    child.show();
    window.gtk_window().add(&child);
}

#[cfg(target_os = "linux")]
pub(crate) fn pin_size(window: &Window, width: f64, height: f64) {
    use gtk::prelude::*;
    use tao::platform::unix::WindowExtUnix;
    let (w, h) = (width.round() as i32, height.round() as i32);
    let gtk_window = window.gtk_window();
    if let Some(child) = gtk_window.child() {
        child.set_size_request(w, h);
    }
    gtk_window.set_default_size(w, h);
    window.set_inner_size_constraints(fixed_size_constraints(width, height));
}
