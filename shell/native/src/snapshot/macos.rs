use std::ptr::{null, null_mut};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_app_kit::{NSImage, NSWindow, NSWindowOcclusionState, NSWindowOrderingMode};
use objc2_core_foundation::{CFData, CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapInfo, CGColor, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage,
    CGImageAlphaInfo, CGImageByteOrderInfo,
};
use objc2_foundation::{MainThreadMarker, NSError, NSNotificationCenter, NSObjectProtocol};
use objc2_quartz_core::{CATransaction, kCAGravityResizeAspect};
use objc2_web_kit::WKSnapshotConfiguration;
use tao::dpi::PhysicalSize;
use tao::event_loop::EventLoopProxy;
use tao::platform::macos::WindowExtMacOS;
use tao::window::Window;
use wry::{WebView, WebViewExtMacOS};

use crate::UserEvent;
use crate::minimize::MinimizeEvent;
use crate::snapshot::macos_view::{SnapshotView, register_observers};
use crate::snapshot::store_pending_snapshot;

pub struct SnapshotImage {
    cg_image: CFRetained<CGImage>,
    width: u32,
    height: u32,
}

impl SnapshotImage {
    pub fn from_premul_rgba(rgba: &[u8], width: u32, height: u32, _scale: f64) -> Option<Self> {
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if width == 0 || height == 0 || rgba.len() < len {
            return None;
        }
        let data = CFData::from_bytes(&rgba[..len]);
        let provider = CGDataProvider::with_cf_data(Some(&data))?;
        let space = CGColorSpace::new_device_rgb()?;
        let bitmap_info = CGBitmapInfo(
            CGImageAlphaInfo::PremultipliedLast.0 | CGImageByteOrderInfo::Order32Big.0,
        );
        let cg_image = unsafe {
            CGImage::new(
                width as usize,
                height as usize,
                8,
                32,
                (width as usize) * 4,
                Some(&space),
                bitmap_info,
                Some(&provider),
                null(),
                false,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }?;
        Some(Self {
            cg_image,
            width,
            height,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

pub struct PlatformSnapshotLayer {
    view: Retained<SnapshotView>,
    stored: Option<SnapshotImage>,
    bg: (u8, u8, u8, u8),
    observers: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
}

impl PlatformSnapshotLayer {
    pub fn attach(
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        bg: (u8, u8, u8, u8),
    ) -> Self {
        let mtm = MainThreadMarker::new().expect("macOS main window runs on main thread");
        let ns_window = ns_window_ref(window);
        let bounds = ns_window
            .contentView()
            .map(|cv| cv.bounds())
            .unwrap_or_else(|| CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(1.0, 1.0)));
        let view = SnapshotView::new(bounds, proxy.clone(), mtm);
        let observers = register_observers(ns_window, proxy);
        let layer = Self {
            view,
            stored: None,
            bg,
            observers,
        };
        layer.apply_layer_style(ns_window.backingScaleFactor().max(1.0));
        layer
    }

    pub fn capture_webview(webview: &WebView, seq: u64, proxy: &EventLoopProxy<UserEvent>) {
        let Some(mtm) = MainThreadMarker::new() else {
            let _ = proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
            return;
        };
        let wk = webview.webview();
        let cfg = unsafe { WKSnapshotConfiguration::new(mtm) };
        unsafe { cfg.setAfterScreenUpdates(false) };
        let done_proxy = proxy.clone();
        let block = RcBlock::new(move |img: *mut NSImage, err: *mut NSError| {
            if err.is_null() && !img.is_null() {
                let ns_img: &NSImage = unsafe { &*img };
                let cg =
                    unsafe { ns_img.CGImageForProposedRect_context_hints(null_mut(), None, None) };
                if let Some(cg_image) = cg {
                    let width = CGImage::width(Some(&cg_image)) as u32;
                    let height = CGImage::height(Some(&cg_image)) as u32;
                    if width > 0 && height > 0 {
                        store_pending_snapshot(
                            seq,
                            SnapshotImage {
                                cg_image: cg_image.into(),
                                width,
                                height,
                            },
                        );
                    }
                }
            }
            let _ = done_proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
        });
        unsafe { wk.takeSnapshotWithConfiguration_completionHandler(Some(&cfg), &block) };
    }

    pub fn set_snapshot(&mut self, image: SnapshotImage) {
        self.stored = Some(image);
    }

    pub fn snapshot_dimensions(&self) -> Option<(u32, u32)> {
        self.stored.as_ref().map(SnapshotImage::dimensions)
    }

    pub fn show_snapshot(&mut self, window: &Window, bg: (u8, u8, u8, u8)) {
        self.bg = bg;
        self.view.set_interactive(false);
        let ns_window = ns_window_ref(window);
        let scale = ns_window.backingScaleFactor().max(1.0);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.apply_layer_style(scale);
        self.mount_overlay(ns_window);
        CATransaction::commit();
        CATransaction::flush();
        ns_window.displayIfNeeded();
    }

    pub fn show_interactive_image(
        &mut self,
        window: &Window,
        image: SnapshotImage,
        bg: (u8, u8, u8, u8),
    ) {
        self.stored = Some(image);
        self.bg = bg;
        self.view.set_interactive(true);
        let ns_window = ns_window_ref(window);
        ns_window.setAcceptsMouseMovedEvents(true);
        let scale = ns_window.backingScaleFactor().max(1.0);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.apply_layer_style(scale);
        if self.view.isHidden() || unsafe { self.view.superview() }.is_none() {
            self.mount_overlay(ns_window);
        }
        CATransaction::commit();
        CATransaction::flush();
        ns_window.displayIfNeeded();
    }

    pub fn keep_on_top_after_webview_create(&mut self, window: &Window) {
        let ns_window = ns_window_ref(window);
        let scale = ns_window.backingScaleFactor().max(1.0);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.apply_layer_style(scale);
        self.view.removeFromSuperview();
        self.mount_overlay(ns_window);
        CATransaction::commit();
    }

    pub fn swap_to_live(&mut self, window: &Window, webview: &WebView) {
        self.view.set_interactive(false);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.view.setHidden(true);
        self.view.removeFromSuperview();
        if let Some(layer) = self.view.layer() {
            unsafe { layer.setContents(None) };
        }
        self.stored = None;
        CATransaction::commit();
        CATransaction::flush();
        if window.is_focused() {
            let _ = webview.focus();
        }
    }

    pub fn clear_and_hide(&mut self, _window: &Window) {
        self.view.set_interactive(false);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.view.setHidden(true);
        self.view.removeFromSuperview();
        if let Some(layer) = self.view.layer() {
            unsafe { layer.setContents(None) };
        }
        self.stored = None;
        CATransaction::commit();
    }

    pub fn set_background(&mut self, window: &Window, bg: (u8, u8, u8, u8)) {
        self.bg = bg;
        let scale = ns_window_ref(window).backingScaleFactor().max(1.0);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.apply_layer_style(scale);
        CATransaction::commit();
    }

    pub fn on_resized(
        &mut self,
        window: &Window,
        _size: PhysicalSize<u32>,
        _webview: Option<&WebView>,
        _restoring: bool,
    ) {
        if !self.view.isHidden() {
            let ns_window = ns_window_ref(window);
            if let Some(content_view) = ns_window.contentView() {
                self.view.setFrame(content_view.bounds());
                ns_window.invalidateCursorRectsForView(&self.view);
            }
        }
    }

    pub fn set_can_intercept_minimize(&self, _enabled: bool) {}

    pub fn begin_atomic_create(&self) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
    }

    pub fn commit_atomic_create(&self) {
        CATransaction::commit();
    }

    pub fn finish_minimize(&mut self, window: &Window) {
        window.set_minimized(true);
    }

    pub fn is_occluded(&self, window: &Window) -> bool {
        !ns_window_ref(window)
            .occlusionState()
            .contains(NSWindowOcclusionState::Visible)
    }

    pub fn clear_occlusion_recheck(&self) {}

    pub fn needs_unfocused_occlusion_poll(&self) -> bool {
        false
    }

    pub fn is_minimize_state_reliable(&self) -> bool {
        true
    }

    fn mount_overlay(&self, ns_window: &NSWindow) {
        if let Some(content_view) = ns_window.contentView() {
            self.view.setFrame(content_view.bounds());
            self.view.setHidden(false);
            content_view.addSubview_positioned_relativeTo(
                &self.view,
                NSWindowOrderingMode::Above,
                None,
            );
            ns_window.makeFirstResponder(Some(&self.view));
            ns_window.invalidateCursorRectsForView(&self.view);
        }
    }

    fn apply_layer_style(&self, scale: f64) {
        let Some(layer) = self.view.layer() else {
            return;
        };
        let cg_bg = CGColor::new_srgb(
            f64::from(self.bg.0) / 255.0,
            f64::from(self.bg.1) / 255.0,
            f64::from(self.bg.2) / 255.0,
            1.0,
        );
        layer.setOpaque(true);
        layer.setBackgroundColor(Some(&cg_bg));
        layer.setContentsGravity(unsafe { kCAGravityResizeAspect });
        layer.setContentsScale(scale);
        if let Some(img) = &self.stored {
            let obj: &AnyObject =
                unsafe { &*(&*img.cg_image as *const CGImage).cast::<AnyObject>() };
            unsafe { layer.setContents(Some(obj)) };
        } else {
            unsafe { layer.setContents(None) };
        }
    }
}

impl Drop for PlatformSnapshotLayer {
    fn drop(&mut self) {
        let center = NSNotificationCenter::defaultCenter();
        for token in self.observers.drain(..) {
            let obj: &AnyObject = unsafe {
                &*(&*token as *const ProtocolObject<dyn NSObjectProtocol>).cast::<AnyObject>()
            };
            unsafe { center.removeObserver(obj) };
        }
        self.view.setHidden(true);
        self.view.removeFromSuperview();
        if let Some(layer) = self.view.layer() {
            unsafe { layer.setContents(None) };
        }
        self.stored = None;
    }
}

fn ns_window_ref(window: &Window) -> &NSWindow {
    unsafe { &*(window.ns_window().cast::<NSWindow>()) }
}
