mod buffered;
mod cache;
mod input;
mod mono16k;
mod mp4;
mod mp4_stream;
mod mpeg;
mod normalization;
mod opus;
mod player;
mod resample;
#[cfg(test)]
mod resample_tests;
mod seek;
#[cfg(test)]
mod seek_tests;
mod sinc;
mod stream;
#[cfg(test)]
mod stream_test_helpers;
#[cfg(test)]
mod stream_tests;
mod stream_worker;

use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use rodio::decoder::DecoderError;
use rodio::{Decoder, Source};

use crate::error::Error;
use mpeg::is_mpeg_audio;
use opus::OpusSource;

pub use buffered::StreamHandle;
pub use cache::AnalysisCache;
pub(crate) use input::ActiveSource;
pub use input::Input;
pub use mono16k::{DecodeMonoError, MONO_16K_RATE, decode_mono_16k, decode_mono_16k_bytes};
pub use normalization::{read_cached_gain, resolve_gain_checked};
pub use opus::is_ogg_opus;
pub(crate) use player::create_player;
pub use player::{BuiltPlayer, StartAt};
pub use resample::SourceTracker;
pub use seek::{InPlaceSeek, SeekControl, TransportState};
pub use stream::ByteStream;

pub type Bytes = Arc<[u8]>;

fn open_decoder(bytes: &Bytes) -> Result<Decoder<Cursor<Bytes>>, DecoderError> {
    let builder = Decoder::builder().with_data(Cursor::new(bytes.clone()));
    let builder = if is_mpeg_audio(bytes) {
        builder.with_seekable(true)
    } else {
        builder.with_byte_len(bytes.len() as u64)
    };
    builder
        .build()
        .or_else(|_| Decoder::new(Cursor::new(bytes.clone())))
}

pub fn open_source(bytes: &Bytes) -> Result<Box<dyn Source + Send>, Error> {
    if !is_ogg_opus(bytes)
        && let Ok(decoder) = open_decoder(bytes)
    {
        return Ok(Box::new(decoder));
    }
    let source = OpusSource::new(bytes.clone()).map_err(Error::Decode)?;
    Ok(Box::new(source))
}

pub fn scanned_duration(bytes: &[u8]) -> Option<Duration> {
    match is_mpeg_audio(bytes) {
        true => mpeg::duration(bytes),
        false => mp4::fragmented_duration(bytes),
    }
}
