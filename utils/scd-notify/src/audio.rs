use std::io::Cursor;
use std::sync::OnceLock;
use std::sync::mpsc::{self, SyncSender};
use std::time::{Duration, Instant};

use rodio::DeviceSinkBuilder;
use sc_notify::SoundKind;

const REBOUND_MP3: &[u8] = include_bytes!("../assets/rebound.mp3");
const MIN_GAP: Duration = Duration::from_millis(150);

#[cfg(test)]
pub(crate) fn decode_rebound() -> Result<u32, rodio::decoder::DecoderError> {
    use rodio::Source;
    let decoder = rodio::Decoder::new(Cursor::new(REBOUND_MP3))?;
    Ok(decoder.sample_rate().get())
}

static SENDER: OnceLock<Option<SyncSender<()>>> = OnceLock::new();

pub(crate) fn play(kind: SoundKind) {
    if matches!(kind, SoundKind::Silent) {
        return;
    }
    if let Some(tx) = sender() {
        let _ = tx.try_send(());
    }
}

fn sender() -> Option<&'static SyncSender<()>> {
    SENDER
        .get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel::<()>(1);
            let spawned = std::thread::Builder::new()
                .name("scd-notify-audio".into())
                .spawn(move || worker(rx));
            match spawned {
                Ok(_) => Some(tx),
                Err(error) => {
                    tracing::warn!(%error, "notification audio thread failed to start");
                    None
                }
            }
        })
        .as_ref()
}

fn worker(rx: mpsc::Receiver<()>) {
    let mut last = Option::<Instant>::None;
    while rx.recv().is_ok() {
        while rx.try_recv().is_ok() {}
        if let Some(prev) = last
            && prev.elapsed() < MIN_GAP
        {
            continue;
        }
        last = Some(Instant::now());
        play_once();
    }
}

fn play_once() {
    let sink = match DeviceSinkBuilder::open_default_sink() {
        Ok(sink) => sink,
        Err(error) => {
            tracing::warn!(%error, "notification audio output unavailable");
            return;
        }
    };
    let player = match rodio::play(sink.mixer(), Cursor::new(REBOUND_MP3)) {
        Ok(player) => player,
        Err(error) => {
            tracing::warn!(%error, "notification audio decode failed");
            return;
        }
    };
    player.sleep_until_end();
}
