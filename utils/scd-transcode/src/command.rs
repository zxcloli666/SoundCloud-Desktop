#[cfg(not(target_os = "android"))]
use std::io::ErrorKind;
use std::path::Path;
use std::process::Stdio;
#[cfg(not(target_os = "android"))]
use std::time::Duration;

use tokio::process::Command;

#[cfg(not(target_os = "android"))]
const BUSY_TRIES: u32 = 10;
#[cfg(not(target_os = "android"))]
const BUSY_PAUSE: Duration = Duration::from_millis(20);

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn bare(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn quiet(ffmpeg: &Path) -> Command {
    let mut cmd = bare(ffmpeg);
    cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error", "-y"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    cmd
}

pub async fn run(mut cmd: Command, what: &str) -> Result<(), String> {
    let output = cmd
        .output()
        .await
        .map_err(|error| format!("{what}: spawn ffmpeg: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let tail: Vec<&str> = stderr.lines().rev().take(3).collect();
    Err(format!(
        "{what}: ffmpeg exit {}: {}",
        output.status,
        tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
    ))
}

#[cfg(not(target_os = "android"))]
pub async fn runs(program: &Path) -> bool {
    for _ in 0..BUSY_TRIES {
        let mut cmd = bare(program);
        cmd.arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        match cmd.status().await {
            Ok(status) => return status.success(),
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                tokio::time::sleep(BUSY_PAUSE).await;
            }
            Err(_) => return false,
        }
    }
    false
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::Duration;

    use super::runs;

    #[tokio::test]
    async fn a_binary_still_open_for_writing_is_retried_until_it_runs() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("ffmpeg");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o755)
            .open(&path)
            .unwrap();
        file.write_all(b"#!/bin/sh\nexit 0\n").unwrap();
        file.flush().unwrap();
        let closing = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            drop(file);
        });
        assert!(runs(&path).await);
        closing.await.unwrap();
    }
}
