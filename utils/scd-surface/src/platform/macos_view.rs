use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::Arc;

use objc2::rc::Retained;
use objc2::{AnyThread, DeclaredClass, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSEvent, NSTrackingArea, NSTrackingAreaOptions, NSView,
    NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::MainThreadMarker;
use objc2_quartz_core::CALayer;
use scd_paint::Rect;

use crate::platform::macos_iosurface::IoSurfacePresenter;
use crate::platform::macos_keys::translate_key_event;
use crate::types::{PointerButton, SurfaceError, SurfaceInput, WindowMaterial};

pub(crate) type InputCallback = Arc<dyn Fn(SurfaceInput) + Send + Sync>;

pub(crate) struct CanvasIvars {
    callback: RefCell<Option<InputCallback>>,
    emit_pointer: RefCell<bool>,
    emit_key: RefCell<bool>,
    presenter: RefCell<IoSurfacePresenter>,
}

define_class!(
    #[unsafe(super(NSView, objc2_app_kit::NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = CanvasIvars]
    #[name = "ScdSurfaceCanvasView"]
    pub(crate) struct CanvasView;

    impl CanvasView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            *self.ivars().emit_key.borrow()
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            if !*self.ivars().emit_key.borrow() {
                let () = unsafe { msg_send![super(self), keyDown: event] };
                return;
            }
            let input = translate_key_event(event, true);
            if let Some(cb) = self.ivars().callback.borrow().as_ref() {
                cb(input);
            }
        }

        #[unsafe(method(keyUp:))]
        fn key_up(&self, event: &NSEvent) {
            if !*self.ivars().emit_key.borrow() {
                let () = unsafe { msg_send![super(self), keyUp: event] };
                return;
            }
            let input = translate_key_event(event, false);
            if let Some(cb) = self.ivars().callback.borrow().as_ref() {
                cb(input);
            }
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if *self.ivars().emit_key.borrow()
                && let Some(win) = self.window()
                && win.canBecomeKeyWindow()
            {
                win.makeKeyWindow();
                let _ = win.makeFirstResponder(Some(self));
            }
            if !self.emit_mouse(event, MouseKind::Down(PointerButton::Left)) {
                unsafe { msg_send![super(self), mouseDown: event] }
            }
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            if !self.emit_mouse(event, MouseKind::Up(PointerButton::Left)) {
                unsafe { msg_send![super(self), mouseUp: event] }
            }
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            if !self.emit_mouse(event, MouseKind::Down(PointerButton::Right)) {
                unsafe { msg_send![super(self), rightMouseDown: event] }
            }
        }

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, event: &NSEvent) {
            if !self.emit_mouse(event, MouseKind::Up(PointerButton::Right)) {
                unsafe { msg_send![super(self), rightMouseUp: event] }
            }
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            if !self.emit_mouse(event, MouseKind::Move) {
                unsafe { msg_send![super(self), mouseMoved: event] }
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            if !self.emit_mouse(event, MouseKind::Move) {
                unsafe { msg_send![super(self), mouseDragged: event] }
            }
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, event: &NSEvent) {
            if !*self.ivars().emit_pointer.borrow() {
                let () = unsafe { msg_send![super(self), mouseExited: event] };
                return;
            }
            if let Some(cb) = self.ivars().callback.borrow().as_ref() {
                cb(SurfaceInput::PointerLeave);
            }
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            if !*self.ivars().emit_pointer.borrow() {
                let () = unsafe { msg_send![super(self), scrollWheel: event] };
                return;
            }
            let (x, y) = self.event_point(event);
            let dx = event.scrollingDeltaX() as f32;
            let dy = event.scrollingDeltaY() as f32;
            if let Some(cb) = self.ivars().callback.borrow().as_ref() {
                cb(SurfaceInput::Wheel {
                    x,
                    y,
                    delta_x: dx,
                    delta_y: dy,
                });
            }
        }
    }
);

enum MouseKind {
    Move,
    Down(PointerButton),
    Up(PointerButton),
}

impl CanvasView {
    pub(crate) fn new(
        bounds: CGRect,
        callback: Option<InputCallback>,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(CanvasIvars {
            callback: RefCell::new(callback),
            emit_pointer: RefCell::new(false),
            emit_key: RefCell::new(false),
            presenter: RefCell::new(IoSurfacePresenter::default()),
        });
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: bounds] };
        view.setWantsLayer(true);
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        if let Some(layer) = view.layer() {
            layer.setOpaque(false);
        }
        let opts = NSTrackingAreaOptions::MouseMoved
            | NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveAlways
            | NSTrackingAreaOptions::InVisibleRect;
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                bounds,
                opts,
                Some(&view),
                None,
            )
        };
        view.addTrackingArea(&area);
        view
    }

    pub(crate) fn set_emit_pointer(&self, enabled: bool) {
        *self.ivars().emit_pointer.borrow_mut() = enabled;
    }

    pub(crate) fn set_emit_key(&self, enabled: bool) {
        *self.ivars().emit_key.borrow_mut() = enabled;
    }

    pub(crate) fn raw_ns_view(&self) -> *mut c_void {
        (self as *const Self).cast::<c_void>() as *mut c_void
    }

    pub(crate) fn present_rgba(
        &self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        scale: f64,
        damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        let Some(layer) = self.layer() else {
            return Err(SurfaceError::Present("NSView has no CALayer".into()));
        };
        self.ivars().presenter.borrow_mut().present_rgba(
            &layer,
            rgba_premul,
            width,
            height,
            scale,
            damage,
        )
    }

    fn event_point(&self, event: &NSEvent) -> (f32, f32) {
        let win_pt = event.locationInWindow();
        let local = self.convertPoint_fromView(win_pt, None);
        let bounds = self.bounds();
        (local.x as f32, (bounds.size.height - local.y) as f32)
    }

    fn emit_mouse(&self, event: &NSEvent, kind: MouseKind) -> bool {
        if !*self.ivars().emit_pointer.borrow() {
            return false;
        }
        let (x, y) = self.event_point(event);
        let input = match kind {
            MouseKind::Move => SurfaceInput::PointerMove { x, y },
            MouseKind::Down(button) => SurfaceInput::PointerDown { x, y, button },
            MouseKind::Up(button) => SurfaceInput::PointerUp { x, y, button },
        };
        if let Some(cb) = self.ivars().callback.borrow().as_ref() {
            cb(input);
        }
        true
    }
}

pub(crate) fn build_host_container(
    bounds: CGRect,
    canvas: &CanvasView,
    material: WindowMaterial,
    corner_radius: f64,
    mtm: MainThreadMarker,
) -> (Retained<NSView>, Option<Retained<NSVisualEffectView>>) {
    let container = NSView::initWithFrame(NSView::alloc(mtm), bounds);
    container.setWantsLayer(true);
    container.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    if let Some(layer) = container.layer() {
        layer.setOpaque(false);
    }

    let effect = if matches!(material, WindowMaterial::Vibrancy | WindowMaterial::Auto) {
        let ev = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), bounds);
        ev.setMaterial(NSVisualEffectMaterial::HUDWindow);
        ev.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        ev.setState(NSVisualEffectState::Active);
        ev.setWantsLayer(true);
        ev.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        if let Some(layer) = ev.layer() {
            layer.setCornerRadius(corner_radius);
            layer.setMasksToBounds(corner_radius > 0.0);
        }
        container.addSubview(&ev);
        Some(ev)
    } else {
        None
    };

    canvas.setFrame(CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(bounds.size.width, bounds.size.height),
    ));
    container.addSubview(canvas);
    (container, effect)
}

pub(crate) fn update_layer_scale(view: &NSView, scale: f64) {
    if let Some(layer) = view.layer() {
        let _: &CALayer = &layer;
        layer.setContentsScale(scale.max(1.0));
    }
}
