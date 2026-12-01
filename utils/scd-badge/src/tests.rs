use std::sync::{Arc, Mutex};

use sc_notify::{Badge, BadgeState};

use crate::driver::BadgeDriver;
use crate::glyphs::{SIZE, render, render_bgra};
use crate::unity::{INTERFACE, PATH, SIGNAL, UnityUpdate, app_uri, update_body};
use crate::{BadgeConfig, BadgeHandle};

#[derive(Clone, Default)]
struct RecordingDriver {
    applied: Arc<Mutex<Vec<BadgeState>>>,
    windows: Arc<Mutex<Vec<isize>>>,
}

impl RecordingDriver {
    fn applied(&self) -> Vec<BadgeState> {
        self.applied.lock().unwrap().clone()
    }

    fn windows(&self) -> Vec<isize> {
        self.windows.lock().unwrap().clone()
    }
}

impl BadgeDriver for RecordingDriver {
    fn apply(&self, state: BadgeState) {
        self.applied.lock().unwrap().push(state);
    }

    fn attach_window(&self, hwnd: isize) {
        self.windows.lock().unwrap().push(hwnd);
    }
}

fn alpha(pixels: &[u8], x: u32, y: u32) -> u8 {
    pixels[((y * SIZE + x) * 4 + 3) as usize]
}

fn white_pixels(pixels: &[u8]) -> usize {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| **pixel == [255, 255, 255, 255])
        .count()
}

#[test]
fn glyph_overlay_is_a_round_red_disc_with_white_ink() {
    let pixels = render("7");
    assert_eq!(pixels.len(), (SIZE * SIZE * 4) as usize);
    assert_eq!(alpha(&pixels, 0, 0), 0);
    assert_eq!(alpha(&pixels, SIZE - 1, SIZE - 1), 0);
    assert_eq!(alpha(&pixels, SIZE / 2, 1), 255);
    let top_disc = ((SIZE / 2 + SIZE) * 4) as usize;
    assert_eq!(&pixels[top_disc..top_disc + 4], &[229, 57, 53, 255]);
    assert!(white_pixels(&pixels) > 0);
}

#[test]
fn glyph_bgra_swaps_red_and_blue_and_zeroes_transparent_corners() {
    let bgra = render_bgra("3");
    assert_eq!(&bgra[0..4], &[0, 0, 0, 0]);
    let top_disc = ((SIZE / 2 + SIZE) * 4) as usize;
    assert_eq!(&bgra[top_disc..top_disc + 4], &[53, 57, 229, 255]);
}

#[test]
fn every_count_and_mention_glyph_draws_inside_the_disc() {
    assert_eq!(white_pixels(&render("")), 0);
    assert_eq!(render_state(BadgeState::EMPTY), None);
    for state in [
        BadgeState::from_counts(1, 0),
        BadgeState::from_counts(8, 0),
        BadgeState::from_counts(12, 0),
        BadgeState::from_counts(3, 1),
        BadgeState::from_counts(0, 2),
    ] {
        let pixels = render_state(state).unwrap();
        assert!(white_pixels(&pixels) > 0);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let at = ((y * SIZE + x) * 4) as usize;
                if pixels[at..at + 4] == [255, 255, 255, 255] {
                    let dx = x as f32 + 0.5 - SIZE as f32 / 2.0;
                    let dy = y as f32 + 0.5 - SIZE as f32 / 2.0;
                    assert!((dx * dx + dy * dy).sqrt() < 15.5, "at {x},{y}");
                }
            }
        }
    }
    assert_eq!(render("123456789").len(), (SIZE * SIZE * 4) as usize);
}

#[test]
fn unity_launcher_entry_id_and_update_body_match_spec() {
    assert_eq!(PATH, "/com/canonical/unity/launcherentry/soundcloud");
    assert_eq!(INTERFACE, "com.canonical.Unity.LauncherEntry");
    assert_eq!(SIGNAL, "Update");

    let flatpak_uri = app_uri(
        Some("io.github.zxcloli666.SoundcloudDesktop"),
        None,
        "soundcloud-desktop",
    );
    assert_eq!(
        flatpak_uri,
        "application://io.github.zxcloli666.SoundcloudDesktop.desktop"
    );
    assert_eq!(
        app_uri(
            None,
            Some("/usr/share/applications/soundcloud-desktop-bin.desktop"),
            "soundcloud-desktop",
        ),
        "application://soundcloud-desktop-bin.desktop"
    );
    assert_eq!(
        app_uri(
            Some(" "),
            Some("/tmp/not-a-desktop-file"),
            "soundcloud-desktop",
        ),
        "application://soundcloud-desktop.desktop"
    );

    assert_eq!(
        update_body(&flatpak_uri, BadgeState::from_counts(5, 1)),
        UnityUpdate {
            app_uri: flatpak_uri.clone(),
            count: 5,
            count_visible: true,
        }
    );
    assert_eq!(
        update_body(&flatpak_uri, BadgeState::EMPTY),
        UnityUpdate {
            app_uri: flatpak_uri,
            count: 0,
            count_visible: false,
        }
    );
}

#[tokio::test]
async fn custom_badge_deduplicates_clears_and_attaches_window() {
    let driver = RecordingDriver::default();
    let handle = BadgeHandle::new(
        BadgeConfig::custom(Box::new(driver.clone())),
        tokio::runtime::Handle::current(),
    );
    let port: Arc<dyn Badge> = Arc::new(handle.clone());

    let unread = BadgeState::from_counts(4, 0);
    let mention = BadgeState::from_counts(4, 2);
    port.set(unread);
    port.set(unread);
    port.set(mention);
    port.set(BadgeState::EMPTY);
    handle.attach_window(0x1234);

    assert_eq!(driver.applied(), vec![unread, mention, BadgeState::EMPTY]);
    assert_eq!(driver.windows(), vec![0x1234]);
    assert_eq!(handle.state(), BadgeState::EMPTY);
}

#[tokio::test]
async fn disabled_badge_does_nothing() {
    let handle = BadgeHandle::new(BadgeConfig::disabled(), tokio::runtime::Handle::current());
    handle.set(BadgeState::from_counts(9, 1));
    handle.attach_window(0x9999);
    handle.reassert();
    handle.clear();
    assert_eq!(handle.state(), BadgeState::EMPTY);
}

fn render_state(state: BadgeState) -> Option<Vec<u8>> {
    state.glyph().map(|glyph| render(&glyph))
}
