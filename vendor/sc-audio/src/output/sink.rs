use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{BufferSize, FromSample, SampleFormat, SizedSample, StreamConfig};
use rodio::mixer::Mixer;
use rodio::stream::DeviceSinkError;
use sc_audio_diag::{AudioStats, WavTap};

use crate::clock::{AudioClock, BufferRecord};
use crate::master::{Master, Render};

const INTERACTIVE_BUFFERS_PER_SEC: u32 = 20;
const LOW_POWER_BUFFERS_PER_SEC: u32 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PowerMode {
    #[default]
    Interactive,
    LowPower,
}

#[derive(Clone, Copy, Debug)]
pub struct OutputTick {
    pub at: Instant,
    pub unix_ms: f64,
    pub latency_secs: f64,
    pub frames: usize,
    pub sample_rate: u32,
    pub source_before: f64,
    pub source_after: f64,
}

pub type OutputProbe = Arc<dyn Fn(OutputTick) + Send + Sync>;

#[derive(Clone)]
pub struct ClockHooks {
    pub clock: Arc<AudioClock>,
    pub speed_bits: Arc<AtomicU64>,
    pub probe: Option<OutputProbe>,
    pub stats: Arc<AudioStats>,
    pub wav_tap: Arc<WavTap>,
}

pub struct DeviceSink {
    mixer: Mixer,
    voice: Mixer,
    config: SinkConfig,
    _stream: cpal::Stream,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SinkConfig {
    pub channels: u16,
    pub sample_rate: u32,
    pub sample_format: SampleFormat,
    pub buffer_size: BufferSize,
}

impl DeviceSink {
    pub fn mixer(&self) -> &Mixer {
        &self.mixer
    }

    pub fn voice(&self) -> &Mixer {
        &self.voice
    }

    pub fn config(&self) -> &SinkConfig {
        &self.config
    }
}

pub fn device_config(
    device: &cpal::Device,
    power_mode: PowerMode,
) -> Result<SinkConfig, DeviceSinkError> {
    let config = device
        .default_output_config()
        .map_err(DeviceSinkError::DefaultSinkConfigError)?;
    let buffers_per_sec = match power_mode {
        PowerMode::Interactive => INTERACTIVE_BUFFERS_PER_SEC,
        PowerMode::LowPower => LOW_POWER_BUFFERS_PER_SEC,
    };
    Ok(SinkConfig {
        channels: config.channels(),
        sample_rate: config.sample_rate(),
        sample_format: config.sample_format(),
        buffer_size: BufferSize::Fixed(buffer_frames_for(config.sample_rate(), buffers_per_sec)),
    })
}

fn buffer_frames_for(sample_rate: u32, buffers_per_sec: u32) -> u32 {
    let frames = sample_rate / buffers_per_sec.max(1);
    if frames <= 1 {
        return 1;
    }
    let above = frames.next_power_of_two();
    let below = above >> 1;
    if frames - below <= above - frames {
        below
    } else {
        above
    }
}

pub fn open<E>(
    device: &cpal::Device,
    config: SinkConfig,
    master: &Arc<Master>,
    hooks: ClockHooks,
    error_callback: E,
) -> Result<DeviceSink, DeviceSinkError>
where
    E: FnMut(cpal::StreamError) + Send + 'static,
{
    let channels = NonZero::new(config.channels).ok_or(DeviceSinkError::NoDevice)?;
    let sample_rate = NonZero::new(config.sample_rate).ok_or(DeviceSinkError::NoDevice)?;
    let (mixer, music) = rodio::mixer::mixer(channels, sample_rate);
    let (voice, speech) = rodio::mixer::mixer(channels, sample_rate);
    let render = Render::new(master.clone(), music, speech);
    let stream = match config.sample_format {
        SampleFormat::F32 => build::<f32, E>(device, &config, render, hooks, error_callback),
        SampleFormat::F64 => build::<f64, E>(device, &config, render, hooks, error_callback),
        SampleFormat::I8 => build::<i8, E>(device, &config, render, hooks, error_callback),
        SampleFormat::I16 => build::<i16, E>(device, &config, render, hooks, error_callback),
        SampleFormat::I24 => build::<cpal::I24, E>(device, &config, render, hooks, error_callback),
        SampleFormat::I32 => build::<i32, E>(device, &config, render, hooks, error_callback),
        SampleFormat::I64 => build::<i64, E>(device, &config, render, hooks, error_callback),
        SampleFormat::U8 => build::<u8, E>(device, &config, render, hooks, error_callback),
        SampleFormat::U16 => build::<u16, E>(device, &config, render, hooks, error_callback),
        SampleFormat::U24 => build::<cpal::U24, E>(device, &config, render, hooks, error_callback),
        SampleFormat::U32 => build::<u32, E>(device, &config, render, hooks, error_callback),
        SampleFormat::U64 => build::<u64, E>(device, &config, render, hooks, error_callback),
        _ => return Err(DeviceSinkError::UnsupportedSampleFormat),
    }
    .map_err(DeviceSinkError::BuildError)?;
    stream.play().map_err(DeviceSinkError::PlayError)?;
    Ok(DeviceSink {
        mixer,
        voice,
        config,
        _stream: stream,
    })
}

fn build<T, E>(
    device: &cpal::Device,
    config: &SinkConfig,
    mut render: Render,
    hooks: ClockHooks,
    error_callback: E,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: SizedSample + FromSample<f32>,
    E: FnMut(cpal::StreamError) + Send + 'static,
{
    let stream_config = StreamConfig {
        channels: config.channels,
        sample_rate: config.sample_rate,
        buffer_size: config.buffer_size,
    };
    let channels = usize::from(config.channels.max(1));
    let sample_rate = config.sample_rate;
    let lookahead_secs = render.lookahead_secs();
    let budget_us = match config.buffer_size {
        BufferSize::Fixed(frames) => {
            ((u64::from(frames) * 1_000_000) / u64::from(sample_rate.max(1))).max(1)
        }
        BufferSize::Default => 50_000,
    };
    hooks
        .stats
        .set_output_format(sample_rate, config.channels, budget_us);
    device.build_output_stream::<T, _, _>(
        &stream_config,
        move |data, info| {
            let cb_at = Instant::now();
            let clock = &hooks.clock;
            let active_before = clock.active_id.load(Ordering::Acquire);
            let seek_seq_before = clock.seek_seq.load(Ordering::Acquire);
            let source_before = f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
            let metrics = render.fill_measured(data, Some(&hooks.wav_tap));
            let elapsed_us = cb_at.elapsed().as_micros() as u64;
            let active_after = clock.active_id.load(Ordering::Acquire);
            let seek_seq_after = clock.seek_seq.load(Ordering::Acquire);
            let source_after = f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
            let seek_pos = f64::from_bits(clock.seek_pos_bits.load(Ordering::Relaxed));
            let rate = f64::from_bits(hooks.speed_bits.load(Ordering::Relaxed)).clamp(0.5, 2.0);
            let frames = data.len() / channels;
            hooks.stats.record_callback(
                frames as u64,
                elapsed_us,
                metrics.peak_l,
                metrics.peak_r,
                metrics.limiter_gr_db,
                metrics.clips,
            );
            let buf_dur = frames as f64 / f64::from(sample_rate.max(1));
            let ts = info.timestamp();
            #[cfg(target_os = "android")]
            let latency_secs = {
                // cpal's AAudio backend reports callback and playback timestamps
                // from different clocks, so subtracting them yields system uptime.
                // Use the buffer duration as a close estimate of output latency.
                let _ = &ts;
                buf_dur + 0.0015
            };
            #[cfg(not(target_os = "android"))]
            let latency_secs = ts
                .playback
                .duration_since(&ts.callback)
                .map_or(0.0, |d| d.as_secs_f64());
            clock.record_buffer(BufferRecord {
                cb_at,
                latency_secs,
                lookahead_secs,
                buf_dur,
                active_before,
                active_after,
                source_before,
                source_after,
                seek_seq_before,
                seek_seq_after,
                seek_pos,
                rate,
            });
            if let Some(probe) = &hooks.probe {
                let unix_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
                probe(OutputTick {
                    at: cb_at,
                    unix_ms,
                    latency_secs,
                    frames,
                    sample_rate,
                    source_before,
                    source_after,
                });
            }
        },
        error_callback,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::{INTERACTIVE_BUFFERS_PER_SEC, buffer_frames_for};

    fn buffer_frames(sample_rate: u32) -> u32 {
        buffer_frames_for(sample_rate, INTERACTIVE_BUFFERS_PER_SEC)
    }

    #[test]
    fn buffer_is_the_power_of_two_nearest_to_50_ms() {
        assert_eq!(buffer_frames(44_100), 2048);
        assert_eq!(buffer_frames(48_000), 2048);
        assert_eq!(buffer_frames(88_200), 4096);
        assert_eq!(buffer_frames(96_000), 4096);
        assert_eq!(buffer_frames(192_000), 8192);
        assert_eq!(buffer_frames(22_050), 1024);
        assert_eq!(buffer_frames(8_000), 512);
        assert_eq!(buffer_frames(20), 1);
    }
}
