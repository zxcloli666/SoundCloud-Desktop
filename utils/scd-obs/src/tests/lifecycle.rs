use std::fs;
use std::net::TcpListener;

use tempfile::tempdir;

use super::client::get;
use super::fixtures::{Rig, serving};
use crate::status::ObsError;

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[tokio::test]
async fn off_means_nothing_listens() {
    let mut sample = serving();
    sample.prefs.server = false;
    let mut rig = Rig::new(&sample);
    let status = rig.apply(&sample).await;
    assert!(!status.running);
    assert_eq!(status.error, None);
}

#[tokio::test]
async fn a_busy_port_is_an_error_status_and_clears_when_freed() {
    let blocker = TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = blocker.local_addr().unwrap().port();
    let mut sample = serving();
    sample.prefs.port = busy;
    let mut rig = Rig::new(&sample);
    let status = rig.apply(&sample).await;
    assert!(!status.running);
    assert_eq!(status.port, busy);
    assert_eq!(status.error, Some(ObsError::InUse));
    sample.prefs.template = "{title}".to_owned();
    assert_eq!(rig.apply(&sample).await.error, Some(ObsError::InUse));
    drop(blocker);
    sample.prefs.port = free_port();
    let status = rig.apply(&sample).await;
    assert!(status.running);
    assert_eq!(status.error, None);
}

#[tokio::test]
async fn a_port_change_rebinds_live() {
    let mut sample = serving();
    sample.prefs.port = free_port();
    let mut rig = Rig::new(&sample);
    let first = rig.apply(&sample).await;
    assert_eq!(first.port, sample.prefs.port);
    assert_eq!(get(first.port, "/np.txt").await.status, 200);
    sample.prefs.port = free_port();
    let second = rig.apply(&sample).await;
    assert!(second.running);
    assert_eq!(second.port, sample.prefs.port);
    assert_eq!(get(second.port, "/np.txt").await.status, 200);
    assert!(
        tokio::net::TcpStream::connect(("127.0.0.1", first.port))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn switching_off_stops_the_listener() {
    let mut sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    sample.prefs.server = false;
    let status = rig.apply(&sample).await;
    assert!(!status.running);
    assert!(
        tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn the_listener_is_loopback_only() {
    let sample = serving();
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    let bound = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    assert!(bound.local_addr().unwrap().ip().is_loopback());
}

#[tokio::test]
async fn closing_stops_the_server_and_clears_the_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("now.txt");
    let mut sample = serving();
    sample.prefs.txt = Some(path.clone());
    let mut rig = Rig::new(&sample);
    let port = rig.apply(&sample).await.port;
    assert_eq!(fs::read_to_string(&path).unwrap(), "M83 - Midnight City");
    rig.core.close().await;
    assert_eq!(fs::read_to_string(&path).unwrap(), "");
    assert!(
        tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn status_reports_running_port_and_preview() {
    let mut sample = serving();
    sample.prefs.template = "{title} / {artist}".to_owned();
    let mut rig = Rig::new(&sample);
    let status = rig.apply(&sample).await;
    assert!(status.running);
    assert_ne!(status.port, 0);
    assert_eq!(status.preview, "Midnight City / M83");
}
