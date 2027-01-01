use std::time::Duration;

use tokio::time::{Instant, sleep, timeout};

use super::*;
use crate::decode::Input;
use crate::error::Error;
use crate::event::Event;
use crate::testing::wav;

const WAIT: Duration = Duration::from_secs(30);

fn silent() -> Engine {
    let engine = Engine::start(EngineConfig {
        cache_dir: None,
        silent: true,
    });
    engine.set_volume(0.0);
    engine.simulate_outputs(&["speakers", "headset", "hdmi"]);
    engine
}

async fn playing(engine: &Engine) {
    let input = Input::Bytes(wav(20.0, 440.0, 0.3));
    engine.load(input, LoadOptions::default()).await.unwrap();
    for _ in 0..200 {
        if engine.position() > 0.3 {
            return;
        }
        sleep(Duration::from_millis(20)).await;
    }
    panic!("the track never played");
}

async fn changed(events: &mut tokio::sync::broadcast::Receiver<Event>) -> String {
    timeout(WAIT, async {
        loop {
            if let Ok(Event::DefaultOutputChanged { name }) = events.recv().await {
                return name;
            }
        }
    })
    .await
    .expect("no default output change")
}

#[tokio::test]
async fn the_list_marks_the_default_and_the_active_output() {
    let engine = silent();
    let devices = engine.output_devices().await.unwrap();
    assert_eq!(devices.len(), 3);
    assert!(devices[0].is_default && !devices[0].is_active);
    assert!(devices.iter().skip(1).all(|device| !device.is_default));

    engine.follow_default_output(false);
    engine
        .set_output_device(Some("headset".into()))
        .await
        .unwrap();
    let devices = engine.output_devices().await.unwrap();
    let active: Vec<_> = devices.iter().filter(|device| device.is_active).collect();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].name, "headset");

    engine.follow_default_output(true);
    engine.set_output_device(None).await.unwrap();
    let devices = engine.output_devices().await.unwrap();
    assert!(devices.iter().all(|device| !device.is_active));
}

#[tokio::test]
async fn an_unknown_output_is_refused_and_keeps_the_choice() {
    let engine = silent();
    engine
        .set_output_device(Some("speakers".into()))
        .await
        .unwrap();
    let error = engine
        .set_output_device(Some("gone".into()))
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Device(message) if message.contains("not found")));
    let devices = engine.output_devices().await.unwrap();
    assert!(
        devices
            .iter()
            .any(|device| device.is_active && device.name == "speakers")
    );
}

#[tokio::test]
async fn switching_keeps_the_track_playing() {
    let engine = silent();
    playing(&engine).await;
    let before = engine.position();
    engine.set_output_device(Some("hdmi".into())).await.unwrap();
    assert!(engine.position() >= before - 0.2);
    let deadline = Instant::now() + WAIT;
    while engine.position() <= before + 0.2 {
        assert!(
            Instant::now() < deadline,
            "the track stopped after the switch"
        );
        sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn following_the_default_moves_the_output_with_it() {
    let engine = silent();
    let mut events = engine.subscribe();
    playing(&engine).await;

    engine.follow_default_output(true);
    engine.simulate_default_output("headset").await;
    assert_eq!(changed(&mut events).await, "headset");
    let devices = engine.output_devices().await.unwrap();
    assert!(
        devices
            .iter()
            .any(|device| device.is_default && device.name == "headset")
    );
}

#[tokio::test]
async fn a_pinned_output_ignores_a_default_change() {
    let engine = silent();
    let mut events = engine.subscribe();
    engine.follow_default_output(false);
    engine.set_output_device(Some("hdmi".into())).await.unwrap();
    engine.simulate_default_output("headset").await;
    sleep(Duration::from_millis(200)).await;
    while let Ok(event) = events.try_recv() {
        assert!(!matches!(event, Event::DefaultOutputChanged { .. }));
    }
    let devices = engine.output_devices().await.unwrap();
    assert!(
        devices
            .iter()
            .any(|device| device.is_active && device.name == "hdmi")
    );

    engine.follow_default_output(true);
    engine.set_output_device(None).await.unwrap();
    engine.simulate_default_output("speakers").await;
    assert_eq!(changed(&mut events).await, "speakers");
}
