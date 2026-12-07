use std::sync::{Arc, Mutex};
use std::time::Instant;

use scd_paint::{AccessibilityNode, Rect, Renderer, Size};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::WindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowBuilder, WindowId};

use crate::a11y::A11yShared;
use crate::input::InputTracker;
use crate::platform::PlatformSurface;
use crate::types::{
    A11yAction, MonitorInfo, PresentStats, SurfaceCapabilities, SurfaceConfig, SurfaceError,
    SurfaceEvent, SurfaceInput, WindowMaterial, WindowMode,
};

pub struct SurfaceWindow {
    window: Window,
    platform: PlatformSurface,
    shared_a11y: Arc<Mutex<A11yShared>>,
    input: InputTracker,
    mode: WindowMode,
    material: WindowMaterial,
    click_through: bool,
    skip_taskbar: bool,
    scale_factor: f64,
    logical_size: Size,
    present_stats: PresentStats,
}

impl SurfaceWindow {
    pub fn new(
        event_loop: &EventLoopWindowTarget<SurfaceEvent>,
        proxy: EventLoopProxy<SurfaceEvent>,
        config: SurfaceConfig,
    ) -> Result<Self, SurfaceError> {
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
            builder = builder.with_skip_taskbar(
                config.skip_taskbar || config.mode == WindowMode::OverlayNoFocus,
            );
        }

        let window = builder
            .build(event_loop)
            .map_err(|e| SurfaceError::WindowCreate(e.to_string()))?;
        let scale_factor = window.scale_factor();
        let shared_a11y = Arc::new(Mutex::new(A11yShared::new(
            config.title.clone(),
            config.width,
            config.height,
            scale_factor,
        )));

        let a11y_proxy = proxy.clone();
        let on_a11y: Arc<dyn Fn(A11yAction) + Send + Sync> = Arc::new(move |act| {
            let _ = a11y_proxy.send_event(SurfaceEvent::A11y(act));
        });

        #[cfg(target_os = "windows")]
        let platform = PlatformSurface::new(
            &window,
            &config,
            proxy,
            Arc::clone(&shared_a11y),
            on_a11y,
            dcomp_seed,
        )?;
        #[cfg(not(target_os = "windows"))]
        let platform =
            PlatformSurface::new(&window, &config, proxy, Arc::clone(&shared_a11y), on_a11y)?;

        #[cfg(target_os = "linux")]
        if !config.visible {
            window.set_visible(false);
        }

        Ok(Self {
            window,
            platform,
            shared_a11y,
            input: InputTracker::default(),
            mode: config.mode,
            material: config.material,
            click_through: config.click_through,
            skip_taskbar: config.skip_taskbar,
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
        let bytes = self
            .platform
            .present(rgba_premul, width, height, self.scale_factor, damage)?;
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
        let Some(pixels) = renderer.premul_rgba() else {
            return Ok(());
        };
        let Some((w, h)) = renderer.dimensions() else {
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
        if let Ok(mut guard) = self.shared_a11y.lock() {
            guard.set_geometry(
                f64::from(self.logical_size.width),
                f64::from(self.logical_size.height),
                self.scale_factor,
            );
            let update = guard.update_nodes(nodes);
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
            SurfaceInput::ScaleChanged { scale } => {
                self.scale_factor = scale;
            }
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

    pub fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        self.platform.set_mode(mode)?;
        self.mode = mode;
        Ok(())
    }

    pub fn mode(&self) -> WindowMode {
        self.mode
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

    pub fn set_size(&mut self, width: f64, height: f64) {
        self.logical_size = Size::new(width as f32, height as f32);
        self.window.set_inner_size(LogicalSize::new(width, height));
        #[cfg(target_os = "macos")]
        self.platform.set_size(width, height);
    }

    pub fn set_visible(&mut self, visible: bool) {
        #[cfg(target_os = "linux")]
        self.window.set_visible(visible);
        self.platform.set_visible(visible);
    }

    pub fn scale_factor(&self) -> f64 {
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

    pub fn monitors(&self) -> Vec<MonitorInfo> {
        MonitorInfo::from_window(&self.window)
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }
}
