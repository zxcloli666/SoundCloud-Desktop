use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};

use crate::error::{CaptureError, ErrorCode};

use super::{Msg, SourceCtx};

pub fn run(ctx: SourceCtx) {
    let device_id = ctx.device.id.clone();
    let input = ctx.input;
    let out = ctx.out;
    let stream = match crate::cpal_host::run(move || open(&device_id, input, out)) {
        Some(Ok(stream)) => stream,
        Some(Err(error)) => {
            let _ = ctx.ready.send(Err(error.for_input(&ctx.device.id)));
            return;
        }
        None => {
            let error = CaptureError::new(ErrorCode::Other, "audio worker stopped");
            let _ = ctx.ready.send(Err(error.for_input(&ctx.device.id)));
            return;
        }
    };
    let _ = ctx.ready.send(Ok(()));
    while !ctx.stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(stream);
}

fn open(device_id: &str, input: usize, out: Sender<Msg>) -> Result<Stream, CaptureError> {
    let host = cpal::default_host();
    let lost = |detail: String| CaptureError::new(ErrorCode::MicLost, detail);
    let id: cpal::DeviceId = device_id.parse().map_err(|e| lost(format!("{e}")))?;
    let device = host
        .device_by_id(&id)
        .ok_or_else(|| lost("device not found".into()))?;
    let supported = device
        .default_input_config()
        .map_err(|e| CaptureError::classify(&e.to_string()))?;
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, input, out),
        SampleFormat::I16 => build::<i16>(&device, &config, input, out),
        SampleFormat::U16 => build::<u16>(&device, &config, input, out),
        SampleFormat::I32 => build::<i32>(&device, &config, input, out),
        other => Err(CaptureError::new(
            ErrorCode::Other,
            format!("sample format {other:?}"),
        )),
    }?;
    stream.play()?;
    Ok(stream)
}

fn build<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    input: usize,
    out: Sender<Msg>,
) -> Result<Stream, CaptureError>
where
    T: SizedSample,
    f32: cpal::FromSample<T>,
{
    let channels = config.channels.max(1) as usize;
    let rate = config.sample_rate;
    let data_tx = out.clone();
    let error_tx = out;
    let scale = 1.0 / channels as f32;
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _| {
            let samples = data
                .chunks_exact(channels)
                .map(|f| f.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() * scale)
                .collect();
            let _ = data_tx.send(Msg::Chunk {
                input,
                samples,
                rate,
            });
        },
        move |error| {
            let _ = error_tx.send(Msg::Lost {
                input,
                error: CaptureError::from(error),
            });
        },
        None,
    )?;
    Ok(stream)
}
