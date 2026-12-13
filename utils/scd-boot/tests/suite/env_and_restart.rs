use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use scd_autostart::USER_RESTART_ENV;
use scd_boot::SavedEnv;
use scd_boot::linux::{
    NV_DISABLE_EXPLICIT_SYNC, WEBKIT_DMABUF_RENDERER_FORCE_SHM, apply_gpu_workarounds_with,
};
use scd_boot::render_mode::{
    DISABLE_GPU_ARG, SAFE_RENDER_ARG, WEBKIT_DISABLE_COMPOSITING_MODE,
    WEBKIT_DISABLE_DMABUF_RENDERER, WEBVIEW2_ARGS_ENV, WEBVIEW2_DEFAULT_ARGS,
    apply_linux_software_env, apply_windows_software_env,
};
use scd_boot::restart::{RestartPlan, filter_args, spawn_relaunch};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

const OUT_ENV: &str = "SCD_BOOT_TEST_OUT";
const DEADLINE: Duration = Duration::from_secs(30);

fn run_helper(name: &str, envs: &[(&str, Option<&str>)]) {
    let exe = std::env::current_exe().unwrap();
    let mut cmd = Command::new(exe);
    cmd.arg("--exact")
        .arg(format!("env_and_restart::{name}"))
        .arg("--ignored")
        .arg("--nocapture");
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
        "helper {name} failed:\nstdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn windows_env_composition_and_restore_in_subprocess() {
    run_helper("helper_windows_env_empty", &[(WEBVIEW2_ARGS_ENV, None)]);
    run_helper(
        "helper_windows_env_existing",
        &[(WEBVIEW2_ARGS_ENV, Some("--lang=ru"))],
    );
    run_helper(
        "helper_windows_env_already_has_disable_gpu",
        &[(WEBVIEW2_ARGS_ENV, Some("--lang=ru --disable-gpu"))],
    );
}

#[test]
#[ignore]
fn helper_windows_env_empty() {
    let mut saved = SavedEnv::new();
    apply_windows_software_env(&mut saved);
    assert_eq!(
        std::env::var(WEBVIEW2_ARGS_ENV).unwrap(),
        format!("{WEBVIEW2_DEFAULT_ARGS} {DISABLE_GPU_ARG}")
    );
    saved.restore_all();
    assert!(std::env::var_os(WEBVIEW2_ARGS_ENV).is_none());
}

#[test]
#[ignore]
fn helper_windows_env_existing() {
    let mut saved = SavedEnv::new();
    apply_windows_software_env(&mut saved);
    assert_eq!(
        std::env::var(WEBVIEW2_ARGS_ENV).unwrap(),
        "--lang=ru --disable-gpu"
    );
    saved.restore_all();
    assert_eq!(std::env::var(WEBVIEW2_ARGS_ENV).unwrap(), "--lang=ru");
}

#[test]
#[ignore]
fn helper_windows_env_already_has_disable_gpu() {
    let mut saved = SavedEnv::new();
    apply_windows_software_env(&mut saved);
    assert_eq!(
        std::env::var(WEBVIEW2_ARGS_ENV).unwrap(),
        "--lang=ru --disable-gpu"
    );
    assert!(saved.entries().is_empty());
}

#[test]
fn linux_gpu_and_render_mode_combined_restore_in_subprocess() {
    run_helper(
        "helper_linux_combined_env",
        &[
            (WEBKIT_DMABUF_RENDERER_FORCE_SHM, None),
            (WEBKIT_DISABLE_DMABUF_RENDERER, None),
            (WEBKIT_DISABLE_COMPOSITING_MODE, None),
            (NV_DISABLE_EXPLICIT_SYNC, None),
        ],
    );
    run_helper(
        "helper_linux_safe_render_env",
        &[
            (WEBKIT_DMABUF_RENDERER_FORCE_SHM, None),
            (WEBKIT_DISABLE_DMABUF_RENDERER, Some("user-orig")),
            (WEBKIT_DISABLE_COMPOSITING_MODE, None),
            (NV_DISABLE_EXPLICIT_SYNC, None),
        ],
    );
}

#[test]
#[ignore]
fn helper_linux_combined_env() {
    let mut saved = SavedEnv::new();
    apply_gpu_workarounds_with(false, true, true, &mut saved);
    assert_eq!(
        std::env::var(WEBKIT_DMABUF_RENDERER_FORCE_SHM).unwrap(),
        "1"
    );
    assert_eq!(std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(), "0");
    assert_eq!(std::env::var(NV_DISABLE_EXPLICIT_SYNC).unwrap(), "1");

    apply_linux_software_env(&mut saved);
    assert_eq!(std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(), "1");
    assert_eq!(std::env::var(WEBKIT_DISABLE_COMPOSITING_MODE).unwrap(), "1");

    saved.restore_all();
    assert!(std::env::var_os(WEBKIT_DMABUF_RENDERER_FORCE_SHM).is_none());
    assert!(std::env::var_os(WEBKIT_DISABLE_DMABUF_RENDERER).is_none());
    assert!(std::env::var_os(WEBKIT_DISABLE_COMPOSITING_MODE).is_none());
    assert!(std::env::var_os(NV_DISABLE_EXPLICIT_SYNC).is_none());
}

#[test]
#[ignore]
fn helper_linux_safe_render_env() {
    let mut saved = SavedEnv::new();
    apply_gpu_workarounds_with(true, true, true, &mut saved);
    assert_eq!(std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(), "1");
    assert_eq!(std::env::var(WEBKIT_DISABLE_COMPOSITING_MODE).unwrap(), "1");
    assert!(std::env::var_os(WEBKIT_DMABUF_RENDERER_FORCE_SHM).is_none());
    assert!(std::env::var_os(NV_DISABLE_EXPLICIT_SYNC).is_none());

    saved.restore_all();
    assert_eq!(
        std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(),
        "user-orig"
    );
    assert!(std::env::var_os(WEBKIT_DISABLE_COMPOSITING_MODE).is_none());
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct RelaunchReport {
    user_restart: Option<String>,
    dmabuf: Option<String>,
    compositing: Option<String>,
    args: Vec<String>,
}

#[test]
fn spawn_relaunch_restores_saved_env_sets_user_restart_and_filters_args() {
    let dir = TempDir::new().unwrap();
    let out_path = dir.path().join("relaunch.json");
    run_helper(
        "helper_relaunch_parent",
        &[
            (OUT_ENV, Some(out_path.to_str().unwrap())),
            (WEBKIT_DISABLE_DMABUF_RENDERER, Some("orig-dmabuf")),
            (WEBKIT_DISABLE_COMPOSITING_MODE, None),
            (USER_RESTART_ENV, None),
        ],
    );

    wait_for_file(&out_path);
    let raw = fs::read_to_string(&out_path).unwrap();
    let report: RelaunchReport = serde_json::from_str(&raw).unwrap();
    assert_eq!(report.user_restart.as_deref(), Some("1"));
    assert_eq!(report.dmabuf.as_deref(), Some("orig-dmabuf"));
    assert_eq!(report.compositing, None);
    assert!(!report.args.iter().any(|arg| arg == "--autostart"));
    assert!(!report.args.iter().any(|arg| arg == SAFE_RENDER_ARG));
    assert!(!report.args.iter().any(|arg| arg.starts_with("sc://")));
}

#[test]
#[ignore]
fn helper_relaunch_parent() {
    let mut saved = SavedEnv::new();
    apply_linux_software_env(&mut saved);
    assert_eq!(std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).unwrap(), "1");
    assert_eq!(std::env::var(WEBKIT_DISABLE_COMPOSITING_MODE).unwrap(), "1");

    let raw_args = [
        "app",
        "--autostart",
        SAFE_RENDER_ARG,
        "sc://track/1",
        "--exact",
        "env_and_restart::helper_relaunch_child",
        "--ignored",
    ];
    let plan = RestartPlan {
        program: std::env::current_exe().unwrap(),
        args: filter_args(&raw_args),
    };
    spawn_relaunch(&plan, &saved).unwrap();
}

#[test]
#[ignore]
fn helper_relaunch_child() {
    let out = std::env::var(OUT_ENV).unwrap();
    let report = RelaunchReport {
        user_restart: std::env::var(USER_RESTART_ENV).ok(),
        dmabuf: std::env::var(WEBKIT_DISABLE_DMABUF_RENDERER).ok(),
        compositing: std::env::var(WEBKIT_DISABLE_COMPOSITING_MODE).ok(),
        args: std::env::args().skip(1).collect(),
    };
    let tmp = format!("{out}.tmp");
    fs::write(&tmp, serde_json::to_vec(&report).unwrap()).unwrap();
    fs::rename(&tmp, &out).unwrap();
}

fn wait_for_file(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(
            start.elapsed() < DEADLINE,
            "timed out waiting for {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
