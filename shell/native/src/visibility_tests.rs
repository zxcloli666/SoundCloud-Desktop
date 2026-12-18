use std::sync::Arc;

use sc_app::{PortError, Window as WindowPort};
use scd_host::{Host, Setup};

use super::{
    VisibilityState, pages_hidden, resolve_main_visibility, should_toggle_webview_visibility,
};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn minimize_and_hide_clear_drawing_surface_and_show_restores_it() {
    let dir = tempfile::tempdir().unwrap();
    let host = Host::start(
        Setup::in_dir(dir.path().join("data")),
        Arc::new(DummyWindow),
        None,
    )
    .await
    .unwrap();

    let state = VisibilityState::new();
    state.set_main_visible(None, &host, true);
    assert!(!state.is_minimized());
    assert!(!pages_hidden(&host));

    state.mark_main_minimized(None, &host);
    assert!(state.is_minimized());
    assert!(pages_hidden(&host));

    state.set_main_visible(None, &host, true);
    assert!(!state.is_minimized());
    assert!(!pages_hidden(&host));

    state.mark_main_minimized_keep_view(&host);
    assert!(state.is_minimized());
    assert!(pages_hidden(&host));

    state.set_main_visible(None, &host, false);
    assert!(pages_hidden(&host));

    state.set_main_visible(None, &host, true);
    assert!(!state.is_minimized());
    assert!(!pages_hidden(&host));
}

#[test]
fn resolve_main_visibility_hides_on_zero_size_minimize_grace_or_missing_webview() {
    assert_eq!(
        resolve_main_visibility(true, false, false, false, true),
        (false, true)
    );
    assert_eq!(
        resolve_main_visibility(true, true, false, false, true),
        (true, false)
    );
    assert_eq!(
        resolve_main_visibility(true, false, true, false, true),
        (true, false)
    );
    assert_eq!(
        resolve_main_visibility(true, false, false, true, true),
        (true, false)
    );
    assert_eq!(
        resolve_main_visibility(false, false, false, false, true),
        (false, false)
    );
    assert_eq!(
        resolve_main_visibility(true, false, false, false, false),
        (false, false)
    );
}

#[test]
fn linux_skips_hiding_webview_widget_while_allowing_show() {
    assert!(!should_toggle_webview_visibility(false, true));
    assert!(should_toggle_webview_visibility(true, true));
    assert!(should_toggle_webview_visibility(false, false));
    assert!(should_toggle_webview_visibility(true, false));
}

struct DummyWindow;

impl WindowPort for DummyWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}
