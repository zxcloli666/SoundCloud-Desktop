use scd_boot::linux::{
    FD_CRITICAL_PCT, FD_HIGH_WATER_LOG_MIN, FD_MONITOR_INTERVAL_SECS, FD_WARN_PCT, FdSnapshot,
    NOFILE_SOFT_CAP, classify_fd, compute_nofile_target, format_fd_snapshot, render_env_line,
};
use scd_boot::restart::{filter_args, resolve_program_with};
use scd_boot::zoom::{
    UI_SCALE_DEFAULT, UI_SCALE_MAX, UI_SCALE_MIN, clamp_ui_scale, main_base_zoom, main_zoom,
    popover_zoom,
};

#[test]
fn zoom_math_matches_old_rules() {
    assert_eq!(clamp_ui_scale(50), UI_SCALE_MIN);
    assert_eq!(clamp_ui_scale(100), UI_SCALE_DEFAULT);
    assert_eq!(clamp_ui_scale(104), 100);
    assert_eq!(clamp_ui_scale(105), 110);
    assert_eq!(clamp_ui_scale(200), UI_SCALE_MAX);

    assert!((main_base_zoom(1.5, 1.0) - 1.5).abs() < 1e-9);
    assert!((main_base_zoom(2.0, 2.0) - 1.0).abs() < 1e-9);
    assert!((main_base_zoom(1.25, 1.0) - 1.0).abs() < 1e-9);

    assert!((main_zoom(120, 1.5, 1.0) - 1.8).abs() < 1e-9);
    assert!((main_zoom(100, 2.0, 2.0) - 1.0).abs() < 1e-9);

    let pop = popover_zoom(1.5, 1.0).unwrap();
    assert!((pop - 1.5).abs() < 1e-9);
    assert_eq!(popover_zoom(1.0, 1.0), None);
    assert_eq!(popover_zoom(1.01, 1.0), None);
    assert!(popover_zoom(1.03, 1.0).is_some());
}

#[test]
fn restart_arg_filtering_and_appimage_resolution() {
    let args = vec![
        "/usr/bin/soundcloud-desktop",
        "--autostart",
        "--safe-render",
        "sc://auth?code=123",
        "SC://track/42",
        "--no-custom-css",
        "--flag=value",
    ];
    assert_eq!(filter_args(&args), vec!["--no-custom-css", "--flag=value"]);

    let exe = std::path::PathBuf::from("/real/exe");
    let resolved =
        resolve_program_with(Some("/opt/SoundCloud.AppImage".into()), Ok(exe.clone())).unwrap();
    if cfg!(target_os = "linux") {
        assert_eq!(
            resolved,
            std::path::PathBuf::from("/opt/SoundCloud.AppImage")
        );
    } else {
        assert_eq!(resolved, exe);
    }
}

#[test]
fn linux_fd_classification_nofile_cap_and_gpu_line() {
    assert_eq!(FD_MONITOR_INTERVAL_SECS, 15);
    assert_eq!(FD_HIGH_WATER_LOG_MIN, 256);
    assert_eq!(FD_WARN_PCT, 70);
    assert_eq!(FD_CRITICAL_PCT, 85);
    assert_eq!(NOFILE_SOFT_CAP, 65_536);

    assert_eq!(compute_nofile_target(1024, 1_073_741_816), Some(65_536));
    assert_eq!(compute_nofile_target(1024, 4096), Some(4096));
    assert_eq!(compute_nofile_target(100_000, 1_073_741_816), None);
    assert_eq!(compute_nofile_target(65_536, 65_536), None);

    let mut snap = FdSnapshot {
        open: 5,
        soft_limit: 100,
        hard_limit: 1000,
        ..FdSnapshot::default()
    };
    classify_fd("socket:[1234]", &mut snap);
    classify_fd("pipe:[5678]", &mut snap);
    classify_fd("anon_inode:[eventfd]", &mut snap);
    classify_fd("/tmp/file.txt", &mut snap);
    classify_fd("memfd:foo", &mut snap);
    assert_eq!(snap.sockets, 1);
    assert_eq!(snap.pipes, 1);
    assert_eq!(snap.anon_inodes, 1);
    assert_eq!(snap.files, 1);
    assert_eq!(snap.other, 1);
    let formatted = format_fd_snapshot(&snap);
    assert!(formatted.contains("[FD] open=5/100 (hard=1000) 5%"));
    assert!(formatted.contains("sockets=1 pipes=1 anon_inode=1 files=1 other=1"));

    let line = render_env_line();
    assert!(line.starts_with("[GPU] "));
    assert!(line.contains("XDG_SESSION_TYPE="));
    assert!(line.contains("__NV_DISABLE_EXPLICIT_SYNC="));
}

#[cfg(target_os = "linux")]
#[test]
fn linux_real_fd_snapshot_and_nofile_raise() {
    use std::fs::File;
    use std::net::TcpListener;
    use tempfile::TempDir;

    let before_res = scd_boot::linux::raise_nofile_limit().unwrap();
    assert!(!matches!(before_res, scd_boot::NofileResult::FailedGet));
    let before = scd_boot::linux::read_fd_snapshot().unwrap();
    assert!(before.open > 0);
    assert!(before.soft_limit <= before.hard_limit);

    let dir = TempDir::new().unwrap();
    let _file = File::create(dir.path().join("probe.tmp")).unwrap();
    let _listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();

    let after = scd_boot::linux::read_fd_snapshot().unwrap();
    assert!(after.open >= before.open + 2);
    assert!(after.files > before.files);
    assert!(after.sockets > before.sockets);
}
