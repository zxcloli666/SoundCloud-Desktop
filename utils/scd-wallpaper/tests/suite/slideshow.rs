use crate::common;

use std::fs;
use std::time::Duration;

use common::{BLUE_PNG, Harness, RED_PNG, wait_state};
use sc_app::WindowState;
use scd_settings::WallpaperRotationOrder;
use scd_wallpaper::{WallpaperConfig, pick_next};

#[tokio::test(start_paused = true)]
async fn slideshow_rotates_in_sequence_pauses_when_hidden_and_shuffles_without_repeats() {
    let harness = Harness::new(WallpaperConfig::disabled());
    let dir = harness.wallpaper.dir();
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.png"), RED_PNG).unwrap();
    fs::write(dir.join("b.png"), BLUE_PNG).unwrap();
    fs::write(dir.join("c.png"), RED_PNG).unwrap();

    harness.desktop.update(|s| {
        s.background_image = "a.png".to_owned();
        s.wallpaper_rotation_names =
            vec!["a.png".to_owned(), "b.png".to_owned(), "c.png".to_owned()];
        s.wallpaper_rotation_minutes = 1;
        s.wallpaper_rotation_order = WallpaperRotationOrder::Sequence;
        s.wallpaper_rotation = true;
    });
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    assert_eq!(harness.wallpaper.state().name.as_deref(), Some("a.png"));

    tokio::time::advance(Duration::from_secs(30)).await;
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    assert_eq!(harness.wallpaper.state().name.as_deref(), Some("a.png"));

    harness.app.window().set(WindowState {
        visible: false,
        focused: false,
        fullscreen: false,
    });
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    tokio::time::advance(Duration::from_secs(600)).await;
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    assert_eq!(harness.wallpaper.state().name.as_deref(), Some("a.png"));

    harness.app.window().set(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    tokio::time::advance(Duration::from_secs(30)).await;
    let at_b = wait_state(&harness.app, |s| s.name.as_deref() == Some("b.png")).await;
    assert_eq!(at_b.name.as_deref(), Some("b.png"));

    tokio::time::advance(Duration::from_secs(60)).await;
    let at_c = wait_state(&harness.app, |s| s.name.as_deref() == Some("c.png")).await;
    assert_eq!(at_c.name.as_deref(), Some("c.png"));

    tokio::time::advance(Duration::from_secs(60)).await;
    let wrapped = wait_state(&harness.app, |s| s.name.as_deref() == Some("a.png")).await;
    assert_eq!(wrapped.name.as_deref(), Some("a.png"));

    harness.desktop.update(|s| {
        s.wallpaper_rotation_order = WallpaperRotationOrder::Shuffle;
    });
    let mut prev = harness.wallpaper.state().name.unwrap();
    for _ in 0..20 {
        tokio::time::advance(Duration::from_secs(60)).await;
        let next = wait_state(&harness.app, |s| s.name.as_deref() != Some(prev.as_str())).await;
        let cur = next.name.unwrap();
        assert_ne!(cur, prev);
        prev = cur;
    }
}

#[test]
fn pick_next_never_repeats_in_shuffle() {
    let names = vec!["a.png".to_owned(), "b.png".to_owned(), "c.png".to_owned()];
    for current in &names {
        for unit in [0.0, 0.001, 0.499, 0.5, 0.999999, 1.0, f64::NAN] {
            let next = pick_next(&names, current, WallpaperRotationOrder::Shuffle, unit).unwrap();
            assert_ne!(&next, current);
        }
    }
    assert_eq!(
        pick_next(&names, "missing.png", WallpaperRotationOrder::Sequence, 0.0).as_deref(),
        Some("a.png")
    );
    assert_eq!(
        pick_next(&[], "a.png", WallpaperRotationOrder::Sequence, 0.0),
        None
    );
}
