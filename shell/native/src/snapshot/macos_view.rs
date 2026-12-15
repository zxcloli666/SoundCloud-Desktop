use std::ptr::{NonNull, null_mut};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSCursor, NSEvent, NSResponder, NSView, NSWindow,
    NSWindowDidChangeOcclusionStateNotification, NSWindowDidDeminiaturizeNotification,
    NSWindowDidMiniaturizeNotification, NSWindowOcclusionState,
    NSWindowWillMiniaturizeNotification,
};
use objc2_core_foundation::CGRect;
use objc2_foundation::{
    MainThreadMarker, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol, NSPoint,
};
use tao::event_loop::EventLoopProxy;

use crate::UserEvent;
use crate::minimize::MinimizeEvent;

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ScdMinimizeSnapshotView"]
    pub(super) struct SnapshotView;

    impl SnapshotView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> *mut NSView {
            if self.isHidden() {
                null_mut()
            } else {
                (self as *const Self).cast_mut().cast::<NSView>()
            }
        }

        #[unsafe(method(resetCursorRects))]
        fn reset_cursor_rects(&self) {
            self.addCursorRect_cursor(self.bounds(), &NSCursor::arrowCursor());
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {}

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _event: &NSEvent) {}

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, _event: &NSEvent) {}

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, _event: &NSEvent) {}

        #[unsafe(method(otherMouseDown:))]
        fn other_mouse_down(&self, _event: &NSEvent) {}

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, _event: &NSEvent) {}

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, _event: &NSEvent) {}

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, _event: &NSEvent) {}

        #[unsafe(method(keyDown:))]
        fn key_down(&self, _event: &NSEvent) {}

        #[unsafe(method(keyUp:))]
        fn key_up(&self, _event: &NSEvent) {}
    }
);

impl SnapshotView {
    pub(super) fn new(bounds: CGRect, mtm: MainThreadMarker) -> Retained<Self> {
        let alloc = mtm.alloc::<Self>().set_ivars(());
        let view: Retained<Self> = unsafe { msg_send![super(alloc), initWithFrame: bounds] };
        view.setWantsLayer(true);
        view.setHidden(true);
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        view
    }
}

pub(super) fn register_observers(
    ns_window: &NSWindow,
    proxy: &EventLoopProxy<UserEvent>,
) -> Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>> {
    let center = NSNotificationCenter::defaultCenter();
    let target: &AnyObject = unsafe { &*(ns_window as *const NSWindow).cast::<AnyObject>() };
    let specs: [(&objc2_foundation::NSNotificationName, MinimizeEvent); 3] = unsafe {
        [
            (
                NSWindowWillMiniaturizeNotification,
                MinimizeEvent::OsWillMinimize,
            ),
            (
                NSWindowDidMiniaturizeNotification,
                MinimizeEvent::OsMinimized,
            ),
            (
                NSWindowDidDeminiaturizeNotification,
                MinimizeEvent::OsRestored,
            ),
        ]
    };
    let mut tokens: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>> = specs
        .into_iter()
        .map(|(name, ev)| {
            let p = proxy.clone();
            let block = RcBlock::new(move |_note: NonNull<NSNotification>| {
                let _ = p.send_event(UserEvent::Minimize(ev));
            });
            unsafe {
                center.addObserverForName_object_queue_usingBlock(
                    Some(name),
                    Some(target),
                    None,
                    &block,
                )
            }
        })
        .collect();

    let occlusion_proxy = proxy.clone();
    let occlusion_block = RcBlock::new(move |note: NonNull<NSNotification>| {
        let visible = unsafe { note.as_ref() }
            .object()
            .map(|obj| {
                let win = unsafe { &*(Retained::as_ptr(&obj).cast::<NSWindow>()) };
                win.occlusionState()
                    .contains(NSWindowOcclusionState::Visible)
            })
            .unwrap_or(true);
        let ev = if visible {
            MinimizeEvent::OsVisible
        } else {
            MinimizeEvent::OsOccluded
        };
        let _ = occlusion_proxy.send_event(UserEvent::Minimize(ev));
    });
    let occlusion_token = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWindowDidChangeOcclusionStateNotification),
            Some(target),
            None,
            &occlusion_block,
        )
    };
    tokens.push(occlusion_token);
    tokens
}
