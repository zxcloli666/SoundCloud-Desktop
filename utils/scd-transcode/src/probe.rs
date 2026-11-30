use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;

use crate::command::bare;

pub async fn duration_ms(ffmpeg: &Path, path: &Path) -> Option<u64> {
    let mut cmd = bare(ffmpeg);
    cmd.args(["-nostdin", "-hide_banner", "-i"])
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let output = cmd.output().await.ok()?;
    parse_duration_ms(&String::from_utf8_lossy(&output.stderr))
}

pub async fn has_mp3_encoder(ffmpeg: &Path) -> bool {
    let mut cmd: Command = bare(ffmpeg);
    cmd.args(["-hide_banner", "-encoders"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    match cmd.output().await {
        Ok(output) => String::from_utf8_lossy(&output.stdout).contains("libmp3lame"),
        Err(_) => false,
    }
}

pub fn parse_duration_ms(stderr: &str) -> Option<u64> {
    let start = stderr.find("Duration:")? + "Duration:".len();
    let token = stderr[start..].trim_start().split(',').next()?.trim();
    if token.starts_with("N/A") {
        return None;
    }
    let mut parts = token.split(':');
    let hours: u64 = parts.next()?.trim().parse().ok()?;
    let minutes: u64 = parts.next()?.trim().parse().ok()?;
    let seconds: f64 = parts.next()?.trim().parse().ok()?;
    let millis = (hours * 3600 + minutes * 60) as f64 * 1000.0 + seconds * 1000.0;
    Some(millis.round() as u64)
}

#[cfg(test)]
mod tests {
    use super::parse_duration_ms;

    #[test]
    fn parses_duration_line() {
        let line = "  Duration: 00:03:25.71, start: 0.000000, bitrate: 256 kb/s";
        assert_eq!(parse_duration_ms(line), Some(205_710));
        assert_eq!(parse_duration_ms("Duration: 01:00:00.00,"), Some(3_600_000));
        assert_eq!(parse_duration_ms("Duration: N/A, bitrate: N/A"), None);
        assert_eq!(parse_duration_ms("no duration here"), None);
    }
}
