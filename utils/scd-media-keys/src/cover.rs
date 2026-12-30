use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use sc_net::Net;

pub type LocalCovers = Arc<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

const MAX_CACHED_COVERS: usize = 24;
const EXTENSIONS: [&str; 3] = ["jpg", "png", "webp"];
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub struct RemoteCoverCache {
    net: Net,
    dir: PathBuf,
    replace_https: bool,
}

impl RemoteCoverCache {
    pub fn new(net: Net, dir: PathBuf) -> Self {
        Self {
            net,
            dir,
            replace_https: cfg!(target_os = "windows"),
        }
    }

    pub fn with_replace_https(mut self, replace_https: bool) -> Self {
        self.replace_https = replace_https;
        self
    }

    pub(crate) fn replace_https(&self) -> bool {
        self.replace_https
    }

    pub(crate) fn cached_url(&self, url: &str) -> Option<String> {
        let stem = url_hash_hex(url);
        for ext in EXTENSIONS {
            let path = self.dir.join(format!("{stem}.{ext}"));
            if path.is_file() {
                return file_cover_url(&path);
            }
        }
        None
    }

    pub(crate) async fn fetch_and_cache(&self, url: &str) -> Option<String> {
        if let Some(existing) = self.cached_url(url) {
            return Some(existing);
        }
        let image = self.net.fetch_image(url).await;
        if image.status != 200 || image.data.is_empty() {
            return None;
        }
        let ext = ext_for_content_type(&image.content_type);
        let path = self.dir.join(format!("{}.{ext}", url_hash_hex(url)));
        let dir = self.dir.clone();
        let data = image.data;
        let written = tokio::task::spawn_blocking(move || -> Option<PathBuf> {
            write_cover_file(&dir, &path, &data)?;
            prune_old_covers(&dir, MAX_CACHED_COVERS);
            Some(path)
        })
        .await
        .ok()??;
        file_cover_url(&written)
    }
}

fn url_hash_hex(url: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in url.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn ext_for_content_type(content_type: &str) -> &'static str {
    let lower = content_type.to_ascii_lowercase();
    if lower.contains("png") {
        "png"
    } else if lower.contains("webp") {
        "webp"
    } else {
        "jpg"
    }
}

fn write_cover_file(dir: &Path, target: &Path, data: &[u8]) -> Option<()> {
    fs::create_dir_all(dir).ok()?;
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!(".cover-{}-{seq}.tmp", std::process::id()));
    if fs::write(&tmp, data).is_err() {
        let _ = fs::remove_file(&tmp);
        return None;
    }
    if fs::rename(&tmp, target).is_err() {
        let _ = fs::remove_file(&tmp);
        return None;
    }
    Some(())
}

fn prune_old_covers(dir: &Path, limit: usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let modified = entry
                .metadata()
                .ok()
                .and_then(|meta| meta.modified().ok())
                .unwrap_or(std::time::UNIX_EPOCH);
            Some((modified, path))
        })
        .collect();
    if files.len() <= limit {
        return;
    }
    files.sort_by_key(|(time, _)| *time);
    let drop_count = files.len().saturating_sub(limit);
    for (_, path) in files.into_iter().take(drop_count) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(windows)]
pub(crate) fn file_cover_url(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    let plain = text.strip_prefix(r"\\?\").unwrap_or(text);
    let drive = plain.as_bytes();
    let local =
        drive.len() > 3 && drive[0].is_ascii_alphabetic() && drive[1] == b':' && drive[2] == b'\\';
    local.then(|| format!("file://{plain}"))
}

#[cfg(not(windows))]
pub(crate) fn file_cover_url(path: &Path) -> Option<String> {
    url::Url::from_file_path(path).ok().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_path_becomes_an_escaped_file_url() {
        let url = file_cover_url(Path::new("/data/local covers/a b.png")).unwrap();
        assert_eq!(url, "file:///data/local%20covers/a%20b.png");
        assert_eq!(file_cover_url(Path::new("relative.png")), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_verbatim_drive_path_becomes_a_plain_file_url() {
        let url = file_cover_url(Path::new(r"\\?\C:\Users\a b\covers\x.png")).unwrap();
        assert_eq!(url, r"file://C:\Users\a b\covers\x.png");
        assert_eq!(file_cover_url(Path::new(r"\\?\UNC\host\share\x.png")), None);
        assert_eq!(file_cover_url(Path::new("relative.png")), None);
    }

    #[test]
    fn cached_cover_writes_file_and_prunes_overflow() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..30 {
            let path = dir.path().join(format!("{i:016x}.jpg"));
            write_cover_file(dir.path(), &path, b"img").unwrap();
        }
        prune_old_covers(dir.path(), MAX_CACHED_COVERS);
        let remaining = fs::read_dir(dir.path()).unwrap().count();
        assert!(remaining <= MAX_CACHED_COVERS);
        assert_eq!(ext_for_content_type("image/png"), "png");
        assert_eq!(ext_for_content_type("image/webp"), "webp");
        assert_eq!(ext_for_content_type("image/jpeg"), "jpg");
    }
}
