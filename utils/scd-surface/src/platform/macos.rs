use std::sync::{Arc, Mutex};
use std::time::Instant;

use accesskit_macos::SubclassingAdapter;
use objc2::rc::Retained;
use objc2_app_kit::{NSView, NSVisualEffectView, NSWindow};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::MainThreadMarker;
use scd_paint::Rect;
use tao::window::Window;

use crate::a11y::{A11yShared, CallbackActionHandler, SharedActivation};
use crate::platform::macos_pacer::MacFramePacer;
use crate::platform::macos_panel::{
    OverlayPanel, appkit_frame_to_top_left, apply_tao_visibility, apply_window_appearance,
    attach_container, attach_panel_container, build_macos_capabilities, build_overlay_panel,
    configure_tao_window, mouse_location_top_left, resolve_tao_window, top_left_to_appkit_frame,
    update_effect_geometry,
};
use crate::platform::macos_pin::{PinObserver, pin_overlay_panel};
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
    pin_observer: Retained<PinObserver>,
    pacer: MacFramePacer,
    a11y: SubclassingAdapter,
    mode: WindowMode,
    always_on_top: bool,
    material: WindowMaterial,
    click_through: bool,
    corner_radius: f64,
    effect_insets: [f64; 4],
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
        let bounds = CGRect::new(CGPoint::ZERO, CGSize::new(config.width, config.height));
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
        let allow_key = config.mode == WindowMode::Normal;
        let panel = build_overlay_panel(
            initial_frame,
            config.dark,
            allow_key,
            config.click_through,
            mtm,
        );
        let pin_observer = PinObserver::install(panel.clone(), mtm);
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
            pin_observer,
            pacer,
            a11y,
            mode: config.mode,
            always_on_top: config.always_on_top,
            material: config.material,
            click_through: config.click_through,
            corner_radius: config.corner_radius,
            effect_insets: [0.0; 4],
            visible: config.visible,
            width: config.width,
            height: config.height,
        };
        if this.uses_panel() {
            attach_panel_container(&this.panel, &this.container, &this.canvas, initial_frame);
            tao_win.orderOut(None);
            this.sync_canvas_input();
            pin_overlay_panel(
                &this.panel,
                this.allow_panel_key(),
                this.click_through,
                this.visible,
            );
            this.sync_pin_observer();
            if this.visible {
                this.pacer.rebind(&this.canvas);
            }
        } else {
            attach_container(&tao_win, &this.container, &this.canvas);
            this.sync_canvas_input();
            tao_win.setIgnoresMouseEvents(config.click_through);
            this.set_visible(config.visible);
        }
        Ok(this)
    }

    pub(crate) fn uses_panel(&self) -> bool {
        self.mode == WindowMode::OverlayNoFocus || self.always_on_top
    }

    pub(crate) fn backing_scale_factor(&self) -> Option<f64> {
        if self.uses_panel() {
            let scale = self.panel.backingScaleFactor();
            (scale > 0.0).then_some(scale)
        } else {
            None
        }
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
        self.pacer
            .set_pacing(self.visible.then_some(next_deadline).flatten(), max_fps);
    }

    pub(crate) fn update_accessibility(&mut self, update: accesskit::TreeUpdate) {
        if let Some(events) = self.a11y.update_if_active(|| update) {
            events.raise();
        }
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        if self.mode == mode {
            self.reassert_topmost();
            return Ok(());
        }
        let was_panel = self.uses_panel();
        self.mode = mode;
        let now_panel = self.uses_panel();
        self.transition_host(was_panel, now_panel);
        Ok(())
    }

    pub(crate) fn set_always_on_top(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        if self.always_on_top == enabled {
            self.reassert_topmost();
            return Ok(());
        }
        let was_panel = self.uses_panel();
        self.always_on_top = enabled;
        let now_panel = self.uses_panel();
        self.transition_host(was_panel, now_panel);
        Ok(())
    }

    pub(crate) fn reassert_topmost(&self) {
        if self.visible && self.uses_panel() {
            pin_overlay_panel(
                &self.panel,
                self.allow_panel_key(),
                self.click_through,
                true,
            );
        }
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.click_through = enabled;
        self.sync_canvas_input();
        self.tao_window().setIgnoresMouseEvents(enabled);
        if self.uses_panel() {
            pin_overlay_panel(&self.panel, self.allow_panel_key(), enabled, self.visible);
        } else {
            self.panel.setIgnoresMouseEvents(enabled);
        }
        self.sync_pin_observer();
        Ok(())
    }

    pub(crate) fn enable_canvas_input(&mut self, enabled: bool) {
        self.canvas.set_emit_pointer(enabled);
        self.canvas.set_emit_key(enabled);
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
        let bounds = CGRect::new(CGPoint::ZERO, CGSize::new(self.width, self.height));
        self.canvas.removeFromSuperview();
        self.container.removeFromSuperview();
        let (container, effect) =
            build_host_container(bounds, &self.canvas, material, self.corner_radius, self.mtm);
        self.container = container;
        self._effect = effect;
        self.sync_effect();
        if self.uses_panel() {
            self.panel.setContentView(Some(&self.container));
            self.container.setFrame(bounds);
            self.canvas.setFrame(bounds);
            self.sync_canvas_input();
            pin_overlay_panel(
                &self.panel,
                self.allow_panel_key(),
                self.click_through,
                self.visible,
            );
        } else {
            attach_container(self.tao_window(), &self.container, &self.canvas);
        }
        self.pacer.rebind(&self.canvas);
        Ok(())
    }

    pub(crate) fn set_skip_taskbar(&mut self, skip: bool) {
        crate::platform::macos_panel::apply_skip_taskbar(self.tao_window(), skip);
    }

    pub(crate) fn set_position(&mut self, x: f64, y: f64) {
        let frame = top_left_to_appkit_frame(x, y, self.width, self.height, self.mtm);
        self.apply_frame(frame);
    }

    pub(crate) fn set_size(&mut self, width: f64, height: f64) {
        self.width = width;
        self.height = height;
        let mut frame = self.active_frame();
        frame.origin.y += frame.size.height - height;
        frame.size = CGSize::new(width, height);
        self.apply_frame(frame);
        let bounds = CGRect::new(CGPoint::ZERO, CGSize::new(width, height));
        self.container.setFrame(bounds);
        self.canvas.setFrame(bounds);
        self.sync_effect();
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        if self.uses_panel() {
            self.sync_canvas_input();
            if visible {
                pin_overlay_panel(
                    &self.panel,
                    self.allow_panel_key(),
                    self.click_through,
                    true,
                );
            } else {
                self.panel.orderOut(None);
            }
        } else {
            apply_tao_visibility(self.tao_window(), visible);
        }
        self.sync_pin_observer();
        if visible {
            self.pacer.rebind(&self.canvas);
        } else {
            self.pacer.set_pacing(None, None);
        }
    }

    pub(crate) fn outer_position(&self) -> (f64, f64) {
        appkit_frame_to_top_left(self.active_frame(), self.mtm)
    }

    pub(crate) fn cursor_position(&self) -> (f64, f64) {
        mouse_location_top_left(self.mtm)
    }

    pub(crate) fn set_corner_radius(&mut self, radius: f64) {
        self.corner_radius = radius;
        self.sync_effect();
    }

    pub(crate) fn set_effect_insets(&mut self, top: f64, right: f64, bottom: f64, left: f64) {
        self.effect_insets = [top, right, bottom, left];
        self.sync_effect();
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        build_macos_capabilities(self.material, self.pacer.pacer_name())
    }

    fn allow_panel_key(&self) -> bool {
        self.mode == WindowMode::Normal
    }

    fn sync_canvas_input(&self) {
        if self.uses_panel() {
            self.canvas.set_emit_pointer(!self.click_through);
            self.canvas
                .set_emit_key(self.allow_panel_key() && !self.click_through);
        } else {
            self.canvas.set_emit_pointer(false);
            self.canvas.set_emit_key(false);
        }
    }

    fn sync_pin_observer(&self) {
        self.pin_observer.sync(
            self.visible && self.uses_panel(),
            self.allow_panel_key(),
            self.click_through,
        );
    }

    fn transition_host(&mut self, was_panel: bool, now_panel: bool) {
        match (was_panel, now_panel) {
            (false, true) => {
                let frame = self.tao_window().frame();
                attach_panel_container(&self.panel, &self.container, &self.canvas, frame);
                self.tao_window().orderOut(None);
                self.sync_canvas_input();
                pin_overlay_panel(
                    &self.panel,
                    self.allow_panel_key(),
                    self.click_through,
                    self.visible,
                );
                self.pacer.rebind(&self.canvas);
            }
            (true, false) => {
                let frame = self.panel.frame();
                self.container.removeFromSuperview();
                self.panel.orderOut(None);
                self.sync_canvas_input();
                self.tao_window().setFrame_display(frame, false);
                attach_container(self.tao_window(), &self.container, &self.canvas);
                self.tao_window().setIgnoresMouseEvents(self.click_through);
                if self.visible {
                    self.tao_window().makeKeyAndOrderFront(None);
                }
                self.pacer.rebind(&self.canvas);
            }
            (true, true) => {
                if !self.allow_panel_key() && self.panel.isKeyWindow() {
                    self.panel.orderOut(None);
                }
                self.sync_canvas_input();
                pin_overlay_panel(
                    &self.panel,
                    self.allow_panel_key(),
                    self.click_through,
                    self.visible,
                );
            }
            (false, false) => {
                self.sync_canvas_input();
            }
        }
        self.sync_pin_observer();
    }

    fn active_frame(&self) -> CGRect {
        if self.uses_panel() {
            self.panel.frame()
        } else {
            self.tao_window().frame()
        }
    }

    fn apply_frame(&self, frame: CGRect) {
        self.tao_window()
            .setFrame_display(frame, !self.uses_panel());
        self.panel.setFrame_display(frame, self.uses_panel());
    }

    fn sync_effect(&self) {
        update_effect_geometry(
            self._effect.as_deref(),
            self.width,
            self.height,
            self.effect_insets,
            self.corner_radius,
        );
    }

    fn tao_window(&self) -> &NSWindow {
        unsafe { &*(self.tao_window_ptr as *const NSWindow) }
    }
}

impl Drop for PlatformSurface {
    fn drop(&mut self) {
        self.pin_observer.unregister();
        self.pacer.set_pacing(None, None);
        self.panel.orderOut(None);
    }
}
