#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../src/platform/macos_view.rs"]
mod macos_view;

#[cfg(target_os = "macos")]
#[path = "../src/platform/macos_keys.rs"]
mod macos_keys;

#[cfg(target_os = "macos")]
mod platform {
    pub(crate) use super::macos_keys;

    pub(crate) mod macos_iosurface {
        use objc2_quartz_core::CALayer;
        use scd_paint::Rect;

        use crate::types::SurfaceError;

        #[derive(Default)]
        pub(crate) struct IoSurfacePresenter(());

        impl IoSurfacePresenter {
            pub(crate) fn present_rgba(
                &mut self,
                _: &CALayer,
                _: &[u8],
                _: u32,
                _: u32,
                _: f64,
                _: Option<Rect>,
            ) -> Result<usize, SurfaceError> {
                Ok(0)
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../src/types.rs"]
mod types;

#[cfg(target_os = "macos")]
fn main() {
    macos::clicks_the_canvas_skips_reach_the_view_below();
    println!("test clicks_the_canvas_skips_reach_the_view_below ... ok");
    macos::clicks_the_canvas_takes_stay_on_the_canvas();
    println!("test clicks_the_canvas_takes_stay_on_the_canvas ... ok");
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    use objc2::rc::Retained;
    use objc2::{DeclaredClass, MainThreadOnly, define_class, msg_send};
    use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType, NSView};
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_foundation::MainThreadMarker;

    use crate::macos_view::{CanvasView, InputCallback};
    use crate::types::{PointerButton, SurfaceInput};

    #[derive(Default)]
    struct BelowIvars {
        seen: RefCell<Vec<&'static str>>,
    }

    define_class!(
        #[unsafe(super(NSView, objc2_app_kit::NSResponder, objc2::runtime::NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = BelowIvars]
        struct Below;

        impl Below {
            #[unsafe(method(mouseDown:))]
            fn mouse_down(&self, _event: &NSEvent) {
                self.ivars().seen.borrow_mut().push("down");
            }

            #[unsafe(method(mouseUp:))]
            fn mouse_up(&self, _event: &NSEvent) {
                self.ivars().seen.borrow_mut().push("up");
            }

            #[unsafe(method(mouseDragged:))]
            fn mouse_dragged(&self, _event: &NSEvent) {
                self.ivars().seen.borrow_mut().push("drag");
            }

            #[unsafe(method(rightMouseDown:))]
            fn right_mouse_down(&self, _event: &NSEvent) {
                self.ivars().seen.borrow_mut().push("right-down");
            }

            #[unsafe(method(rightMouseUp:))]
            fn right_mouse_up(&self, _event: &NSEvent) {
                self.ivars().seen.borrow_mut().push("right-up");
            }
        }
    );

    struct Rig {
        below: Retained<Below>,
        canvas: Retained<CanvasView>,
        emitted: Arc<Mutex<Vec<SurfaceInput>>>,
    }

    fn rig() -> Rig {
        let mtm = MainThreadMarker::new().expect("harness-free tests run on the main thread");
        let bounds = CGRect::new(CGPoint::ZERO, CGSize::new(240.0, 120.0));
        let below = mtm.alloc::<Below>().set_ivars(BelowIvars::default());
        let below: Retained<Below> = unsafe { msg_send![super(below), initWithFrame: bounds] };
        let emitted = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&emitted);
        let callback: InputCallback = Arc::new(move |input| sink.lock().unwrap().push(input));
        let canvas = CanvasView::new(bounds, Some(callback), mtm);
        below.addSubview(&canvas);
        Rig {
            below,
            canvas,
            emitted,
        }
    }

    fn mouse(kind: NSEventType) -> Retained<NSEvent> {
        NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind,
            CGPoint::new(60.0, 30.0),
            NSEventModifierFlags::empty(),
            0.0,
            0,
            None,
            1,
            1,
            1.0,
        )
        .expect("mouse event")
    }

    fn click_through_canvas(rig: &Rig) {
        rig.canvas.mouseDown(&mouse(NSEventType::LeftMouseDown));
        rig.canvas
            .mouseDragged(&mouse(NSEventType::LeftMouseDragged));
        rig.canvas.mouseUp(&mouse(NSEventType::LeftMouseUp));
        rig.canvas
            .rightMouseDown(&mouse(NSEventType::RightMouseDown));
        rig.canvas.rightMouseUp(&mouse(NSEventType::RightMouseUp));
    }

    pub fn clicks_the_canvas_skips_reach_the_view_below() {
        let rig = rig();
        click_through_canvas(&rig);
        assert_eq!(
            *rig.below.ivars().seen.borrow(),
            ["down", "drag", "up", "right-down", "right-up"],
            "the window view under the canvas must get the clicks the canvas does not emit"
        );
        assert!(rig.emitted.lock().unwrap().is_empty());
    }

    pub fn clicks_the_canvas_takes_stay_on_the_canvas() {
        let rig = rig();
        rig.canvas.set_emit_pointer(true);
        click_through_canvas(&rig);
        assert!(rig.below.ivars().seen.borrow().is_empty());
        assert_eq!(
            *rig.emitted.lock().unwrap(),
            [
                SurfaceInput::PointerDown {
                    x: 60.0,
                    y: 90.0,
                    button: PointerButton::Left
                },
                SurfaceInput::PointerMove { x: 60.0, y: 90.0 },
                SurfaceInput::PointerUp {
                    x: 60.0,
                    y: 90.0,
                    button: PointerButton::Left
                },
                SurfaceInput::PointerDown {
                    x: 60.0,
                    y: 90.0,
                    button: PointerButton::Right
                },
                SurfaceInput::PointerUp {
                    x: 60.0,
                    y: 90.0,
                    button: PointerButton::Right
                },
            ]
        );
    }
}
