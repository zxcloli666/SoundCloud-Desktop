use std::path::Path;
use std::time::Duration;

use futures_util::StreamExt;
use sc_net::Net;
use sc_net::wreq::Response;
use tempfile::TempPath;
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::fetch;

pub(crate) const PART_PREFIX: &str = "update-";
const PART_SUFFIX: &str = ".part";
const STEP_BYTES: u64 = 512 * 1024;
const STEP_TIME: Duration = Duration::from_secs(1);
const STALL_AFTER: Duration = Duration::from_secs(25);
const MAX_BYTES: u64 = 1 << 30;

#[derive(Debug)]
pub(crate) enum Stop {
    Cancelled,
    Failed(String),
}

pub(crate) async fn download(
    net: &Net,
    urls: &[String],
    dir: &Path,
    cancel: &mut watch::Receiver<bool>,
    report: &mut impl FnMut(u64, Option<u64>, bool),
) -> Result<TempPath, Stop> {
    let mut errors = Vec::new();
    for url in urls {
        let opened = tokio::select! {
            biased;
            Ok(_) = cancel.wait_for(|cancelled| *cancelled) => return Err(Stop::Cancelled),
            opened = fetch::open(net, url) => opened,
        };
        let response = match opened {
            Ok((response, _)) => response,
            Err(error) => {
                tracing::warn!(%error, "update download did not start");
                errors.push(error);
                continue;
            }
        };
        match save(response, dir, cancel, report).await {
            Ok(path) => return Ok(path),
            Err(Stop::Cancelled) => return Err(Stop::Cancelled),
            Err(Stop::Failed(error)) => {
                tracing::warn!(%url, %error, "update download broke");
                errors.push(error);
            }
        }
    }
    Err(Stop::Failed(errors.join("; ")))
}

async fn save(
    response: Response,
    dir: &Path,
    cancel: &mut watch::Receiver<bool>,
    report: &mut impl FnMut(u64, Option<u64>, bool),
) -> Result<TempPath, Stop> {
    let total = response.content_length();
    if total.is_some_and(|total| total > MAX_BYTES) {
        return Err(Stop::Failed("the update is too large".to_owned()));
    }
    tokio::fs::create_dir_all(dir).await.map_err(failed)?;
    let path = tempfile::Builder::new()
        .prefix(PART_PREFIX)
        .suffix(PART_SUFFIX)
        .tempfile_in(dir)
        .map_err(failed)?
        .into_temp_path();
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(&path)
        .await
        .map_err(failed)?;
    let mut stream = response.bytes_stream();
    let mut done = 0u64;
    let mut reported = 0u64;
    let mut reported_at = Instant::now();
    let mut stalled = false;
    report(0, total, false);
    loop {
        let next = tokio::select! {
            biased;
            Ok(_) = cancel.wait_for(|cancelled| *cancelled) => return Err(Stop::Cancelled),
            next = tokio::time::timeout(STALL_AFTER, stream.next()) => next,
        };
        let chunk = match next {
            Err(_) => {
                if !stalled {
                    stalled = true;
                    report(done, total, true);
                }
                continue;
            }
            Ok(None) => break,
            Ok(Some(Err(error))) => return Err(Stop::Failed(error.to_string())),
            Ok(Some(Ok(chunk))) => chunk,
        };
        done += chunk.len() as u64;
        if done > MAX_BYTES {
            return Err(Stop::Failed("the update is too large".to_owned()));
        }
        file.write_all(&chunk).await.map_err(failed)?;
        let finished = total.is_some_and(|total| done >= total);
        let due = done - reported >= STEP_BYTES || reported_at.elapsed() >= STEP_TIME;
        if stalled || finished || due {
            stalled = false;
            reported = done;
            reported_at = Instant::now();
            report(done, total, false);
        }
    }
    file.sync_all().await.map_err(failed)?;
    if reported != done {
        report(done, total, false);
    }
    Ok(path)
}

pub(crate) fn sweep(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(PART_PREFIX) && name.ends_with(PART_SUFFIX) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn failed(error: std::io::Error) -> Stop {
    Stop::Failed(error.to_string())
}
