use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;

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

pub async fn runs(program: &Path) -> bool {
    let mut cmd = bare(program);
    cmd.arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    matches!(cmd.status().await, Ok(status) if status.success())
}
