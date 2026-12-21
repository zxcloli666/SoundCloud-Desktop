use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use sc_app::{App, Config, NoPicker, PortError, Ports, Window};
use scd_boot::render_mode::{
    DISABLE_GPU_ARG, FLAG_FILE, RENDER_MODE_KEY, RenderModeBoot, RenderModeState, SUPPORTED,
    WEBVIEW2_DEFAULT_ARGS, compose_webview2_args, current_state, load_flag, save_flag_atomic,
};
use scd_boot::{BootState, ShellCommand};
use serde_json::{Value, json};
use tempfile::TempDir;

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

struct NoOpener;

impl sc_app::Opener for NoOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &std::path::Path) -> Result<(), PortError> {
        Ok(())
    }
}

fn test_app(dir: &TempDir, boot: BootState, hits: Arc<AtomicUsize>) -> (App, scd_boot::BootHandle) {
    let config = Config {
        version: "9.1.0".to_owned(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoWindow),
        opener: Arc::new(NoOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
    let handle = scd_boot::register(
        &mut builder,
        boot,
        Some(Arc::new(move || {
            hits.fetch_add(1, Ordering::Relaxed);
        })),
    );
    (builder.build(), handle)
}

#[test]
fn render_mode_file_round_trip_and_corrupt_fallback() {
    let dir = TempDir::new().unwrap();
    assert!(!load_flag(dir.path()));

    fs::write(dir.path().join(FLAG_FILE), b"{not valid json").unwrap();
    assert!(!load_flag(dir.path()));

    save_flag_atomic(dir.path(), true).unwrap();
    let raw = fs::read_to_string(dir.path().join(FLAG_FILE)).unwrap();
    assert_eq!(raw, r#"{"software_rendering":true}"#);
    assert!(load_flag(dir.path()));

    fs::write(dir.path().join(FLAG_FILE), br#"{"softwareRendering":true}"#).unwrap();
    assert!(load_flag(dir.path()));

    let state = current_state(
        dir.path(),
        RenderModeBoot {
            launched_software: false,
            safe_render: false,
        },
    );
    assert_eq!(state.supported, SUPPORTED);
    assert_eq!(state.software_rendering, SUPPORTED);
    assert_eq!(state.restart_required, SUPPORTED);

    save_flag_atomic(dir.path(), false).unwrap();
    let cleared = current_state(
        dir.path(),
        RenderModeBoot {
            launched_software: false,
            safe_render: false,
        },
    );
    assert!(!cleared.software_rendering);
    assert!(!cleared.restart_required);
}

#[tokio::test]
async fn boot_rpc_render_mode_restart_and_dpr() {
    let dir = TempDir::new().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let (app, handle) = test_app(&dir, BootState::default(), Arc::clone(&hits));
    let mut cmds = handle.shell_commands();

    let got: RenderModeState =
        serde_json::from_value(app.dispatch("render_mode.get", Value::Null).await.unwrap())
            .unwrap();
    assert_eq!(got.supported, SUPPORTED);
    assert!(!got.software_rendering);
    assert!(!got.restart_required);

    let set_result = app
        .dispatch("render_mode.set", json!({ "software_rendering": true }))
        .await;
    if SUPPORTED {
        let updated: RenderModeState = serde_json::from_value(set_result.unwrap()).unwrap();
        assert!(updated.software_rendering);
        assert!(updated.restart_required);
        assert_eq!(hits.load(Ordering::Relaxed), 1);
        let snap = app.store().snapshot(&[RENDER_MODE_KEY.to_owned()]);
        let slice_state: RenderModeState =
            serde_json::from_value(snap.slices[0].value.as_ref().clone()).unwrap();
        assert_eq!(slice_state, updated);

        let reverted: RenderModeState = serde_json::from_value(
            app.dispatch("render_mode.set", json!({ "software_rendering": false }))
                .await
                .unwrap(),
        )
        .unwrap();
        assert!(!reverted.software_rendering);
        assert!(!reverted.restart_required);
        assert_eq!(hits.load(Ordering::Relaxed), 1);
    } else {
        let err = set_result.unwrap_err();
        assert_eq!(err.code, "unsupported");
        assert_eq!(hits.load(Ordering::Relaxed), 0);
    }

    app.dispatch("window.report_dpr", json!({ "dpr": 1.5 }))
        .await
        .unwrap();
    assert_eq!(handle.main_dpr(), Some(1.5));
    assert_eq!(cmds.try_recv().unwrap(), ShellCommand::MainDpr(1.5));

    let bad_dpr = app
        .dispatch("window.report_dpr", json!({ "dpr": 0.0 }))
        .await
        .unwrap_err();
    assert_eq!(bad_dpr.code, "bad_args");

    app.dispatch("app.restart", Value::Null).await.unwrap();
    assert_eq!(cmds.try_recv().unwrap(), ShellCommand::Restart);

    app.dispatch("render_mode.restart", Value::Null)
        .await
        .unwrap();
    assert_eq!(cmds.try_recv().unwrap(), ShellCommand::Restart);
}

#[test]
fn webview2_args_composition_rules() {
    assert_eq!(
        compose_webview2_args(None).as_deref(),
        Some(format!("{WEBVIEW2_DEFAULT_ARGS} {DISABLE_GPU_ARG}").as_str())
    );
    assert_eq!(
        compose_webview2_args(Some("   ")).as_deref(),
        Some(format!("{WEBVIEW2_DEFAULT_ARGS} {DISABLE_GPU_ARG}").as_str())
    );
    assert_eq!(
        compose_webview2_args(Some("--lang=ru")).as_deref(),
        Some("--lang=ru --disable-gpu")
    );
    assert_eq!(
        compose_webview2_args(Some("--lang=ru --disable-gpu --other")),
        None
    );
}
