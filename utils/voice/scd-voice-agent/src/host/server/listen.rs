use std::sync::Arc;
use std::time::Duration;

use audiopus::coder::Encoder;
use audiopus::{Application, Channels, SampleRate};
use futures_util::StreamExt;
use ogg::{PacketWriteEndInfo, PacketWriter};
use sc_api::{Api, Call};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use voice_chat::Parser as SseParser;
use voice_engine::{Language, ListenAsk, ListenEvent, ListenServer, ListenStream};

const PATH: &str = "/voice/listen";
const EVENT_STREAM: &str = "text/event-stream";
const SAMPLE_RATE: u32 = 16_000;
const FRAME_SAMPLES: usize = 320;
const CHUNK_SAMPLES: usize = 3840;
const GRANULE_STEP: u64 = 960;
const MAX_PACKET: usize = 1276;
const POST_TIMEOUT: Duration = Duration::from_secs(10);
const AUDIO_TIMEOUT: Duration = Duration::from_secs(10);
const READY_TIMEOUT: Duration = Duration::from_secs(10);
const STREAM_STALL: Duration = Duration::from_secs(40);
const SERIAL: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadyState {
    Pending,
    Ready,
    Closed,
}

struct AudioMsg {
    samples: Vec<f32>,
    end: bool,
}

pub struct ApiListenServer {
    pub api: Api,
    pub rt: Handle,
}

struct ApiListenStream {
    api: Api,
    rt: Handle,
    id: String,
    tx: Option<mpsc::UnboundedSender<AudioMsg>>,
    sse_task: Option<JoinHandle<()>>,
    upload_task: Option<JoinHandle<()>>,
    cancelled: bool,
}

impl ListenServer for ApiListenServer {
    fn open(
        &self,
        ask: ListenAsk,
        emit: Box<dyn Fn(ListenEvent) + Send + Sync>,
    ) -> Result<Box<dyn ListenStream>, String> {
        let lang = match ask.language {
            Language::Ru => "ru",
            Language::En => "en",
        };
        let body = json!({
            "language": lang,
            "hints": ask.hints,
            "sample_rate": ask.sample_rate.max(SAMPLE_RATE),
        });
        let post = Call::post(PATH).json(&body).timeout(POST_TIMEOUT);
        let val: Value = self
            .rt
            .block_on(self.api.call(post))
            .map_err(|err| err.to_string())?;
        let id = val
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "missing listen id".to_owned())?
            .to_owned();
        let encoder = Encoder::new(SampleRate::Hz16000, Channels::Mono, Application::Voip)
            .map_err(|err| format!("opus init: {err}"))?;
        let emit: Arc<dyn Fn(ListenEvent) + Send + Sync> = Arc::from(emit);
        let (ready_tx, ready_rx) = watch::channel(ReadyState::Pending);
        let (tx, rx) = mpsc::unbounded_channel();
        let sse_api = self.api.clone();
        let sse_id = id.clone();
        let sse_emit = emit.clone();
        let sse_task = self.rt.spawn(async move {
            read_sse(sse_api, sse_id, sse_emit, ready_tx).await;
        });
        let up_api = self.api.clone();
        let up_id = id.clone();
        let upload_task = self.rt.spawn(async move {
            upload_loop(up_api, up_id, encoder, rx, ready_rx, emit).await;
        });
        Ok(Box::new(ApiListenStream {
            api: self.api.clone(),
            rt: self.rt.clone(),
            id,
            tx: Some(tx),
            sse_task: Some(sse_task),
            upload_task: Some(upload_task),
            cancelled: false,
        }))
    }
}

impl ListenStream for ApiListenStream {
    fn push(&mut self, samples: &[f32], end: bool) -> Result<(), String> {
        if self.cancelled {
            return Ok(());
        }
        let Some(tx) = self.tx.as_ref() else {
            return Err("listen stream closed".into());
        };
        tx.send(AudioMsg {
            samples: samples.to_vec(),
            end,
        })
        .map_err(|_| "listen uploader stopped".to_owned())?;
        if end {
            self.tx.take();
        }
        Ok(())
    }

    fn cancel(&mut self) {
        if self.cancelled {
            return;
        }
        self.cancelled = true;
        self.tx.take();
        if let Some(task) = self.upload_task.take() {
            task.abort();
        }
        if let Some(task) = self.sse_task.take() {
            task.abort();
        }
        let api = self.api.clone();
        let id = self.id.clone();
        self.rt.spawn(async move {
            let call = Call::delete(format!("{PATH}/{id}"))
                .timeout(POST_TIMEOUT)
                .quiet();
            let _ = api.bytes(call).await;
        });
    }
}

impl Drop for ApiListenStream {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(task) = self.upload_task.take() {
            task.abort();
        }
        if let Some(task) = self.sse_task.take() {
            task.abort();
        }
    }
}

async fn upload_loop(
    api: Api,
    id: String,
    mut encoder: Encoder,
    mut rx: mpsc::UnboundedReceiver<AudioMsg>,
    mut ready_rx: watch::Receiver<ReadyState>,
    emit: Arc<dyn Fn(ListenEvent) + Send + Sync>,
) {
    let mut pending = Vec::with_capacity(CHUNK_SAMPLES * 2);
    let mut ended = false;
    let mut ready = *ready_rx.borrow() == ReadyState::Ready;
    let ready_deadline = tokio::time::Instant::now() + READY_TIMEOUT;
    let mut seq = 0u64;

    while !ready {
        tokio::select! {
            changed = ready_rx.changed() => {
                match changed {
                    Ok(()) => match *ready_rx.borrow() {
                        ReadyState::Ready => ready = true,
                        ReadyState::Closed => return,
                        ReadyState::Pending => {}
                    },
                    Err(_) => return,
                }
            }
            msg = rx.recv(), if !ended => {
                match msg {
                    Some(msg) => {
                        pending.extend_from_slice(&msg.samples);
                        if msg.end {
                            ended = true;
                        }
                    }
                    None => return,
                }
            }
            () = tokio::time::sleep_until(ready_deadline) => {
                emit(ListenEvent::Error("listen_ready_timeout".into()));
                return;
            }
        }
    }

    if !pending.is_empty() || ended {
        if let Err(err) = flush_chunk(&api, &id, &mut encoder, &mut pending, ended, &mut seq).await
        {
            emit(ListenEvent::Error(err));
            return;
        }
        if ended {
            return;
        }
    }

    while let Some(msg) = rx.recv().await {
        if *ready_rx.borrow() == ReadyState::Closed {
            return;
        }
        pending.extend_from_slice(&msg.samples);
        if pending.len() < CHUNK_SAMPLES && !msg.end {
            continue;
        }
        if let Err(err) =
            flush_chunk(&api, &id, &mut encoder, &mut pending, msg.end, &mut seq).await
        {
            emit(ListenEvent::Error(err));
            return;
        }
        if msg.end {
            return;
        }
    }
}

async fn flush_chunk(
    api: &Api,
    id: &str,
    encoder: &mut Encoder,
    pending: &mut Vec<f32>,
    end: bool,
    seq: &mut u64,
) -> Result<(), String> {
    let ogg_bytes = encode_ogg_chunk(encoder, pending, end)?;
    if ogg_bytes.is_empty() && !end {
        return Ok(());
    }
    let body = audio_payload(*seq, &ogg_bytes, end);
    *seq = seq.saturating_add(1);
    let post = Call::post(format!("{PATH}/{id}/audio"))
        .json(&body)
        .timeout(AUDIO_TIMEOUT)
        .quiet();
    api.bytes(post).await.map_err(|err| err.to_string())?;
    Ok(())
}

fn audio_payload(seq: u64, ogg_bytes: &[u8], end: bool) -> Value {
    if ogg_bytes.is_empty() {
        json!({
            "seq": seq,
            "end": end,
        })
    } else {
        json!({
            "seq": seq,
            "ogg": encode_base64(ogg_bytes),
            "end": end,
        })
    }
}

async fn read_sse(
    api: Api,
    id: String,
    emit: Arc<dyn Fn(ListenEvent) + Send + Sync>,
    ready_tx: watch::Sender<ReadyState>,
) {
    let call = Call::get(format!("{PATH}/{id}"))
        .header("accept", EVENT_STREAM)
        .stall(STREAM_STALL)
        .long_poll()
        .quiet();
    let mut streaming = match api.stream(call).await {
        Ok(streaming) => streaming,
        Err(err) => {
            let _ = ready_tx.send(ReadyState::Closed);
            emit(ListenEvent::Error(err.to_string()));
            return;
        }
    };
    let mut parser = SseParser::default();
    while let Some(chunk) = streaming.body.next().await {
        let Ok(bytes) = chunk else {
            let _ = ready_tx.send(ReadyState::Closed);
            emit(ListenEvent::Error("stream_read_failed".into()));
            return;
        };
        for frame in parser.push(&bytes) {
            let value = serde_json::from_str::<Value>(&frame.data).ok();
            let kind = if !frame.event.is_empty() && frame.event != "message" {
                frame.event.as_str()
            } else {
                value
                    .as_ref()
                    .and_then(|v| v.get("type").and_then(Value::as_str))
                    .unwrap_or("")
            };
            match kind {
                "ready" => {
                    let _ = ready_tx.send(ReadyState::Ready);
                    emit(ListenEvent::Ready);
                }
                "partial" => {
                    let text = value
                        .as_ref()
                        .and_then(|v| v.get("text").and_then(Value::as_str))
                        .unwrap_or_default()
                        .to_owned();
                    emit(ListenEvent::Partial(text));
                }
                "speech_end" => emit(ListenEvent::SpeechEnd),
                "final" => {
                    let _ = ready_tx.send(ReadyState::Closed);
                    let text = value
                        .as_ref()
                        .and_then(|v| v.get("text").and_then(Value::as_str))
                        .unwrap_or_default()
                        .to_owned();
                    emit(ListenEvent::Final(text));
                    return;
                }
                "error" => {
                    let _ = ready_tx.send(ReadyState::Closed);
                    let msg = value
                        .as_ref()
                        .and_then(|v| {
                            v.get("code")
                                .or_else(|| v.get("message"))
                                .or_else(|| v.get("error"))
                                .and_then(Value::as_str)
                        })
                        .unwrap_or("listen_failed")
                        .to_owned();
                    emit(ListenEvent::Error(msg));
                    return;
                }
                _ => {}
            }
        }
    }
    for frame in parser.finish() {
        let value = serde_json::from_str::<Value>(&frame.data).ok();
        let kind = value
            .as_ref()
            .and_then(|v| v.get("event").and_then(Value::as_str))
            .unwrap_or(frame.event.as_str());
        match kind {
            "final" => {
                let _ = ready_tx.send(ReadyState::Closed);
                let text = value
                    .as_ref()
                    .and_then(|v| v.get("text").and_then(Value::as_str))
                    .unwrap_or_default()
                    .to_owned();
                emit(ListenEvent::Final(text));
                return;
            }
            "error" => {
                let _ = ready_tx.send(ReadyState::Closed);
                let msg = value
                    .as_ref()
                    .and_then(|v| {
                        v.get("code")
                            .or_else(|| v.get("message"))
                            .or_else(|| v.get("error"))
                            .and_then(Value::as_str)
                    })
                    .unwrap_or("listen_failed")
                    .to_owned();
                emit(ListenEvent::Error(msg));
                return;
            }
            _ => {}
        }
    }
    let _ = ready_tx.send(ReadyState::Closed);
    emit(ListenEvent::Error("server_stt_closed".into()));
}

fn encode_ogg_chunk(
    encoder: &mut Encoder,
    pending: &mut Vec<f32>,
    end: bool,
) -> Result<Vec<u8>, String> {
    let full_frames = pending.len() / FRAME_SAMPLES;
    let has_tail = end && !pending.len().is_multiple_of(FRAME_SAMPLES);
    let total_frames = full_frames + usize::from(has_tail);
    if total_frames == 0 {
        return Ok(Vec::new());
    }
    let mut writer = PacketWriter::new(Vec::new());
    writer
        .write_packet(opus_head(), SERIAL, PacketWriteEndInfo::EndPage, 0)
        .map_err(|err| format!("ogg head: {err}"))?;
    writer
        .write_packet(opus_tags(), SERIAL, PacketWriteEndInfo::EndPage, 0)
        .map_err(|err| format!("ogg tags: {err}"))?;

    let mut packet = vec![0u8; MAX_PACKET];
    let mut frame_buf = [0f32; FRAME_SAMPLES];
    let mut granule = 0u64;
    for idx in 0..total_frames {
        let start = idx * FRAME_SAMPLES;
        let available = (pending.len() - start).min(FRAME_SAMPLES);
        frame_buf[..available].copy_from_slice(&pending[start..start + available]);
        if available < FRAME_SAMPLES {
            frame_buf[available..].fill(0.0);
        }
        let len = encoder
            .encode_float(&frame_buf, &mut packet)
            .map_err(|err| format!("opus encode: {err}"))?;
        granule += GRANULE_STEP;
        let end_info = if idx + 1 == total_frames {
            PacketWriteEndInfo::EndStream
        } else {
            PacketWriteEndInfo::NormalPacket
        };
        writer
            .write_packet(packet[..len].to_vec(), SERIAL, end_info, granule)
            .map_err(|err| format!("ogg packet: {err}"))?;
    }
    let consumed = if end {
        pending.len()
    } else {
        full_frames * FRAME_SAMPLES
    };
    pending.drain(..consumed);
    Ok(writer.into_inner())
}

fn opus_head() -> Vec<u8> {
    let mut head = Vec::with_capacity(19);
    head.extend_from_slice(b"OpusHead");
    head.push(1);
    head.push(1);
    head.extend_from_slice(&0u16.to_le_bytes());
    head.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    head.extend_from_slice(&0i16.to_le_bytes());
    head.push(0);
    head
}

fn opus_tags() -> Vec<u8> {
    let vendor = b"scnative";
    let mut tags = Vec::with_capacity(16 + vendor.len());
    tags.extend_from_slice(b"OpusTags");
    tags.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    tags.extend_from_slice(vendor);
    tags.extend_from_slice(&0u32.to_le_bytes());
    tags
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_payload_omits_ogg_on_empty_end() {
        let payload = audio_payload(3, &[], true);
        assert_eq!(payload["seq"], 3);
        assert_eq!(payload["end"], true);
        assert!(payload.get("ogg").is_none());
    }

    #[test]
    fn encode_ogg_chunk_writes_self_contained_eos_stream() {
        let mut encoder =
            Encoder::new(SampleRate::Hz16000, Channels::Mono, Application::Voip).unwrap();
        let mut samples = vec![0.01f32; CHUNK_SAMPLES];
        let ogg = encode_ogg_chunk(&mut encoder, &mut samples, false).unwrap();
        assert!(samples.is_empty());
        assert!(ogg.starts_with(b"OggS"));
        assert!(ogg.windows(8).any(|w| w == b"OpusHead"));
        assert!(ogg.windows(8).any(|w| w == b"OpusTags"));
        let mut reader = ogg::PacketReader::new(std::io::Cursor::new(ogg));
        let mut packets = 0usize;
        while let Some(pkt) = reader.read_packet().unwrap() {
            packets += 1;
            if pkt.last_in_stream() {
                break;
            }
        }
        assert!(packets >= 3);
    }
}
