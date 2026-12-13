use crate::common;

use sc_app::{WINDOW_KEY, WindowState};
use serde_json::json;

use common::{next_slice, slice, subscribe};

#[tokio::test]
async fn the_shell_window_state_reaches_the_slice() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[WINDOW_KEY]).await;
    assert_eq!(
        slice(&snapshot, WINDOW_KEY),
        &json!({ "visible": true, "focused": false, "fullscreen": false })
    );

    fixture.host.set_window(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    assert_eq!(
        next_slice(&mut socket, WINDOW_KEY).await,
        json!({ "visible": true, "focused": true, "fullscreen": false })
    );

    let hidden = WindowState {
        visible: false,
        focused: false,
        fullscreen: false,
    };
    fixture.host.set_window(hidden);
    fixture.host.set_window(hidden);
    fixture.host.set_window(WindowState {
        fullscreen: true,
        ..hidden
    });
    assert_eq!(
        next_slice(&mut socket, WINDOW_KEY).await,
        json!({ "visible": false, "focused": false, "fullscreen": false })
    );
    assert_eq!(
        next_slice(&mut socket, WINDOW_KEY).await,
        json!({ "visible": false, "focused": false, "fullscreen": true })
    );
    assert!(fixture.host.app().window().get().fullscreen);
}
