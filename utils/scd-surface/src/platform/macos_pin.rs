use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{DeclaredClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplicationDidBecomeActiveNotification, NSApplicationDidResignActiveNotification,
    NSApplicationDidUnhideNotification, NSStatusWindowLevel, NSWindowCollectionBehavior,
    NSWorkspace, NSWorkspaceActiveSpaceDidChangeNotification,
};
use objc2_foundation::{MainThreadMarker, NSNotification, NSNotificationCenter};

use crate::platform::macos_panel::OverlayPanel;

pub(crate) fn pinned_collection_behavior() -> NSWindowCollectionBehavior {
    NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary
        | NSWindowCollectionBehavior::Stationary
        | NSWindowCollectionBehavior::IgnoresCycle
}

pub(crate) fn pin_overlay_panel(
    panel: &OverlayPanel,
    allow_key: bool,
    click_through: bool,
    order_front: bool,
) {
    panel.set_allow_key(allow_key);
    panel.setFloatingPanel(true);
    panel.setLevel(NSStatusWindowLevel);
    panel.setCollectionBehavior(pinned_collection_behavior());
    panel.setHidesOnDeactivate(false);
    panel.setCanHide(false);
    panel.setWorksWhenModal(true);
    panel.setBecomesKeyOnlyIfNeeded(!allow_key);
    panel.setIgnoresMouseEvents(click_through);
    if order_front {
        panel.orderFrontRegardless();
    }
}

pub(crate) struct PinObserverIvars {
    panel: Retained<OverlayPanel>,
    active: Cell<bool>,
    allow_key: Cell<bool>,
    click_through: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = PinObserverIvars]
    #[name = "ScdSurfacePinObserver"]
    pub(crate) struct PinObserver;

    impl PinObserver {
        #[unsafe(method(onPinEvent:))]
        fn on_pin_event(&self, _note: &NSNotification) {
            if !self.ivars().active.get() {
                return;
            }
            pin_overlay_panel(
                &self.ivars().panel,
                self.ivars().allow_key.get(),
                self.ivars().click_through.get(),
                true,
            );
        }
    }
);

impl PinObserver {
    pub(crate) fn install(panel: Retained<OverlayPanel>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(PinObserverIvars {
            panel,
            active: Cell::new(false),
            allow_key: Cell::new(false),
            click_through: Cell::new(false),
        });
        let observer: Retained<Self> = unsafe { msg_send![super(this), init] };
        let workspace_center = NSWorkspace::sharedWorkspace().notificationCenter();
        let app_center = NSNotificationCenter::defaultCenter();
        unsafe {
            workspace_center.addObserver_selector_name_object(
                &observer,
                sel!(onPinEvent:),
                Some(NSWorkspaceActiveSpaceDidChangeNotification),
                None,
            );
            app_center.addObserver_selector_name_object(
                &observer,
                sel!(onPinEvent:),
                Some(NSApplicationDidResignActiveNotification),
                None,
            );
            app_center.addObserver_selector_name_object(
                &observer,
                sel!(onPinEvent:),
                Some(NSApplicationDidBecomeActiveNotification),
                None,
            );
            app_center.addObserver_selector_name_object(
                &observer,
                sel!(onPinEvent:),
                Some(NSApplicationDidUnhideNotification),
                None,
            );
        }
        observer
    }

    pub(crate) fn sync(&self, active: bool, allow_key: bool, click_through: bool) {
        self.ivars().active.set(active);
        self.ivars().allow_key.set(allow_key);
        self.ivars().click_through.set(click_through);
    }

    pub(crate) fn unregister(&self) {
        self.ivars().active.set(false);
        let workspace_center = NSWorkspace::sharedWorkspace().notificationCenter();
        let app_center = NSNotificationCenter::defaultCenter();
        unsafe {
            workspace_center.removeObserver(self);
            app_center.removeObserver(self);
        }
    }
}
