mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

use sc_app::{Change, Feed, Scope};
use sc_rpc::ServerMsg;
use scd_instance::{
    Acquire, FOCUS_EVENT, InstanceLink, LINK_EVENT, LOGIN_ARG, NO_CUSTOM_CSS_ARG, SLICE_KEY,
    acquire,
};
use serde_json::{Value, json};

use common::{app_in, test_app};

async fn next_event(feed: &mut Feed, name: &str) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let msg = tokio::time::timeout(remaining, feed.next())
            .await
            .expect("event arrived in time")
            .expect("feed stayed open");
        if let ServerMsg::Event(event) = msg
            && event.name.as_ref() == name
        {
            return (*event.payload).clone();
        }
    }
}

#[tokio::test]
async fn two_instances_in_one_process_hand_off_args_link_and_focus() {
    let (dir, app, handle) = test_app(vec!["soundcloud-desktop".into()]);
    let mut feed = app.feed(Scope::Main);
    feed.subscribe(vec![LINK_EVENT.into(), FOCUS_EVENT.into()]);
    let mut focus = handle.focus_requests();

    let data_dir = dir.path().to_path_buf();
    let forwarded = vec![
        "soundcloud-desktop".into(),
        NO_CUSTOM_CSS_ARG.into(),
        "sc://auth?code=c42&state=s99".into(),
    ];
    let second = tokio::task::spawn_blocking(move || acquire(&data_dir, &forwarded))
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(second, Acquire::Secondary));

    let payload = next_event(&mut feed, LINK_EVENT).await;
    assert_eq!(
        payload,
        json!({ "kind": "auth", "code": "c42", "state": "s99" })
    );
    tokio::time::timeout(Duration::from_secs(1), focus.recv())
        .await
        .expect("focus arrived")
        .unwrap();

    let state = handle.slice().get();
    assert!(state.safe_mode);
    assert!(state.has_pending_link);
    assert_eq!(SLICE_KEY, "instance.state");

    let pending = app
        .dispatch("instance.take_pending", Value::Null)
        .await
        .unwrap();
    assert_eq!(
        pending,
        json!({ "kind": "auth", "code": "c42", "state": "s99" })
    );
    assert!(!handle.slice().get().has_pending_link);
    let empty = app
        .dispatch("instance.take_pending", Value::Null)
        .await
        .unwrap();
    assert_eq!(empty, Value::Null);

    handle.shutdown();
}

#[tokio::test]
async fn second_instance_autostart_without_link_does_not_focus() {
    let (dir, _app, handle) = test_app(vec!["soundcloud-desktop".into()]);
    let mut focus = handle.focus_requests();

    let data_dir = dir.path().to_path_buf();
    let forwarded = vec!["soundcloud-desktop".into(), LOGIN_ARG.into()];
    let second = tokio::task::spawn_blocking(move || acquire(&data_dir, &forwarded))
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(second, Acquire::Secondary));

    let received = tokio::time::timeout(Duration::from_millis(120), focus.recv()).await;
    assert!(received.is_err());

    handle.shutdown();
}

#[tokio::test]
async fn stale_lock_and_endpoint_after_crash_do_not_block_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let closed_port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::fs::write(dir.path().join("instance.lock"), b"").unwrap();
    std::fs::write(
        dir.path().join("instance.endpoint"),
        format!(r#"{{"port":{closed_port},"token":"deadbeef"}}"#),
    )
    .unwrap();

    let first_lock = match acquire(dir.path(), &[]).unwrap() {
        Acquire::Primary(lock) => lock,
        Acquire::Secondary => panic!("stale files should not look like a live instance"),
    };
    let stale_bytes = std::fs::read(first_lock.endpoint_path()).unwrap();
    drop(first_lock);

    std::fs::write(dir.path().join("instance.endpoint"), stale_bytes).unwrap();
    let (app, handle) = app_in(dir.path(), vec![], None);
    let mut feed = app.feed(Scope::Main);
    feed.subscribe(vec![LINK_EVENT.into()]);

    let data_dir = dir.path().to_path_buf();
    let args = vec!["app".into(), "sc://auth?code=after&state=crash1".into()];
    let second = tokio::task::spawn_blocking(move || acquire(&data_dir, &args))
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(second, Acquire::Secondary));

    let payload = next_event(&mut feed, LINK_EVENT).await;
    assert_eq!(
        payload,
        json!({ "kind": "auth", "code": "after", "state": "crash1" })
    );
    handle.shutdown();
}

#[tokio::test]
async fn launch_args_open_urls_and_rpc_work_on_real_app() {
    let (_dir, app, handle) = test_app(vec![
        "soundcloud-desktop".into(),
        NO_CUSTOM_CSS_ARG.into(),
        "sc://auth?code=cold&state=st1".into(),
    ]);
    assert!(handle.slice().get().safe_mode);
    assert!(handle.slice().get().has_pending_link);

    let cold: Option<InstanceLink> = serde_json::from_value(
        app.dispatch("instance.take_pending", Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        cold,
        Some(InstanceLink::Auth {
            code: "cold".into(),
            state: "st1".into(),
        })
    );

    let mut bus = app.store().bus().subscribe();
    let mut focus = handle.focus_requests();
    handle.open_urls(&[
        "sc://auth?code=mac&state=st2",
        "sc://auth?code=dup&state=st1",
        "https://example.com/ignored",
    ]);

    let first_change = tokio::time::timeout(Duration::from_secs(1), bus.recv())
        .await
        .unwrap()
        .unwrap();
    let mut saw_link = false;
    let mut saw_focus = false;
    let mut changes = vec![first_change];
    while let Ok(Ok(change)) = tokio::time::timeout(Duration::from_millis(50), bus.recv()).await {
        changes.push(change);
    }
    for change in changes {
        if let Change::Event(event) = change {
            if event.name.as_ref() == LINK_EVENT {
                assert_eq!(
                    *event.payload,
                    json!({ "kind": "auth", "code": "mac", "state": "st2" })
                );
                saw_link = true;
            } else if event.name.as_ref() == FOCUS_EVENT {
                saw_focus = true;
            }
        }
    }
    assert!(saw_link);
    assert!(saw_focus);
    focus.try_recv().unwrap();

    let parsed = app
        .dispatch(
            "instance.parse_link",
            json!({ "url": "sc://auth?code=manual&state=st3" }),
        )
        .await
        .unwrap();
    assert_eq!(
        parsed,
        json!({ "kind": "auth", "code": "manual", "state": "st3" })
    );

    let bad = app
        .dispatch("instance.parse_link", json!({ "url": "https://nope" }))
        .await
        .unwrap_err();
    assert_eq!(bad.code, "invalid_link");

    let unknown = app
        .dispatch(
            "instance.parse_link",
            json!({ "url": "sc://auth?code=a&state=b", "extra": 1 }),
        )
        .await
        .unwrap_err();
    assert!(
        unknown.message.contains("unknown field"),
        "{}",
        unknown.message
    );

    handle.shutdown();
}

#[tokio::test]
async fn wrong_token_on_local_channel_is_rejected() {
    let (_dir, _app, handle) = test_app(vec![]);
    let port = handle.port().unwrap();
    let mut focus = handle.focus_requests();

    let reply = tokio::task::spawn_blocking(move || {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(1)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let req =
            r#"{"token":"0000","args":["app","sc://auth?code=evil&state=bad"]}"#.to_owned() + "\n";
        stream.write_all(req.as_bytes()).unwrap();
        stream.flush().unwrap();
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).unwrap();
        line
    })
    .await
    .unwrap();

    let parsed: Value = serde_json::from_str(reply.trim()).unwrap();
    assert_eq!(parsed["ok"], false);
    assert!(!handle.has_pending_link());
    assert!(
        tokio::time::timeout(Duration::from_millis(80), focus.recv())
            .await
            .is_err()
    );

    handle.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn linux_scheme_registration_writes_desktop_file_in_temp_dir() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = scd_instance::InstanceConfig::in_dir(dir.path());
    config.exe = Some("/opt/soundcloud/soundcloud-desktop".into());
    scd_instance::register_scheme(&config).unwrap();

    let path = dir.path().join("soundcloud-desktop-handler.desktop");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("MimeType=x-scheme-handler/sc;\n"));
    assert!(text.contains("Exec=\"/opt/soundcloud/soundcloud-desktop\" %u\n"));
}

#[cfg(target_os = "windows")]
#[test]
fn windows_scheme_registration_writes_reg_file_in_temp_dir() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = scd_instance::InstanceConfig::in_dir(dir.path());
    config.exe = Some(r"C:\Program Files\SoundCloud\soundcloud-desktop.exe".into());
    scd_instance::register_scheme(&config).unwrap();

    let path = dir.path().join("sc.reg");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(r"[HKEY_CURRENT_USER\Software\Classes\sc]"));
    assert!(text.contains("\"URL Protocol\"=\"\""));
}
