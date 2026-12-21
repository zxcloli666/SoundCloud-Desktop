use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSColor, NSEvent, NSFont, NSImageView, NSLineBreakMode,
    NSPanel, NSScreen, NSStatusWindowLevel, NSTextField, NSView, NSVisualEffectBlendingMode,
    NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSString;

use crate::driver::{ClickCallback, PreparedAlert};
use crate::platform::MainThread;

const BANNER_WIDTH: f64 = 344.0;
const BANNER_HEIGHT: f64 = 74.0;
const MARGIN_RIGHT: f64 = 16.0;
const MARGIN_TOP: f64 = 14.0;
const STACK_GAP: f64 = 10.0;
const MAX_BANNERS: usize = 3;
const AUTO_DISMISS: Duration = Duration::from_secs(5);

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

struct BannerIvars {
    alert_id: String,
    token: u64,
    on_click: ClickCallback,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ScdNotifyBannerView"]
    #[ivars = BannerIvars]
    struct BannerView;

    impl BannerView {
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            let token = self.ivars().token;
            let alert_id = self.ivars().alert_id.clone();
            let on_click = self.ivars().on_click.clone();
            dismiss_by_token(token);
            on_click(&alert_id);
        }
    }
);

impl BannerView {
    fn new(
        mtm: MainThreadMarker,
        frame: CGRect,
        alert_id: String,
        token: u64,
        on_click: ClickCallback,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(BannerIvars {
            alert_id,
            token,
            on_click,
        });
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
}

struct ActiveBanner {
    token: u64,
    group: String,
    panel: Retained<NSPanel>,
}

thread_local! {
    static BANNERS: RefCell<Vec<ActiveBanner>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn show(
    alert: &PreparedAlert,
    on_click: ClickCallback,
    main_thread: Option<MainThread>,
) {
    let Some(mtm) = MainThreadMarker::new() else {
        tracing::warn!("macOS fallback banner requested off main thread");
        return;
    };
    let group = alert.group.clone().unwrap_or_else(|| alert.id.clone());
    let token = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    let panel = build_panel(mtm, alert, token, on_click);

    BANNERS.with(|cell| {
        let mut list = cell.borrow_mut();
        list.retain(|item| {
            if item.group == group {
                item.panel.orderOut(None);
                false
            } else {
                true
            }
        });
        while list.len() >= MAX_BANNERS {
            let oldest = list.remove(0);
            oldest.panel.orderOut(None);
        }
        list.push(ActiveBanner {
            token,
            group,
            panel: panel.clone(),
        });
        layout_banners(mtm, &list);
    });

    panel.orderFrontRegardless();

    if let Some(dispatch) = main_thread {
        std::thread::spawn(move || {
            std::thread::sleep(AUTO_DISMISS);
            dispatch(Box::new(move || dismiss_by_token(token)));
        });
    }
}

pub(crate) fn clear_all() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    BANNERS.with(|cell| {
        let mut list = cell.borrow_mut();
        for item in list.drain(..) {
            item.panel.orderOut(None);
        }
    });
}

fn dismiss_by_token(token: u64) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    BANNERS.with(|cell| {
        let mut list = cell.borrow_mut();
        let before = list.len();
        list.retain(|item| {
            if item.token == token {
                item.panel.orderOut(None);
                false
            } else {
                true
            }
        });
        if list.len() != before {
            layout_banners(mtm, &list);
        }
    });
}

fn layout_banners(mtm: MainThreadMarker, list: &[ActiveBanner]) {
    let Some(screen) = NSScreen::mainScreen(mtm) else {
        return;
    };
    let visible = screen.visibleFrame();
    let x = visible.origin.x + visible.size.width - BANNER_WIDTH - MARGIN_RIGHT;
    let top = visible.origin.y + visible.size.height - MARGIN_TOP;
    for (idx, item) in list.iter().rev().enumerate() {
        let y = top - BANNER_HEIGHT - (idx as f64) * (BANNER_HEIGHT + STACK_GAP);
        let frame = CGRect::new(CGPoint::new(x, y), CGSize::new(BANNER_WIDTH, BANNER_HEIGHT));
        item.panel.setFrame_display(frame, true);
    }
}

fn build_panel(
    mtm: MainThreadMarker,
    alert: &PreparedAlert,
    token: u64,
    on_click: ClickCallback,
) -> Retained<NSPanel> {
    let bounds = CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(BANNER_WIDTH, BANNER_HEIGHT),
    );
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        bounds,
        style,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setLevel(NSStatusWindowLevel);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );

    let root = BannerView::new(mtm, bounds, alert.id.clone(), token, on_click);
    let effect = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), bounds);
    effect.setMaterial(NSVisualEffectMaterial::HUDWindow);
    effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    effect.setState(NSVisualEffectState::Active);
    effect.setWantsLayer(true);
    if let Some(layer) = effect.layer() {
        layer.setCornerRadius(16.0);
        layer.setMasksToBounds(true);
    }

    let app = NSApplication::sharedApplication(mtm);
    if let Some(icon) = app.applicationIconImage() {
        let icon_view = NSImageView::imageViewWithImage(&icon, mtm);
        icon_view.setFrame(CGRect::new(
            CGPoint::new(14.0, 17.0),
            CGSize::new(40.0, 40.0),
        ));
        effect.addSubview(&icon_view);
    }

    let text_x = 64.0;
    let text_w = BANNER_WIDTH - text_x - 14.0;

    let title = NSTextField::labelWithString(&NSString::from_str(&alert.title), mtm);
    title.setFont(Some(&NSFont::boldSystemFontOfSize(13.0)));
    title.setTextColor(Some(&NSColor::labelColor()));
    title.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    title.setMaximumNumberOfLines(1);
    title.setFrame(CGRect::new(
        CGPoint::new(text_x, 42.0),
        CGSize::new(text_w, 18.0),
    ));
    effect.addSubview(&title);

    let body = NSTextField::wrappingLabelWithString(&NSString::from_str(&alert.body), mtm);
    body.setFont(Some(&NSFont::systemFontOfSize(12.5)));
    body.setTextColor(Some(&NSColor::secondaryLabelColor()));
    body.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    body.setMaximumNumberOfLines(2);
    body.setFrame(CGRect::new(
        CGPoint::new(text_x, 10.0),
        CGSize::new(text_w, 32.0),
    ));
    effect.addSubview(&body);

    root.addSubview(&effect);
    panel.setContentView(Some(&root));
    panel
}
