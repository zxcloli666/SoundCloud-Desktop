mod common;
#[path = "shell_support/lifecycle.rs"]
mod lifecycle;

use std::time::Duration;

use common::{slice, subscribe};
use futures_util::StreamExt;
use reqwest::StatusCode;
use scd_boot::render_mode::SUPPORTED;
use scd_boot::{RENDER_MODE_KEY, ShellCommand};
use scd_settings::{PERF_NOTICE_EVENT, SLICE_KEY as DESKTOP_SLICE};
use scd_tray::TrayShellEvent;
use serde_json::{Value, json};

pub(crate) const DEADLINE: Duration = Duration::from_secs(30);

async fn read_ws(socket: &mut common::Socket) -> Value {
    let message = tokio::time::timeout(DEADLINE, socket.next())
        .await
        .expect("timed out waiting for ws message")
        .unwrap()
        .unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

async fn next_event(socket: &mut common::Socket, name: &str) -> Value {
    tokio::time::timeout(DEADLINE, async {
        loop {
            let msg = read_ws(socket).await;
            if msg["type"] == "event" && msg["name"] == name {
                return msg["payload"].clone();
            }
        }
    })
    .await
    .expect("timed out waiting for ws event")
}

async fn next_slice_deadline(socket: &mut common::Socket, key: &str) -> Value {
    tokio::time::timeout(DEADLINE, async {
        loop {
            let msg = read_ws(socket).await;
            if msg["type"] == "slice" && msg["key"] == key {
                return msg["value"].clone();
            }
        }
    })
    .await
    .expect("timed out waiting for ws slice")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn render_mode_perf_probe_and_dpr_work_over_http_and_ws() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(
        &mut socket,
        &[RENDER_MODE_KEY, DESKTOP_SLICE, PERF_NOTICE_EVENT],
    )
    .await;
    assert_eq!(slice(&snapshot, RENDER_MODE_KEY)["supported"], SUPPORTED);
    assert_eq!(
        slice(&snapshot, RENDER_MODE_KEY)["softwareRendering"],
        false
    );
    assert_eq!(slice(&snapshot, DESKTOP_SLICE)["perfMode"], "beauty");

    let mut commands = fixture.host.shell_commands();
    let set_response = fixture
        .client
        .post(format!("{}/rpc/render_mode.set", fixture.base))
        .header("cookie", &cookie)
        .json(&json!({ "softwareRendering": true }))
        .send()
        .await
        .unwrap();
    if SUPPORTED {
        assert_eq!(set_response.status(), StatusCode::OK);
        let body: Value = set_response.json().await.unwrap();
        assert_eq!(body["softwareRendering"], true);
        assert_eq!(body["restartRequired"], true);
        let updated = next_slice_deadline(&mut socket, RENDER_MODE_KEY).await;
        assert_eq!(updated["softwareRendering"], true);
        let desktop = next_slice_deadline(&mut socket, DESKTOP_SLICE).await;
        assert_eq!(desktop["perfMode"], "light");
        let notice = next_event(&mut socket, PERF_NOTICE_EVENT).await;
        assert_eq!(notice["kind"], "softwareRenderingAutoLight");
    } else {
        assert_eq!(set_response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let err: Value = set_response.json().await.unwrap();
        assert_eq!(err["code"], "unsupported");

        let probe = fixture
            .rpc(
                &cookie,
                "settings.desktop_report_perf_probe",
                json!({
                    "webglAvailable": true,
                    "renderer": "Google SwiftShader",
                    "medianFrameMs": 16.0,
                    "resampleFrameMs": null,
                    "focusedVisible": true,
                }),
            )
            .await;
        assert_eq!(probe, "switchedToLight");
        let desktop = next_slice_deadline(&mut socket, DESKTOP_SLICE).await;
        assert_eq!(desktop["perfMode"], "light");
        assert_eq!(desktop["perfProbed"], true);
        let notice = next_event(&mut socket, PERF_NOTICE_EVENT).await;
        assert_eq!(notice["kind"], "perfAutoLight");
    }

    fixture
        .rpc(&cookie, "window.report_dpr", json!({ "dpr": 2.0 }))
        .await;
    let cmd = tokio::time::timeout(DEADLINE, commands.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cmd, ShellCommand::MainDpr(2.0));

    fixture.rpc(&cookie, "app.restart", Value::Null).await;
    let restart = tokio::time::timeout(DEADLINE, commands.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(restart, ShellCommand::Restart);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn tray_popover_client_receives_player_and_settings_and_sends_shell_events() {
    let fixture = common::start().await;
    let main_cookie = fixture.login().await;

    let tray_url = fixture.host.issue_tray_url();
    let expected_prefix = format!("{}/tray.html#t=", fixture.base);
    let tray_token = tray_url
        .strip_prefix(&expected_prefix)
        .expect("tray url must target /tray.html#t=");
    let tray_login = fixture
        .client
        .post(format!("{}/auth", fixture.base))
        .json(&json!({ "token": tray_token }))
        .send()
        .await
        .unwrap();
    assert_eq!(tray_login.status(), StatusCode::NO_CONTENT);
    let tray_cookie = tray_login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    let mut tray_socket = fixture.socket(&tray_cookie).await;
    let snapshot = subscribe(&mut tray_socket, &[sc_player::NOW_KEY, DESKTOP_SLICE]).await;
    assert!(slice(&snapshot, sc_player::NOW_KEY).is_object());
    assert_eq!(slice(&snapshot, DESKTOP_SLICE)["miniPlayerSolid"], false);

    fixture
        .rpc(
            &main_cookie,
            "settings.desktop_patch",
            json!({ "miniPlayerOpacity": 0.75, "miniPlayerSolid": true }),
        )
        .await;
    let desktop = next_slice_deadline(&mut tray_socket, DESKTOP_SLICE).await;
    assert_eq!(desktop["miniPlayerOpacity"], 0.75);
    assert_eq!(desktop["miniPlayerSolid"], true);

    let mut events = fixture.host.tray_events();
    fixture
        .rpc(&tray_cookie, "tray.start_drag", Value::Null)
        .await;
    assert_eq!(
        tokio::time::timeout(DEADLINE, events.recv())
            .await
            .unwrap()
            .unwrap(),
        TrayShellEvent::StartPopoverDrag
    );

    fixture
        .rpc(&tray_cookie, "tray.report_dpr", json!({ "dpr": 1.5 }))
        .await;
    assert_eq!(
        tokio::time::timeout(DEADLINE, events.recv())
            .await
            .unwrap()
            .unwrap(),
        TrayShellEvent::PopoverDpr { dpr: 1.5 }
    );

    fixture
        .rpc(&tray_cookie, "tray.hide_popover", Value::Null)
        .await;
    assert_eq!(
        tokio::time::timeout(DEADLINE, events.recv())
            .await
            .unwrap()
            .unwrap(),
        TrayShellEvent::HidePopover
    );
}
