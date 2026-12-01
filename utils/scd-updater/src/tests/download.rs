use std::fs;
use std::path::Path;

use sc_net::{Net, NetConfig};
use tokio::sync::watch;

use crate::download::{Stop, download, sweep};
use crate::tests::server::{Reply, Server};

const MIB: usize = 1024 * 1024;

fn net(dir: &Path) -> Net {
    Net::new(NetConfig::new(dir, dir.join("cache"))).unwrap()
}

fn files_in(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test]
async fn reports_throttled_progress_and_keeps_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let parts = dir.path().join("parts");
    let server = Server::start().await;
    let body: Vec<u8> = (0..3 * MIB).map(|at| (at % 251) as u8).collect();
    server.serve("/big", Reply::Body(body.clone()));
    let (_cancel, mut cancelled) = watch::channel(false);
    let mut reports = Vec::new();
    let mut report = |done, total, stalled| reports.push((done, total, stalled));
    let path = download(
        &net(dir.path()),
        &[server.url("/big")],
        &parts,
        &mut cancelled,
        &mut report,
    )
    .await
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), body);
    let total = Some(body.len() as u64);
    assert_eq!(reports.first(), Some(&(0, total, false)));
    assert_eq!(reports.last(), Some(&(body.len() as u64, total, false)));
    assert!(reports.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert!(reports.len() <= 3 * 2 + 2, "{} reports", reports.len());
    drop(path);
    assert!(files_in(&parts).is_empty());
}

#[tokio::test]
async fn falls_back_to_the_next_url() {
    let dir = tempfile::tempdir().unwrap();
    let parts = dir.path().join("parts");
    let server = Server::start().await;
    server.serve("/good", Reply::Body(b"payload".to_vec()));
    let (_cancel, mut cancelled) = watch::channel(false);
    let urls = [server.url("/missing"), server.url("/good")];
    let path = download(
        &net(dir.path()),
        &urls,
        &parts,
        &mut cancelled,
        &mut |_, _, _| {},
    )
    .await
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"payload");
    assert_eq!(server.hits("/missing"), 1);
    assert_eq!(server.hits("/good"), 1);
}

#[tokio::test]
async fn failed_download_leaves_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let parts = dir.path().join("parts");
    let server = Server::start().await;
    server.serve("/gone", Reply::Status(500));
    let (_cancel, mut cancelled) = watch::channel(false);
    let urls = [server.url("/missing"), server.url("/gone")];
    let stop = download(
        &net(dir.path()),
        &urls,
        &parts,
        &mut cancelled,
        &mut |_, _, _| {},
    )
    .await
    .unwrap_err();
    assert!(matches!(stop, Stop::Failed(_)), "{stop:?}");
    assert!(files_in(&parts).is_empty());
}

#[tokio::test]
async fn cancel_stops_a_running_download_and_removes_the_part() {
    let dir = tempfile::tempdir().unwrap();
    let parts = dir.path().join("parts");
    let server = Server::start().await;
    server.serve(
        "/slow",
        Reply::Stall {
            sent: vec![1; MIB],
            total: 8 * MIB,
        },
    );
    let (cancel, mut cancelled) = watch::channel(false);
    let mut seen = 0;
    let mut report = |done, _, _| {
        seen = done;
        if done > 0 {
            cancel.send_replace(true);
        }
    };
    let stop = download(
        &net(dir.path()),
        &[server.url("/slow")],
        &parts,
        &mut cancelled,
        &mut report,
    )
    .await
    .unwrap_err();
    assert!(matches!(stop, Stop::Cancelled), "{stop:?}");
    assert!(seen > 0);
    assert!(files_in(&parts).is_empty());
}

#[test]
fn sweep_removes_only_stale_parts() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("update-abc.part"), b"x").unwrap();
    fs::write(dir.path().join("keep.part"), b"x").unwrap();
    fs::write(dir.path().join("update-abc.bin"), b"x").unwrap();
    sweep(dir.path());
    let mut left = files_in(dir.path());
    left.sort();
    assert_eq!(left, ["keep.part", "update-abc.bin"]);
    sweep(&dir.path().join("missing"));
}

#[tokio::test]
async fn a_cut_or_oversized_download_moves_on_to_the_next_url() {
    let dir = tempfile::tempdir().unwrap();
    let parts = dir.path().join("parts");
    let server = Server::start().await;
    let cut = Reply::Cut {
        sent: vec![7; 1000],
        total: 4000,
    };
    let huge = Reply::Stall {
        sent: vec![7; 10],
        total: 2 << 30,
    };
    server.serve("/cut", cut);
    server.serve("/huge", huge);
    server.serve("/good", Reply::Body(b"payload".to_vec()));
    let (_cancel, mut cancelled) = watch::channel(false);
    let urls = [server.url("/cut"), server.url("/huge"), server.url("/good")];
    let path = download(
        &net(dir.path()),
        &urls,
        &parts,
        &mut cancelled,
        &mut |_, _, _| {},
    )
    .await
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"payload");
    assert_eq!(server.hits("/cut"), 1);
    assert_eq!(server.hits("/huge"), 1);
    drop(path);
    assert!(files_in(&parts).is_empty());
}
