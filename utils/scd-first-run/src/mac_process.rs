use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;

use crate::mac_detect::{plist_string_value, strip_psn_args};
use crate::mac_ops::MoveError;
use crate::mac_translocate::{process_alive, sh_quote};

pub fn quit_running_bundle(bundle_id: &str, target_bundle: &Path) {
    let self_pid = std::process::id() as libc::pid_t;
    let ns_id = NSString::from_str(bundle_id);
    let running = NSRunningApplication::runningApplicationsWithBundleIdentifier(&ns_id);
    let mut matched = Vec::new();
    for app in running.iter() {
        let pid = app.processIdentifier();
        if pid > 0 && pid != self_pid {
            let _ = app.terminate();
            matched.push(app);
        }
    }

    let extra_pids = pids_running_inside(target_bundle, self_pid);
    for &pid in &extra_pids {
        unsafe {
            let _ = libc::kill(pid, libc::SIGTERM);
        }
    }

    if matched.is_empty() && extra_pids.is_empty() {
        return;
    }

    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        let all_done = matched.iter().all(|a| a.isTerminated())
            && extra_pids.iter().all(|&pid| !process_alive(pid));
        if all_done {
            return;
        }
        thread::sleep(Duration::from_millis(120));
    }

    for app in &matched {
        if !app.isTerminated() {
            let _ = app.forceTerminate();
        }
    }
    for &pid in &extra_pids {
        if process_alive(pid) {
            unsafe {
                let _ = libc::kill(pid, libc::SIGKILL);
            }
        }
    }
    let force_deadline = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < force_deadline {
        if matched.iter().all(|a| a.isTerminated())
            && extra_pids.iter().all(|&pid| !process_alive(pid))
        {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn pids_running_inside(bundle: &Path, self_pid: libc::pid_t) -> Vec<libc::pid_t> {
    let prefix = bundle.join("Contents").join("MacOS");
    let prefix_str = prefix.to_string_lossy();
    let Ok(out) = Command::new("/bin/ps")
        .args(["-axo", "pid=,comm="])
        .output()
    else {
        return Vec::new();
    };
    let mut pids = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let trimmed = line.trim_start();
        let Some((pid_s, comm)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        let Ok(pid) = pid_s.trim().parse::<libc::pid_t>() else {
            continue;
        };
        if pid > 0 && pid != self_pid && comm.trim().starts_with(prefix_str.as_ref()) {
            pids.push(pid);
        }
    }
    pids
}

pub fn relaunch_moved_bundle(dest: &Path, launch_args: &[String]) -> Result<(), MoveError> {
    let forwarded = strip_psn_args(launch_args);
    let mut cmd = Command::new("/usr/bin/open");
    cmd.arg("-n").arg(dest);
    if !forwarded.is_empty() {
        cmd.arg("--args").args(&forwarded);
    }
    cmd.current_dir("/");
    if let Ok(status) = cmd.status()
        && status.success()
    {
        return Ok(());
    }
    let exe = bundle_executable(dest)
        .ok_or_else(|| MoveError::Failed("cannot resolve moved bundle executable".to_owned()))?;
    Command::new(exe)
        .args(&forwarded)
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| MoveError::Failed(format!("failed to relaunch moved app: {e}")))?;
    Ok(())
}

fn bundle_executable(bundle: &Path) -> Option<PathBuf> {
    let plist_path = bundle.join("Contents").join("Info.plist");
    let plist = fs::read_to_string(plist_path).ok()?;
    let name = plist_string_value(&plist, "CFBundleExecutable")?;
    let exe = bundle.join("Contents").join("MacOS").join(name);
    exe.is_file().then_some(exe)
}

pub fn schedule_dmg_eject(mount_point: &Path, wait_pid: u32) {
    let quoted = sh_quote(mount_point);
    let script = format!(
        "i=0; while kill -0 {wait_pid} 2>/dev/null && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done; /usr/bin/hdiutil detach -quiet {quoted} 2>/dev/null || (sleep 0.4; /usr/bin/hdiutil detach -force -quiet {quoted} 2>/dev/null)"
    );
    let _ = Command::new("/bin/sh")
        .args(["-c", &script])
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}
