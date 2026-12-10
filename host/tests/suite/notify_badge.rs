use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use sc_app::WindowState;
use sc_notify::{Alert, Badge, BadgeState, Notifier, SoundKind};
use scd_badge::{BadgeConfig, BadgeDriver, BadgeHandle};
use scd_notify::{NotifyConfig, NotifyDriver, NotifyHandle, NotifyStatus, PreparedAlert};

#[derive(Clone, Default)]
struct RecordingNotifierDriver {
    shown: Arc<Mutex<Vec<PreparedAlert>>>,
}

impl NotifyDriver for RecordingNotifierDriver {
    fn show(&self, alert: &PreparedAlert) {
        self.shown.lock().unwrap().push(alert.clone());
    }
}

#[derive(Clone, Default)]
struct RecordingBadgeDriver {
    states: Arc<Mutex<Vec<BadgeState>>>,
    windows: Arc<Mutex<Vec<isize>>>,
}

impl BadgeDriver for RecordingBadgeDriver {
    fn apply(&self, state: BadgeState) {
        self.states.lock().unwrap().push(state);
    }

    fn attach_window(&self, hwnd: isize) {
        self.windows.lock().unwrap().push(hwnd);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_starts_disabled_in_tests_and_does_nothing() {
    let fixture = common::start().await;
    assert_eq!(fixture.host.notify().status(), NotifyStatus::Disabled);

    let clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&clicks);
    fixture.host.notify().on_click(Arc::new(move |id| {
        sink.lock().unwrap().push(id.to_owned());
    }));
    fixture.host.notify().show(Alert {
        id: "msg:1".to_owned(),
        title: Some("Test".to_owned()),
        body: "body".to_owned(),
        sound: SoundKind::Message,
        group: None,
    });
    fixture.host.notify().clicked("msg:1");
    assert!(clicks.lock().unwrap().is_empty());

    fixture.host.badge().set(BadgeState::from_counts(3, 1));
    fixture.host.attach_badge(0x42);
    assert_eq!(fixture.host.badge().state(), BadgeState::EMPTY);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_exposes_notify_and_badge_handles_and_forwards_window_attach() {
    let notify_driver = RecordingNotifierDriver::default();
    let badge_driver = RecordingBadgeDriver::default();
    let notify_for_host = notify_driver.clone();
    let badge_for_host = badge_driver.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.notify = NotifyConfig::custom(Box::new(notify_for_host));
            setup.badge = BadgeConfig::custom(Box::new(badge_for_host));
        },
    )
    .await;

    let notify_from_app = fixture.host.app().state::<NotifyHandle>().clone();
    let badge_from_app = fixture.host.app().state::<BadgeHandle>().clone();

    let clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&clicks);
    notify_from_app.on_click(Arc::new(move |id| {
        sink.lock().unwrap().push(id.to_owned());
    }));
    fixture.host.notify().show(Alert {
        id: "chat:99".to_owned(),
        title: Some("Alice".to_owned()),
        body: "hello".to_owned(),
        sound: SoundKind::Message,
        group: Some("99".to_owned()),
    });
    fixture.host.notify().clicked("chat:99");

    assert_eq!(notify_driver.shown.lock().unwrap().len(), 1);
    assert_eq!(notify_driver.shown.lock().unwrap()[0].id, "chat:99");
    assert_eq!(clicks.lock().unwrap().as_slice(), &["chat:99".to_owned()]);

    let unread = BadgeState::from_counts(5, 1);
    badge_from_app.set(unread);
    fixture.host.attach_badge(0x55AA);
    fixture.host.badge().clear();

    assert_eq!(
        badge_driver.states.lock().unwrap().as_slice(),
        &[unread, BadgeState::EMPTY]
    );
    assert_eq!(badge_driver.windows.lock().unwrap().as_slice(), &[0x55AA]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn main_window_focus_reasserts_badge_once() {
    let badge_driver = RecordingBadgeDriver::default();
    let badge_for_host = badge_driver.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.badge = BadgeConfig::custom(Box::new(badge_for_host));
        },
    )
    .await;

    let unread = BadgeState::from_counts(4, 1);
    fixture.host.badge().set(unread);
    assert_eq!(badge_driver.states.lock().unwrap().as_slice(), &[unread]);

    fixture.host.set_window(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if badge_driver.states.lock().unwrap().len() >= 2 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("focus true should reassert badge");
    assert_eq!(
        badge_driver.states.lock().unwrap().as_slice(),
        &[unread, unread]
    );

    fixture.host.set_window(WindowState {
        visible: true,
        focused: true,
        fullscreen: true,
    });
    fixture.host.set_window(WindowState {
        visible: true,
        focused: false,
        fullscreen: false,
    });
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(
        badge_driver.states.lock().unwrap().as_slice(),
        &[unread, unread]
    );

    fixture.host.set_window(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if badge_driver.states.lock().unwrap().len() >= 3 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("second focus gain should reassert badge");
    assert_eq!(
        badge_driver.states.lock().unwrap().as_slice(),
        &[unread, unread, unread]
    );
}
