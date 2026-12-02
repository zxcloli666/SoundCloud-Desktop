use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::env::SavedEnv;
use crate::render_mode::{WEBKIT_DISABLE_COMPOSITING_MODE, WEBKIT_DISABLE_DMABUF_RENDERER};

pub const NOFILE_SOFT_CAP: u64 = 65_536;
pub const FD_MONITOR_INTERVAL_SECS: u64 = 15;
pub const FD_HIGH_WATER_LOG_MIN: usize = 256;
pub const FD_WARN_PCT: u64 = 70;
pub const FD_CRITICAL_PCT: u64 = 85;

pub const WEBKIT_DMABUF_RENDERER_FORCE_SHM: &str = "WEBKIT_DMABUF_RENDERER_FORCE_SHM";
pub const NV_DISABLE_EXPLICIT_SYNC: &str = "__NV_DISABLE_EXPLICIT_SYNC";

pub const RENDER_ENV_KEYS: [&str; 7] = [
    "XDG_SESSION_TYPE",
    "WAYLAND_DISPLAY",
    "GDK_BACKEND",
    WEBKIT_DMABUF_RENDERER_FORCE_SHM,
    WEBKIT_DISABLE_DMABUF_RENDERER,
    WEBKIT_DISABLE_COMPOSITING_MODE,
    NV_DISABLE_EXPLICIT_SYNC,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NofileResult {
    Unchanged { soft: u64, hard: u64 },
    Raised { from: u64, to: u64, hard: u64 },
    FailedGet,
    FailedSet { from: u64, to: u64, hard: u64 },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FdSnapshot {
    pub open: usize,
    pub soft_limit: u64,
    pub hard_limit: u64,
    pub sockets: usize,
    pub pipes: usize,
    pub anon_inodes: usize,
    pub files: usize,
    pub other: usize,
}

pub fn compute_nofile_target(soft: u64, hard: u64) -> Option<u64> {
    let target = hard.min(NOFILE_SOFT_CAP);
    (soft < target).then_some(target)
}

pub fn apply_gpu_workarounds_with(
    safe_render: bool,
    is_wayland: bool,
    has_nvidia: bool,
    saved: &mut SavedEnv,
) {
    if safe_render {
        saved.apply_force(WEBKIT_DISABLE_DMABUF_RENDERER, "1");
        saved.apply_force(WEBKIT_DISABLE_COMPOSITING_MODE, "1");
        return;
    }
    if is_wayland || has_nvidia {
        saved.apply_if_unset(WEBKIT_DMABUF_RENDERER_FORCE_SHM, "1");
    }
    if is_wayland && has_nvidia {
        saved.apply_if_unset(WEBKIT_DISABLE_DMABUF_RENDERER, "0");
        saved.apply_if_unset(NV_DISABLE_EXPLICIT_SYNC, "1");
    }
}

#[cfg(target_os = "linux")]
pub fn apply_gpu_workarounds<S: AsRef<str>>(args: &[S], saved: &mut SavedEnv) {
    let safe_render = crate::render_mode::has_safe_render_arg(args);
    let is_wayland = std::env::var("WAYLAND_DISPLAY").is_ok()
        || std::env::var("XDG_SESSION_TYPE")
            .map(|value| value == "wayland")
            .unwrap_or(false);
    let has_nvidia = std::path::Path::new("/proc/driver/nvidia/version").exists()
        || std::fs::read_to_string("/proc/modules")
            .map(|modules| modules.contains("nvidia"))
            .unwrap_or(false);
    apply_gpu_workarounds_with(safe_render, is_wayland, has_nvidia, saved);
}

#[cfg(not(target_os = "linux"))]
pub fn apply_gpu_workarounds<S: AsRef<str>>(_args: &[S], _saved: &mut SavedEnv) {}

#[cfg(target_os = "linux")]
pub fn raise_nofile_limit() -> Option<NofileResult> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    unsafe {
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) != 0 {
            return Some(NofileResult::FailedGet);
        }
    }
    let soft = limit.rlim_cur;
    let hard = limit.rlim_max;
    let Some(target) = compute_nofile_target(soft, hard) else {
        return Some(NofileResult::Unchanged { soft, hard });
    };
    let next = libc::rlimit {
        rlim_cur: target as libc::rlim_t,
        rlim_max: limit.rlim_max,
    };
    let rc = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &next) };
    if rc == 0 {
        Some(NofileResult::Raised {
            from: soft,
            to: target,
            hard,
        })
    } else {
        Some(NofileResult::FailedSet {
            from: soft,
            to: target,
            hard,
        })
    }
}

#[cfg(not(target_os = "linux"))]
pub fn raise_nofile_limit() -> Option<NofileResult> {
    None
}

pub fn log_nofile_result(result: Option<NofileResult>) {
    match result {
        Some(NofileResult::Raised { from, to, hard }) => {
            tracing::info!("[FD] Raised RLIMIT_NOFILE soft limit: {from} -> {to} (hard={hard})");
        }
        Some(NofileResult::Unchanged { soft, hard }) => {
            tracing::info!("[FD] RLIMIT_NOFILE soft limit kept: {soft} (hard={hard})");
        }
        Some(NofileResult::FailedGet) => {
            tracing::warn!("[FD] getrlimit(RLIMIT_NOFILE) failed");
        }
        Some(NofileResult::FailedSet { from, to, hard }) => {
            tracing::warn!(
                "[FD] Failed to raise RLIMIT_NOFILE soft limit: {from} -> {to} (hard={hard})"
            );
        }
        None => {}
    }
}

pub fn render_env_line() -> String {
    let env = RENDER_ENV_KEYS
        .iter()
        .map(|key| format!("{key}={}", std::env::var(key).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join(" ");
    format!("[GPU] {env}")
}

#[cfg(target_os = "linux")]
pub fn log_render_env() {
    tracing::info!("{}", render_env_line());
}

#[cfg(not(target_os = "linux"))]
pub fn log_render_env() {}

pub fn classify_fd(target: &str, snapshot: &mut FdSnapshot) {
    if target.starts_with("socket:") {
        snapshot.sockets += 1;
    } else if target.starts_with("pipe:") {
        snapshot.pipes += 1;
    } else if target.starts_with("anon_inode:") {
        snapshot.anon_inodes += 1;
    } else if target.starts_with('/') {
        snapshot.files += 1;
    } else {
        snapshot.other += 1;
    }
}

pub fn format_fd_snapshot(snapshot: &FdSnapshot) -> String {
    let pct = (snapshot.open as u64)
        .saturating_mul(100)
        .checked_div(snapshot.soft_limit)
        .unwrap_or(0);
    format!(
        "[FD] open={}/{} (hard={}) {}% sockets={} pipes={} anon_inode={} files={} other={}",
        snapshot.open,
        snapshot.soft_limit,
        snapshot.hard_limit,
        pct,
        snapshot.sockets,
        snapshot.pipes,
        snapshot.anon_inodes,
        snapshot.files,
        snapshot.other
    )
}

#[cfg(target_os = "linux")]
pub fn read_fd_snapshot() -> Result<FdSnapshot, String> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    unsafe {
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) != 0 {
            return Err("getrlimit(RLIMIT_NOFILE) failed".to_owned());
        }
    }
    let mut snapshot = FdSnapshot {
        soft_limit: limit.rlim_cur,
        hard_limit: limit.rlim_max,
        ..FdSnapshot::default()
    };
    let entries = std::fs::read_dir("/proc/self/fd")
        .map_err(|error| format!("read_dir(/proc/self/fd): {error}"))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("fd entry read failed: {error}"))?;
        snapshot.open += 1;
        let target = std::fs::read_link(entry.path())
            .ok()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        classify_fd(&target, &mut snapshot);
    }
    Ok(snapshot)
}

#[cfg(target_os = "linux")]
pub fn start_fd_monitor(runtime: &Handle) -> Option<AbortHandle> {
    let blocking = runtime.clone();
    let task = runtime.spawn(async move {
        let mut high_water = 0usize;
        let mut last_warn_bucket = 0u64;
        let mut last_critical_bucket = 0u64;
        let interval = std::time::Duration::from_secs(FD_MONITOR_INTERVAL_SECS);
        loop {
            let snapshot = match blocking.spawn_blocking(read_fd_snapshot).await {
                Ok(Ok(snapshot)) => snapshot,
                Ok(Err(error)) => {
                    tracing::warn!("[FD] Snapshot failed: {error}");
                    tokio::time::sleep(interval).await;
                    continue;
                }
                Err(error) => {
                    tracing::warn!("[FD] Snapshot task failed: {error}");
                    tokio::time::sleep(interval).await;
                    continue;
                }
            };
            let usage_pct = (snapshot.open as u64)
                .saturating_mul(100)
                .checked_div(snapshot.soft_limit)
                .unwrap_or(0);
            if high_water == 0 {
                high_water = snapshot.open;
                tracing::info!("[FD] Monitor started {}", format_fd_snapshot(&snapshot));
            } else if snapshot.open > high_water {
                high_water = snapshot.open;
                if snapshot.open >= FD_HIGH_WATER_LOG_MIN {
                    tracing::info!("[FD] New high-water mark {}", format_fd_snapshot(&snapshot));
                }
            }
            if usage_pct >= FD_CRITICAL_PCT {
                let bucket = usage_pct / 2;
                if bucket > last_critical_bucket {
                    last_critical_bucket = bucket;
                    tracing::error!(
                        "[FD] Critical descriptor pressure {}",
                        format_fd_snapshot(&snapshot)
                    );
                }
            } else if usage_pct >= FD_WARN_PCT {
                let bucket = usage_pct / 5;
                if bucket > last_warn_bucket {
                    last_warn_bucket = bucket;
                    tracing::warn!(
                        "[FD] High descriptor pressure {}",
                        format_fd_snapshot(&snapshot)
                    );
                }
            }
            tokio::time::sleep(interval).await;
        }
    });
    Some(task.abort_handle())
}

#[cfg(not(target_os = "linux"))]
pub fn start_fd_monitor(_runtime: &Handle) -> Option<AbortHandle> {
    None
}
