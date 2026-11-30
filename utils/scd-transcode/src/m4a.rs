use std::path::Path;

use tokio::io::AsyncReadExt;

use crate::command::{quiet, run};
use crate::temp::sibling;

const AAC_BITRATE: &str = "256k";

pub fn is_mp4_container(head: &[u8]) -> bool {
    head.len() >= 8 && &head[4..8] == b"ftyp"
}

pub async fn is_mp4_file(path: &Path) -> bool {
    let Ok(mut file) = tokio::fs::File::open(path).await else {
        return false;
    };
    let mut head = [0u8; 16];
    match file.read(&mut head).await {
        Ok(read) => is_mp4_container(&head[..read]),
        Err(_) => false,
    }
}

pub async fn to_m4a(ffmpeg: &Path, input: &Path, dest: &Path) -> Result<(), String> {
    let tmp = sibling(dest, "m4a");
    let copied = is_mp4_file(input).await && remux(ffmpeg, input, &tmp).await;
    if !copied && let Err(error) = encode(ffmpeg, input, &tmp).await {
        tokio::fs::remove_file(&tmp).await.ok();
        return Err(error);
    }
    match tokio::fs::rename(&tmp, dest).await {
        Ok(()) => Ok(()),
        Err(error) => {
            tokio::fs::remove_file(&tmp).await.ok();
            Err(format!("commit transcode: {error}"))
        }
    }
}

async fn remux(ffmpeg: &Path, input: &Path, tmp: &Path) -> bool {
    let mut cmd = quiet(ffmpeg);
    cmd.arg("-i")
        .arg(input)
        .args(["-vn", "-c:a", "copy", "-movflags", "+faststart"])
        .arg(tmp);
    match run(cmd, "remux").await {
        Ok(()) => true,
        Err(error) => {
            tokio::fs::remove_file(tmp).await.ok();
            tracing::warn!("copy failed, re-encoding: {error}");
            false
        }
    }
}

async fn encode(ffmpeg: &Path, input: &Path, tmp: &Path) -> Result<(), String> {
    let mut cmd = quiet(ffmpeg);
    cmd.arg("-i")
        .arg(input)
        .args(["-vn", "-c:a", "aac", "-b:a", AAC_BITRATE])
        .args(["-movflags", "+faststart"])
        .arg(tmp);
    run(cmd, "encode").await
}

#[cfg(test)]
mod tests {
    use super::is_mp4_container;

    #[test]
    fn detects_mp4_container() {
        assert!(is_mp4_container(b"\x00\x00\x00\x20ftypM4A "));
        assert!(!is_mp4_container(b"ID3\x04\x00\x00\x00\x00"));
        assert!(!is_mp4_container(b"OggS\x00\x02\x00\x00"));
        assert!(!is_mp4_container(b"\xff\xf1\x50\x80"));
    }
}
