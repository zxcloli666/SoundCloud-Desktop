use std::collections::VecDeque;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::num::NonZero;
use std::sync::Arc;
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use crate::types::{ChannelCount, SampleRate};

pub fn is_ogg_opus(bytes: &[u8]) -> bool {
    bytes.len() >= 36
        && &bytes[0..4] == b"OggS"
        && bytes[..bytes.len().min(64)]
            .windows(8)
            .any(|w| w == b"OpusHead")
}

const OPUS_MAX_PACKET_FRAMES: usize = 5760;
const OGG_PAGE_HEADER_LEN: usize = 27;
const OGG_TAIL_SCAN_BYTES: u64 = 128 * 1024;

fn last_granule<R: Read + Seek>(reader: &mut R) -> Option<u64> {
    let mut first_page = [0u8; OGG_PAGE_HEADER_LEN];
    reader.read_exact(&mut first_page).ok()?;
    let serial = &first_page[14..18];
    let end = reader.seek(SeekFrom::End(0)).ok()?;
    reader
        .seek(SeekFrom::Start(end.saturating_sub(OGG_TAIL_SCAN_BYTES)))
        .ok()?;
    let mut tail = Vec::new();
    reader.read_to_end(&mut tail).ok()?;
    tail.windows(OGG_PAGE_HEADER_LEN).rev().find_map(|page| {
        let granule = u64::from_le_bytes(page[6..14].try_into().ok()?);
        let is_ours = page.starts_with(b"OggS") && page[4] == 0 && &page[14..18] == serial;
        (is_ours && granule != u64::MAX).then_some(granule)
    })
}

pub(super) struct OpusSource<R: std::io::Read + std::io::Seek> {
    reader: ogg::reading::PacketReader<R>,
    decoder: audiopus::coder::Decoder,
    channels: ChannelCount,
    buffer: Vec<f32>,
    buf_pos: usize,
    serial: u32,
    pre_skip: u64,
    skip: usize,
    pending: VecDeque<Vec<u8>>,
    total_duration: Option<Duration>,
}

impl OpusSource<Cursor<Arc<[u8]>>> {
    pub(super) fn new(data: Arc<[u8]>) -> Result<Self, String> {
        Self::from_reader(Cursor::new(data))
    }
}

impl<R: std::io::Read + std::io::Seek> OpusSource<R> {
    fn from_reader(reader: R) -> Result<Self, String> {
        Self::from_reader_streaming(reader, None, true)
    }

    pub(super) fn from_reader_streaming(
        mut reader: R,
        expected_duration: Option<Duration>,
        can_seek_end: bool,
    ) -> Result<Self, String> {
        let end_granule = if expected_duration.is_none() && can_seek_end {
            let granule = last_granule(&mut reader);
            reader
                .rewind()
                .map_err(|e| format!("OGG read error: {}", e))?;
            granule
        } else {
            None
        };
        let mut reader = ogg::reading::PacketReader::new(reader);

        let head_pkt = reader
            .read_packet()
            .map_err(|e| format!("OGG read error: {}", e))?
            .ok_or("No OpusHead packet")?;

        let head = &head_pkt.data;
        if head.len() < 19 || &head[..8] != b"OpusHead" {
            return Err("Invalid OpusHead".into());
        }

        let serial = head_pkt.stream_serial();
        let ch_count = head[9];
        let pre_skip = u16::from_le_bytes([head[10], head[11]]) as usize;
        let opus_ch = if ch_count == 1 {
            audiopus::Channels::Mono
        } else {
            audiopus::Channels::Stereo
        };

        reader
            .read_packet()
            .map_err(|e| format!("OGG read error: {}", e))?;

        let decoder = audiopus::coder::Decoder::new(audiopus::SampleRate::Hz48000, opus_ch)
            .map_err(|e| format!("Opus decoder error: {:?}", e))?;

        let channel_count = if ch_count == 1 { 1u16 } else { 2u16 };
        let total_duration = end_granule
            .map(|granule| granule.saturating_sub(pre_skip as u64) as f64 / 48000.0)
            .map(Duration::from_secs_f64)
            .filter(|duration| !duration.is_zero())
            .or_else(|| expected_duration.filter(|duration| !duration.is_zero()));

        Ok(Self {
            reader,
            decoder,
            channels: NonZero::new(channel_count).unwrap(),
            buffer: Vec::new(),
            buf_pos: 0,
            serial,
            pre_skip: pre_skip as u64,
            skip: pre_skip * channel_count as usize,
            pending: VecDeque::new(),
            total_duration,
        })
    }

    fn next_packet(&mut self) -> Option<Vec<u8>> {
        if let Some(data) = self.pending.pop_front() {
            return Some(data);
        }
        self.reader
            .read_packet()
            .ok()
            .flatten()
            .map(|packet| packet.data)
    }

    fn decode_next_packet(&mut self) -> bool {
        while let Some(data) = self.next_packet() {
            if data.is_empty() {
                continue;
            }
            let channels = self.channels.get() as usize;
            let mut buf = vec![0f32; OPUS_MAX_PACKET_FRAMES * channels];
            let Ok(samples_per_ch) = self.decoder.decode_float(Some(&data), &mut buf, false) else {
                continue;
            };
            let total = samples_per_ch * channels;
            buf.truncate(total);

            let skip = self.skip.min(total);
            self.skip -= skip;
            if skip == total {
                continue;
            }
            buf.drain(..skip);
            self.buffer = buf;
            self.buf_pos = 0;
            return true;
        }
        false
    }

    fn queue_first_page(&mut self) -> Option<u64> {
        self.pending.clear();
        let mut frames = 0;
        while let Ok(Some(packet)) = self.reader.read_packet() {
            frames += audiopus::packet::nb_samples(&packet.data, audiopus::SampleRate::Hz48000)
                .ok()
                .filter(|&count| count <= OPUS_MAX_PACKET_FRAMES)
                .unwrap_or(0) as u64;
            let page_end = packet.absgp_page();
            let last_in_page = packet.last_in_page();
            self.pending.push_back(packet.data);
            if last_in_page {
                return Some(page_end.saturating_sub(frames));
            }
        }
        None
    }
}

impl<R: std::io::Read + std::io::Seek> Iterator for OpusSource<R> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.buf_pos >= self.buffer.len() && !self.decode_next_packet() {
            return None;
        }
        let sample = self.buffer[self.buf_pos];
        self.buf_pos += 1;
        Some(sample)
    }
}

impl<R: std::io::Read + std::io::Seek> Source for OpusSource<R> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(48000).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let target_gp = (pos.as_secs_f64() * 48000.0) as u64 + self.pre_skip;

        match self.reader.seek_absgp(Some(self.serial), target_gp) {
            Ok(true) => {
                let opus_ch = if self.channels.get() == 1 {
                    audiopus::Channels::Mono
                } else {
                    audiopus::Channels::Stereo
                };
                self.decoder =
                    audiopus::coder::Decoder::new(audiopus::SampleRate::Hz48000, opus_ch).map_err(
                        |_| SeekError::NotSupported {
                            underlying_source: "opus decoder reinit failed",
                        },
                    )?;
                self.buffer.clear();
                self.buf_pos = 0;
                let page_start = self.queue_first_page().unwrap_or(target_gp);
                self.skip =
                    target_gp.saturating_sub(page_start) as usize * self.channels.get() as usize;
                Ok(())
            }
            Ok(false) | Err(_) => Err(SeekError::NotSupported {
                underlying_source: "ogg seek failed",
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use ogg::writing::{PacketWriteEndInfo, PacketWriter};

    use super::*;

    const RATE: usize = 48_000;
    const PACKET_FRAMES: usize = 960;
    const PACKETS_PER_PAGE: usize = 50;
    const SERIAL: u32 = 7;

    fn chirp(frame: usize) -> f32 {
        let t = frame as f32 / RATE as f32;
        (std::f32::consts::TAU * (200.0 * t + 150.0 * t * t)).sin() * 0.5
    }

    fn opus_stream(seconds: usize) -> Vec<u8> {
        opus_stream_with(seconds, None, PACKETS_PER_PAGE)
    }

    fn opus_stream_with(seconds: usize, bitrate: Option<i32>, packets_per_page: usize) -> Vec<u8> {
        let mut encoder = audiopus::coder::Encoder::new(
            audiopus::SampleRate::Hz48000,
            audiopus::Channels::Stereo,
            audiopus::Application::Audio,
        )
        .unwrap();
        if let Some(bitrate) = bitrate {
            encoder.set_vbr(false).unwrap();
            encoder
                .set_bitrate(audiopus::Bitrate::BitsPerSecond(bitrate))
                .unwrap();
        }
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
                    let value = chirp(index * PACKET_FRAMES + i);
                    [value, value]
                })
                .collect::<Vec<_>>();
            let mut data = vec![0u8; 4000];
            let len = encoder.encode_float(&pcm, &mut data).unwrap();
            data.truncate(len);
            let end = if index + 1 == packets {
                PacketWriteEndInfo::EndStream
            } else if (index + 1) % packets_per_page == 0 {
                PacketWriteEndInfo::EndPage
            } else {
                PacketWriteEndInfo::NormalPacket
            };
            let granule = ((index + 1) * PACKET_FRAMES) as u64;
            writer.write_packet(data, SERIAL, end, granule).unwrap();
        }
        writer.into_inner().into_inner()
    }

    fn offset_of(segment: &[f32], reference: &[f32], around: usize, search: usize) -> isize {
        let error = |start: usize| -> f32 {
            segment
                .iter()
                .zip(&reference[start..])
                .map(|(a, b)| (a - b) * (a - b))
                .sum()
        };
        let best = (around - search..=around + search)
            .step_by(2)
            .min_by(|&a, &b| error(a).total_cmp(&error(b)))
            .unwrap();
        (best as isize - around as isize) / 2
    }

    #[test]
    fn opus_seek_lands_on_the_requested_time() {
        assert_seeks_land(opus_stream(6));
    }

    #[test]
    fn opus_seek_lands_when_packets_span_pages() {
        let bytes = opus_stream_with(6, Some(510_000), usize::MAX);
        let continued = bytes
            .windows(6)
            .filter(|page| page.starts_with(b"OggS") && page[5] & 0x01 != 0)
            .count();
        assert!(continued >= 3);
        assert_seeks_land(bytes);
    }

    fn assert_seeks_land(bytes: Vec<u8>) {
        let reference = OpusSource::new(bytes.clone().into())
            .unwrap()
            .collect::<Vec<_>>();

        for seconds in [0.0, 0.73, 1.0, 2.37, 4.99] {
            let mut source = OpusSource::new(bytes.clone().into()).unwrap();
            source.by_ref().take(RATE).for_each(drop);
            source.try_seek(Duration::from_secs_f64(seconds)).unwrap();

            let settle = RATE / 10;
            let segment = source.skip(settle * 2).take(RATE / 10).collect::<Vec<_>>();
            let target = ((seconds * RATE as f64) as usize + settle) * 2;
            let offset = offset_of(&segment, &reference, target, RATE / 10);
            assert!(offset.abs() <= 2, "{seconds}s: off by {offset} frames");
        }
    }

    #[test]
    fn opus_reports_its_decoded_length() {
        let bytes = opus_stream(6);
        let duration = OpusSource::new(bytes.clone().into())
            .unwrap()
            .total_duration()
            .unwrap();
        let frames = OpusSource::new(bytes.into()).unwrap().count() / 2;
        let decoded = frames as f64 / RATE as f64;
        assert!(
            (duration.as_secs_f64() - decoded).abs() < 0.001,
            "{duration:?} vs {decoded}s"
        );
    }

    #[test]
    fn opus_seek_past_the_end_fails() {
        let mut source = OpusSource::new(opus_stream(2).into()).unwrap();
        assert!(source.try_seek(Duration::from_secs(10)).is_err());
    }
}
