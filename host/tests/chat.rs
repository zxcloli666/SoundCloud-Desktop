mod common;
#[path = "chat_support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::StatusCode;
use sc_app::{App, Scope};
use sc_app_icon::AppIcon;
use sc_auth::Auth;
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{BADGE_KEY, Chat, ChatBadge, MEDIA_ROUTE, OPEN_EVENT, STATUS_KEY};
use sc_notify::{BadgeState, Notifier, SoundKind};
use scd_badge::{BadgeConfig, BadgeDriver};
use scd_notify::{NotifyConfig, NotifyDriver, PreparedAlert};
use scd_tray::{MenuChange, TrayBackend, TrayConfig, TrayDriver, TrayIconImage, TrayShellEvent};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::watch;
use uuid::Uuid;

use common::{Fixture, next, subscribe};
use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, user};

#[derive(Clone)]
struct Shown(Arc<watch::Sender<Vec<PreparedAlert>>>);

impl NotifyDriver for Shown {
    fn show(&self, alert: &PreparedAlert) {
        self.0.send_modify(|shown| shown.push(alert.clone()));
    }
}

#[derive(Clone, Default)]
struct Drawn(Arc<Mutex<Vec<BadgeState>>>);

impl BadgeDriver for Drawn {
    fn apply(&self, state: BadgeState) {
        self.0.lock().unwrap().push(state);
    }

    fn attach_window(&self, _: isize) {}
}

#[derive(Clone)]
struct TrayIcons(Arc<watch::Sender<Vec<TrayIconImage>>>);

impl TrayDriver for TrayIcons {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        true
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn set_icon(&self, icon: &TrayIconImage) {
        self.0.send_modify(|icons| icons.push(icon.clone()));
    }

    fn set_tooltip(&self, _tooltip: &str) {}
}

struct Chats {
    fixture: Fixture,
    stack: Stack,
    shown: Shown,
    drawn: Drawn,
    tray_icons: TrayIcons,
}

async fn boot() -> Chats {
    let stack = Stack::start().await;
    let shown = Shown(Arc::new(watch::Sender::new(Vec::new())));
    let drawn = Drawn::default();
    let tray_icons = TrayIcons(Arc::new(watch::Sender::new(Vec::new())));
    let (origin, pin) = (stack.origin.base.clone(), stack.origin.pin());
    let (notify, badge, tray) = (shown.clone(), drawn.clone(), tray_icons.clone());
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
            setup.notify = NotifyConfig::custom(Box::new(notify));
            setup.badge = BadgeConfig::custom(Box::new(badge));
            setup.tray = TrayConfig::custom(Box::new(tray), None);
        },
    )
    .await;
    Chats {
        fixture,
        stack,
        shown,
        drawn,
        tray_icons,
    }
}

impl Chats {
    fn app(&self) -> &App {
        self.fixture.host.app()
    }

    fn chat(&self) -> Chat {
        self.app().state::<Chat>().clone()
    }

    async fn sign_in(&self) {
        self.app().state::<Auth>().set_session(TOKEN).await.unwrap();
    }

    async fn until<T: DeserializeOwned + std::fmt::Debug>(
        &self,
        key: &str,
        done: impl Fn(&T) -> bool,
    ) -> T {
        let read = || {
            self.app()
                .store()
                .get(key)
                .map(|found| serde_json::from_value::<T>((*found.value).clone()).unwrap())
        };
        let mut changes = self.app().store().bus().subscribe();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        loop {
            let now = read();
            if let Some(value) = now.as_ref()
                && done(value)
            {
                return now.unwrap();
            }
            if tokio::time::timeout_at(deadline, changes.recv())
                .await
                .is_err()
            {
                panic!("{key} never got there: {now:?}");
            }
        }
    }

    async fn deliver(&self, pos: u64, entries: Vec<Value>) {
        self.stack
            .origin
            .feed
            .offer(sc_chat::testkit::fixtures::answer(pos, INC, entries));
        self.chat().runtime().kick();
        self.stack
            .origin
            .feed
            .applied("the answer is applied")
            .await;
    }
}

async fn alerts(shown: &Shown, count: usize) -> Vec<PreparedAlert> {
    let mut seen = shown.0.subscribe();
    tokio::time::timeout(
        Duration::from_secs(15),
        seen.wait_for(|alerts| alerts.len() >= count),
    )
    .await
    .expect("the alert is shown")
    .unwrap()
    .clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn chat_comes_up_and_a_message_raises_the_badge_the_title_and_an_alert() {
    let chats = boot().await;
    let first = conv(1);
    let id = first.id;
    chats
        .stack
        .script(&chats.chat(), vec![first], vec![user(PEER, "Peer")]);
    let mut title = chats.fixture.host.window_title();
    let mut tray = chats.fixture.host.tray_events();
    assert_eq!(*title.borrow(), "SoundCloud Desktop");

    chats.sign_in().await;
    let status: Value = chats
        .until(STATUS_KEY, |status: &Value| status["phase"] == "ready")
        .await;
    assert_eq!(status["user"], ME);

    chats
        .deliver(
            2,
            vec![entry_of(id, 3, vec![post_from(id, 3, PEER, "hello there")])],
        )
        .await;
    let badge: ChatBadge = chats
        .until(BADGE_KEY, |badge: &ChatBadge| badge.count == 1)
        .await;
    assert_eq!(badge.label.as_deref(), Some("1"));
    tokio::time::timeout(
        Duration::from_secs(15),
        title.wait_for(|text| text == "(1) SoundCloud Desktop"),
    )
    .await
    .expect("the window title shows the count")
    .unwrap();
    assert!(chats.drawn.0.lock().unwrap().contains(&BadgeState {
        count: 1,
        mention: false
    }));
    let raw = chats.app().state::<AppIcon>().icon_rgba(64);
    let base = TrayIconImage {
        rgba: raw.rgba,
        width: raw.width,
        height: raw.height,
    };
    let dotted = base.with_unread_dot();
    assert_ne!(dotted, base);
    let mut seen_icons = chats.tray_icons.0.subscribe();
    tokio::time::timeout(
        Duration::from_secs(15),
        seen_icons.wait_for(|icons| icons.contains(&dotted)),
    )
    .await
    .expect("tray icon gets unread dot on unread chat message")
    .unwrap();

    let shown = alerts(&chats.shown, 1).await;
    assert_eq!(shown[0].id, format!("chat:{id}"));
    assert_eq!(shown[0].sound, SoundKind::Message);

    let cookie = chats.fixture.login().await;
    let mut socket = chats.fixture.socket(&cookie).await;
    subscribe(&mut socket, &[OPEN_EVENT]).await;
    while tray.try_recv().is_ok() {}
    chats.fixture.host.notify().clicked(&shown[0].id);
    let mut raised = false;
    let mut opened = Value::Null;
    while !raised || opened.is_null() {
        let message = next(&mut socket).await;
        if message["type"] == "event" && message["name"] == OPEN_EVENT {
            opened = message["payload"].clone();
        }
        while let Ok(event) = tray.try_recv() {
            raised |= matches!(event, TrayShellEvent::ShowWindow);
        }
    }
    assert_eq!(opened, json!({ "conv": id }));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_chatmedia_route_answers_only_in_the_main_scope() {
    let chats = boot().await;
    let app = chats.app();
    assert!(app.allows(Scope::Main, MEDIA_ROUTE));
    assert!(!app.allows(Scope::Shared, MEDIA_ROUTE));

    let cookie = chats.fixture.login().await;
    let media = Uuid::from_u128(0x77);
    let response = chats
        .fixture
        .client
        .get(format!(
            "{}/m/{MEDIA_ROUTE}/{media}/thumb",
            chats.fixture.base
        ))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_ne!(response.status(), StatusCode::FORBIDDEN);
    assert_ne!(response.status(), StatusCode::OK);
    let anonymous = chats
        .fixture
        .client
        .get(format!(
            "{}/m/{MEDIA_ROUTE}/{media}/thumb",
            chats.fixture.base
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
}
