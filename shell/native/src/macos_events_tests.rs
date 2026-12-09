use std::sync::Arc;
use std::time::Duration;

use sc_app::{PortError, Window as WindowPort};
use scd_host::{Host, Setup};
use url::Url;

use super::{handle_opened_urls, reopen_should_show};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn opened_sc_url_forwards_to_host_and_requests_window_focus() {
    let dir = tempfile::tempdir().unwrap();
    let host = Host::start(
        Setup::in_dir(dir.path().join("data")),
        Arc::new(DummyWindow),
        None,
    )
    .await
    .unwrap();
    let mut focus = host.focus_requests();

    handle_opened_urls(
        &host,
        vec![Url::parse("sc://auth?code=mac_code&state=mac_state").unwrap()],
    );

    tokio::time::timeout(Duration::from_secs(3), focus.recv())
        .await
        .expect("sc:// URL opened event must trigger window focus")
        .unwrap();
}

#[test]
fn reopen_event_shows_main_window_only_when_no_windows_are_visible() {
    assert!(reopen_should_show(false));
    assert!(!reopen_should_show(true));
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
