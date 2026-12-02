use super::*;

struct Gate {
    take: Mutex<bool>,
    seen: Mutex<Vec<HeadsetKey>>,
    saved: Mutex<Option<Replay>>,
}

impl HeadsetHook for Gate {
    fn key(&self, key: HeadsetKey, replay: &Replay) -> bool {
        self.seen.lock().unwrap().push(key);
        *self.saved.lock().unwrap() = Some(replay.clone());
        *self.take.lock().unwrap()
    }
}

#[tokio::test]
async fn a_headset_hook_consumes_keys_and_can_replay_them_later() {
    let harness = boot(false);
    let track = sample_track(1, "Held", "Artist", None, None, None, 100_000);
    harness.player.play(track.clone(), Some(vec![track]), None);
    flush_tasks().await;
    let gate = Arc::new(Gate {
        take: Mutex::new(true),
        seen: Mutex::default(),
        saved: Mutex::default(),
    });
    harness.handle.set_headset(Some(gate.clone()));

    harness.events_tx.send(MediaKeyEvent::Toggle).unwrap();
    flush_tasks().await;
    assert!(harness.player.now().playing);
    assert_eq!(*gate.seen.lock().unwrap(), vec![HeadsetKey::Toggle]);

    let replay = gate.saved.lock().unwrap().clone().unwrap();
    replay(HeadsetKey::Toggle);
    flush_tasks().await;
    assert!(!harness.player.now().playing);

    *gate.take.lock().unwrap() = false;
    harness.events_tx.send(MediaKeyEvent::Toggle).unwrap();
    flush_tasks().await;
    assert!(harness.player.now().playing);

    harness
        .events_tx
        .send(MediaKeyEvent::Seek(Duration::from_secs(5)))
        .unwrap();
    flush_tasks().await;
    assert_eq!(gate.seen.lock().unwrap().len(), 2);

    harness.handle.set_headset(None);
    harness.events_tx.send(MediaKeyEvent::Toggle).unwrap();
    flush_tasks().await;
    assert!(!harness.player.now().playing);
    assert_eq!(gate.seen.lock().unwrap().len(), 2);
}
