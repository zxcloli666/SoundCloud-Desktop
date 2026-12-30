use std::path::Path;
use std::process::Command;

use sc_cache::{ExportFormat, ExportJob, ExportTags, Transcoder};
use tempfile::TempDir;

use crate::FfmpegTranscoder;

fn tools_present() -> bool {
    let found = ["ffmpeg", "ffprobe"].iter().all(|tool| {
        Command::new(tool)
            .arg("-version")
            .output()
            .is_ok_and(|output| output.status.success())
    });
    if !found && std::env::var("SCD_REQUIRE_FFMPEG").is_ok_and(|value| !value.is_empty()) {
        panic!("SCD_REQUIRE_FFMPEG is set but ffmpeg or ffprobe is missing");
    }
    found
}

fn ffmpeg(args: &[&str], out: &Path) {
    let status = Command::new("ffmpeg")
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(out)
        .status()
        .unwrap();
    assert!(status.success(), "ffmpeg {args:?}");
}

fn probe(path: &Path) -> String {
    let output = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries"])
        .arg("format=duration:format_tags=title,artist:stream=codec_name,codec_type")
        .args(["-of", "default=noprint_wrappers=1"])
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn duration(probed: &str) -> f64 {
    let line = probed
        .lines()
        .find_map(|line| line.strip_prefix("duration="))
        .unwrap();
    line.parse().unwrap()
}

fn tag(probed: &str, name: &str) -> Option<String> {
    probed.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        key.strip_prefix("TAG:")
            .is_some_and(|key| key.eq_ignore_ascii_case(name))
            .then(|| value.to_string())
    })
}

async fn acquired(dir: &Path) -> FfmpegTranscoder {
    let transcoder = FfmpegTranscoder::new(dir.join("install"));
    transcoder.acquire().await;
    transcoder
}

#[tokio::test]
async fn real_ffmpeg_remuxes_probes_and_exports() {
    if !tools_present() {
        return;
    }
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let transcoder = acquired(root).await;
    let wav = root.join("tone.wav");
    ffmpeg(&["-f", "lavfi", "-i", "sine=duration=2"], &wav);
    let source_m4a = root.join("source.m4a");
    ffmpeg(&["-i", wav.to_str().unwrap(), "-c:a", "aac"], &source_m4a);
    let cover = root.join("cover.png");
    ffmpeg(
        &["-f", "lavfi", "-i", "color=c=red:s=64x64", "-frames:v", "1"],
        &cover,
    );

    let remuxed = root.join("remuxed.m4a");
    transcoder
        .to_m4a(source_m4a.clone(), remuxed.clone())
        .await
        .unwrap();
    let probed = probe(&remuxed);
    assert!(probed.contains("codec_name=aac"));
    assert!((duration(&probed) - 2.0).abs() < 0.3);
    let ms = transcoder.probe_duration_ms(remuxed).await.unwrap();
    assert!((1700..2300).contains(&ms));

    let encoded = root.join("encoded.m4a");
    transcoder
        .to_m4a(wav.clone(), encoded.clone())
        .await
        .unwrap();
    assert!(probe(&encoded).contains("codec_name=aac"));

    assert!(transcoder.mp3_supported().await);
    let mp3 = root.join("song.mp3");
    let tags = ExportTags {
        title: Some("Night Drive".into()),
        artist: Some("Kavinsky".into()),
        track: None,
    };
    let job = ExportJob {
        audio: source_m4a,
        cover: Some(std::fs::read(&cover).unwrap()),
        dest: mp3.clone(),
        format: ExportFormat::Mp3,
        tags: tags.clone(),
        effects: None,
    };
    transcoder.export(job).await.unwrap();
    let probed = probe(&mp3);
    assert!(probed.contains("codec_name=mp3"));
    assert!(probed.contains("codec_type=video"));
    assert!((duration(&probed) - 2.0).abs() < 0.3);
    assert_eq!(tag(&probed, "title").as_deref(), Some("Night Drive"));
    assert_eq!(tag(&probed, "artist").as_deref(), Some("Kavinsky"));

    let exported = root.join("song.m4a");
    let job = ExportJob {
        audio: wav,
        cover: Some(std::fs::read(&cover).unwrap()),
        dest: exported.clone(),
        format: ExportFormat::M4a,
        tags,
        effects: None,
    };
    transcoder.export(job).await.unwrap();
    let probed = probe(&exported);
    assert!(probed.contains("codec_name=aac"));
    assert!(probed.contains("codec_type=video"));
    assert!((duration(&probed) - 2.0).abs() < 0.3);
    assert_eq!(tag(&probed, "title").as_deref(), Some("Night Drive"));
    assert_eq!(tag(&probed, "artist").as_deref(), Some("Kavinsky"));
}
