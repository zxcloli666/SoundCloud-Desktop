use std::f32::consts::TAU;

use crate::decode::Bytes;

const RATE: u32 = 44_100;

pub fn wav(seconds: f32, frequency: f32, amplitude: f32) -> Bytes {
    let frames = (RATE as f32 * seconds) as usize;
    let data_len = (frames * 4) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend(b"RIFF");
    bytes.extend((36 + data_len).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 4).to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data_len.to_le_bytes());
    for frame in 0..frames {
        let value = (frame as f32 / RATE as f32 * frequency * TAU).sin() * amplitude;
        let sample = (value * i16::MAX as f32) as i16;
        bytes.extend(sample.to_le_bytes());
        bytes.extend(sample.to_le_bytes());
    }
    bytes.into()
}

pub fn silent_wav(seconds: f32) -> Bytes {
    wav(seconds, 0.0, 0.0)
}
