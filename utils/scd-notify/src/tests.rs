use std::sync::{Arc, Mutex};

use sc_notify::{Alert, Notifier, SoundKind};

use crate::driver::{NotifyDriver, NotifyStatus, PreparedAlert};
use crate::markup;
use crate::sound::{
    LINUX_MESSAGE_SOUND, LinuxSound, MACOS_MESSAGE_SOUND, MacSound, WINDOWS_DEFAULT_SOUND,
    WINDOWS_MESSAGE_SOUND, linux_sound, macos_sound, windows_sound,
};
use crate::toast_xml;
use crate::{NotifyConfig, NotifyHandle};

#[derive(Clone, Default)]
struct RecordingDriver {
    shown: Arc<Mutex<Vec<PreparedAlert>>>,
    status: Arc<Mutex<Option<NotifyStatus>>>,
}

impl RecordingDriver {
    fn shown(&self) -> Vec<PreparedAlert> {
        self.shown.lock().unwrap().clone()
    }

    fn with_status(status: NotifyStatus) -> Self {
        Self {
            shown: Arc::new(Mutex::new(Vec::new())),
            status: Arc::new(Mutex::new(Some(status))),
        }
    }
}

impl NotifyDriver for RecordingDriver {
    fn show(&self, alert: &PreparedAlert) {
        self.shown.lock().unwrap().push(alert.clone());
    }

    fn status(&self) -> NotifyStatus {
        self.status
            .lock()
            .unwrap()
            .clone()
            .unwrap_or(NotifyStatus::Ready)
    }
}

#[test]
fn linux_markup_escapes_html_metacharacters() {
    assert_eq!(markup::escape("plain text"), "plain text");
    assert_eq!(
        markup::escape("<b>hi</b> & <a href=\"x\">link</a>"),
        "&lt;b&gt;hi&lt;/b&gt; &amp; &lt;a href=\"x\"&gt;link&lt;/a&gt;"
    );
    assert_eq!(markup::escape("a & b < c > d"), "a &amp; b &lt; c &gt; d");
}

#[test]
fn sound_pick_matches_each_os_and_kind() {
    assert_eq!(macos_sound(SoundKind::Silent), MacSound::Silent);
    assert_eq!(macos_sound(SoundKind::Default), MacSound::Default);
    assert_eq!(
        macos_sound(SoundKind::Message),
        MacSound::Named(MACOS_MESSAGE_SOUND)
    );

    assert_eq!(windows_sound(SoundKind::Silent), None);
    assert_eq!(
        windows_sound(SoundKind::Default),
        Some(WINDOWS_DEFAULT_SOUND)
    );
    assert_eq!(
        windows_sound(SoundKind::Message),
        Some(WINDOWS_MESSAGE_SOUND)
    );

    assert_eq!(
        linux_sound(SoundKind::Silent),
        LinuxSound {
            name: None,
            suppress: true,
        }
    );
    assert_eq!(
        linux_sound(SoundKind::Default),
        LinuxSound {
            name: None,
            suppress: false,
        }
    );
    assert_eq!(
        linux_sound(SoundKind::Message),
        LinuxSound {
            name: Some(LINUX_MESSAGE_SOUND),
            suppress: false,
        }
    );
}

#[test]
fn windows_toast_xml_escapes_fields_and_selects_audio() {
    let message = PreparedAlert {
        id: "chat:42&\"x\"".to_owned(),
        title: "Alice & <Bob>".to_owned(),
        body: "hi 'there' <3\u{0000}!".to_owned(),
        sound: SoundKind::Message,
        group: Some("conv:42".to_owned()),
    };
    let xml = toast_xml::build(&message);
    assert!(xml.contains(r#"<toast launch="chat:42&amp;&quot;x&quot;">"#));
    assert!(xml.contains("<text>Alice &amp; &lt;Bob&gt;</text>"));
    assert!(xml.contains("<text>hi &apos;there&apos; &lt;3!</text>"));
    assert!(xml.contains(r#"<audio src="ms-winsoundevent:Notification.IM"/>"#));

    let silent = PreparedAlert {
        sound: SoundKind::Silent,
        ..message.clone()
    };
    assert!(toast_xml::build(&silent).contains(r#"<audio silent="true"/>"#));

    let default = PreparedAlert {
        sound: SoundKind::Default,
        ..message
    };
    assert!(
        toast_xml::build(&default)
            .contains(r#"<audio src="ms-winsoundevent:Notification.Default"/>"#)
    );
}

#[test]
fn windows_toast_tag_and_group_follow_group_and_stay_bounded() {
    let grouped = PreparedAlert {
        id: "msg-9".to_owned(),
        title: "Chat".to_owned(),
        body: "hey".to_owned(),
        sound: SoundKind::Message,
        group: Some("conv-42".to_owned()),
    };
    assert_eq!(
        toast_xml::tag_and_group(&grouped),
        ("conv-42".to_owned(), "conv-42".to_owned())
    );

    let ungrouped = PreparedAlert {
        group: None,
        ..grouped.clone()
    };
    assert_eq!(
        toast_xml::tag_and_group(&ungrouped),
        ("msg-9".to_owned(), "default".to_owned())
    );

    let long = PreparedAlert {
        group: Some("привет".repeat(30)),
        ..grouped
    };
    let (tag, group) = toast_xml::tag_and_group(&long);
    assert_eq!(tag, group);
    assert_eq!(tag.len(), 16);
    assert!(tag.is_ascii());
}

#[tokio::test]
async fn custom_notifier_delivers_alerts_and_clicks_by_id() {
    let driver = RecordingDriver::default();
    let handle = NotifyHandle::new(
        NotifyConfig::custom(Box::new(driver.clone())).with_app_name("SoundCloud Desktop"),
        tokio::runtime::Handle::current(),
    );
    let port: Arc<dyn Notifier> = Arc::new(handle.clone());
    let clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&clicks);
    port.on_click(Arc::new(move |id| {
        sink.lock().unwrap().push(id.to_owned());
    }));

    assert_eq!(handle.status(), NotifyStatus::Ready);
    port.show(Alert {
        id: "chat:7".to_owned(),
        title: None,
        body: "hello".to_owned(),
        sound: SoundKind::Message,
        group: Some("7".to_owned()),
    });
    port.clicked("chat:7");

    assert_eq!(
        driver.shown(),
        vec![PreparedAlert {
            id: "chat:7".to_owned(),
            title: "SoundCloud Desktop".to_owned(),
            body: "hello".to_owned(),
            sound: SoundKind::Message,
            group: Some("7".to_owned()),
        }]
    );
    assert_eq!(clicks.lock().unwrap().as_slice(), &["chat:7".to_owned()]);
}

#[tokio::test]
async fn disabled_notifier_does_nothing_and_reports_disabled() {
    let handle = NotifyHandle::new(NotifyConfig::disabled(), tokio::runtime::Handle::current());
    assert_eq!(handle.status(), NotifyStatus::Disabled);
    assert!(!handle.status().is_available());

    let clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&clicks);
    handle.on_click(Arc::new(move |id| {
        sink.lock().unwrap().push(id.to_owned());
    }));
    handle.show(Alert {
        id: "chat:1".to_owned(),
        title: Some("Alice".to_owned()),
        body: "ping".to_owned(),
        sound: SoundKind::Message,
        group: None,
    });
    handle.clicked("chat:1");
    assert!(clicks.lock().unwrap().is_empty());
}

#[tokio::test]
async fn denied_or_unavailable_status_is_readable_and_instances_are_isolated() {
    let denied = NotifyHandle::new(
        NotifyConfig::custom(Box::new(RecordingDriver::with_status(NotifyStatus::Denied))),
        tokio::runtime::Handle::current(),
    );
    let unavailable = NotifyHandle::new(
        NotifyConfig::custom(Box::new(RecordingDriver::with_status(
            NotifyStatus::Unavailable("no bus".to_owned()),
        ))),
        tokio::runtime::Handle::current(),
    );

    assert_eq!(denied.status(), NotifyStatus::Denied);
    assert!(!denied.status().is_available());
    assert_eq!(
        unavailable.status(),
        NotifyStatus::Unavailable("no bus".to_owned())
    );
    assert!(!unavailable.status().is_available());

    let left_clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let right_clicks = Arc::new(Mutex::new(Vec::<String>::new()));
    let lc = Arc::clone(&left_clicks);
    let rc = Arc::clone(&right_clicks);
    denied.on_click(Arc::new(move |id| lc.lock().unwrap().push(id.to_owned())));
    unavailable.on_click(Arc::new(move |id| rc.lock().unwrap().push(id.to_owned())));

    denied.clicked("only-left");
    assert_eq!(left_clicks.lock().unwrap().as_slice(), &["only-left"]);
    assert!(right_clicks.lock().unwrap().is_empty());
}
