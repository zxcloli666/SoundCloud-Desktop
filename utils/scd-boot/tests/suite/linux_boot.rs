use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_boot::BootState;
use scd_boot::linux::{NV_DISABLE_EXPLICIT_SYNC, WEBKIT_DMABUF_RENDERER_FORCE_SHM};
use scd_boot::render_mode::{
    SAFE_RENDER_ARG, WEBKIT_DISABLE_COMPOSITING_MODE, WEBKIT_DISABLE_DMABUF_RENDERER,
    save_flag_atomic,
};
use scd_boot::webview_data::wipe_before_launch;
use tempfile::TempDir;

const CASE_ENV: &str = "SCD_LINUX_BOOT_CASE";

#[test]
fn boot_state_init_early_and_apply_render_mode_cover_safe_render_wayland_and_software() {
    if let Ok(case) = std::env::var(CASE_ENV) {
        match case.as_str() {
            "safe_render" => child_safe_render(),
            "wayland_display" => child_wayland_display(),
            "xdg_session_wayland" => child_xdg_session_wayland(),
            "software_flag" => child_software_flag(),
            other => panic!("unknown case {other}"),
        }
        return;
    }

    let base_clean = [
        (WEBKIT_DMABUF_RENDERER_FORCE_SHM, None),
        (WEBKIT_DISABLE_DMABUF_RENDERER, None),
        (WEBKIT_DISABLE_COMPOSITING_MODE, None),
        (NV_DISABLE_EXPLICIT_SYNC, None),
        ("WAYLAND_DISPLAY", None),
        ("XDG_SESSION_TYPE", None),
    ];

    run_case("safe_render", &base_clean);

    let mut wayland_display = base_clean.to_vec();
    wayland_display.push(("WAYLAND_DISPLAY", Some("wayland-0")));
    run_case("wayland_display", &wayland_display);

    let mut xdg_wayland = base_clean.to_vec();
    xdg_wayland.push(("XDG_SESSION_TYPE", Some("wayland")));
    run_case("xdg_session_wayland", &xdg_wayland);

    run_case("software_flag", &base_clean);
}

#[test]
fn wipe_before_launch_removes_linux_webkitgtk_entries_and_preserves_siblings() {
    let dir = TempDir::new().unwrap();
    let cache = dir.path().join("cache");
    let local = dir.path().join("local");
    let home = dir.path().join("home");
    fs::create_dir_all(local.join("WebKitCache/sub")).unwrap();
    fs::write(local.join("cookies"), b"cookie").unwrap();
    fs::write(local.join("hsts-storage.sqlite"), b"hsts").unwrap();
    fs::write(local.join("cookies.trash-42"), b"old").unwrap();
    fs::create_dir_all(local.join("state")).unwrap();
    fs::write(local.join("state/settings.json"), b"{}").unwrap();
    fs::create_dir_all(&cache).unwrap();
    fs::create_dir_all(&home).unwrap();

    let handle = wipe_before_launch(&cache, &local, Some(&home), "com.soundcloud.desktop")
        .expect("wipe thread should spawn");
    handle.join().unwrap();

    assert!(!local.join("WebKitCache").exists());
    assert!(!local.join("cookies").exists());
    assert!(!local.join("hsts-storage.sqlite").exists());
    assert!(!local.join("cookies.trash-42").exists());
    assert!(local.join("state/settings.json").is_file());
    assert!(wipe_before_launch(&cache, &local, Some(&home), "com.soundcloud.desktop").is_none());
}

fn run_case(case: &str, envs: &[(&str, Option<&str>)]) {
    let exe = std::env::current_exe().unwrap();
    let mut cmd = Command::new(exe);
    cmd.args([
        "--exact",
        "linux_boot::boot_state_init_early_and_apply_render_mode_cover_safe_render_wayland_and_software",
        "--nocapture",
    ]);
    cmd.env(CASE_ENV, case);
    for (key, value) in envs {
        match value {
            Some(v) => {
                cmd.env(key, v);
            }
            None => {
                cmd.env_remove(key);
            }
        }
    }
    let output = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "case {case} failed:\nstdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn child_safe_render() {
    let dir = TempDir::new().unwrap();
    let mut boot = BootState::init_early(vec!["soundcloud-desktop".into(), SAFE_RENDER_ARG.into()]);
    boot.apply_render_mode(dir.path());
    assert_eq!(std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(), "1");
    assert_eq!(std::env::var(WEBKIT_DISABLE_COMPOSITING_MODE).unwrap(), "1");
    assert!(boot.render_mode.safe_render);
    assert!(!boot.render_mode.launched_software);
    assert!(boot.nofile.is_some());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let _enter = rt.enter();
    let config = Config {
        version: "9.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, rt.handle().clone(), ports);
    let handle = scd_boot::register(&mut builder, boot, None);
    let _app = builder.build();
    let state = handle.render_mode();
    assert!(state.supported);
    assert!(state.safe_render);
    assert!(!state.software_rendering);
}

fn child_wayland_display() {
    let _boot = BootState::init_early(vec!["soundcloud-desktop".into()]);
    assert_eq!(
        std::env::var(WEBKIT_DMABUF_RENDERER_FORCE_SHM).unwrap(),
        "1"
    );
}

fn child_xdg_session_wayland() {
    let _boot = BootState::init_early(vec!["soundcloud-desktop".into()]);
    assert_eq!(
        std::env::var(WEBKIT_DMABUF_RENDERER_FORCE_SHM).unwrap(),
        "1"
    );
}

fn child_software_flag() {
    let dir = TempDir::new().unwrap();
    save_flag_atomic(dir.path(), true).unwrap();
    let mut boot = BootState::init_early(vec!["soundcloud-desktop".into()]);
    boot.apply_render_mode(dir.path());
    assert!(boot.render_mode.launched_software);
    assert!(!boot.render_mode.safe_render);
    assert_eq!(std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(), "1");
    assert_eq!(std::env::var(WEBKIT_DISABLE_COMPOSITING_MODE).unwrap(), "1");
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
