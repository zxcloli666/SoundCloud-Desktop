use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::{ImageFormat, Rgba, RgbaImage};
use serde_json::json;
use sha2::{Digest, Sha256};

pub fn waveform_json(url: &str) -> String {
    let mut seed: u64 = 0xcbf29ce484222325;
    for b in url.bytes() {
        seed ^= u64::from(b);
        seed = seed.wrapping_mul(0x100000001b3);
    }
    let samples: Vec<u32> = (0..1800)
        .map(|i| {
            let phase = (i as f64) / 1800.0;
            let env = (phase * std::f64::consts::PI).sin().powf(0.55);
            let beat = ((phase * 38.0).sin() * 0.5 + 0.5) * 0.45;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let noise = ((seed >> 33) as f64) / (u32::MAX as f64) * 0.45;
            ((24.0 + (env * 0.5 + beat + noise) * 102.0).clamp(16.0, 138.0)) as u32
        })
        .collect();
    json!({
        "width": 1800,
        "height": 140,
        "samples": samples,
    })
    .to_string()
}

pub fn write_cover(images_dir: &Path, url: &str, palette: ([u8; 3], [u8; 3], [u8; 3])) {
    let key = hex::encode(Sha256::digest(url.as_bytes()));
    let dir = images_dir.join(&key[..2]);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(&key), render_cover(palette)).unwrap();
}

pub fn wav(samples: u32) -> String {
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.reserve(samples as usize);
    let cycle_len = (samples as usize).min(16_000);
    let mut cycle = Vec::with_capacity(cycle_len);
    let mut rng: u32 = 0x1234_5678;
    for i in 0..cycle_len {
        let t = i as f32 / 8000.0;
        let beat = 0.6 + 0.4 * (t * 2.0 * std::f32::consts::PI * 2.0).sin();
        let sweep = 0.5 + 0.5 * (t * 2.0 * std::f32::consts::PI * 0.5).cos();
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((rng >> 24) as f32 / 255.0 - 0.5) * 0.28;
        let wave = (t * 2.0 * std::f32::consts::PI * 74.0).sin() * 0.34
            + (t * 2.0 * std::f32::consts::PI * 148.0).sin() * 0.24
            + (t * 2.0 * std::f32::consts::PI * 310.0).sin() * 0.20 * sweep
            + (t * 2.0 * std::f32::consts::PI * 640.0).sin() * 0.16
            + (t * 2.0 * std::f32::consts::PI * 1180.0).sin() * 0.14 * beat
            + (t * 2.0 * std::f32::consts::PI * 2240.0).sin() * 0.10 * sweep
            + noise;
        cycle.push((64.0 + wave * beat * 50.0).round().clamp(12.0, 118.0) as u8);
    }
    let mut left = samples as usize;
    while left > 0 {
        let take = left.min(cycle.len());
        bytes.extend_from_slice(&cycle[..take]);
        left -= take;
    }
    String::from_utf8(bytes).expect("ascii wav bytes")
}

pub fn render_cover(palette: ([u8; 3], [u8; 3], [u8; 3])) -> Vec<u8> {
    let size = 96u32;
    let mut img = RgbaImage::new(size, size);
    let (a, b, c) = palette;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 / size as f32;
            let fy = y as f32 / size as f32;
            let t = (fx * 0.55 + fy * 0.45).clamp(0.0, 1.0);
            let glow = ((fx - 0.65).powi(2) + (fy - 0.32).powi(2)).sqrt();
            let mix = (1.0 - glow * 1.9).clamp(0.0, 1.0);
            let ch = |i: usize| -> u8 {
                let base = (a[i] as f32) * (1.0 - t) + (c[i] as f32) * t;
                let lit = base * (1.0 - mix * 0.45) + (b[i] as f32) * (mix * 0.45);
                lit.clamp(0.0, 255.0) as u8
            };
            img.put_pixel(x, y, Rgba([ch(0), ch(1), ch(2), 255]));
        }
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}
