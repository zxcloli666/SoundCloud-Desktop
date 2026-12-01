#![cfg(unix)]

mod common;

use std::fs;
use std::sync::{Arc, Mutex};

use common::media_files::{flac_bytes, minimal_png, wav_bytes};
use common::{eventually, subscribe};
use sc_local::Local;
use scd_dialogs::DialogsConfig;
use scd_media_keys::{MediaKeysConfig, MediaKeysDriver, PlaybackState, TrackMetadata};
use serde_json::json;

#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<TrackMetadata>>>);

impl MediaKeysDriver for Recorder {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        self.0.lock().unwrap().push(metadata.clone());
    }

    fn set_playback(&self, _: PlaybackState) {}

    fn clear(&self) {}

    fn attach_window(&self, _: isize) {}

    fn shutdown(&self) {}
}

impl Recorder {
    fn covers_of(&self, title: &str) -> Vec<Option<String>> {
        let seen = self.0.lock().unwrap();
        seen.iter()
            .filter(|meta| meta.title == title)
            .map(|meta| meta.cover_url.clone())
            .collect()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn local_tracks_reach_the_media_keys_with_a_file_cover_only_when_one_exists() {
    let music = tempfile::tempdir().unwrap();
    let flac = flac_bytes(
        44_100,
        44_100,
        &[("TITLE", "Covered")],
        Some(&minimal_png()),
    );
    fs::write(music.path().join("covered.flac"), flac).unwrap();
    fs::write(music.path().join("plain.wav"), wav_bytes(1.0)).unwrap();
    let answer = vec![music.path().to_path_buf()];
    let recorder = Recorder::default();
    let driver = recorder.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.dialogs = DialogsConfig::with_runner(common::picking(answer));
            setup.media_keys = MediaKeysConfig::custom(Box::new(driver), None);
        },
    )
    .await;
    let cookie = fixture.login().await;
    fixture
        .rpc(&cookie, "local.pick_folders", json!(null))
        .await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["local.library"]).await;
    let urns = snapshot["slices"][0]["value"]["railUrns"].clone();
    let local = fixture.host.app().state::<Local>().clone();

    for urn in urns.as_array().unwrap() {
        let urn = urn.as_str().unwrap();
        fixture
            .rpc(
                &cookie,
                "local.play",
                json!({ "id": urn, "scope": "library" }),
            )
            .await;
        let title = local.track_model(urn).unwrap().title;
        let expected = local
            .cover_path(urn)
            .map(|path| url::Url::from_file_path(path).unwrap().to_string());
        eventually("the media keys saw the local track", || {
            let recorder = recorder.clone();
            let title = title.clone();
            async move { !recorder.covers_of(&title).is_empty() }
        })
        .await;
        for cover in recorder.covers_of(&title) {
            assert_eq!(cover, expected, "{title}");
        }
        assert_eq!(expected.is_some(), title == "Covered");
    }
}
