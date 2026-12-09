#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::future::poll_fn;
use std::io::{BufRead, BufReader};
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use sc_notify::{Badge, BadgeState};
use scd_badge::{BadgeConfig, BadgeHandle};
use zbus::export::futures_core::Stream;
use zbus::message::Type as MessageType;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, MatchRule, MessageStream};

const PATH: &str = "/com/canonical/unity/launcherentry/soundcloud";
const INTERFACE: &str = "com.canonical.Unity.LauncherEntry";
const SIGNAL: &str = "Update";
const TIMEOUT: Duration = Duration::from_secs(10);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_unity_launcher_entry_emits_update_signals_over_session_dbus() {
    let _bus = PrivateBus::start();
    unsafe {
        std::env::remove_var("FLATPAK_ID");
        std::env::remove_var("GIO_LAUNCHED_DESKTOP_FILE");
    }

    let listener = Connection::session().await.unwrap();
    let rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .interface(INTERFACE)
        .unwrap()
        .member(SIGNAL)
        .unwrap()
        .path(PATH)
        .unwrap()
        .build();
    let mut stream = MessageStream::for_match_rule(rule, &listener, None)
        .await
        .unwrap();

    let (tx, rx) = mpsc::channel::<(String, i64, bool)>();
    let reader = tokio::spawn(async move {
        while let Some(Ok(message)) = poll_fn(|cx| Pin::new(&mut stream).poll_next(cx)).await {
            if let Ok((uri, props)) = message
                .body()
                .deserialize::<(String, HashMap<String, OwnedValue>)>()
            {
                let count = i64::try_from(props.get("count").unwrap()).unwrap();
                let visible = bool::try_from(props.get("count-visible").unwrap()).unwrap();
                if tx.send((uri, count, visible)).is_err() {
                    break;
                }
            }
        }
    });

    let handle = BadgeHandle::new(BadgeConfig::system(), tokio::runtime::Handle::current());
    handle.set(BadgeState::from_counts(4, 0));

    let first = tokio::task::spawn_blocking(move || {
        let first = rx.recv_timeout(TIMEOUT).expect("first Unity Update signal");
        (first, rx)
    })
    .await
    .unwrap();
    assert_eq!(
        first.0,
        (
            "application://soundcloud-desktop.desktop".to_owned(),
            4,
            true
        )
    );

    let rx = first.1;
    handle.clear();
    let cleared = tokio::task::spawn_blocking(move || {
        rx.recv_timeout(TIMEOUT).expect("clear Unity Update signal")
    })
    .await
    .unwrap();
    assert_eq!(
        cleared,
        (
            "application://soundcloud-desktop.desktop".to_owned(),
            0,
            false
        )
    );

    handle.shutdown();
    reader.abort();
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
        let stdout = child.stdout.take().unwrap();
        let mut address = String::new();
        BufReader::new(stdout).read_line(&mut address).unwrap();
        let address = address.trim().to_owned();
        assert!(!address.is_empty(), "dbus-daemon printed empty address");
        unsafe {
            std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &address);
        }
        Self { child }
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
