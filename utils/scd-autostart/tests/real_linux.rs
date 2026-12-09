#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_store::Store;
use scd_autostart::{AutostartConfig, AutostartHandle, ENTRY_NAME, LOGIN_ARG, register};

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_system_autostart_writes_refreshes_and_removes_xdg_desktop_file() {
    let dir = tempfile::tempdir().unwrap();
    let xdg_config = dir.path().join("xdg-config");
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", &xdg_config);
        std::env::remove_var("APPIMAGE");
    }

    let exe = PathBuf::from("/opt/soundcloud/soundcloud-desktop");
    let (_app, handle) = boot_system(dir.path(), exe.clone());
    let desktop_path = xdg_config
        .join("autostart")
        .join(format!("{ENTRY_NAME}.desktop"));

    assert!(!handle.get().enabled);
    assert!(!desktop_path.exists());

    let state = handle.set_enabled(true, "test enable").await.unwrap();
    assert!(state.enabled);
    assert!(desktop_path.is_file());
    let text = std::fs::read_to_string(&desktop_path).unwrap();
    assert!(text.contains(&format!("Exec=\"{}\" {LOGIN_ARG}\n", exe.display())));
    assert!(text.contains("X-GNOME-Autostart-enabled=true\n"));

    let disabled = handle.set_enabled(false, "test disable").await.unwrap();
    assert!(!disabled.enabled);
    assert!(!desktop_path.exists());
}

fn boot_system(dir: &Path, exe: PathBuf) -> (App, AutostartHandle) {
    let runtime = tokio::runtime::Handle::current();
    let store =
        Store::new(dir.join("state"), runtime.clone()).with_throttle(Duration::from_millis(20));
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut autostart = AutostartConfig::system();
    autostart.refresh_on_start = false;
    autostart.exe = Some(exe);
    let mut builder = App::builder(config, runtime, ports);
    let handle = register(&mut builder, &store, autostart).unwrap();
    (builder.build(), handle)
}

struct NoopWindow;

impl Window for NoopWindow {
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

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}
