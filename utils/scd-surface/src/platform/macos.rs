use std::sync::{Arc, Mutex};
use std::time::Instant;

use accesskit_macos::SubclassingAdapter;
use objc2::rc::Retained;
use objc2_app_kit::{NSView, NSVisualEffectView, NSWindow, NSWindowCollectionBehavior};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::MainThreadMarker;
use scd_paint::Rect;
use tao::window::Window;

use crate::a11y::{A11yShared, CallbackActionHandler, SharedActivation};
use crate::platform::macos_pacer::MacFramePacer;
use crate::platform::macos_panel::{
    OverlayPanel, appkit_frame_to_top_left, apply_window_appearance, attach_container,
    build_macos_capabilities, build_overlay_panel, configure_tao_window, mouse_location_top_left,
    resolve_tao_window, top_left_to_appkit_frame, update_effect_corner_radius,
};
use crate::platform::macos_view::{
    CanvasView, InputCallback, build_host_container, update_layer_scale,
};
use crate::types::{
    A11yAction, SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEvent, SurfaceEventSink,
    WindowMaterial, WindowMode,
};

pub(crate) struct PlatformSurface {
    mtm: MainThreadMarker,
    tao_window_ptr: usize,
    canvas: Retained<CanvasView>,
    container: Retained<NSView>,
    _effect: Option<Retained<NSVisualEffectView>>,
    panel: Retained<OverlayPanel>,
    pacer: MacFramePacer,
    a11y: SubclassingAdapter,
    mode: WindowMode,
    material: WindowMaterial,
    click_through: bool,
    corner_radius: f64,
    visible: bool,
    width: f64,
    height: f64,
}

impl PlatformSurface {
    pub(crate) fn new(
        window: &Window,
        config: &SurfaceConfig,
        sink: SurfaceEventSink,
        shared_a11y: Arc<Mutex<A11yShared>>,
        on_a11y: Arc<dyn Fn(A11yAction) + Send + Sync>,
    ) -> Result<Self, SurfaceError> {
        let mtm = MainThreadMarker::new().ok_or_else(|| {
            SurfaceError::Platform("macOS surface must run on main thread".into())
        })?;
        let tao_win = resolve_tao_window(window)?;
        configure_tao_window(&tao_win, config.dark, config.skip_taskbar);

        let input_sink = Arc::clone(&sink);
        let on_overlay_input: InputCallback = Arc::new(move |ev| {
            let _ = input_sink(SurfaceEvent::Input(ev));
        });
        let bounds = CGRect::new(
            CGPoint::new(0.0, 0.0),
            CGSize::new(config.width, config.height),
        );
        let canvas = CanvasView::new(bounds, Some(on_overlay_input), mtm);
        let pacer = MacFramePacer::new(&canvas, sink, mtm);
        let (container, effect) =
            build_host_container(bounds, &canvas, config.material, config.corner_radius, mtm);
        let initial_frame = match config.position {
            Some((x, y)) => {
                let f = top_left_to_appkit_frame(x, y, config.width, config.height, mtm);
                tao_win.setFrame_display(f, false);
                f
            }
            None => tao_win.frame(),
        };
        let panel = build_overlay_panel(initial_frame, config.dark, config.click_through, mtm);
        let a11y = unsafe {
            SubclassingAdapter::new(
                canvas.raw_ns_view(),
                SharedActivation {
                    shared: Arc::clone(&shared_a11y),
                },
                CallbackActionHandler {
                    shared: shared_a11y,
                    on_action: on_a11y,
                },
            )
        };
        let mut this = Self {
            mtm,
            tao_window_ptr: (&*tao_win as *const NSWindow) as usize,
            canvas,
            container,
            _effect: effect,
            panel,
            pacer,
            a11y,
            mode: WindowMode::Normal,
            material: config.material,
            click_through: config.click_through,
            corner_radius: config.corner_radius,
            visible: config.visible,
            width: config.width,
            height: config.height,
        };
        attach_container(&tao_win, &this.container);
        this.set_click_through(config.click_through)?;
        if config.mode == WindowMode::OverlayNoFocus {
            this.set_mode(WindowMode::OverlayNoFocus)?;
        } else {
            this.set_visible(config.visible);
        }
        Ok(this)
    }

    pub(crate) fn present(
        &mut self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        scale: f64,
        damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        update_layer_scale(&self.canvas, scale);
        self.canvas
            .present_rgba(rgba_premul, width, height, scale, damage)
    }

    pub(crate) fn set_frame_pacing(
        &mut self,
        next_deadline: Option<Instant>,
        max_fps: Option<f32>,
    ) {
        self.pacer.set_pacing(next_deadline, max_fps);
    }

    pub(crate) fn update_accessibility(&mut self, update: accesskit::TreeUpdate) {
        if let Some(events) = self.a11y.update_if_active(|| update) {
            events.raise();
        }
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        if self.mode == mode {
            return Ok(());
        }
        let tao_win = self.tao_window();
        match mode {
            WindowMode::OverlayNoFocus => {
                let frame = tao_win.frame();
                self.container.removeFromSuperview();
                self.panel.setFrame_display(frame, false);
                self.panel.setContentView(Some(&self.container));
                self.canvas.set_emit_pointer(!self.click_through);
                self.panel.setIgnoresMouseEvents(self.click_through);
                tao_win.orderOut(None);
                if self.visible {
                    self.panel.orderFrontRegardless();
                }
            }
            WindowMode::Normal => {
                let frame = self.panel.frame();
                self.container.removeFromSuperview();
                self.panel.orderOut(None);
                self.canvas.set_emit_pointer(false);
                tao_win.setFrame_display(frame, false);
                attach_container(tao_win, &self.container);
                tao_win.setIgnoresMouseEvents(self.click_through);
                if self.visible {
                    tao_win.makeKeyAndOrderFront(None);
                }
            }
        }
        self.mode = mode;
        Ok(())
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.click_through = enabled;
        self.canvas
            .set_emit_pointer(self.mode == WindowMode::OverlayNoFocus && !enabled);
        self.tao_window().setIgnoresMouseEvents(enabled);
        self.panel.setIgnoresMouseEvents(enabled);
        Ok(())
    }

    pub(crate) fn enable_canvas_input(&mut self, enabled: bool) {
        self.canvas.set_emit_pointer(enabled);
    }

    pub(crate) fn set_dark(&mut self, dark: bool) {
        apply_window_appearance(self.tao_window(), dark);
        apply_window_appearance(&self.panel, dark);
    }

    pub(crate) fn set_material(&mut self, material: WindowMaterial) -> Result<(), SurfaceError> {
        if self.material == material {
            return Ok(());
        }
        self.material = material;
        let bounds = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(self.width, self.height));
        self.canvas.removeFromSuperview();
        self.container.removeFromSuperview();
        let (container, effect) =
            build_host_container(bounds, &self.canvas, material, self.corner_radius, self.mtm);
        self.container = container;
        self._effect = effect;
        match self.mode {
            WindowMode::Normal => attach_container(self.tao_window(), &self.container),
            WindowMode::OverlayNoFocus => self.panel.setContentView(Some(&self.container)),
        }
        Ok(())
    }

    pub(crate) fn set_skip_taskbar(&mut self, skip: bool) {
        let behavior = if skip {
            NSWindowCollectionBehavior::IgnoresCycle | NSWindowCollectionBehavior::Transient
        } else {
            NSWindowCollectionBehavior::Default
        };
        self.tao_window().setCollectionBehavior(behavior);
    }

    pub(crate) fn set_position(&mut self, x: f64, y: f64) {
        let frame = top_left_to_appkit_frame(x, y, self.width, self.height, self.mtm);
        self.tao_window()
            .setFrame_display(frame, self.mode == WindowMode::Normal);
        self.panel
            .setFrame_display(frame, self.mode == WindowMode::OverlayNoFocus);
    }

    pub(crate) fn set_size(&mut self, width: f64, height: f64) {
        self.width = width;
        self.height = height;
        let mut frame = match self.mode {
            WindowMode::Normal => self.tao_window().frame(),
            WindowMode::OverlayNoFocus => self.panel.frame(),
        };
        frame.origin.y += frame.size.height - height;
        frame.size = CGSize::new(width, height);
        self.tao_window()
            .setFrame_display(frame, self.mode == WindowMode::Normal);
        self.panel
            .setFrame_display(frame, self.mode == WindowMode::OverlayNoFocus);
        self.container.setFrame(CGRect::new(
            CGPoint::new(0.0, 0.0),
            CGSize::new(width, height),
        ));
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        match (self.mode, visible) {
            (WindowMode::Normal, true) => self.tao_window().makeKeyAndOrderFront(None),
            (WindowMode::Normal, false) => self.tao_window().orderOut(None),
            (WindowMode::OverlayNoFocus, true) => self.panel.orderFrontRegardless(),
            (WindowMode::OverlayNoFocus, false) => self.panel.orderOut(None),
        }
    }

    pub(crate) fn outer_position(&self) -> (f64, f64) {
        let frame = match self.mode {
            WindowMode::Normal => self.tao_window().frame(),
            WindowMode::OverlayNoFocus => self.panel.frame(),
        };
        appkit_frame_to_top_left(frame, self.mtm)
    }

    pub(crate) fn cursor_position(&self) -> (f64, f64) {
        mouse_location_top_left(self.mtm)
    }

    pub(crate) fn set_corner_radius(&mut self, radius: f64) {
        self.corner_radius = radius;
        update_effect_corner_radius(self._effect.as_deref(), radius);
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        build_macos_capabilities(self.material, self.pacer.pacer_name())
    }

    fn tao_window(&self) -> &NSWindow {
        unsafe { &*(self.tao_window_ptr as *const NSWindow) }
    }
}

impl Drop for PlatformSurface {
    fn drop(&mut self) {
        self.pacer.set_pacing(None, None);
        self.panel.orderOut(None);
    }
}
