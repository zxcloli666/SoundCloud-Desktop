use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::{Decoder, Source};
use tokio::sync::watch;

use super::mp4_stream::FaststartMp4Source;
use super::mpeg::{audio_start, is_mpeg_audio};
use super::opus::{OpusSource, is_ogg_opus};
use crate::error::Error;

const SNIFF_LEN: usize = 64;

pub trait ByteStream: Send + Sync + 'static {
    fn total_len(&self) -> Option<u64>;
    fn supports_range(&self) -> bool;
    fn read_at(&self, offset: u64, buf: &mut [u8], cancel: &AtomicBool) -> io::Result<usize>;
    fn expected_duration(&self) -> Option<Duration> {
        None
    }
    fn on_complete(&self) -> Option<watch::Receiver<Option<Result<PathBuf, String>>>> {
        None
    }
}

pub(super) struct SeekableStream {
    stream: Arc<dyn ByteStream>,
    cancel: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    head: Vec<u8>,
    pos: u64,
}

impl SeekableStream {
    pub(super) fn with_head(
        stream: Arc<dyn ByteStream>,
        cancel: Arc<AtomicBool>,
        error: Arc<Mutex<Option<String>>>,
        head: Vec<u8>,
    ) -> Self {
        Self {
            stream,
            cancel,
            error,
            head,
            pos: 0,
        }
    }

    fn record_error(&self, error: &io::Error) {
        if !self.cancel.load(Ordering::Acquire) && error.kind() != io::ErrorKind::Interrupted {
            let mut slot = self.error.lock().unwrap();
            if slot.is_none() {
                *slot = Some(error.to_string());
            }
        }
    }
}

impl Read for SeekableStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "stream cancelled",
            ));
        }
        if self.stream.total_len().is_some_and(|len| self.pos >= len) {
            return Ok(0);
        }
        let head_len = self.head.len() as u64;
        if self.pos < head_len {
            let start = self.pos as usize;
            let count = (self.head.len() - start).min(buf.len());
            buf[..count].copy_from_slice(&self.head[start..start + count]);
            self.pos += count as u64;
            return Ok(count);
        }
        match self.stream.read_at(self.pos, buf, &self.cancel) {
            Ok(count) => {
                self.pos += count as u64;
                Ok(count)
            }
            Err(error) => {
                self.record_error(&error);
                Err(error)
            }
        }
    }
}

impl Seek for SeekableStream {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let next = match pos {
            SeekFrom::Start(offset) => offset,
            SeekFrom::Current(delta) => self.pos.checked_add_signed(delta).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "seek before stream start")
            })?,
            SeekFrom::End(delta) => {
                let len = self.stream.total_len().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::Unsupported, "stream length is unknown")
                })?;
                len.checked_add_signed(delta).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "seek before stream start")
                })?
            }
        };
        self.pos = next;
        Ok(next)
    }
}

fn read_exact_range(
    stream: &dyn ByteStream,
    offset: u64,
    limit: usize,
    cancel: &AtomicBool,
) -> io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(limit);
    let mut buf = vec![0u8; limit];
    while out.len() < limit {
        if cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "stream cancelled",
            ));
        }
        let count = stream.read_at(offset + out.len() as u64, &mut buf[out.len()..], cancel)?;
        if count == 0 {
            break;
        }
        out.extend_from_slice(&buf[out.len()..out.len() + count]);
    }
    Ok(out)
}

fn is_mpeg_stream(head: &[u8], stream: &dyn ByteStream, cancel: &AtomicBool) -> bool {
    if is_mpeg_audio(head) {
        return true;
    }
    if head.len() < 10 || !head.starts_with(b"ID3") || !stream.supports_range() {
        return false;
    }
    let start = audio_start(head);
    if start + 2 <= head.len() {
        return false;
    }
    match read_exact_range(stream, start as u64, 2, cancel) {
        Ok(sync) if sync.len() == 2 => sync[0] == 0xFF && sync[1] & 0xE0 == 0xE0,
        _ => false,
    }
}

fn has_moov_before_mdat(head: &[u8], stream: &dyn ByteStream, cancel: &AtomicBool) -> bool {
    if head.len() < 12 || &head[4..8] != b"ftyp" {
        return false;
    }
    let mut pos = 0u64;
    for _ in 0..16 {
        let header = if (pos + 8) as usize <= head.len() && pos < head.len() as u64 {
            head[pos as usize..(pos + 8) as usize].to_vec()
        } else {
            match read_exact_range(stream, pos, 8, cancel) {
                Ok(buf) if buf.len() == 8 => buf,
                _ => return false,
            }
        };
        let size = u32::from_be_bytes(header[0..4].try_into().unwrap()) as u64;
        let kind = &header[4..8];
        if kind == b"moov" {
            return true;
        }
        if kind == b"mdat" || kind == b"moof" {
            return false;
        }
        let step = match size {
            0 => return false,
            1 => {
                let ext = if (pos + 16) as usize <= head.len() && pos < head.len() as u64 {
                    head[(pos + 8) as usize..(pos + 16) as usize].to_vec()
                } else {
                    match read_exact_range(stream, pos + 8, 8, cancel) {
                        Ok(buf) if buf.len() == 8 => buf,
                        _ => return false,
                    }
                };
                u64::from_be_bytes(ext.try_into().unwrap())
            }
            n if n >= 8 => n,
            _ => return false,
        };
        let Some(next) = pos.checked_add(step) else {
            return false;
        };
        pos = next;
    }
    false
}

pub(super) fn open_stream_source(
    stream: Arc<dyn ByteStream>,
    cancel: Arc<AtomicBool>,
    error_slot: Arc<Mutex<Option<String>>>,
) -> Result<Box<dyn Source<Item = f32> + Send>, Error> {
    let head = read_exact_range(stream.as_ref(), 0, SNIFF_LEN, &cancel).map_err(|error| {
        if cancel.load(Ordering::Acquire) && error.kind() == io::ErrorKind::Interrupted {
            Error::Superseded
        } else {
            Error::Decode(error.to_string())
        }
    })?;
    if head.is_empty() {
        return Err(Error::Decode("empty audio stream".into()));
    }

    if is_ogg_opus(&head) {
        let reader = SeekableStream::with_head(stream.clone(), cancel, error_slot, head);
        let can_seek_end = stream.total_len().is_some() && stream.supports_range();
        let source =
            OpusSource::from_reader_streaming(reader, stream.expected_duration(), can_seek_end)
                .map_err(Error::Decode)?;
        return Ok(Box::new(source));
    }

    let total_len = stream.total_len();
    let supports_range = stream.supports_range();
    if total_len.is_some() && has_moov_before_mdat(&head, stream.as_ref(), &cancel) {
        let reader = SeekableStream::with_head(stream, cancel.clone(), error_slot.clone(), head);
        return FaststartMp4Source::open(reader, total_len, supports_range)
            .map(|source| Box::new(source) as Box<dyn Source<Item = f32> + Send>)
            .map_err(|error| {
                if cancel.load(Ordering::Acquire) {
                    return Error::Superseded;
                }
                if let Some(io_error) = error_slot.lock().unwrap().take() {
                    return Error::Decode(io_error);
                }
                error
            });
    }

    let is_mpeg = total_len.is_some() && is_mpeg_stream(&head, stream.as_ref(), &cancel);
    let reader = SeekableStream::with_head(stream, cancel.clone(), error_slot.clone(), head);
    let builder = Decoder::builder().with_data(reader);
    let builder = match total_len {
        Some(len) if is_mpeg => builder
            .with_byte_len(len)
            .with_seekable(supports_range)
            .with_coarse_seek(supports_range),
        Some(len) => builder.with_byte_len(len).with_seekable(supports_range),
        None => builder.with_seekable(false),
    };

    builder
        .build()
        .map(|d| Box::new(d) as Box<dyn Source<Item = f32> + Send>)
        .map_err(|error| {
            if cancel.load(Ordering::Acquire) {
                return Error::Superseded;
            }
            if let Some(io_error) = error_slot.lock().unwrap().take() {
                return Error::Decode(io_error);
            }
            Error::Decode(error.to_string())
        })
}
