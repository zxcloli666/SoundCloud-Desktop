#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sc_notify::{Alert, Notifier, SoundKind};
use scd_notify::{NotifyConfig, NotifyHandle};
use tokio::sync::Notify;
use zbus::interface;
use zbus::zvariant::OwnedValue;

const DEST: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const IFACE: &str = "org.freedesktop.Notifications";
const DEADLINE: Duration = Duration::from_secs(10);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_notify_sends_dbus_notify_replaces_by_group_and_routes_action_invoked() {
    let _bus = PrivateBus::start();
    unsafe {
        std::env::remove_var("FLATPAK_ID");
        std::env::remove_var("GIO_LAUNCHED_DESKTOP_FILE");
    }

    let seen = Arc::new(Mutex::new(Vec::<RecordedNotify>::new()));
    let seen_wake = Arc::new(Notify::new());
    let service = zbus::connection::Builder::session()
        .unwrap()
        .name(DEST)
        .unwrap()
        .serve_at(
            PATH,
            FakeNotifications {
                next_id: AtomicU32::new(1),
                seen: Arc::clone(&seen),
                wake: Arc::clone(&seen_wake),
            },
        )
        .unwrap()
        .build()
        .await
        .unwrap();

    let handle = NotifyHandle::new(NotifyConfig::system(), tokio::runtime::Handle::current());
    let clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let click_wake = Arc::new(Notify::new());
    handle.on_click({
        let (sink, wake) = (Arc::clone(&clicks), Arc::clone(&click_wake));
        Arc::new(move |id| {
            sink.lock().unwrap().push(id.to_owned());
            wake.notify_waiters();
        })
    });

    let sink = Sink {
        handle: &handle,
        seen: &seen,
        wake: &seen_wake,
    };
    let first = sink
        .send("chat:42", "<b>hi & bye</b>", SoundKind::Message, "conv-42")
        .await;
    assert_eq!(first.app_name, "SoundCloud Desktop");
    assert_eq!(first.replaces_id, 0);
    assert_eq!(first.app_icon, "soundcloud-desktop");
    assert_eq!(first.summary, "Alice");
    assert_eq!(first.body, "&lt;b&gt;hi &amp; bye&lt;/b&gt;");
    assert_eq!(first.sound_name.as_deref(), Some("message-new-instant"));
    assert_eq!(first.suppress_sound, None);
    assert_eq!(first.desktop_entry.as_deref(), Some("soundcloud-desktop"));
    assert_eq!(first.category.as_deref(), Some("im.received"));

    let second = sink
        .send("chat:42:next", "silent", SoundKind::Silent, "conv-42")
        .await;
    assert_eq!(second.replaces_id, first.returned_id);
    assert_eq!(second.suppress_sound, Some(true));
    assert_eq!(second.sound_name, None);

    let third = sink
        .send("chat:99", "b", SoundKind::Message, "conv-99")
        .await;
    let fourth = sink
        .send("chat:100", "c", SoundKind::Message, "conv-100")
        .await;
    sink.send("chat:101", "d", SoundKind::Message, "conv-101")
        .await;

    emit(&service, "ActionInvoked", second.returned_id).await;
    wait_clicks(&clicks, &click_wake, &["chat:42:next"]).await;
    emit(&service, "NotificationClosed", second.returned_id).await;
    emit(&service, "ActionInvoked", third.returned_id).await;
    wait_clicks(&clicks, &click_wake, &["chat:42:next", "chat:99"]).await;
    emit(&service, "ActionInvoked", fourth.returned_id).await;
    wait_clicks(
        &clicks,
        &click_wake,
        &["chat:42:next", "chat:99", "chat:100"],
    )
    .await;

    let after_close = sink
        .send(
            "chat:42:fresh",
            "after close",
            SoundKind::Message,
            "conv-42",
        )
        .await;
    assert_eq!(after_close.replaces_id, 0);

    handle.shutdown();
}

struct Sink<'a> {
    handle: &'a NotifyHandle,
    seen: &'a Mutex<Vec<RecordedNotify>>,
    wake: &'a Notify,
}

impl Sink<'_> {
    async fn send(&self, id: &str, body: &str, sound: SoundKind, group: &str) -> RecordedNotify {
        let target = self.seen.lock().unwrap().len() + 1;
        self.handle.show(Alert {
            id: id.to_owned(),
            title: Some("Alice".to_owned()),
            body: body.to_owned(),
            sound,
            group: Some(group.to_owned()),
        });
        wait_notified(self.wake, "Notify call", || {
            self.seen.lock().unwrap().len() >= target
        })
        .await;
        self.seen.lock().unwrap()[target - 1].clone()
    }
}

async fn wait_clicks(clicks: &Mutex<Vec<String>>, wake: &Notify, expected: &[&str]) {
    wait_notified(wake, "ActionInvoked click callback", || {
        clicks.lock().unwrap().as_slice() == expected
    })
    .await;
}

async fn emit(service: &zbus::Connection, name: &str, id: u32) {
    if name == "ActionInvoked" {
        service
            .emit_signal(None::<&str>, PATH, IFACE, name, &(id, "default"))
            .await
            .unwrap();
    } else {
        service
            .emit_signal(None::<&str>, PATH, IFACE, name, &(id, 2u32))
            .await
            .unwrap();
    }
}

async fn wait_notified(wake: &Notify, what: &str, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    loop {
        let notified = wake.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if check() {
            return;
        }
        let Some(remaining) = DEADLINE.checked_sub(start.elapsed()) else {
            panic!("timed out waiting for: {what}");
        };
        if tokio::time::timeout(remaining, notified).await.is_err() {
            assert!(check(), "timed out waiting for: {what}");
            return;
        }
    }
}

#[derive(Clone, Debug)]
struct RecordedNotify {
    returned_id: u32,
    app_name: String,
    replaces_id: u32,
    app_icon: String,
    summary: String,
    body: String,
    sound_name: Option<String>,
    suppress_sound: Option<bool>,
    desktop_entry: Option<String>,
    category: Option<String>,
}

struct FakeNotifications {
    next_id: AtomicU32,
    seen: Arc<Mutex<Vec<RecordedNotify>>>,
    wake: Arc<Notify>,
}

#[interface(name = "org.freedesktop.Notifications")]
impl FakeNotifications {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        _actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        _expire_timeout: i32,
    ) -> u32 {
        let returned_id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let str_hint = |k: &str| {
            hints
                .get(k)
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| String::try_from(v).ok())
        };
        self.seen.lock().unwrap().push(RecordedNotify {
            returned_id,
            app_name,
            replaces_id,
            app_icon,
            summary,
            body,
            sound_name: str_hint("sound-name"),
            suppress_sound: hints
                .get("suppress-sound")
                .and_then(|v| bool::try_from(v).ok()),
            desktop_entry: str_hint("desktop-entry"),
            category: str_hint("category"),
        });
        self.wake.notify_waiters();
        returned_id
    }
}

struct PrivateBus {
    child: Child,
}

impl PrivateBus {
    fn start() -> Self {
        let mut child = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--nopidfile", "--print-address=1"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("dbus-daemon must start");
        let mut address = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        let address = address.trim();
        assert!(!address.is_empty(), "dbus-daemon printed empty address");
        unsafe { std::env::set_var("DBUS_SESSION_BUS_ADDRESS", address) };
        Self { child }
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
