use crate::common;

use std::fs;
use std::time::Duration;

use common::{BLUE_PNG, FakeReader, Harness, RED_PNG, wait_state};
use sc_app::WindowState;
use scd_wallpaper::{MEDIA_ROUTE, WallpaperConfig};

#[tokio::test(start_paused = true)]
async fn desktop_follow_swaps_on_change_pauses_when_hidden_and_sets_lost() {
    let dir = tempfile::tempdir().unwrap();
    let wall1 = dir.path().join("os1.png");
    let wall2 = dir.path().join("os2.png");
    fs::write(&wall1, RED_PNG).unwrap();
    fs::write(&wall2, BLUE_PNG).unwrap();

    let reader = FakeReader::new(Some(wall1.clone()));
    let config = WallpaperConfig::custom(Box::new(reader.clone()))
        .with_poll_interval(Duration::from_secs(5));
    let harness = Harness::with_dir(dir, config);

    let state = harness.wallpaper.follow_desktop(true).await.unwrap();
    assert!(state.following_desktop);
    assert!(state.desktop_available);
    assert!(!state.desktop_lost);
    let first_name = state.name.clone().unwrap();
    assert!(first_name.starts_with("desktop_"));
    assert_eq!(
        state.url.as_deref(),
        Some(format!("/m/{MEDIA_ROUTE}/{first_name}").as_str())
    );

    let wait_next = reader.called.notified();
    tokio::pin!(wait_next);
    wait_next.as_mut().enable();
    reader.set(Some(wall2.clone()));
    tokio::time::advance(Duration::from_secs(5)).await;
    wait_next.await;
    let swapped = wait_state(&harness.app, |s| {
        s.name.as_deref() != Some(first_name.as_str())
    })
    .await;
    let second_name = swapped.name.clone().unwrap();
    assert!(second_name.starts_with("desktop_"));
    assert_ne!(first_name, second_name);
    assert!(!swapped.desktop_lost);

    harness.app.window().set(WindowState {
        visible: false,
        focused: false,
        fullscreen: false,
    });
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    let calls_while_hidden = reader.calls();
    reader.set(Some(wall1.clone()));
    for _ in 0..6 {
        tokio::time::advance(Duration::from_secs(10)).await;
        tokio::task::yield_now().await;
    }
    assert_eq!(reader.calls(), calls_while_hidden);
    assert_eq!(
        harness.wallpaper.state().name.as_deref(),
        Some(second_name.as_str())
    );

    let wait_resume = reader.called.notified();
    tokio::pin!(wait_resume);
    wait_resume.as_mut().enable();
    harness.app.window().set(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    wait_resume.await;
    let resumed = wait_state(&harness.app, |s| {
        s.name.as_deref() == Some(first_name.as_str())
    })
    .await;
    assert!(!resumed.desktop_lost);

    let wait_lost = reader.called.notified();
    tokio::pin!(wait_lost);
    wait_lost.as_mut().enable();
    reader.set(None);
    tokio::time::advance(Duration::from_secs(5)).await;
    wait_lost.await;
    let lost = wait_state(&harness.app, |s| s.desktop_lost).await;
    assert!(lost.following_desktop);
    assert!(lost.desktop_lost);
    assert!(!lost.desktop_available);

    let stopped = harness.wallpaper.follow_desktop(false).await.unwrap();
    assert!(!stopped.following_desktop);
    assert!(!stopped.desktop_lost);
    assert_eq!(stopped.name, None);
}

#[tokio::test]
async fn desktop_probe_waits_for_first_show_after_hidden_start() {
    let dir = tempfile::tempdir().unwrap();
    let wall = dir.path().join("os.png");
    fs::write(&wall, RED_PNG).unwrap();

    let reader = FakeReader::new(Some(wall));
    let config = WallpaperConfig::custom(Box::new(reader.clone()))
        .with_poll_interval(Duration::from_secs(5));
    let harness = Harness::with_dir_hidden(dir, config);

    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(reader.calls(), 0);
    assert!(!harness.wallpaper.state().desktop_available);

    harness.app.window().set(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    let shown = wait_state(&harness.app, |s| s.desktop_available).await;
    assert!(shown.desktop_available);
    assert!(reader.calls() >= 1);
}
