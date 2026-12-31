use std::io;
#[cfg(feature = "decode-opus")]
use std::io::Cursor;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

#[cfg(feature = "decode-opus")]
use ogg::writing::{PacketWriteEndInfo, PacketWriter};
use tokio::sync::watch;

use super::stream::ByteStream;

pub struct GateState {
    pub paused: bool,
    pub block_after_offset: Option<u64>,
    pub fail_after_bytes: Option<(usize, String)>,
    pub fail_now: Option<String>,
}

pub struct MockStream {
    data: Arc<[u8]>,
    supports_range: bool,
    report_len: bool,
    expected_duration: Option<Duration>,
    chunk_cap: Option<usize>,
    reads: Mutex<Vec<(u64, usize)>>,
    total_bytes_read: AtomicUsize,
    cancelled_reads: AtomicUsize,
    blocked_readers: AtomicUsize,
    gate: (Mutex<GateState>, Condvar),
    complete_tx: watch::Sender<Option<Result<PathBuf, String>>>,
    complete_rx: Option<watch::Receiver<Option<Result<PathBuf, String>>>>,
}

impl MockStream {
    pub fn new(data: Vec<u8>) -> Arc<Self> {
        let (tx, rx) = watch::channel(None);
        Arc::new(Self {
            data: data.into(),
            supports_range: true,
            report_len: true,
            expected_duration: None,
            chunk_cap: None,
            reads: Mutex::new(Vec::new()),
            total_bytes_read: AtomicUsize::new(0),
            cancelled_reads: AtomicUsize::new(0),
            blocked_readers: AtomicUsize::new(0),
            gate: (
                Mutex::new(GateState {
                    paused: false,
                    block_after_offset: None,
                    fail_after_bytes: None,
                    fail_now: None,
                }),
                Condvar::new(),
            ),
            complete_tx: tx,
            complete_rx: Some(rx),
        })
    }

    pub fn chunked(data: Vec<u8>, expected_duration: Option<Duration>) -> Arc<Self> {
        let (tx, _rx) = watch::channel(None);
        Arc::new(Self {
            data: data.into(),
            supports_range: false,
            report_len: false,
            expected_duration,
            chunk_cap: Some(4096),
            reads: Mutex::new(Vec::new()),
            total_bytes_read: AtomicUsize::new(0),
            cancelled_reads: AtomicUsize::new(0),
            blocked_readers: AtomicUsize::new(0),
            gate: (
                Mutex::new(GateState {
                    paused: false,
                    block_after_offset: None,
                    fail_after_bytes: None,
                    fail_now: None,
                }),
                Condvar::new(),
            ),
            complete_tx: tx,
            complete_rx: None,
        })
    }

    pub fn with_expected_duration(data: Vec<u8>, duration: Duration) -> Arc<Self> {
        let (tx, rx) = watch::channel(None);
        Arc::new(Self {
            data: data.into(),
            supports_range: true,
            report_len: true,
            expected_duration: Some(duration),
            chunk_cap: Some(8192),
            reads: Mutex::new(Vec::new()),
            total_bytes_read: AtomicUsize::new(0),
            cancelled_reads: AtomicUsize::new(0),
            blocked_readers: AtomicUsize::new(0),
            gate: (
                Mutex::new(GateState {
                    paused: false,
                    block_after_offset: None,
                    fail_after_bytes: None,
                    fail_now: None,
                }),
                Condvar::new(),
            ),
            complete_tx: tx,
            complete_rx: Some(rx),
        })
    }

    pub fn data_len(&self) -> usize {
        self.data.len()
    }

    pub fn total_bytes_read(&self) -> usize {
        self.total_bytes_read.load(Ordering::Acquire)
    }

    pub fn cancelled_reads(&self) -> usize {
        self.cancelled_reads.load(Ordering::Acquire)
    }

    pub fn blocked_readers(&self) -> usize {
        self.blocked_readers.load(Ordering::Acquire)
    }

    pub fn reads(&self) -> Vec<(u64, usize)> {
        self.reads.lock().unwrap().clone()
    }

    pub fn pause_delivery(&self) {
        let mut gate = self.gate.0.lock().unwrap();
        gate.paused = true;
    }

    pub fn resume_delivery(&self) {
        let mut gate = self.gate.0.lock().unwrap();
        gate.paused = false;
        gate.block_after_offset = None;
        self.gate.1.notify_all();
    }

    pub fn block_after(&self, offset: u64) {
        let mut gate = self.gate.0.lock().unwrap();
        gate.block_after_offset = Some(offset);
    }

    pub fn fail_after(&self, bytes: usize, message: &str) {
        let mut gate = self.gate.0.lock().unwrap();
        gate.fail_after_bytes = Some((bytes, message.to_string()));
        self.gate.1.notify_all();
    }

    pub fn complete(&self, path: PathBuf) {
        let _ = self.complete_tx.send(Some(Ok(path)));
    }
}

impl ByteStream for MockStream {
    fn total_len(&self) -> Option<u64> {
        self.report_len.then_some(self.data.len() as u64)
    }

    fn supports_range(&self) -> bool {
        self.supports_range
    }

    fn read_at(&self, offset: u64, buf: &mut [u8], cancel: &AtomicBool) -> io::Result<usize> {
        let limit_end = loop {
            if cancel.load(Ordering::Acquire) {
                self.cancelled_reads.fetch_add(1, Ordering::AcqRel);
                return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
            }
            let gate = self.gate.0.lock().unwrap();
            if let Some(msg) = &gate.fail_now {
                return Err(io::Error::new(io::ErrorKind::ConnectionReset, msg.clone()));
            }
            if let Some((limit, msg)) = &gate.fail_after_bytes
                && self.total_bytes_read.load(Ordering::Acquire) >= *limit
            {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, msg.clone()));
            }
            let blocked_by_offset = gate.block_after_offset.is_some_and(|limit| offset >= limit);
            if !gate.paused && !blocked_by_offset {
                break gate.block_after_offset;
            }
            self.blocked_readers.fetch_add(1, Ordering::AcqRel);
            let _ = self.gate.1.wait_timeout(gate, Duration::from_millis(5));
            self.blocked_readers.fetch_sub(1, Ordering::AcqRel);
        };

        let start = offset as usize;
        if start >= self.data.len() {
            return Ok(0);
        }
        let ceiling = limit_end.map_or(self.data.len(), |limit| {
            (limit as usize).min(self.data.len())
        });
        let available = ceiling.saturating_sub(start);
        let cap = self.chunk_cap.unwrap_or(usize::MAX);
        let count = buf.len().min(available).min(cap);
        buf[..count].copy_from_slice(&self.data[start..start + count]);
        self.total_bytes_read.fetch_add(count, Ordering::AcqRel);
        self.reads.lock().unwrap().push((offset, count));
        Ok(count)
    }

    fn expected_duration(&self) -> Option<Duration> {
        self.expected_duration
    }

    fn on_complete(&self) -> Option<watch::Receiver<Option<Result<PathBuf, String>>>> {
        self.complete_rx.clone()
    }
}

pub fn ffmpeg_path() -> Option<PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| {
        if let Ok(home) = std::env::var("HOME") {
            let cached =
                PathBuf::from(home).join("Library/Caches/com.soundcloud.desktop/ffmpeg/ffmpeg");
            if cached.is_file() {
                return Some(cached);
            }
        }
        Command::new("ffmpeg")
            .arg("-version")
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|_| PathBuf::from("ffmpeg"))
    })
    .clone()
}

fn run_ffmpeg(args: &[&str]) -> Vec<u8> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let bin = ffmpeg_path().expect("ffmpeg not available");
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let out_path =
        std::env::temp_dir().join(format!("sc-audio-fixture-{}-{seq}.bin", std::process::id(),));
    let mut cmd = Command::new(bin);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y"]);
    cmd.args(args);
    cmd.arg(&out_path);
    let status = cmd.status().expect("failed to execute ffmpeg");
    assert!(status.success(), "ffmpeg exited with {status}");
    let bytes = std::fs::read(&out_path).expect("failed to read ffmpeg output");
    let _ = std::fs::remove_file(&out_path);
    bytes
}

pub fn m4a_faststart_60s() -> Vec<u8> {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    DATA.get_or_init(|| {
        run_ffmpeg(&[
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:sample_rate=44100:duration=60",
            "-ac",
            "2",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
            "-f",
            "ipod",
        ])
    })
    .clone()
}

pub fn m4a_moov_end_30s() -> Vec<u8> {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    DATA.get_or_init(|| {
        run_ffmpeg(&[
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=520:sample_rate=44100:duration=30",
            "-ac",
            "2",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-f",
            "ipod",
        ])
    })
    .clone()
}

pub fn mp3_60s() -> Vec<u8> {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    DATA.get_or_init(|| {
        run_ffmpeg(&[
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:sample_rate=44100:duration=60",
            "-ac",
            "2",
            "-c:a",
            "libmp3lame",
            "-b:a",
            "192k",
            "-f",
            "mp3",
        ])
    })
    .clone()
}

#[cfg(feature = "decode-opus")]
pub fn opus_bytes(seconds: usize, amplitude: f32) -> Vec<u8> {
    const RATE: usize = 48_000;
    const PACKET_FRAMES: usize = 960;
    const PACKETS_PER_PAGE: usize = 25;
    const SERIAL: u32 = 42;

    let encoder = audiopus::coder::Encoder::new(
        audiopus::SampleRate::Hz48000,
        audiopus::Channels::Stereo,
        audiopus::Application::Audio,
    )
    .unwrap();
    let pre_skip = encoder.lookahead().unwrap() as u16;
    let mut writer = PacketWriter::new(Cursor::new(Vec::new()));

    let mut head = b"OpusHead".to_vec();
    head.extend([1, 2]);
    head.extend(pre_skip.to_le_bytes());
    head.extend((RATE as u32).to_le_bytes());
    head.extend([0, 0, 0]);
    writer
        .write_packet(head, SERIAL, PacketWriteEndInfo::EndPage, 0)
        .unwrap();
    let mut tags = b"OpusTags".to_vec();
    tags.extend([0; 8]);
    writer
        .write_packet(tags, SERIAL, PacketWriteEndInfo::EndPage, 0)
        .unwrap();

    let packets = seconds * RATE / PACKET_FRAMES;
    for index in 0..packets {
        let pcm = (0..PACKET_FRAMES)
            .flat_map(|i| {
                let t = (index * PACKET_FRAMES + i) as f32 / RATE as f32;
                let value = (std::f32::consts::TAU * 440.0 * t).sin() * amplitude;
                [value, value]
            })
            .collect::<Vec<_>>();
        let mut data = vec![0u8; 4000];
        let len = encoder.encode_float(&pcm, &mut data).unwrap();
        data.truncate(len);
        let end = if index + 1 == packets {
            PacketWriteEndInfo::EndStream
        } else if (index + 1) % PACKETS_PER_PAGE == 0 {
            PacketWriteEndInfo::EndPage
        } else {
            PacketWriteEndInfo::NormalPacket
        };
        let granule = ((index + 1) * PACKET_FRAMES) as u64;
        writer.write_packet(data, SERIAL, end, granule).unwrap();
    }
    writer.into_inner().into_inner()
}

pub fn find_top_level_box(bytes: &[u8], tag: &[u8; 4]) -> Option<usize> {
    let mut pos = 0usize;
    while pos + 8 <= bytes.len() {
        let size = u32::from_be_bytes(bytes[pos..pos + 4].try_into().ok()?) as usize;
        let kind = &bytes[pos + 4..pos + 8];
        if kind == tag {
            return Some(pos);
        }
        let step = match size {
            0 => return None,
            1 if pos + 16 <= bytes.len() => {
                u64::from_be_bytes(bytes[pos + 8..pos + 16].try_into().ok()?) as usize
            }
            n if n >= 8 => n,
            _ => return None,
        };
        pos = pos.checked_add(step)?;
    }
    None
}
