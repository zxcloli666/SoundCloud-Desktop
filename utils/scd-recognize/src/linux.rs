#[cfg(target_os = "linux")]
use std::io::Read;
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};
#[cfg(target_os = "linux")]
use std::sync::Arc;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "linux")]
use std::sync::mpsc::{channel, sync_channel};
#[cfg(target_os = "linux")]
use std::time::Duration;

#[cfg(target_os = "linux")]
use crate::types::{CHUNK_CHANNEL_CAP, CaptureError, CaptureSession, CaptureSource, PcmChunk};

const SAMPLE_RATE: u32 = 16_000;
#[cfg(target_os = "linux")]
const READ_SAMPLES: usize = 320;
#[cfg(target_os = "linux")]
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) fn parse_default_sink(output: &str) -> Option<String> {
    let trimmed = output.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(format!("{trimmed}.monitor"))
}

pub(crate) fn parse_default_source(output: &str) -> Option<String> {
    let trimmed = output.trim();
    if trimmed.is_empty() || trimmed.ends_with(".monitor") {
        return None;
    }
    Some(trimmed.to_owned())
}

#[cfg(target_os = "linux")]
fn pactl(args: &[&str]) -> Option<String> {
    let out = Command::new("pactl")
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(target_os = "linux")]
pub(crate) fn default_monitor() -> Option<String> {
    pactl(&["get-default-sink"]).and_then(|out| parse_default_sink(&out))
}

#[cfg(target_os = "linux")]
pub(crate) fn default_mic_source() -> Option<String> {
    pactl(&["get-default-source"]).and_then(|out| parse_default_source(&out))
}

#[cfg(target_os = "linux")]
pub(crate) fn start_system() -> Result<CaptureSession, CaptureError> {
    let monitor = default_monitor().ok_or(CaptureError::NoDevice(CaptureSource::System))?;
    start_parec(&monitor, CaptureSource::System)
}

#[cfg(target_os = "linux")]
pub(crate) fn start_mic() -> Result<CaptureSession, CaptureError> {
    if let Some(source) = default_mic_source() {
        if let Ok(session) = start_parec(&source, CaptureSource::Mic) {
            return Ok(session);
        }
    }
    crate::cpal_worker::start_mic()
}

pub(crate) fn parec_args(device: &str) -> Vec<String> {
    vec![
        "--device".into(),
        device.to_owned(),
        format!("--rate={SAMPLE_RATE}"),
        "--channels=1".into(),
        "--format=float32le".into(),
        "--latency-msec=20".into(),
        "--raw".into(),
    ]
}

#[cfg(target_os = "linux")]
fn start_parec(device: &str, source: CaptureSource) -> Result<CaptureSession, CaptureError> {
    let args = parec_args(device);
    let (tx, rx) = sync_channel(CHUNK_CHANNEL_CAP);
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = stop.clone();
    let (ready_tx, ready_rx) = channel();

    let worker = std::thread::Builder::new()
        .name(match source {
            CaptureSource::Mic => "recognize-parec-mic".into(),
            CaptureSource::System => "recognize-parec-sys".into(),
        })
        .spawn(move || {
            let mut child = match Command::new("parec")
                .args(&args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(child) => child,
                Err(err) => {
                    let _ = ready_tx.send(Err(CaptureError::Other(format!("parec: {err}"))));
                    return;
                }
            };
            let Some(mut stdout) = child.stdout.take() else {
                let _ = child.kill();
                let _ = child.wait();
                let _ = ready_tx.send(Err(CaptureError::Other("parec stdout unavailable".into())));
                return;
            };
            let mut bytes = vec![0u8; READ_SAMPLES * 4];
            let mut started = false;
            loop {
                if worker_stop.load(Ordering::Relaxed) {
                    break;
                }
                if stdout.read_exact(&mut bytes).is_err() {
                    let mut stderr_text = String::new();
                    if let Some(mut stderr) = child.stderr.take() {
                        let _ = stderr.read_to_string(&mut stderr_text);
                    }
                    if !started {
                        let detail = if stderr_text.trim().is_empty() {
                            "parec ended before producing audio".to_owned()
                        } else {
                            stderr_text.trim().to_owned()
                        };
                        let _ = ready_tx.send(Err(CaptureError::DeviceLost(detail)));
                    }
                    break;
                }
                if !started {
                    started = true;
                    let _ = ready_tx.send(Ok(()));
                }
                let samples = decode_f32_le(&bytes);
                let _ = tx.try_send(PcmChunk {
                    samples,
                    sample_rate: SAMPLE_RATE,
                    channels: 1,
                });
            }
            let _ = child.kill();
            let _ = child.wait();
        })
        .map_err(|err| CaptureError::Other(err.to_string()))?;

    match ready_rx.recv_timeout(OPEN_TIMEOUT) {
        Ok(Ok(())) => Ok(CaptureSession::from_worker(rx, stop, worker)),
        Ok(Err(err)) => {
            stop.store(true, Ordering::Relaxed);
            let _ = worker.join();
            Err(err)
        }
        Err(_) => {
            stop.store(true, Ordering::Relaxed);
            let _ = worker.join();
            Err(CaptureError::Other("parec open timed out".into()))
        }
    }
}

pub(crate) fn decode_f32_le(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| f32::from_le_bytes(*chunk))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_sink_and_source() {
        assert_eq!(
            parse_default_sink("alsa_output.pci-0000_00_1f.3.analog-stereo\n"),
            Some("alsa_output.pci-0000_00_1f.3.analog-stereo.monitor".into())
        );
        assert_eq!(parse_default_sink("   \n"), None);
        assert_eq!(
            parse_default_source("alsa_input.usb-mic\n"),
            Some("alsa_input.usb-mic".into())
        );
        assert_eq!(parse_default_source("alsa_output.analog.monitor\n"), None);
    }

    #[test]
    fn builds_parec_args_and_decodes_pcm() {
        let args = parec_args("sink.monitor");
        assert_eq!(args[0], "--device");
        assert_eq!(args[1], "sink.monitor");
        assert!(args.contains(&"--rate=16000".to_owned()));
        assert!(args.contains(&"--format=float32le".to_owned()));

        let mut raw = Vec::new();
        raw.extend_from_slice(&0.5_f32.to_le_bytes());
        raw.extend_from_slice(&(-0.25_f32).to_le_bytes());
        assert_eq!(decode_f32_le(&raw), vec![0.5, -0.25]);
    }
}
