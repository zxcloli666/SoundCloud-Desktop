use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, channel, sync_channel};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};

use crate::types::{CHUNK_CHANNEL_CAP, CaptureError, CaptureSession, CaptureSource, PcmChunk};

const OPEN_TIMEOUT: Duration = Duration::from_secs(8);

#[cfg(target_os = "windows")]
mod com_thread {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::OnceLock;
    use std::sync::mpsc::{Sender, channel};

    type Job = Box<dyn FnOnce() + Send>;

    static WORKER: OnceLock<Option<Sender<Job>>> = OnceLock::new();

    fn sender() -> Option<&'static Sender<Job>> {
        WORKER
            .get_or_init(|| {
                let (tx, rx) = channel::<Job>();
                std::thread::Builder::new()
                    .name("recognize-cpal".into())
                    .spawn(move || {
                        for job in rx {
                            let _ = catch_unwind(AssertUnwindSafe(job));
                        }
                    })
                    .ok()?;
                Some(tx)
            })
            .as_ref()
    }

    pub fn run<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = channel();
        sender()?
            .send(Box::new(move || {
                let _ = tx.send(job());
            }))
            .ok()?;
        rx.recv().ok()
    }
}

pub(crate) fn run_on_host<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    #[cfg(target_os = "windows")]
    {
        com_thread::run(job)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Some(job())
    }
}

pub(crate) fn has_default_mic() -> bool {
    run_on_host(|| cpal::default_host().default_input_device().is_some()).unwrap_or(false)
}

#[cfg(target_os = "windows")]
pub(crate) fn has_default_output() -> bool {
    run_on_host(|| cpal::default_host().default_output_device().is_some()).unwrap_or(false)
}

pub(crate) fn start_mic() -> Result<CaptureSession, CaptureError> {
    start_stream(CaptureSource::Mic)
}

#[cfg(target_os = "windows")]
pub(crate) fn start_wasapi_loopback() -> Result<CaptureSession, CaptureError> {
    start_stream(CaptureSource::System)
}

fn start_stream(source: CaptureSource) -> Result<CaptureSession, CaptureError> {
    let (tx, rx) = sync_channel(CHUNK_CHANNEL_CAP);
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = stop.clone();
    let (ready_tx, ready_rx) = channel();

    let worker = std::thread::Builder::new()
        .name(match source {
            CaptureSource::Mic => "recognize-mic".into(),
            CaptureSource::System => "recognize-loopback".into(),
        })
        .spawn(move || {
            let opened = run_on_host(move || open_device_stream(source, tx));
            let stream = match opened {
                Some(Ok(stream)) => stream,
                Some(Err(err)) => {
                    let _ = ready_tx.send(Err(err));
                    return;
                }
                None => {
                    let _ = ready_tx.send(Err(CaptureError::Other(
                        "audio worker thread unavailable".into(),
                    )));
                    return;
                }
            };
            let _ = ready_tx.send(Ok(()));
            while !worker_stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(20));
            }
            drop(stream);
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
            Err(CaptureError::Other("audio capture open timed out".into()))
        }
    }
}

fn open_device_stream(
    source: CaptureSource,
    out: SyncSender<PcmChunk>,
) -> Result<Stream, CaptureError> {
    let host = cpal::default_host();
    let (device, supported) = match source {
        CaptureSource::Mic => {
            let device = host
                .default_input_device()
                .ok_or(CaptureError::NoDevice(CaptureSource::Mic))?;
            let cfg = device
                .default_input_config()
                .map_err(|err| classify_cpal_error(source, &err.to_string()))?;
            (device, cfg)
        }
        CaptureSource::System => {
            let device = host
                .default_output_device()
                .ok_or(CaptureError::NoDevice(CaptureSource::System))?;
            let cfg = device
                .default_output_config()
                .map_err(|err| classify_cpal_error(source, &err.to_string()))?;
            (device, cfg)
        }
    };
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build_input::<f32>(&device, &config, out),
        SampleFormat::I16 => build_input::<i16>(&device, &config, out),
        SampleFormat::U16 => build_input::<u16>(&device, &config, out),
        SampleFormat::I32 => build_input::<i32>(&device, &config, out),
        other => Err(CaptureError::Other(format!(
            "unsupported sample format {other:?}"
        ))),
    }?;
    stream
        .play()
        .map_err(|err| classify_cpal_error(source, &err.to_string()))?;
    Ok(stream)
}

fn build_input<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    out: SyncSender<PcmChunk>,
) -> Result<Stream, CaptureError>
where
    T: SizedSample,
    f32: cpal::FromSample<T>,
{
    let channels = config.channels.max(1);
    let sample_rate = config.sample_rate;
    let stream = device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                if data.is_empty() {
                    return;
                }
                let samples: Vec<f32> = data.iter().map(|s| s.to_sample::<f32>()).collect();
                let _ = out.try_send(PcmChunk {
                    samples,
                    sample_rate,
                    channels,
                });
            },
            move |err| {
                tracing::warn!(%err, "recognize cpal stream error");
            },
            None,
        )
        .map_err(|err| CaptureError::DeviceLost(err.to_string()))?;
    Ok(stream)
}

pub(crate) fn classify_cpal_error(source: CaptureSource, detail: &str) -> CaptureError {
    let lower = detail.to_lowercase();
    if lower.contains("permission") || lower.contains("denied") || lower.contains("access") {
        return CaptureError::PermissionDenied(source);
    }
    if lower.contains("no longer available") || lower.contains("disconnected") {
        return CaptureError::DeviceLost(detail.to_owned());
    }
    CaptureError::Other(detail.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_permission_and_lost_errors() {
        assert_eq!(
            classify_cpal_error(CaptureSource::Mic, "Permission denied by OS"),
            CaptureError::PermissionDenied(CaptureSource::Mic)
        );
        assert_eq!(
            classify_cpal_error(CaptureSource::System, "Device disconnected"),
            CaptureError::DeviceLost("Device disconnected".into())
        );
    }
}
