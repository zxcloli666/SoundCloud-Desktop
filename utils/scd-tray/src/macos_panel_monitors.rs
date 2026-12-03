use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_app_kit::{
    NSEvent, NSEventMask, NSEventType, NSWindowDidResignKeyNotification, NSWorkspace,
    NSWorkspaceDidActivateApplicationNotification,
};
use objc2_foundation::{MainThreadMarker, NSNotification, NSNotificationCenter, NSObjectProtocol};

use crate::macos_panel::{PANELS, hide_slot};

const ESC_KEY_CODE: u16 = 53;

pub(crate) struct PanelMonitors {
    global_click: Option<Retained<AnyObject>>,
    local_event: Option<Retained<AnyObject>>,
    app_switch: Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    resign_key: Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
}

impl PanelMonitors {
    pub(crate) fn empty() -> Self {
        Self {
            global_click: None,
            local_event: None,
            app_switch: None,
            resign_key: None,
        }
    }

    pub(crate) fn clear(&mut self) {
        if let Some(monitor) = self.global_click.take() {
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        if let Some(monitor) = self.local_event.take() {
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        if let Some(observer) = self.app_switch.take() {
            let center = NSWorkspace::sharedWorkspace().notificationCenter();
            let obj: &AnyObject = observer.as_ref();
            unsafe { center.removeObserver(obj) };
        }
        if let Some(observer) = self.resign_key.take() {
            let center = NSNotificationCenter::defaultCenter();
            let obj: &AnyObject = observer.as_ref();
            unsafe { center.removeObserver(obj) };
        }
    }
}

pub(crate) fn install_monitors(slot: u64) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let panel_ptr = PANELS.with(|map| {
        map.borrow()
            .get(&slot)
            .map(|entry| Retained::as_ptr(&entry.panel) as usize)
    });
    let Some(panel_ptr) = panel_ptr else {
        return;
    };

    let click_mask =
        NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown | NSEventMask::OtherMouseDown;
    let global_block = RcBlock::new(move |_event: NonNull<NSEvent>| {
        hide_slot(slot);
    });
    let global_click =
        NSEvent::addGlobalMonitorForEventsMatchingMask_handler(click_mask, &global_block);

    let local_mask = click_mask | NSEventMask::KeyDown;
    let local_block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        let ev = unsafe { event.as_ref() };
        if ev.r#type() == NSEventType::KeyDown {
            if ev.keyCode() == ESC_KEY_CODE {
                hide_slot(slot);
                return std::ptr::null_mut();
            }
            return event.as_ptr();
        }
        let target_ptr = ev
            .window(mtm)
            .map(|w| Retained::as_ptr(&w) as usize)
            .unwrap_or(0);
        if target_ptr != panel_ptr {
            hide_slot(slot);
        }
        event.as_ptr()
    });
    let local_event =
        unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(local_mask, &local_block) };

    let ws_center = NSWorkspace::sharedWorkspace().notificationCenter();
    let ws_block = RcBlock::new(move |_note: NonNull<NSNotification>| {
        hide_slot(slot);
    });
    let app_switch = unsafe {
        ws_center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidActivateApplicationNotification),
            None,
            None,
            &ws_block,
        )
    };

    let resign_key = PANELS.with(|map| {
        let borrow = map.borrow();
        let entry = borrow.get(&slot)?;
        let center = NSNotificationCenter::defaultCenter();
        let rk_block = RcBlock::new(move |_note: NonNull<NSNotification>| {
            hide_slot(slot);
        });
        let obj: &AnyObject = entry.panel.as_ref();
        Some(unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(NSWindowDidResignKeyNotification),
                Some(obj),
                None,
                &rk_block,
            )
        })
    });

    PANELS.with(|map| {
        if let Some(entry) = map.borrow_mut().get_mut(&slot) {
            entry.monitors.clear();
            entry.monitors = PanelMonitors {
                global_click,
                local_event,
                app_switch: Some(app_switch),
                resign_key,
            };
        }
    });
}
