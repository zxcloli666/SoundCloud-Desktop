use std::fs;
use std::path::PathBuf;

use tempfile::{TempDir, tempdir};

use super::fixtures::{Rig, input};
use crate::input::Input;

fn writing(template: &str) -> (TempDir, PathBuf, Input) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("now.txt");
    let mut sample = input();
    sample.prefs.txt = Some(path.clone());
    sample.prefs.template = template.to_owned();
    (dir, path, sample)
}

fn read(path: &PathBuf) -> String {
    fs::read_to_string(path).unwrap()
}

#[tokio::test]
async fn template_fills_the_file() {
    let (_dir, path, sample) = writing("{title} by {artist}");
    let mut rig = Rig::new(&sample);
    rig.apply(&sample).await;
    assert_eq!(read(&path), "Midnight City by M83");
}

#[tokio::test]
async fn blank_template_writes_the_default() {
    let (_dir, path, sample) = writing("   ");
    let mut rig = Rig::new(&sample);
    rig.apply(&sample).await;
    assert_eq!(read(&path), "M83 - Midnight City");
}

#[tokio::test]
async fn multibyte_text_is_written_whole() {
    let (_dir, path, mut sample) = writing("『{artist}』\\n{title}");
    let track = sample.track.as_mut().unwrap();
    track.artist = "Ёлка".to_owned();
    track.title = "夜に駆ける 🎵".to_owned();
    let mut rig = Rig::new(&sample);
    rig.apply(&sample).await;
    assert_eq!(read(&path), "『Ёлка』\n夜に駆ける 🎵");
}

#[tokio::test]
async fn hide_paused_clears_on_pause_and_returns_on_resume() {
    let (_dir, path, mut sample) = writing("{artist} - {title}");
    sample.prefs.hide_paused = true;
    let mut rig = Rig::new(&sample);
    rig.apply(&sample).await;
    assert_eq!(read(&path), "M83 - Midnight City");
    sample.playing = false;
    rig.apply(&sample).await;
    assert_eq!(read(&path), "");
    sample.playing = true;
    rig.apply(&sample).await;
    assert_eq!(read(&path), "M83 - Midnight City");
}

#[tokio::test]
async fn pause_keeps_the_text_without_hide_paused() {
    let (_dir, path, mut sample) = writing("{artist} - {title}");
    let mut rig = Rig::new(&sample);
    sample.playing = false;
    rig.apply(&sample).await;
    assert_eq!(read(&path), "M83 - Midnight City");
}

#[tokio::test]
async fn no_track_leaves_the_file_empty() {
    let (_dir, path, mut sample) = writing("{artist} - {title}");
    let mut rig = Rig::new(&sample);
    rig.apply(&sample).await;
    sample.track = None;
    rig.apply(&sample).await;
    assert_eq!(read(&path), "");
}

#[tokio::test]
async fn switching_the_file_off_clears_it_and_stops_writing() {
    let (_dir, path, mut sample) = writing("{artist} - {title}");
    let mut rig = Rig::new(&sample);
    rig.apply(&sample).await;
    sample.prefs.txt = None;
    rig.apply(&sample).await;
    assert_eq!(read(&path), "");
    sample.track.as_mut().unwrap().title = "Next".to_owned();
    rig.apply(&sample).await;
    assert_eq!(read(&path), "");
}

#[tokio::test]
async fn a_bad_path_is_reported_and_heals() {
    let (dir, path, mut sample) = writing("{artist} - {title}");
    let folder = dir.path().join("later");
    sample.prefs.txt = Some(folder.join("now.txt"));
    let mut rig = Rig::new(&sample);
    assert!(rig.apply(&sample).await.txt_error.is_some());
    fs::create_dir(&folder).unwrap();
    assert_eq!(rig.apply(&sample).await.txt_error, None);
    assert_eq!(read(&folder.join("now.txt")), "M83 - Midnight City");
    assert!(!path.exists());
}

#[tokio::test]
async fn the_status_preview_follows_the_template_and_ignores_hide_paused() {
    let (_dir, _path, mut sample) = writing("{title}!");
    sample.prefs.hide_paused = true;
    sample.playing = false;
    let mut rig = Rig::new(&sample);
    assert_eq!(rig.apply(&sample).await.preview, "Midnight City!");
}
