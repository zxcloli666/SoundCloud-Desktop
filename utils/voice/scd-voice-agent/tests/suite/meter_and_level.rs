use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use common::port::{NoLists, fake};
use common::rig::{HOTKEY, Plan, eventually, rig};
use sc_app::Change;
use serde_json::{Value, json};
use tokio::sync::{Notify, broadcast};
use voice_audio::source::{Msg, OpenFn, SourceCtx};

fn loud_source(running: Arc<AtomicBool>, stopped: Arc<Notify>) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        running.store(true, Ordering::SeqCst);
        let _ = ctx.ready.send(Ok(()));
        while !ctx.stop.load(Ordering::Relaxed) {
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: vec![0.5; 160],
                rate: 16_000,
            });
            std::thread::sleep(Duration::from_millis(10));
        }
        running.store(false, Ordering::SeqCst);
        stopped.notify_waiters();
    })
}

async fn next_level(
    bus: &mut broadcast::Receiver<Change>,
    limit: Duration,
) -> Option<(Instant, Value)> {
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        if left.is_zero() {
            return None;
        }
        match tokio::time::timeout(left, bus.recv()).await {
            Ok(Ok(Change::Event(ev))) if ev.name.as_ref() == "voice.level" => {
                return Some((Instant::now(), (*ev.payload).clone()));
            }
            Ok(Ok(_)) | Ok(Err(broadcast::error::RecvError::Lagged(_))) => continue,
            Ok(Err(broadcast::error::RecvError::Closed)) | Err(_) => return None,
        }
    }
}

fn drain_bus(bus: &mut broadcast::Receiver<Change>) {
    loop {
        match bus.try_recv() {
            Ok(_) | Err(broadcast::error::TryRecvError::Lagged(_)) => continue,
            Err(_) => return,
        }
    }
}

async fn wait_stopped(running: &AtomicBool, stopped: &Notify, what: &str) {
    let wait = stopped.notified();
    tokio::pin!(wait);
    wait.as_mut().enable();
    if running.load(Ordering::SeqCst) {
        tokio::time::timeout(Duration::from_secs(5), wait)
            .await
            .expect(what);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn voice_meter_emits_throttled_levels_gates_on_drawing_and_stops() {
    let running = Arc::new(AtomicBool::new(false));
    let stopped = Arc::new(Notify::new());
    let rig = rig(Plan {
        open: loud_source(running.clone(), stopped.clone()),
        bind: Some((fake(), Arc::new(NoLists))),
        ..Plan::default()
    });
    rig.started.app.set_surface("main", true);
    rig.call(
        "voice.patch",
        json!({ "enabled": true, "activation": { "hotkey": HOTKEY } }),
    )
    .await
    .unwrap();
    eventually("devices ready", || {
        !rig.slice("voice.devices")["inputs"]
            .as_array()
            .unwrap()
            .is_empty()
    })
    .await;
    let mut bus = rig.started.app.store().bus().subscribe();

    rig.call("voice.meter", json!({ "on": true }))
        .await
        .unwrap();

    let mut samples = Vec::new();
    for _ in 0..4 {
        let (at, payload) = next_level(&mut bus, Duration::from_secs(5))
            .await
            .expect("expected live voice.level event");
        assert_eq!(payload["input"], "mic");
        let rms = payload["rms"].as_f64().unwrap();
        assert!((0.3..=0.7).contains(&rms), "unexpected rms {rms}");
        samples.push(at);
    }
    let span = samples[3].duration_since(samples[0]);
    assert!(
        span >= Duration::from_millis(75),
        "levels arrived faster than 33 ms throttle: {span:?}"
    );

    rig.started.app.set_surface("main", false);
    wait_stopped(&running, &stopped, "capture did not stop when hidden").await;
    drain_bus(&mut bus);
    assert!(
        next_level(&mut bus, Duration::from_millis(120))
            .await
            .is_none(),
        "levels emitted while not drawing"
    );

    rig.started.app.set_surface("main", true);
    let (_, resumed) = next_level(&mut bus, Duration::from_secs(5))
        .await
        .expect("levels did not resume when drawing");
    assert_eq!(resumed["input"], "mic");

    rig.call("voice.meter", json!({ "on": false }))
        .await
        .unwrap();
    wait_stopped(
        &running,
        &stopped,
        "capture did not stop on voice.meter off",
    )
    .await;
    drain_bus(&mut bus);
    assert!(
        next_level(&mut bus, Duration::from_millis(120))
            .await
            .is_none(),
        "levels emitted after voice.meter off"
    );
}
