use std::sync::{Arc, Mutex};
use std::time::Instant;

use scd_paint::{AccessibilityNode, LayerId, Rect, Renderer, Size};
use tao::dpi::LogicalPosition;
use tao::event::WindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowId};

use crate::a11y::A11yShared;
use crate::input::InputTracker;
use crate::platform::PlatformSurface;
use crate::types::{
    A11yAction, PresentStats, SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEvent,
    SurfaceEventSink, SurfaceInput, WindowMaterial, WindowMode,
};
use crate::window::build_surface_window;

pub struct SurfaceWindow {
    pub(crate) window: Window,
    pub(crate) platform: PlatformSurface,
    shared_a11y: Arc<Mutex<A11yShared>>,
    input: InputTracker,
    mode: WindowMode,
    always_on_top: bool,
    material: WindowMaterial,
    click_through: bool,
    skip_taskbar: bool,
    #[cfg(target_os = "linux")]
    pub(crate) resizable: bool,
    pub(crate) scale_factor: f64,
    pub(crate) logical_size: Size,
    present_stats: PresentStats,
}

impl SurfaceWindow {
    pub fn new(
        event_loop: &EventLoopWindowTarget<SurfaceEvent>,
        proxy: EventLoopProxy<SurfaceEvent>,
        config: SurfaceConfig,
    ) -> Result<Self, SurfaceError> {
        let sink: SurfaceEventSink = Arc::new(move |ev| proxy.send_event(ev).is_ok());
        Self::new_with_sink(event_loop, sink, config)
    }

    pub fn new_with_sink<E: 'static>(
        event_loop: &EventLoopWindowTarget<E>,
        sink: SurfaceEventSink,
        config: SurfaceConfig,
    ) -> Result<Self, SurfaceError> {
        #[cfg(target_os = "windows")]
        let (window, dcomp_seed) = build_surface_window(event_loop, &config)?;
        #[cfg(not(target_os = "windows"))]
        let window = build_surface_window(event_loop, &config)?;
        let scale_factor = window.scale_factor();
        let shared_a11y = Arc::new(Mutex::new(A11yShared::new(
            config.title.clone(),
            config.width,
            config.height,
            scale_factor,
        )));

        let a11y_sink = Arc::clone(&sink);
        let on_a11y: Arc<dyn Fn(A11yAction) + Send + Sync> = Arc::new(move |act| {
            let _ = a11y_sink(SurfaceEvent::A11y(act));
        });

        #[cfg(target_os = "windows")]
        let platform = PlatformSurface::new(
            &window,
            &config,
            sink,
            Arc::clone(&shared_a11y),
            on_a11y,
            dcomp_seed,
        )?;
        #[cfg(not(target_os = "windows"))]
        let platform =
            PlatformSurface::new(&window, &config, sink, Arc::clone(&shared_a11y), on_a11y)?;

        #[cfg(target_os = "linux")]
        {
            platform.sync_gtk_mode(&window, config.mode);
            if !config.visible {
                window.set_visible(false);
            }
        }

        Ok(Self {
            window,
            platform,
            shared_a11y,
            input: InputTracker::default(),
            mode: config.mode,
            always_on_top: config.always_on_top,
            material: config.material,
            click_through: config.click_through,
            skip_taskbar: config.skip_taskbar,
            #[cfg(target_os = "linux")]
            resizable: config.resizable,
            scale_factor,
            logical_size: Size::new(config.width as f32, config.height as f32),
            present_stats: PresentStats::default(),
        })
    }

    pub fn present(
        &mut self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        damage: Option<Rect>,
    ) -> Result<(), SurfaceError> {
        let scale = self.scale_factor();
        let bytes = self
            .platform
            .present(rgba_premul, width, height, scale, damage)?;
        self.present_stats.last_bytes = bytes;
        self.present_stats.total_bytes =
            self.present_stats.total_bytes.saturating_add(bytes as u64);
        self.present_stats.frames = self.present_stats.frames.saturating_add(1);
        Ok(())
    }

    pub fn present_renderer(
        &mut self,
        renderer: &Renderer,
        damage: Option<Rect>,
    ) -> Result<(), SurfaceError> {
        let (Some(pixels), Some((w, h))) = (renderer.premul_rgba(), renderer.dimensions()) else {
            return Ok(());
        };
        self.present(pixels, w, h, damage)
    }

    pub fn present_stats(&self) -> PresentStats {
        self.present_stats
    }

    pub fn set_frame_pacing(&mut self, next_deadline: Option<Instant>, max_fps: Option<f32>) {
        self.platform.set_frame_pacing(next_deadline, max_fps);
    }

    pub fn poll_frame_tick(&mut self) -> bool {
        #[cfg(target_os = "linux")]
        return self.platform.poll_frame_tick();
        #[cfg(not(target_os = "linux"))]
        true
    }

    pub fn frame_callback_count(&self) -> u64 {
        #[cfg(target_os = "linux")]
        return self.platform.frame_callback_count();
        #[cfg(not(target_os = "linux"))]
        0
    }

    pub fn update_accessibility(&mut self, nodes: &[AccessibilityNode]) {
        self.update_accessibility_with_focus(nodes, None);
    }

    pub fn update_accessibility_with_focus(
        &mut self,
        nodes: &[AccessibilityNode],
        focused: Option<&LayerId>,
    ) {
        if let Ok(mut guard) = self.shared_a11y.lock() {
            guard.set_geometry(
                f64::from(self.logical_size.width),
                f64::from(self.logical_size.height),
                self.scale_factor,
            );
            let update = guard.update_nodes(nodes, focused);
            drop(guard);
            self.platform.update_accessibility(update);
        }
    }

    pub fn translate_window_event(&mut self, event: &WindowEvent<'_>) -> Option<SurfaceInput> {
        let translated = self.input.translate(event, self.scale_factor, self.mode)?;
        if self.click_through && translated.is_pointer() {
            return None;
        }
        match translated {
            SurfaceInput::ScaleChanged { scale } => self.scale_factor = scale,
            SurfaceInput::Resized { width, height } => {
                let inv = if self.scale_factor > 0.0 {
                    1.0 / self.scale_factor as f32
                } else {
                    1.0
                };
                self.logical_size = Size::new(width as f32 * inv, height as f32 * inv);
            }
            _ => {}
        }
        Some(translated)
    }

    pub fn enable_canvas_input(&mut self, enabled: bool) {
        #[cfg(target_os = "macos")]
        self.platform.enable_canvas_input(enabled);
        #[cfg(not(target_os = "macos"))]
        let _ = enabled;
    }

    pub fn set_dark(&mut self, dark: bool) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        self.platform.set_dark(dark);
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = dark;
    }

    pub fn sync_external_geometry(&mut self, width: f64, height: f64, scale: f64) {
        self.logical_size = Size::new(width as f32, height as f32);
        if scale > 0.0 {
            self.scale_factor = scale;
        }
    }

    pub fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        self.platform.set_mode(mode)?;
        #[cfg(target_os = "linux")]
        self.platform.sync_gtk_mode(&self.window, mode);
        self.mode = mode;
        Ok(())
    }

    pub fn mode(&self) -> WindowMode {
        self.mode
    }

    pub fn set_always_on_top(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.platform.set_always_on_top(enabled)?;
        #[cfg(target_os = "linux")]
        self.platform.sync_gtk_mode(&self.window, self.mode);
        self.always_on_top = enabled;
        Ok(())
    }

    pub fn always_on_top(&self) -> bool {
        self.always_on_top
    }

    pub fn reassert_topmost(&self) {
        #[cfg(target_os = "linux")]
        self.platform.reassert_topmost(&self.window, self.mode);
        #[cfg(not(target_os = "linux"))]
        self.platform.reassert_topmost();
    }

    pub fn uses_manual_drag(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.platform.uses_panel()
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.mode == WindowMode::OverlayNoFocus
        }
    }

    pub fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.platform.set_click_through(enabled)?;
        self.click_through = enabled;
        Ok(())
    }

    pub fn click_through(&self) -> bool {
        self.click_through
    }

    pub fn set_material(&mut self, material: WindowMaterial) -> Result<(), SurfaceError> {
        self.platform.set_material(material)?;
        self.material = material;
        Ok(())
    }

    pub fn material(&self) -> WindowMaterial {
        self.material
    }

    pub fn set_skip_taskbar(&mut self, skip: bool) {
        self.skip_taskbar = skip;
        self.platform.set_skip_taskbar(skip);
    }

    pub fn skip_taskbar(&self) -> bool {
        self.skip_taskbar
    }

    pub fn set_position(&mut self, x: f64, y: f64) {
        self.window.set_outer_position(LogicalPosition::new(x, y));
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.platform.set_position(x, y);
    }

    pub fn set_visible(&mut self, visible: bool) {
        #[cfg(target_os = "linux")]
        self.platform
            .sync_gtk_window(&self.window, self.mode, visible);
        self.platform.set_visible(visible);
    }

    pub fn scale_factor(&self) -> f64 {
        #[cfg(target_os = "macos")]
        if let Some(scale) = self.platform.backing_scale_factor() {
            return scale;
        }
        self.scale_factor
    }

    pub fn logical_size(&self) -> Size {
        self.logical_size
    }

    pub fn window_id(&self) -> WindowId {
        self.window.id()
    }

    pub fn window(&self) -> &Window {
        &self.window
    }

    pub fn capabilities(&self) -> SurfaceCapabilities {
        self.platform.capabilities()
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }
}
