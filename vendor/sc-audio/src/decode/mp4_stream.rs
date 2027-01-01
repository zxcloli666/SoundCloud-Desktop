use std::io::{self, Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;
use symphonia::core::audio::{AudioBufferRef, SampleBuffer, SignalSpec};
use symphonia::core::codecs::{CODEC_TYPE_NULL, Decoder, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, SeekedTo};
use symphonia::core::io::{MediaSource, MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units;

use super::stream::SeekableStream;
use crate::error::Error;
use crate::types::{ChannelCount, SampleRate};

struct ToggleSeekSource {
    inner: SeekableStream,
    byte_len: Option<u64>,
    seekable: Arc<AtomicBool>,
}

impl Read for ToggleSeekSource {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl Seek for ToggleSeekSource {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

impl MediaSource for ToggleSeekSource {
    fn is_seekable(&self) -> bool {
        self.seekable.load(Ordering::Acquire)
    }

    fn byte_len(&self) -> Option<u64> {
        self.byte_len
    }
}

pub(super) struct FaststartMp4Source {
    decoder: Box<dyn Decoder>,
    format: Box<dyn FormatReader>,
    buffer: SampleBuffer<f32>,
    spec: SignalSpec,
    offset: usize,
    total_duration: Option<Duration>,
}

impl FaststartMp4Source {
    pub(super) fn open(
        reader: SeekableStream,
        byte_len: Option<u64>,
        allow_seek: bool,
    ) -> Result<Self, Error> {
        let seekable = Arc::new(AtomicBool::new(false));
        let source = ToggleSeekSource {
            inner: reader,
            byte_len,
            seekable: Arc::clone(&seekable),
        };
        let mss = MediaSourceStream::new(Box::new(source), MediaSourceStreamOptions::default());
        let mut hint = Hint::new();
        hint.mime_type("audio/mp4");
        let format_opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let mut probed = symphonia::default::get_probe()
            .format(&hint, mss, &format_opts, &MetadataOptions::default())
            .map_err(|error| Error::Decode(error.to_string()))?;

        seekable.store(allow_seek, Ordering::Release);

        let track = probed
            .format
            .tracks()
            .iter()
            .find(|track| track.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or_else(|| Error::Decode("no supported audio track".into()))?;
        let track_id = track.id;
        let codec_params = track.codec_params.clone();
        let total_duration = codec_params
            .time_base
            .zip(codec_params.n_frames)
            .map(|(base, frames)| Duration::from(base.calc_time(frames)))
            .filter(|duration| !duration.is_zero());

        let mut decoder = symphonia::default::get_codecs()
            .make(&codec_params, &DecoderOptions::default())
            .map_err(|error| Error::Decode(error.to_string()))?;

        let decoded = loop {
            let packet = match probed.format.next_packet() {
                Ok(packet) => packet,
                Err(SymphoniaError::IoError(_)) => break decoder.last_decoded(),
                Err(error) => return Err(Error::Decode(error.to_string())),
            };
            if packet.track_id() != track_id {
                continue;
            }
            match decoder.decode(&packet) {
                Ok(decoded) => break decoded,
                Err(SymphoniaError::DecodeError(_)) => continue,
                Err(error) => return Err(Error::Decode(error.to_string())),
            }
        };
        let spec = *decoded.spec();
        let buffer = copy_buffer(decoded, &spec);

        Ok(Self {
            decoder,
            format: probed.format,
            buffer,
            spec,
            offset: 0,
            total_duration,
        })
    }

    fn refine_position(&mut self, seek_res: SeekedTo) {
        let Some(base) = self.decoder.codec_params().time_base else {
            return;
        };
        let delta =
            Duration::from(base.calc_time(seek_res.required_ts.saturating_sub(seek_res.actual_ts)));
        let ch = self.spec.channels.count().max(1);
        let mut skip = (delta.as_secs_f32() * self.spec.rate as f32 * ch as f32).ceil() as usize;
        skip -= skip % ch;
        for _ in 0..skip {
            if self.next().is_none() {
                break;
            }
        }
    }
}

fn copy_buffer(decoded: AudioBufferRef<'_>, spec: &SignalSpec) -> SampleBuffer<f32> {
    let mut buffer =
        SampleBuffer::<f32>::new(units::Duration::from(decoded.capacity() as u64), *spec);
    buffer.copy_interleaved_ref(decoded);
    buffer
}

impl Iterator for FaststartMp4Source {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.offset >= self.buffer.len() {
            let decoded = loop {
                let packet = self.format.next_packet().ok()?;
                match self.decoder.decode(&packet) {
                    Ok(decoded) if decoded.frames() > 0 => break decoded,
                    Ok(_) | Err(SymphoniaError::DecodeError(_)) => continue,
                    Err(_) => return None,
                }
            };
            self.spec = *decoded.spec();
            self.buffer = copy_buffer(decoded, &self.spec);
            self.offset = 0;
        }
        let sample = *self.buffer.samples().get(self.offset)?;
        self.offset += 1;
        Some(sample)
    }
}

impl Source for FaststartMp4Source {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.buffer.len())
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(self.spec.channels.count().max(1) as u16).unwrap()
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(self.spec.rate.max(1)).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let target = self.total_duration.map_or(pos, |total| pos.min(total));
        let ch = self.channels().get() as usize;
        let active_channel = self.offset % ch;
        let seek_res = self
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time: target.into(),
                    track_id: None,
                },
            )
            .map_err(|_| SeekError::NotSupported {
                underlying_source: "isomp4 seek failed",
            })?;
        self.decoder.reset();
        self.offset = usize::MAX;
        self.refine_position(seek_res);
        for _ in 0..active_channel {
            self.next();
        }
        Ok(())
    }
}
