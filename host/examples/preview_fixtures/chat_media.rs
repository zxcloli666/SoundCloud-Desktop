use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use image::{ImageFormat, Rgb, RgbImage};
use sc_chat::media::prepare_image;
use sc_chat::sc_chat_wire::proto::Attachment;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use uuid::Uuid;

pub const MEDIA_IMG_BASE: u128 = 0xAA00_0000;
pub const MEDIA_THUMB_BASE: u128 = 0xAB00_0000;
pub const STORAGE_ITEM_COUNT: usize = 2_000;

pub struct PreparedSample {
    pub png: Vec<u8>,
    pub image_cipher: Vec<u8>,
    pub thumb_cipher: Vec<u8>,
    pub attachment: Attachment,
}

static SAMPLES: OnceLock<Vec<PreparedSample>> = OnceLock::new();

const PALETTES: [([u8; 3], [u8; 3], [u8; 3]); 6] = [
    ([255, 114, 62], [198, 46, 134], [28, 22, 68]),
    ([24, 186, 162], [38, 124, 208], [16, 26, 48]),
    ([132, 74, 244], [34, 211, 238], [18, 16, 42]),
    ([245, 166, 56], [202, 74, 52], [36, 20, 24]),
    ([96, 165, 250], [167, 139, 250], [15, 23, 42]),
    ([244, 114, 182], [251, 146, 60], [49, 24, 58]),
];

const SIZES: [(u32, u32); 6] = [
    (1200, 840),
    (960, 1200),
    (1280, 720),
    (1024, 1024),
    (1120, 780),
    (840, 1120),
];

fn make_artwork_png(idx: usize) -> Vec<u8> {
    let (a, b, c) = PALETTES[idx % PALETTES.len()];
    let (w, h) = SIZES[idx % SIZES.len()];
    let mut img = RgbImage::new(w, h);
    let cx = (w as f32) * (0.32 + 0.08 * (idx % 5) as f32);
    let cy = (h as f32) * (0.36 + 0.07 * (idx % 3) as f32);
    let radius = (w.min(h) as f32) * 0.62;
    for y in 0..h {
        let ty = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let tx = x as f32 / (w - 1) as f32;
            let dx = (x as f32 - cx) / radius;
            let dy = (y as f32 - cy) / radius;
            let dist = (dx * dx + dy * dy).sqrt();
            let glow = (1.0 - dist).clamp(0.0, 1.0).powf(1.8);
            let ring = (1.0 - ((dist - 0.58).abs() * 14.0)).clamp(0.0, 1.0) * 0.35;
            let mix = (tx * 0.55 + ty * 0.45).clamp(0.0, 1.0);
            let mut rgb = [0u8; 3];
            for ch in 0..3 {
                let base = b[ch] as f32 * (1.0 - mix) + c[ch] as f32 * mix;
                let lit = base * (1.0 - glow) + a[ch] as f32 * glow + 255.0 * ring;
                rgb[ch] = lit.clamp(0.0, 255.0) as u8;
            }
            img.put_pixel(x, y, Rgb(rgb));
        }
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

pub fn samples() -> &'static [PreparedSample] {
    SAMPLES.get_or_init(|| {
        (0..PALETTES.len())
            .map(|idx| {
                let png = make_artwork_png(idx);
                let prep = prepare_image(&png).expect("prepare preview image");
                PreparedSample {
                    png,
                    image_cipher: prep.image,
                    thumb_cipher: prep.thumb,
                    attachment: prep.attachment,
                }
            })
            .collect()
    })
}

pub fn sample_png_bytes(idx: usize) -> Vec<u8> {
    let list = samples();
    list[idx % list.len()].png.clone()
}

pub fn media_uuid(n: usize) -> Uuid {
    Uuid::from_u128(MEDIA_IMG_BASE + n as u128)
}

pub fn thumb_uuid(n: usize) -> Uuid {
    Uuid::from_u128(MEDIA_THUMB_BASE + n as u128)
}

pub fn attachment_for(n: usize) -> Attachment {
    let list = samples();
    let sample = &list[n % list.len()];
    let mut att = sample.attachment.clone();
    att.media_id = media_uuid(n).to_string();
    if let Some(thumb) = att.thumb.as_mut() {
        thumb.media_id = thumb_uuid(n).to_string();
    }
    att
}

struct BucketState {
    uploaded: Mutex<HashMap<Uuid, Vec<u8>>>,
    hold: AtomicBool,
    slow_ms: AtomicU64,
    release: Notify,
}

pub struct MediaBucket {
    pub base: String,
    state: Arc<BucketState>,
}

impl MediaBucket {
    pub async fn start() -> Self {
        let _ = samples();
        let state = Arc::new(BucketState {
            uploaded: Mutex::new(HashMap::new()),
            hold: AtomicBool::new(false),
            slow_ms: AtomicU64::new(0),
            release: Notify::new(),
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let serving = state.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let s = serving.clone();
                tokio::spawn(async move {
                    serve_bucket_conn(socket, s).await;
                });
            }
        });
        Self { base, state }
    }

    pub fn url(&self, id: Uuid) -> String {
        format!("{}/obj/{id}", self.base)
    }

    pub fn set_hold(&self, on: bool) {
        self.state.hold.store(on, Ordering::SeqCst);
        if !on {
            self.state.release.notify_waiters();
        }
    }

    pub fn set_slow_ms(&self, ms: u64) {
        self.state.slow_ms.store(ms, Ordering::SeqCst);
    }

    pub fn uploaded_count(&self) -> usize {
        self.state.uploaded.lock().unwrap().len()
    }
}

fn seeded_blob(id: Uuid) -> Option<Vec<u8>> {
    let raw = id.as_u128();
    let list = samples();
    if raw >= MEDIA_IMG_BASE && raw < MEDIA_IMG_BASE + (STORAGE_ITEM_COUNT as u128 + 64) {
        let idx = (raw - MEDIA_IMG_BASE) as usize;
        return Some(list[idx % list.len()].image_cipher.clone());
    }
    if raw >= MEDIA_THUMB_BASE && raw < MEDIA_THUMB_BASE + (STORAGE_ITEM_COUNT as u128 + 64) {
        let idx = (raw - MEDIA_THUMB_BASE) as usize;
        return Some(list[idx % list.len()].thumb_cipher.clone());
    }
    None
}

async fn serve_bucket_conn(mut socket: TcpStream, state: Arc<BucketState>) {
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    let head_end = loop {
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        let Ok(n) = socket.read(&mut buf).await else {
            return;
        };
        if n == 0 {
            return;
        }
        raw.extend_from_slice(&buf[..n]);
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
    let first = head.lines().next().unwrap_or_default();
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    let id = path
        .strip_prefix("/obj/")
        .and_then(|s| Uuid::parse_str(s).ok());
    let content_len = head
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0);

    match (method, id) {
        ("GET", Some(id)) => {
            let blob = state
                .uploaded
                .lock()
                .unwrap()
                .get(&id)
                .cloned()
                .or_else(|| seeded_blob(id));
            match blob {
                Some(bytes) => write_resp(&mut socket, 200, &bytes).await,
                None => write_resp(&mut socket, 404, b"").await,
            }
        }
        ("PUT", Some(id)) => {
            let mut body = raw[head_end + 4..].to_vec();
            let slow = state.slow_ms.load(Ordering::SeqCst);
            while body.len() < content_len {
                if state.hold.load(Ordering::SeqCst) {
                    state.release.notified().await;
                }
                if slow > 0 {
                    tokio::time::sleep(Duration::from_millis(slow)).await;
                }
                let Ok(n) = socket.read(&mut buf).await else {
                    return;
                };
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&buf[..n]);
            }
            if state.hold.load(Ordering::SeqCst) {
                state.release.notified().await;
            }
            body.truncate(content_len);
            state.uploaded.lock().unwrap().insert(id, body);
            write_resp(&mut socket, 200, b"").await;
        }
        _ => write_resp(&mut socket, 404, b"").await,
    }
}

async fn write_resp(socket: &mut TcpStream, status: u16, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status} OK\r\ncontent-type: application/octet-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    let _ = socket.write_all(head.as_bytes()).await;
    let _ = socket.write_all(body).await;
    let _ = socket.shutdown().await;
}
