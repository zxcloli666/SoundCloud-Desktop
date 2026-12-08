use objc2::rc::Retained;
use objc2::{MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSBackingStoreType, NSColor, NSFloatingWindowLevel, NSPanel, NSScreen, NSWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::MainThreadMarker;

define_class!(
    #[unsafe(super(NSPanel, NSWindow, objc2_app_kit::NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ScdSurfaceOverlayPanel"]
    pub(crate) struct OverlayPanel;

    impl OverlayPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            false
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

pub(crate) fn build_overlay_panel(
    frame: CGRect,
    dark: bool,
    click_through: bool,
    mtm: MainThreadMarker,
) -> Retained<OverlayPanel> {
    let mask = NSWindowStyleMask::NonactivatingPanel | NSWindowStyleMask::Borderless;
    let panel: Retained<OverlayPanel> = unsafe {
        msg_send![
            mtm.alloc::<OverlayPanel>(),
            initWithContentRect: frame,
            styleMask: mask,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    panel.setLevel(NSFloatingWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setHidesOnDeactivate(false);
    panel.setFloatingPanel(true);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setIgnoresMouseEvents(click_through);
    apply_window_appearance(&panel, dark);
    panel
}

pub(crate) fn apply_window_appearance(window: &NSWindow, dark: bool) {
    let name = if dark {
        unsafe { NSAppearanceNameDarkAqua }
    } else {
        unsafe { NSAppearanceNameAqua }
    };
    let appearance = NSAppearance::appearanceNamed(name);
    window.setAppearance(appearance.as_deref());
}

pub(crate) fn configure_tao_window(tao_win: &NSWindow, dark: bool, skip_taskbar: bool) {
    tao_win.setOpaque(false);
    tao_win.setBackgroundColor(Some(&NSColor::clearColor()));
    tao_win.setHasShadow(false);
    apply_window_appearance(tao_win, dark);
    if skip_taskbar {
        tao_win.setCollectionBehavior(
            NSWindowCollectionBehavior::IgnoresCycle | NSWindowCollectionBehavior::Transient,
        );
    }
}

pub(crate) fn attach_container(tao_win: &NSWindow, container: &objc2_app_kit::NSView) {
    if let Some(content) = tao_win.contentView() {
        container.setFrame(content.bounds());
        content.addSubview(container);
    }
}

pub(crate) fn primary_screen_height(mtm: MainThreadMarker) -> f64 {
    NSScreen::screens(mtm)
        .firstObject()
        .map(|s| s.frame().size.height)
        .unwrap_or(900.0)
}

pub(crate) fn top_left_to_appkit_frame(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    mtm: MainThreadMarker,
) -> CGRect {
    let primary_h = primary_screen_height(mtm);
    CGRect::new(
        CGPoint::new(x, primary_h - (y + height)),
        CGSize::new(width, height),
    )
}

pub(crate) fn resolve_tao_window(
    window: &tao::window::Window,
) -> Result<objc2::rc::Retained<NSWindow>, crate::types::SurfaceError> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window
        .window_handle()
        .map_err(|e| crate::types::SurfaceError::WindowCreate(e.to_string()))?;
    let ns_view_ptr = match handle.as_raw() {
        RawWindowHandle::AppKit(h) => h.ns_view.as_ptr(),
        _ => {
            return Err(crate::types::SurfaceError::WindowCreate(
                "expected AppKit handle".into(),
            ));
        }
    };
    let tao_view: &objc2_app_kit::NSView = unsafe { &*(ns_view_ptr.cast()) };
    tao_view.window().ok_or_else(|| {
        crate::types::SurfaceError::WindowCreate("tao NSView has no NSWindow".into())
    })
}
