use crate::common;
#[path = "shell_support/lifecycle.rs"]
mod lifecycle;

use std::time::Duration;

use common::{slice, subscribe};
use futures_util::StreamExt;
use reqwest::StatusCode;
use scd_boot::render_mode::SUPPORTED;
use scd_boot::{RENDER_MODE_KEY, ShellCommand};
use scd_settings::{PERF_NOTICE_EVENT, SLICE_KEY as DESKTOP_SLICE};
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
        slice(&snapshot, RENDER_MODE_KEY)["software_rendering"],
        false
    );
    assert_eq!(slice(&snapshot, DESKTOP_SLICE)["perf_mode"], "beauty");

    let mut commands = fixture.host.shell_commands();
    let set_response = fixture
        .client
        .post(format!("{}/rpc/render_mode.set", fixture.base))
        .header("cookie", &cookie)
        .json(&json!({ "software_rendering": true }))
        .send()
        .await
        .unwrap();
    if SUPPORTED {
        assert_eq!(set_response.status(), StatusCode::OK);
        let body: Value = set_response.json().await.unwrap();
        assert_eq!(body["software_rendering"], true);
        assert_eq!(body["restart_required"], true);
        let updated = next_slice_deadline(&mut socket, RENDER_MODE_KEY).await;
        assert_eq!(updated["software_rendering"], true);
        let desktop = next_slice_deadline(&mut socket, DESKTOP_SLICE).await;
        assert_eq!(desktop["perf_mode"], "light");
        let notice = next_event(&mut socket, PERF_NOTICE_EVENT).await;
        assert_eq!(notice["kind"], "software_rendering_auto_light");
    } else {
        assert_eq!(set_response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let err: Value = set_response.json().await.unwrap();
        assert_eq!(err["code"], "unsupported");

        let probe = fixture
            .rpc(
                &cookie,
                "settings.desktop_report_perf_probe",
                json!({
                    "webgl_available": true,
                    "renderer": "Google SwiftShader",
                    "median_frame_ms": 16.0,
                    "resample_frame_ms": null,
                    "focused_visible": true,
                }),
            )
            .await;
        assert_eq!(probe, "switched_to_light");
        let desktop = next_slice_deadline(&mut socket, DESKTOP_SLICE).await;
        assert_eq!(desktop["perf_mode"], "light");
        assert_eq!(desktop["perf_probed"], true);
        let notice = next_event(&mut socket, PERF_NOTICE_EVENT).await;
        assert_eq!(notice["kind"], "perf_auto_light");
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
async fn tray_popover_html_and_webview_rpcs_are_removed() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let gone_html = fixture
        .client
        .get(format!("{}/tray.html", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(gone_html.status(), StatusCode::NOT_FOUND);

    for removed in ["tray.hide_popover", "tray.start_drag", "tray.report_dpr"] {
        let resp = fixture
            .client
            .post(format!("{}/rpc/{removed}", fixture.base))
            .header("cookie", &cookie)
            .json(&Value::Null)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{removed}");
    }
}
