use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use rodio::source::SineWave;

use super::seek::{InPlaceSeek, SeekSource};

const BOUND: Duration = Duration::from_secs(3);

#[test]
fn held_slot_refuses_in_place_seek_instead_of_waiting_for_a_paused_source() {
    let (source, _guard, control) = SeekSource::wrap(SineWave::new(440.0), ());
    control.hold();
    let (tx, rx) = mpsc::channel();
    let seeker = control.clone();
    thread::spawn(move || {
        let refused = matches!(
            seeker.try_seek(Duration::from_secs(1)),
            InPlaceSeek::Unavailable
        );
        let _ = tx.send(refused);
    });
    assert!(
        rx.recv_timeout(BOUND)
            .expect("in-place seek waited on a held slot")
    );
    drop(source);
}

#[test]
fn released_slot_takes_in_place_seeks_again() {
    let (mut source, _guard, control) = SeekSource::wrap(SineWave::new(440.0), ());
    control.hold();
    control.release();
    let (tx, rx) = mpsc::channel();
    let seeker = control.clone();
    thread::spawn(move || {
        let landed = matches!(
            seeker.try_seek(Duration::from_millis(500)),
            InPlaceSeek::Done(Ok(()))
        );
        let _ = tx.send(landed);
    });
    let deadline = Instant::now() + BOUND;
    let landed = loop {
        source.next();
        if let Ok(landed) = rx.try_recv() {
            break landed;
        }
        assert!(Instant::now() < deadline, "released seek never landed");
        thread::yield_now();
    };
    assert!(landed);
}
