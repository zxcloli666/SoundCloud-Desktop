use std::collections::HashMap;
use std::fs;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

const REV: &str = "1111111111111111111111111111111111111111";

pub struct ThemeCatalogServer {
    pub base: String,
    task: JoinHandle<()>,
}

impl Drop for ThemeCatalogServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub async fn start_shipped_catalog() -> ThemeCatalogServer {
    let root = themes_root();
    let mut files: HashMap<String, Vec<u8>> = HashMap::new();
    let mut entries = Vec::new();

    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(read_dir) = fs::read_dir(&root) {
        dirs.extend(
            read_dir
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.is_dir() && p.join("theme.json").is_file()),
        );
    }
    if let Some(extra) = std::env::var_os("SCD_PREVIEW_THEME_DIRS") {
        for dir in std::env::split_paths(&extra) {
            if dir.is_dir() && dir.join("theme.json").is_file() && !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs.sort();
    for dir in dirs {
        if let Some(entry) = load_theme(&dir, &mut files) {
            entries.push(entry);
        }
    }

    let index = json!({
        "schema": 1,
        "generated": "2026-12-03T00:00:00Z",
        "rev": REV,
        "themes": entries,
        "revoked": []
    });
    files.insert(
        "/refs/heads/themes-dist/v1/index.json".to_owned(),
        serde_json::to_vec(&index).unwrap(),
    );
    let clip = include_bytes!("clip.mp4").to_vec();
    files.insert("/video/nightcall-clip.mp4".to_owned(), clip.clone());
    files.insert("/video/acid-rain-clip.mp4".to_owned(), clip);

    let files = Arc::new(files);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let files = Arc::clone(&files);
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("");
                match files.get(path) {
                    Some(bytes) => {
                        let range = req.lines().find_map(|line| {
                            let (k, v) = line.split_once(':')?;
                            k.eq_ignore_ascii_case("range").then(|| v.trim())
                        });
                        if let Some(spec) = range.and_then(|r| r.strip_prefix("bytes=")) {
                            let (a, b) = spec.split_once('-').unwrap_or((spec, ""));
                            let start = a.parse::<usize>().unwrap_or(0).min(bytes.len());
                            let end = b
                                .parse::<usize>()
                                .map(|n| (n + 1).min(bytes.len()))
                                .unwrap_or(bytes.len());
                            let slice = &bytes[start..end.max(start)];
                            let head = format!(
                                "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                start + slice.len().saturating_sub(1),
                                bytes.len(),
                                slice.len()
                            );
                            let _ = stream.write_all(head.as_bytes()).await;
                            let _ = stream.write_all(slice).await;
                        } else {
                            let head = format!(
                                "HTTP/1.1 200 OK\r\nAccept-Ranges: bytes\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                bytes.len()
                            );
                            let _ = stream.write_all(head.as_bytes()).await;
                            let _ = stream.write_all(bytes).await;
                        }
                    }
                    None => {
                        let _ = stream
                            .write_all(
                                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                            )
                            .await;
                    }
                }
            });
        }
    });

    ThemeCatalogServer {
        base: format!("http://127.0.0.1:{port}"),
        task,
    }
}

fn themes_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("themes")
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn load_theme(dir: &Path, files: &mut HashMap<String, Vec<u8>>) -> Option<Value> {
    let meta: Value = serde_json::from_slice(&fs::read(dir.join("theme.json")).ok()?).ok()?;
    let id = meta["id"].as_str()?.to_owned();
    let css = fs::read(dir.join("theme.css")).ok()?;
    let css_sha = sha(&css);
    let mut total_size = css.len();
    files.insert(format!("/{REV}/themes/{id}/theme.css"), css);

    let mut assets = Vec::new();
    let assets_dir = dir.join("assets");
    if let Ok(read_dir) = fs::read_dir(&assets_dir) {
        let mut paths: Vec<PathBuf> = read_dir
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        paths.sort();
        for path in paths {
            let name = path.file_name()?.to_str()?.to_owned();
            let bytes = fs::read(&path).ok()?;
            let digest = sha(&bytes);
            total_size += bytes.len();
            let rel = format!("assets/{name}");
            files.insert(format!("/{REV}/themes/{id}/{rel}"), bytes.clone());
            assets.push(json!({
                "path": rel,
                "sha256": digest,
                "size": bytes.len(),
            }));
        }
    }

    let (preview_name, preview) = if let Ok(bytes) = fs::read(dir.join("preview.webp")) {
        ("preview.webp", bytes)
    } else if let Ok(bytes) = fs::read(dir.join("preview.png")) {
        ("preview.png", bytes)
    } else {
        ("preview.webp", Vec::new())
    };
    let preview_sha = sha(&preview);
    let preview_len = preview.len();
    files.insert(format!("/{REV}/themes/{id}/{preview_name}"), preview);

    let mini_player = fs::read(dir.join("mini-player.json")).ok().map(|bytes| {
        let digest = sha(&bytes);
        let len = bytes.len();
        total_size += len;
        files.insert(format!("/{REV}/themes/{id}/mini-player.json"), bytes);
        json!({ "path": "mini-player.json", "sha256": digest, "size": len })
    });
    let mini_preview = load_mini_preview(dir, &id, "mini-preview.png", files);
    let mini_preview_game = load_mini_preview(dir, &id, "mini-preview-game.png", files);

    let hash = sha(format!("{id}:{css_sha}:{total_size}").as_bytes());
    let mut obj = meta;
    let map = obj.as_object_mut()?;
    map.remove("$schema");
    map.remove("minApp");
    map.insert("rev".to_owned(), json!(REV));
    map.insert("updated".to_owned(), json!("2026-12-03T00:00:00Z"));
    map.insert("hash".to_owned(), json!(hash));
    map.insert("size".to_owned(), json!(total_size));
    map.insert(
        "preview".to_owned(),
        json!({
            "path": preview_name,
            "sha256": preview_sha,
            "size": preview_len,
            "width": 1280,
            "height": 800,
        }),
    );
    map.insert(
        "css".to_owned(),
        json!({
            "path": "theme.css",
            "sha256": css_sha,
            "size": files[&format!("/{REV}/themes/{id}/theme.css")].len(),
        }),
    );
    map.insert("assets".to_owned(), Value::Array(assets));
    if let Some(entry) = mini_player {
        map.insert("miniPlayer".to_owned(), entry);
    }
    if let Some(entry) = mini_preview {
        map.insert("miniPreview".to_owned(), entry);
    }
    if let Some(entry) = mini_preview_game {
        map.insert("miniPreviewGame".to_owned(), entry);
    }
    Some(obj)
}

fn load_mini_preview(
    dir: &Path,
    id: &str,
    name: &str,
    files: &mut HashMap<String, Vec<u8>>,
) -> Option<Value> {
    let bytes = fs::read(dir.join(name)).ok()?;
    let dims = scd_themes::rules::image_size(&bytes)?;
    let digest = sha(&bytes);
    let len = bytes.len();
    files.insert(format!("/{REV}/themes/{id}/{name}"), bytes);
    Some(json!({
        "path": name,
        "sha256": digest,
        "size": len,
        "width": dims.width,
        "height": dims.height,
    }))
}
