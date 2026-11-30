use std::path::{Path, PathBuf};

use crate::command::runs;

fn bin_name() -> &'static str {
    if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

pub async fn acquire(install_dir: &Path) -> Option<PathBuf> {
    let bundled = install_dir.join(bin_name());
    if bundled.is_file() && runs(&bundled).await {
        return Some(bundled);
    }
    let system = PathBuf::from("ffmpeg");
    if runs(&system).await {
        return Some(system);
    }
    download(install_dir).await
}

async fn download(install_dir: &Path) -> Option<PathBuf> {
    let dir = install_dir.to_path_buf();
    let fetched = tokio::task::spawn_blocking(move || fetch(&dir)).await;
    match fetched {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            tracing::warn!("ffmpeg download failed: {error}");
            return None;
        }
        Err(error) => {
            tracing::warn!("ffmpeg download task failed: {error}");
            return None;
        }
    }
    let bin = install_dir.join(bin_name());
    if bin.is_file() && runs(&bin).await {
        return Some(bin);
    }
    tracing::warn!("downloaded ffmpeg does not run, discarding");
    tokio::fs::remove_file(&bin).await.ok();
    None
}

fn fetch(dir: &Path) -> Result<(), String> {
    use ffmpeg_sidecar::download::{
        download_ffmpeg_package, ffmpeg_download_url, unpack_ffmpeg_without_extras,
    };
    std::fs::create_dir_all(dir).map_err(|error| format!("create ffmpeg dir: {error}"))?;
    let url = ffmpeg_download_url().map_err(|error| error.to_string())?;
    let archive = download_ffmpeg_package(url, dir).map_err(|error| error.to_string())?;
    let unpacked = unpack_ffmpeg_without_extras(&archive, dir).map_err(|error| error.to_string());
    std::fs::remove_file(&archive).ok();
    unpacked
}
