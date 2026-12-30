use std::path::Path;
use std::sync::Arc;

use sc_cache::{ExportFormat, ExportJob, ExportTags, Transcoder, TranscoderState};
use tempfile::TempDir;

use crate::FfmpegTranscoder;
use crate::fake;

async fn ready(dir: &Path) -> Arc<FfmpegTranscoder> {
    let install = dir.join("ffmpeg-dir");
    std::fs::create_dir_all(&install).unwrap();
    fake::install(&install);
    let transcoder = Arc::new(FfmpegTranscoder::new(install));
    transcoder.acquire().await;
    transcoder
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn state_is_preparing_until_acquired() {
    let dir = TempDir::new().unwrap();
    let transcoder = FfmpegTranscoder::new(dir.path().join("none"));
    assert_eq!(*transcoder.state().borrow(), TranscoderState::Preparing);
    assert!(transcoder.to_m4a("a".into(), "b".into()).await.is_err());
    assert_eq!(transcoder.probe_duration_ms("a".into()).await, None);
    assert!(!transcoder.mp3_supported().await);
}

#[tokio::test]
async fn bundled_binary_becomes_ready() {
    let dir = TempDir::new().unwrap();
    let transcoder = ready(dir.path()).await;
    assert_eq!(*transcoder.state().borrow(), TranscoderState::Ready);
    assert!(transcoder.mp3_supported().await);
    let audio = dir.path().join("a.mp3");
    std::fs::write(&audio, b"ID3").unwrap();
    assert_eq!(transcoder.probe_duration_ms(audio).await, Some(60_500));
}

#[tokio::test]
async fn to_m4a_commits_and_leaves_no_part() {
    let dir = TempDir::new().unwrap();
    let transcoder = ready(dir.path()).await;
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    let input = dir.path().join("in.mp3");
    std::fs::write(&input, b"ID3 payload").unwrap();
    let dest = out.join("track.m4a");
    transcoder.to_m4a(input, dest.clone()).await.unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), b"ID3 payload");
    assert_eq!(names(&out), vec!["track.m4a"]);
}

#[tokio::test]
async fn failed_transcode_cleans_up() {
    let dir = TempDir::new().unwrap();
    let transcoder = ready(dir.path()).await;
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    let input = dir.path().join("bad.mp3");
    std::fs::write(&input, b"x").unwrap();
    let error = transcoder
        .to_m4a(input, out.join("track.m4a"))
        .await
        .unwrap_err();
    assert!(error.contains("boom"));
    assert!(names(&out).is_empty());
}

#[tokio::test]
async fn export_writes_dest_and_removes_cover_temp() {
    let dir = TempDir::new().unwrap();
    let transcoder = ready(dir.path()).await;
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    let audio = dir.path().join("a.m4a");
    std::fs::write(&audio, b"audio").unwrap();
    let job = ExportJob {
        audio,
        cover: Some(vec![1, 2, 3]),
        dest: out.join("song.mp3"),
        format: ExportFormat::Mp3,
        tags: ExportTags::default(),
        effects: None,
    };
    transcoder.export(job).await.unwrap();
    assert_eq!(names(&out), vec!["song.mp3"]);
}
