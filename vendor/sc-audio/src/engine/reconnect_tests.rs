use std::num::NonZero;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use tokio::sync::broadcast::Receiver;
use tokio::time::{sleep, timeout};

use super::*;
use crate::decode::Input;
use crate::event::Event;
use crate::output::Command;
use crate::testing::wav;

const WAIT: Duration = Duration::from_secs(15);

static SERIAL: Mutex<()> = Mutex::const_new(());

async fn next_event(events: &mut Receiver<Event>, wanted: impl Fn(&Event) -> bool) -> Event {
    timeout(WAIT, async {
        loop {
            let event = events.recv().await.unwrap();
            if wanted(&event) {
                return event;
            }
        }
    })
    .await
    .expect("expected audio event did not arrive")
}

async fn until(check: impl Fn() -> bool) -> bool {
    timeout(WAIT, async {
        while !check() {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .is_ok()
}

fn output_device_opens() -> bool {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host()
        .default_output_device()
        .is_some_and(|device| device.default_output_config().is_ok())
}

#[tokio::test]
async fn a_stalled_output_emits_device_lost_reconnects_and_reloads_the_track() {
    let _guard = SERIAL.lock().await;
    let engine = Engine::start(EngineConfig::default());
    engine.set_volume(0.0);

    let has_hardware = output_device_opens();
    let mut events = engine.subscribe();
    engine
        .load(Input::Bytes(wav(20.0, 440.0, 0.3)), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.25).await);
    let before_stall = engine.position();

    let (stalled_mixer, _undrained) =
        rodio::mixer::mixer(NonZero::new(2).unwrap(), NonZero::new(44_100).unwrap());
    *engine.core.mixer.lock().unwrap() = stalled_mixer;
    engine.reload_current_track().unwrap();
    engine
        .core
        .suppress_stall_until_ms
        .store(0, Ordering::Relaxed);

    next_event(&mut events, |event| *event == Event::DeviceLost).await;

    if has_hardware {
        next_event(&mut events, |event| *event == Event::DeviceRestored).await;
        assert!(engine.is_playing());
        assert!(
            until(|| engine.position() > before_stall + 0.2).await,
            "position did not resume after device restore (was {before_stall}, now {})",
            engine.position()
        );
    } else {
        assert!(engine.has_track());
    }
}

#[tokio::test]
async fn repeated_reconnects_back_off_their_delay_and_keep_playing() {
    let _guard = SERIAL.lock().await;
    let engine = Engine::start(EngineConfig::default());
    engine.set_volume(0.0);

    let has_hardware = output_device_opens();
    let mut events = engine.subscribe();
    engine
        .load(Input::Bytes(wav(20.0, 440.0, 0.3)), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.2).await);

    if has_hardware {
        let first_started = Instant::now();
        engine.core.commands.send(Command::Reconnect).unwrap();
        next_event(&mut events, |event| *event == Event::DeviceRestored).await;
        let first_elapsed = first_started.elapsed();
        assert!(
            first_elapsed >= Duration::from_millis(400),
            "first reconnect ran too early: {first_elapsed:?}"
        );

        let second_started = Instant::now();
        engine.core.commands.send(Command::Reconnect).unwrap();
        next_event(&mut events, |event| *event == Event::DeviceRestored).await;
        let second_elapsed = second_started.elapsed();
        assert!(
            second_elapsed >= Duration::from_millis(900),
            "second reconnect did not back off: {second_elapsed:?}"
        );

        let after = engine.position();
        assert!(engine.is_playing());
        assert!(until(|| engine.position() > after + 0.2).await);
    } else {
        engine.core.commands.send(Command::Reconnect).unwrap();
        engine.core.commands.send(Command::Reconnect).unwrap();
        let after = engine.position();
        assert!(engine.is_playing());
        assert!(until(|| engine.position() > after + 0.2).await);
    }
}
