use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use sc_app::{FileFilter, FilePicker, OpenSpec, PickError, PickKind, SaveSpec};
use scd_dialogs::{DialogMode, DialogRunner, DialogSpec, DialogsConfig, NativePicker};
use tokio::sync::{Notify, oneshot};

fn scripted(replies: Vec<Vec<PathBuf>>) -> (NativePicker, Arc<Mutex<Vec<DialogSpec>>>) {
    let queue = Arc::new(Mutex::new(VecDeque::from(replies)));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_ref = Arc::clone(&seen);
    let runner: DialogRunner = Arc::new(move |spec| {
        seen_ref.lock().unwrap().push(spec);
        let reply = queue.lock().unwrap().pop_front().unwrap_or_default();
        Box::pin(async move { Ok(reply) })
    });
    (NativePicker::new(DialogsConfig::with_runner(runner)), seen)
}

fn open(kind: PickKind, extensions: &[&str]) -> OpenSpec {
    OpenSpec {
        kind,
        title: Some("Add tracks".into()),
        filter: Some(FileFilter::new(Some("Audio files".into()), extensions)),
        directory: None,
    }
}

fn save(name: &str, extension: &str) -> SaveSpec {
    SaveSpec {
        title: None,
        name: name.into(),
        filter: Some(FileFilter::new(None, &[extension])),
        directory: None,
    }
}

#[tokio::test]
async fn open_and_cancel_go_through_the_dialog() {
    let (picker, seen) = scripted(vec![
        vec![
            PathBuf::from("/music/one.flac"),
            PathBuf::from("/music/two.mp3"),
        ],
        vec![
            PathBuf::from("/music/first.wav"),
            PathBuf::from("/music/extra.wav"),
        ],
        vec![],
        vec![PathBuf::from("/new-storage")],
    ]);

    let many = picker
        .open(open(PickKind::Files, &["flac", "mp3"]))
        .await
        .unwrap();
    assert_eq!(
        many,
        [
            PathBuf::from("/music/one.flac"),
            PathBuf::from("/music/two.mp3")
        ]
    );
    let single = picker.open(open(PickKind::File, &["wav"])).await.unwrap();
    assert_eq!(single, [PathBuf::from("/music/first.wav")]);
    let cancelled = picker.open(open(PickKind::File, &["png"])).await.unwrap();
    assert!(cancelled.is_empty());
    let folder = OpenSpec {
        kind: PickKind::Folder,
        title: None,
        filter: None,
        directory: Some(PathBuf::from("/data")),
    };
    assert_eq!(
        picker.open(folder).await.unwrap(),
        [PathBuf::from("/new-storage")]
    );

    let specs = seen.lock().unwrap();
    assert_eq!(specs.len(), 4);
    assert_eq!(specs[0].mode, DialogMode::Files);
    assert_eq!(specs[0].title.as_deref(), Some("Add tracks"));
    let filter = specs[0].filter.as_ref().unwrap();
    assert_eq!(filter.label, "Audio files");
    assert_eq!(filter.extensions, ["flac", "mp3"]);
    assert_eq!(specs[1].mode, DialogMode::File);
    assert_eq!(specs[3].mode, DialogMode::Folder);
    assert_eq!(specs[3].filter, None);
    assert_eq!(specs[3].directory, Some(PathBuf::from("/data")));
}

#[tokio::test]
async fn save_enforces_the_extension_and_handles_cancel() {
    let (picker, seen) = scripted(vec![
        vec![PathBuf::from("/out/my-eq")],
        vec![PathBuf::from("/out/Artist - Pt. 2")],
        vec![PathBuf::from("/out/cover.JPG")],
        vec![],
    ]);

    let eq = picker.save(save("soundcloud-graphiceq.txt", "txt")).await;
    assert_eq!(eq.unwrap(), Some(PathBuf::from("/out/my-eq.txt")));
    let track = picker.save(save("Artist - Pt. 2.m4a", "m4a")).await;
    assert_eq!(
        track.unwrap(),
        Some(PathBuf::from("/out/Artist - Pt. 2.m4a"))
    );
    let cover = picker.save(save("Artist - Cover.jpg", "jpg")).await;
    assert_eq!(cover.unwrap(), Some(PathBuf::from("/out/cover.JPG")));
    let cancelled = picker.save(save("now-playing.txt", "txt")).await;
    assert_eq!(cancelled.unwrap(), None);

    let specs = seen.lock().unwrap();
    assert!(specs.iter().all(|spec| spec.mode == DialogMode::Save));
    assert_eq!(
        specs[0].file_name.as_deref(),
        Some("soundcloud-graphiceq.txt")
    );
    assert_eq!(specs[1].file_name.as_deref(), Some("Artist - Pt. 2.m4a"));
    assert_eq!(specs[2].filter.as_ref().unwrap().label, "*.jpg");
    assert_eq!(specs[3].file_name.as_deref(), Some("now-playing.txt"));
}

#[tokio::test]
async fn a_second_dialog_is_busy_until_the_first_closes() {
    let opened = Arc::new(Notify::new());
    let (release_tx, release_rx) = oneshot::channel::<Vec<PathBuf>>();
    let release_rx = Arc::new(Mutex::new(Some(release_rx)));
    let opened_ref = Arc::clone(&opened);
    let runner: DialogRunner = Arc::new(move |_| {
        let opened = Arc::clone(&opened_ref);
        let rx = release_rx.lock().unwrap().take();
        Box::pin(async move {
            opened.notify_one();
            match rx {
                Some(rx) => Ok(rx.await.unwrap_or_default()),
                None => Ok(vec![PathBuf::from("/after-busy.txt")]),
            }
        })
    });
    let picker = NativePicker::new(DialogsConfig::with_runner(runner));

    let first_picker = picker.clone();
    let first = tokio::spawn(async move {
        let folder = OpenSpec {
            kind: PickKind::Folder,
            title: None,
            filter: None,
            directory: None,
        };
        first_picker.open(folder).await
    });
    opened.notified().await;

    let busy_open = picker.open(open(PickKind::Folders, &[])).await;
    assert_eq!(busy_open.unwrap_err(), PickError::Busy);
    let busy_save = picker.save(save("now-playing.txt", "txt")).await;
    assert_eq!(busy_save.unwrap_err(), PickError::Busy);

    release_tx.send(vec![PathBuf::from("/exports")]).unwrap();
    assert_eq!(first.await.unwrap().unwrap(), [PathBuf::from("/exports")]);
    let next = picker.save(save("now-playing.txt", "txt")).await.unwrap();
    assert_eq!(next, Some(PathBuf::from("/after-busy.txt")));
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn macos_without_a_window_is_unavailable() {
    let picker = NativePicker::new(DialogsConfig::default());
    let error = picker
        .open(open(PickKind::File, &["mp3"]))
        .await
        .unwrap_err();
    assert!(matches!(error, PickError::Unavailable(_)), "{error:?}");
}
