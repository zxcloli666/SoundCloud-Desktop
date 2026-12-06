use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{MainThreadOnly, Message, msg_send, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSAutoresizingMaskOptions, NSBackingStoreType, NSColor, NSPopUpMenuWindowLevel, NSScreen,
    NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState,
    NSVisualEffectView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGDisplayPixelsHigh, CGMainDisplayID};
use objc2_foundation::{
    MainThreadMarker, NSNumber, NSObjectNSKeyValueCoding, NSObjectProtocol, NSString,
};

use crate::action::{TrayAnchor, TrayRect};
use crate::macos_panel::{MacPanel, TrayMenuPanel};
use crate::macos_panel_monitors::PanelMonitors;
use crate::menu_panel::VisibilityCallback;
use crate::menu_placement::{
    MenuGuard, TRAY_MENU_GAP_MACOS, TRAY_MENU_INITIAL_HEIGHT, TRAY_MENU_MARGIN,
    TRAY_MENU_WIDTH_MACOS, WorkArea, place_under_status_item,
};

const GLASS_RADIUS: f64 = 16.0;
const VIBRANCY_RADIUS: f64 = 12.0;

pub(crate) fn build_panel(
    raw_ns_window: isize,
    dark: bool,
    on_visibility: Option<VisibilityCallback>,
    mtm: MainThreadMarker,
) -> Option<MacPanel> {
    let source = unsafe { (raw_ns_window as *const NSWindow).as_ref()? };
    let source_content = source.contentView()?;
    let webview = find_wk_webview(&source_content).unwrap_or(source_content);

    let frame = CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(TRAY_MENU_WIDTH_MACOS, TRAY_MENU_INITIAL_HEIGHT),
    );
    let mask = NSWindowStyleMask::NonactivatingPanel | NSWindowStyleMask::Borderless;
    let panel: Retained<TrayMenuPanel> = unsafe {
        msg_send![
            mtm.alloc::<TrayMenuPanel>(),
            initWithContentRect: frame,
            styleMask: mask,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    panel.setLevel(NSPopUpMenuWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Transient,
    );
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    panel.setHidesOnDeactivate(false);
    panel.setFloatingPanel(true);
    panel.setBecomesKeyOnlyIfNeeded(false);
    apply_appearance(&panel, dark);

    let bounds = CGRect::new(CGPoint::new(0.0, 0.0), frame.size);
    webview.removeFromSuperview();
    make_webview_transparent(&webview);
    webview.setFrame(bounds);
    webview.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );

    let backdrop = create_backdrop(bounds, &webview, mtm);
    panel.setContentView(Some(&backdrop));
    source.orderOut(None);

    Some(MacPanel {
        panel,
        guard: MenuGuard::macos(),
        height: TRAY_MENU_INITIAL_HEIGHT,
        last_anchor: None,
        monitors: PanelMonitors::empty(),
        on_visibility,
    })
}

pub(crate) fn apply_appearance(panel: &TrayMenuPanel, dark: bool) {
    let name = if dark {
        unsafe { NSAppearanceNameDarkAqua }
    } else {
        unsafe { NSAppearanceNameAqua }
    };
    let appearance = NSAppearance::appearanceNamed(name);
    panel.setAppearance(appearance.as_deref());
}

pub(crate) fn position_panel(panel: &TrayMenuPanel, anchor: &TrayAnchor, height: f64) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let primary_h = CGDisplayPixelsHigh(CGMainDisplayID()) as f64;
    let mut chosen_work = None;
    let mut chosen_scale = 1.0;

    for screen in NSScreen::screens(mtm) {
        let scale = screen.backingScaleFactor();
        let frame = screen.frame();
        let screen_area = WorkArea {
            x: frame.origin.x,
            y: primary_h - (frame.origin.y + frame.size.height),
            width: frame.size.width,
            height: frame.size.height,
        };
        let logical = physical_to_logical(anchor, scale);
        let hit = logical
            .rect
            .map(|r| {
                (
                    r.x + f64::from(r.width) / 2.0,
                    r.y + f64::from(r.height) / 2.0,
                )
            })
            .or_else(|| logical.cursor_x.zip(logical.cursor_y));
        if hit.is_some_and(|(x, y)| screen_area.contains(x, y)) {
            let visible = screen.visibleFrame();
            chosen_work = Some(WorkArea {
                x: visible.origin.x,
                y: primary_h - (visible.origin.y + visible.size.height),
                width: visible.size.width,
                height: visible.size.height,
            });
            chosen_scale = scale;
            break;
        }
    }

    let work = chosen_work.unwrap_or_else(|| {
        NSScreen::mainScreen(mtm)
            .map(|s| {
                chosen_scale = s.backingScaleFactor();
                let visible = s.visibleFrame();
                WorkArea {
                    x: visible.origin.x,
                    y: primary_h - (visible.origin.y + visible.size.height),
                    width: visible.size.width,
                    height: visible.size.height,
                }
            })
            .unwrap_or(WorkArea {
                x: 0.0,
                y: 25.0,
                width: 1440.0,
                height: 875.0,
            })
    });

    let logical_anchor = physical_to_logical(anchor, chosen_scale);
    let point = place_under_status_item(
        &logical_anchor,
        (TRAY_MENU_WIDTH_MACOS, height),
        work,
        TRAY_MENU_GAP_MACOS,
        TRAY_MENU_MARGIN,
    );
    let appkit_y = primary_h - (f64::from(point.y) + height);
    let rect = CGRect::new(
        CGPoint::new(f64::from(point.x), appkit_y),
        CGSize::new(TRAY_MENU_WIDTH_MACOS, height),
    );
    panel.setFrame_display(rect, true);
}

fn find_wk_webview(view: &NSView) -> Option<Retained<NSView>> {
    if let Some(wk_cls) = AnyClass::get(c"WKWebView")
        && view.isKindOfClass(wk_cls)
    {
        return Some(view.retain());
    }
    for sub in view.subviews() {
        if let Some(found) = find_wk_webview(&sub) {
            return Some(found);
        }
    }
    None
}

fn make_webview_transparent(webview: &NSView) {
    let key = NSString::from_str("drawsBackground");
    let value = NSNumber::new_bool(false);
    unsafe { webview.setValue_forKey(Some(&value), &key) };
}

fn create_backdrop(bounds: CGRect, webview: &NSView, mtm: MainThreadMarker) -> Retained<NSView> {
    if let Some(glass_cls) = AnyClass::get(c"NSGlassEffectView") {
        let glass: Option<Retained<NSView>> = unsafe {
            let alloc: *mut AnyObject = msg_send![glass_cls, alloc];
            let raw: *mut NSView = msg_send![alloc, initWithFrame: bounds];
            Retained::from_raw(raw)
        };
        if let Some(glass) = glass {
            unsafe {
                let _: () = msg_send![&*glass, setCornerRadius: GLASS_RADIUS];
                let has_content: bool =
                    msg_send![&*glass, respondsToSelector: sel!(setContentView:)];
                if has_content {
                    let _: () = msg_send![&*glass, setContentView: webview];
                } else {
                    glass.addSubview(webview);
                }
            }
            glass.setAutoresizingMask(
                NSAutoresizingMaskOptions::ViewWidthSizable
                    | NSAutoresizingMaskOptions::ViewHeightSizable,
            );
            return glass;
        }
    }

    let effect = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), bounds);
    effect.setMaterial(NSVisualEffectMaterial::Menu);
    effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    effect.setState(NSVisualEffectState::Active);
    effect.setWantsLayer(true);
    if let Some(layer) = effect.layer() {
        layer.setCornerRadius(VIBRANCY_RADIUS);
        layer.setMasksToBounds(true);
    }
    effect.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    effect.addSubview(webview);
    effect.into_super()
}

fn physical_to_logical(anchor: &TrayAnchor, scale: f64) -> TrayAnchor {
    let inv = if scale > 0.0 { 1.0 / scale } else { 1.0 };
    TrayAnchor {
        cursor_x: anchor.cursor_x.map(|v| v * inv),
        cursor_y: anchor.cursor_y.map(|v| v * inv),
        rect: anchor.rect.map(|r| TrayRect {
            x: r.x * inv,
            y: r.y * inv,
            width: (f64::from(r.width) * inv).round() as u32,
            height: (f64::from(r.height) * inv).round() as u32,
        }),
    }
}
