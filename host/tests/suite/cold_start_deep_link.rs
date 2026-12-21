use crate::common;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use serde_json::{Value, json};

struct NoWindow;
impl Window for NoWindow {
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

fn build_setup(
    dir: &std::path::Path,
    api_base: &str,
    status_base: &str,
    launch_args: Vec<String>,
) -> Setup {
    let mut setup = Setup::in_dir(dir);
    setup.opener = setup.opener.with_runner(Arc::new(|_| Ok(())));
    setup.api = endpoints(api_base, api_base, status_base);
    setup.bases = common::bases(api_base);
    setup.images_upstream = status_base.to_owned();
    setup.news.raw_base = status_base.to_owned();
    setup.silent = true;
    setup.instance.single_instance = false;
    setup.instance.launch_args = launch_args;
    setup
}

async fn wait_for(what: &str, mut check: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("timed out waiting for {what}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cold_start_sc_auth_deep_link_drains_on_phone_resume_to_callback_endpoint() {
    let dir = tempfile::tempdir().unwrap();
    common::legacy_files(dir.path());

    let callbacks: Arc<Mutex<Vec<(String, String, Value)>>> = Arc::default();
    let seen = callbacks.clone();
    let api = Server::start(move |hit: &Hit| match hit.path.split('?').next() {
        Some("/auth/mobile/link") if hit.method == "POST" => Reply::json(
            200,
            &json!({
                "id": "flow-42",
                "url": "https://soundcloud.com/link/flow-42",
                "account": { "username": "fixture", "avatarUrl": null }
            })
            .to_string(),
        ),
        Some("/auth/mobile/link/callback") => {
            let body: Value = serde_json::from_str(&hit.body).unwrap_or(Value::Null);
            seen.lock()
                .unwrap()
                .push((hit.method.clone(), hit.path.clone(), body));
            Reply::json(200, r#"{"ok":true}"#)
        }
        Some("/auth/mobile/link/status") => {
            let done = !seen.lock().unwrap().is_empty();
            let status = if done { "completed" } else { "pending" };
            Reply::json(200, &json!({ "status": status }).to_string())
        }
        _ => common::answer(hit),
    })
    .await;
    let status = Server::closed().await;

    let first_setup = build_setup(dir.path(), &api.base, &status, Vec::new());
    let first = Host::start(first_setup, Arc::new(NoWindow), None)
        .await
        .unwrap();
    let first_app = first.app().clone();
    wait_for("first host logged in", || {
        first_app
            .store()
            .get("auth.session")
            .is_some_and(|s| s.value["logged_in"] == true)
    })
    .await;
    first_app
        .dispatch("link.phone_start", Value::Null)
        .await
        .unwrap();
    wait_for("phone link waiting and persisted", || {
        first_app
            .store()
            .get(sc_link::PHONE_KEY)
            .is_some_and(|s| s.value["phase"] == "waiting")
            && dir.path().join("state").join("phone_link.json").is_file()
    })
    .await;
    drop(first_app);
    drop(first);

    let second_setup = build_setup(
        dir.path(),
        &api.base,
        &status,
        vec![
            "soundcloud-desktop".to_owned(),
            "sc://auth?code=cold-code-7&state=cold-state-9".to_owned(),
        ],
    );
    let second = Host::start(second_setup, Arc::new(NoWindow), None)
        .await
        .unwrap();
    wait_for("cold-start sc://auth drained to callback", || {
        !callbacks.lock().unwrap().is_empty()
    })
    .await;

    let calls = callbacks.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "POST");
    assert_eq!(calls[0].1, "/auth/mobile/link/callback");
    assert_eq!(
        calls[0].2,
        json!({
            "id": "flow-42",
            "code": "cold-code-7",
            "state": "cold-state-9"
        })
    );

    drop(second);
    drop(api);
}
