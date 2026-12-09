#![cfg(target_os = "windows")]

use std::sync::{Arc, Mutex};

use sc_notify::{Badge, BadgeState};
use scd_badge::{BadgeConfig, BadgeHandle};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn windows_taskbar_overlay_applies_reasserts_and_clears_without_com_errors() {
    let window = TestWindow::create();
    let warnings = Arc::new(Mutex::new(Vec::<String>::new()));
    let _guard = tracing::subscriber::set_default(WarnCapture {
        warnings: Arc::clone(&warnings),
    });

    let handle = BadgeHandle::new(BadgeConfig::system(), tokio::runtime::Handle::current());
    handle.attach_window(window.hwnd.0 as isize);

    let five = BadgeState::from_counts(5, 0);
    handle.set(five);
    assert_eq!(handle.state(), five);

    let mention = BadgeState::from_counts(100, 1);
    handle.set(mention);
    assert_eq!(handle.state(), mention);

    handle.reassert();
    handle.clear();
    assert_eq!(handle.state(), BadgeState::EMPTY);
    handle.shutdown();

    let logged = warnings.lock().unwrap();
    assert!(
        logged.is_empty(),
        "unexpected Windows overlay warnings: {logged:?}"
    );
}

struct TestWindow {
    hwnd: HWND,
}

impl TestWindow {
    fn create() -> Self {
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("scd-badge-test"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                100,
                100,
                None,
                None,
                None,
                None,
            )
            .expect("CreateWindowExW must succeed")
        };
        Self { hwnd }
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

struct WarnCapture {
    warnings: Arc<Mutex<Vec<String>>>,
}

struct MsgVisitor(String);

impl tracing::field::Visit for MsgVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

impl Subscriber for WarnCapture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::WARN
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        if *event.metadata().level() <= Level::WARN {
            let mut visitor = MsgVisitor(String::new());
            event.record(&mut visitor);
            self.warnings.lock().unwrap().push(visitor.0);
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}
