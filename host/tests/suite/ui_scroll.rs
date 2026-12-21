use crate::common;

use common::{next_slice, slice, subscribe};
use scd_host::{UI_ROUTE_KEY, UI_SCROLL_KEY};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scroll_slice_persists_page_and_list_and_resets_on_route_change() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[UI_ROUTE_KEY, UI_SCROLL_KEY]).await;
    assert_eq!(
        *slice(&snapshot, UI_SCROLL_KEY),
        json!({ "pathname": "", "page_top": 0.0, "list_top": 0.0 })
    );

    fixture
        .rpc(
            &cookie,
            "ui.set_route",
            json!({ "pathname": "/library/likes" }),
        )
        .await;
    let reset = next_slice(&mut socket, UI_SCROLL_KEY).await;
    assert_eq!(
        reset,
        json!({ "pathname": "/library/likes", "page_top": 0.0, "list_top": 0.0 })
    );
    assert_eq!(
        fixture.host.current_route().as_deref(),
        Some("/library/likes")
    );
    assert!(fixture.host.issue_main_url().contains("/library/likes#t="));

    let updated = fixture
        .rpc(
            &cookie,
            "ui.set_scroll",
            json!({ "pathname": "/library/likes", "list_top": 1420.4 }),
        )
        .await;
    assert_eq!(
        updated,
        json!({ "pathname": "/library/likes", "page_top": 0.0, "list_top": 1420.0 })
    );
    assert_eq!(
        next_slice(&mut socket, UI_SCROLL_KEY).await,
        json!({ "pathname": "/library/likes", "page_top": 0.0, "list_top": 1420.0 })
    );

    fixture
        .rpc(
            &cookie,
            "ui.set_scroll",
            json!({ "pathname": "/library/likes", "page_top": 320.0 }),
        )
        .await;
    assert_eq!(
        next_slice(&mut socket, UI_SCROLL_KEY).await,
        json!({ "pathname": "/library/likes", "page_top": 320.0, "list_top": 1420.0 })
    );

    fixture
        .rpc(
            &cookie,
            "ui.set_route",
            json!({ "pathname": "/library/likes" }),
        )
        .await;
    assert_eq!(
        *fixture.host.app().store().get(UI_SCROLL_KEY).unwrap().value,
        json!({ "pathname": "/library/likes", "page_top": 320.0, "list_top": 1420.0 })
    );

    fixture.host.set_route_from_tray("settings");
    assert_eq!(
        next_slice(&mut socket, UI_SCROLL_KEY).await,
        json!({ "pathname": "/settings", "page_top": 0.0, "list_top": 0.0 })
    );
    assert_eq!(fixture.host.current_route().as_deref(), Some("/settings"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn visible_window_accepts_scroll_and_hidden_window_ignores_it() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    fixture
        .rpc(
            &cookie,
            "ui.set_route",
            json!({ "pathname": "/library/likes" }),
        )
        .await;
    assert!(fixture.host.app().window().get().visible);

    let accepted = fixture
        .rpc(
            &cookie,
            "ui.set_scroll",
            json!({ "pathname": "/library/likes", "list_top": 900.0, "page_top": 120.0 }),
        )
        .await;
    assert_eq!(
        accepted,
        json!({ "pathname": "/library/likes", "page_top": 120.0, "list_top": 900.0 })
    );

    fixture.host.set_window(sc_app::WindowState {
        visible: false,
        focused: false,
        fullscreen: false,
    });
    let ignored = fixture
        .rpc(
            &cookie,
            "ui.set_scroll",
            json!({ "pathname": "/library/likes", "list_top": 0.0, "page_top": 0.0 }),
        )
        .await;
    assert_eq!(
        ignored,
        json!({ "pathname": "/library/likes", "page_top": 120.0, "list_top": 900.0 })
    );
    assert_eq!(
        *fixture.host.app().store().get(UI_SCROLL_KEY).unwrap().value,
        json!({ "pathname": "/library/likes", "page_top": 120.0, "list_top": 900.0 })
    );

    fixture.host.set_window(sc_app::WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    let after_restore = fixture
        .rpc(
            &cookie,
            "ui.set_scroll",
            json!({ "pathname": "/library/likes", "list_top": 1500.0 }),
        )
        .await;
    assert_eq!(
        after_restore,
        json!({ "pathname": "/library/likes", "page_top": 120.0, "list_top": 1500.0 })
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn desktop_step_scale_steps_and_resets_within_bounds() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let up = fixture
        .rpc(
            &cookie,
            "settings.desktop_step_scale",
            json!({ "action": "in" }),
        )
        .await;
    assert_eq!(up["ui_scale"], 110);

    for _ in 0..5 {
        fixture
            .rpc(
                &cookie,
                "settings.desktop_step_scale",
                json!({ "action": "in" }),
            )
            .await;
    }
    let maxed = fixture
        .rpc(
            &cookie,
            "settings.desktop_step_scale",
            json!({ "action": "in" }),
        )
        .await;
    assert_eq!(maxed["ui_scale"], 130);

    let reset = fixture
        .rpc(
            &cookie,
            "settings.desktop_step_scale",
            json!({ "action": "reset" }),
        )
        .await;
    assert_eq!(reset["ui_scale"], 100);

    for _ in 0..5 {
        fixture
            .rpc(
                &cookie,
                "settings.desktop_step_scale",
                json!({ "action": "out" }),
            )
            .await;
    }
    let floored = fixture
        .rpc(
            &cookie,
            "settings.desktop_step_scale",
            json!({ "action": "out" }),
        )
        .await;
    assert_eq!(floored["ui_scale"], 80);
}
