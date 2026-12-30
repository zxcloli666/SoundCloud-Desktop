use std::path::PathBuf;

#[cfg(not(target_os = "android"))]
use std::path::Path;

#[cfg(not(target_os = "android"))]
use crate::command::runs;

#[cfg(target_os = "android")]
pub async fn acquire(_install_dir: &std::path::Path) -> Option<PathBuf> {
    None
}

#[cfg(not(target_os = "android"))]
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

#[cfg(not(target_os = "android"))]
fn bin_name() -> &'static str {
    if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

#[cfg(not(target_os = "android"))]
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

#[cfg(not(target_os = "android"))]
const MAC_ARM_URL: &str =
    "https://ffmpeg.martin-riedl.de/download/macos/arm64/1795207104_9.1/ffmpeg.zip";
#[cfg(not(target_os = "android"))]
const MAC_ARM_SHA256: &str = "1f66e9a690a7f1c9e60b012379f8869c11818d1797f45b21dbb2f2564ba61ae1";

#[cfg(not(target_os = "android"))]
fn source() -> Result<(&'static str, Option<&'static str>), String> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Ok((MAC_ARM_URL, Some(MAC_ARM_SHA256)));
    }
    ffmpeg_sidecar::download::ffmpeg_download_url()
        .map(|url| (url, None))
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "android"))]
fn fetch(dir: &Path) -> Result<(), String> {
    use ffmpeg_sidecar::download::{download_ffmpeg_package, unpack_ffmpeg_without_extras};
    std::fs::create_dir_all(dir).map_err(|error| format!("create ffmpeg dir: {error}"))?;
    let (url, sha256) = source()?;
    let archive = download_ffmpeg_package(url, dir).map_err(|error| error.to_string())?;
    if let Some(want) = sha256
        && let Err(error) = verify(&archive, want)
    {
        std::fs::remove_file(&archive).ok();
        return Err(error);
    }
    let unpacked = unpack_ffmpeg_without_extras(&archive, dir).map_err(|error| error.to_string());
    std::fs::remove_file(&archive).ok();
    unpacked
}

#[cfg(not(target_os = "android"))]
fn verify(archive: &Path, want: &str) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(archive).map_err(|error| format!("read ffmpeg archive: {error}"))?;
    let got = format!("{:x}", Sha256::digest(&bytes));
    if got == want {
        Ok(())
    } else {
        Err(format!("ffmpeg archive sha256 {got}, want {want}"))
    }
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::verify;

    #[test]
    fn verify_accepts_the_pinned_hash_and_refuses_any_other() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("ffmpeg.zip");
        std::fs::write(&archive, b"abc").unwrap();
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify(&archive, abc).is_ok());
        let error = verify(&archive, &"0".repeat(64)).unwrap_err();
        assert!(error.contains(abc));
    }
}
