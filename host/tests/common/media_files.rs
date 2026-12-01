use std::f32::consts::TAU;

pub fn wav_bytes(seconds: f32) -> Vec<u8> {
    let rate: u32 = 22_050;
    let frames = (rate as f32 * seconds).round() as usize;
    let data_bytes = (frames * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..frames {
        let t = i as f32 / rate as f32;
        let sample = ((t * 440.0 * TAU).sin() * 12000.0) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

pub fn minimal_png() -> Vec<u8> {
    vec![
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08, 0xd7, 0x63, 0xf8,
        0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d, 0xb0, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ]
}

pub fn flac_bytes(
    sample_rate: u32,
    total_samples: u64,
    comments: &[(&str, &str)],
    cover_png: Option<&[u8]>,
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"fLaC");

    let mut streaminfo = [0u8; 34];
    streaminfo[0..2].copy_from_slice(&4096u16.to_be_bytes());
    streaminfo[2..4].copy_from_slice(&4096u16.to_be_bytes());
    let packed: u64 = ((sample_rate as u64 & 0x000f_ffff) << 44)
        | (15u64 << 36)
        | (total_samples & 0x000f_ffff_ffff);
    streaminfo[10..18].copy_from_slice(&packed.to_be_bytes());

    let has_comments = !comments.is_empty();
    let has_cover = cover_png.is_some();

    push_flac_block(&mut out, 0, !has_comments && !has_cover, &streaminfo);

    if has_comments {
        let mut vc = Vec::new();
        let vendor = b"sc-local";
        vc.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        vc.extend_from_slice(vendor);
        vc.extend_from_slice(&(comments.len() as u32).to_le_bytes());
        for (k, v) in comments {
            let entry = format!("{k}={v}");
            vc.extend_from_slice(&(entry.len() as u32).to_le_bytes());
            vc.extend_from_slice(entry.as_bytes());
        }
        push_flac_block(&mut out, 4, !has_cover, &vc);
    }

    if let Some(png) = cover_png {
        let mut pic = Vec::new();
        pic.extend_from_slice(&3u32.to_be_bytes());
        let mime = b"image/png";
        pic.extend_from_slice(&(mime.len() as u32).to_be_bytes());
        pic.extend_from_slice(mime);
        pic.extend_from_slice(&0u32.to_be_bytes());
        pic.extend_from_slice(&1u32.to_be_bytes());
        pic.extend_from_slice(&1u32.to_be_bytes());
        pic.extend_from_slice(&24u32.to_be_bytes());
        pic.extend_from_slice(&0u32.to_be_bytes());
        pic.extend_from_slice(&(png.len() as u32).to_be_bytes());
        pic.extend_from_slice(png);
        push_flac_block(&mut out, 6, true, &pic);
    }

    let frame_header = [0xffu8, 0xf8, 0x19, 0x08, 0x00];
    let mut frame = Vec::from(frame_header);
    frame.push(crc8(&frame_header));
    frame.extend_from_slice(&[0x00, 0x00, 0x00]);
    let crc = crc16(&frame);
    frame.extend_from_slice(&crc.to_be_bytes());
    out.extend_from_slice(&frame);

    out
}

fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    crc
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x8005
            } else {
                crc << 1
            };
        }
    }
    crc
}

fn push_flac_block(out: &mut Vec<u8>, kind: u8, last: bool, payload: &[u8]) {
    let header = if last { kind | 0x80 } else { kind };
    out.push(header);
    let len = payload.len() as u32;
    out.push(((len >> 16) & 0xff) as u8);
    out.push(((len >> 8) & 0xff) as u8);
    out.push((len & 0xff) as u8);
    out.extend_from_slice(payload);
}
