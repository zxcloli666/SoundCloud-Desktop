pub mod dmg_bg;
pub mod linux_appimage;
pub mod linux_deb;
pub mod linux_desktop;
pub mod linux_rpm;
pub mod macos;
pub mod macos_dmg;
pub mod manifest;
pub mod metainfo;
pub mod sign;
pub mod webview2;
pub mod windows_msi;
pub mod windows_setup;

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use sha2::{Digest, Sha256};

pub const APP_NAME: &str = "soundcloud-desktop";
pub const DISPLAY_NAME: &str = "SoundCloud Desktop";
pub const MAC_APP_BUNDLE_NAME: &str = "SoundCloud Desktop.app";
pub const BUNDLE_ID: &str = "com.soundcloud.desktop";
pub const FLATPAK_APP_ID: &str = "io.github.zxcloli666.SoundcloudDesktop";
pub const MANUFACTURER: &str = "soundcloud";
pub const MAINTAINER: &str = "zxcloli666";
pub const HOMEPAGE: &str = "https://getsoundcloud.app";
pub const LICENSE: &str = "MIT";
pub const SUMMARY: &str = "Fast native desktop client for SoundCloud";
pub const DESCRIPTION: &str = "SoundCloud Desktop is a native music player for SoundCloud with synchronized library browsing, custom themes, audio controls, and desktop integrations.";
pub const GITHUB_REPO: &str = "zxcloli666/SoundCloud-Desktop";
pub const MIRROR_BASE: &str = "https://images.scnative.dev";

pub fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(manifest_dir)
}

pub fn icons_dir() -> PathBuf {
    repo_root().join("assets").join("icons")
}

pub fn run_command(cmd: &mut Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("failed to launch {label}: {e}"))?;
    if !status.success() {
        return Err(format!("{label} exited with {status}"));
    }
    Ok(())
}

pub fn run_command_output(cmd: &mut Command, label: &str) -> Result<String, String> {
    let output = cmd
        .output()
        .map_err(|e| format!("failed to launch {label}: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "{label} exited with {}: {} {}",
            output.status,
            stdout.trim(),
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn download_bytes(url: &str) -> Result<Vec<u8>, String> {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(Some(Duration::from_secs(300)))
        .build();
    let agent: ureq::Agent = config.into();
    let mut last_err = String::new();
    for attempt in 1..=3 {
        match agent.get(url).call() {
            Ok(resp) => {
                let mut buf = Vec::new();
                resp.into_body()
                    .into_reader()
                    .read_to_end(&mut buf)
                    .map_err(|e| format!("read {url}: {e}"))?;
                return Ok(buf);
            }
            Err(err) => {
                last_err = err.to_string();
                if attempt < 3 {
                    std::thread::sleep(Duration::from_secs(attempt * 2));
                }
            }
        }
    }
    Err(format!("download {url} failed: {last_err}"))
}

pub fn download_cached(
    cache_dir: &Path,
    file_name: &str,
    url: &str,
    expected_sha256: Option<&str>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(cache_dir).map_err(|e| format!("mkdir {}: {e}", cache_dir.display()))?;
    let dest = cache_dir.join(file_name);
    if dest.is_file() {
        if let Some(want) = expected_sha256 {
            let actual = sha256_file(&dest)?;
            if actual.eq_ignore_ascii_case(want) {
                return Ok(dest);
            }
            let _ = fs::remove_file(&dest);
        } else {
            return Ok(dest);
        }
    }
    let bytes = download_bytes(url)?;
    if let Some(want) = expected_sha256 {
        let actual = sha256_bytes(&bytes);
        if !actual.eq_ignore_ascii_case(want) {
            return Err(format!(
                "sha256 mismatch for {url}: expected {want}, got {actual}"
            ));
        }
    }
    let tmp = cache_dir.join(format!("{file_name}.tmp.{}", std::process::id()));
    fs::write(&tmp, &bytes).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &dest).map_err(|e| format!("rename {}: {e}", dest.display()))?;
    Ok(dest)
}

pub fn sha256_bytes(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    Ok(out)
}

pub fn tools_cache_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("SCD_PACKAGE_CACHE")
        && !dir.trim().is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Ok(target) = std::env::var("CARGO_TARGET_DIR")
        && !target.trim().is_empty()
    {
        return PathBuf::from(target).join("scd-package-cache");
    }
    repo_root().join("target").join("scd-package-cache")
}

pub fn copy_file_mode(src: &Path, dst: &Path, executable: bool) -> io::Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(src, dst)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if executable { 0o755 } else { 0o644 };
        fs::set_permissions(dst, fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

pub fn strip_v_prefix(version: &str) -> &str {
    version.trim().trim_start_matches('v')
}

pub fn utc_parts_now() -> (i64, u32, u32, u64, u64, u64) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32, hour, min, sec)
}

pub fn utc_date_ymd() -> String {
    let (year, month, day, ..) = utc_parts_now();
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn rfc3339_now() -> String {
    let (year, month, day, hour, min, sec) = utc_parts_now();
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}.000Z")
}
