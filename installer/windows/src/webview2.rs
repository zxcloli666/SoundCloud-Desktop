use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sc_i18n::Lang;

pub const WEBVIEW2_APP_GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
pub const MIRROR_BASE: &str = "https://images.scnative.dev";
pub const GITHUB_REPO: &str = "zxcloli666/SoundCloud-Desktop";
pub const WEBVIEW2_ASSET_NAME: &str = "MicrosoftEdgeWebview2Setup.exe";
pub const MICROSOFT_EVERGREEN_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
pub const GUIDE_RU: &str = "https://docs.getsoundcloud.app/webview2";
pub const GUIDE_EN: &str = "https://docs.getsoundcloud.app/en/webview2";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebView2Status {
    Present(String),
    Installed(String),
    DownloadedOnly { source: String, verified: bool },
    Skipped,
}

#[derive(Debug, Clone)]
pub enum WebView2Event {
    Downloading {
        url: String,
        done: u64,
        total: Option<u64>,
    },
    VerifyingSignature,
    Installing,
}

#[derive(Debug, Clone)]
pub struct WebView2Error {
    pub message: String,
    pub offline_or_network: bool,
}

impl std::fmt::Display for WebView2Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

pub fn guide_url(lang: Lang) -> &'static str {
    if lang == Lang::Ru { GUIDE_RU } else { GUIDE_EN }
}

pub fn mirrored_url(base: &str, origin: &str) -> String {
    format!(
        "{}/x-target/{}",
        base.trim_end_matches('/'),
        STANDARD.encode(origin)
    )
}

pub fn default_candidate_urls() -> Vec<String> {
    let release_asset =
        format!("https://github.com/{GITHUB_REPO}/releases/latest/download/{WEBVIEW2_ASSET_NAME}");
    vec![
        mirrored_url(MIRROR_BASE, &release_asset),
        release_asset,
        MICROSOFT_EVERGREEN_URL.to_owned(),
    ]
}

#[cfg(windows)]
pub fn detect_installed_version() -> Option<String> {
    crate::sys::detect_webview2_version()
}

#[cfg(windows)]
pub fn ensure_webview2(
    force_missing: bool,
    download_only: bool,
    urls: &[String],
    mut on_event: impl FnMut(WebView2Event),
) -> Result<WebView2Status, WebView2Error> {
    if !force_missing && let Some(ver) = detect_installed_version() {
        crate::log_line(format!("[webview2] already present: {ver}"));
        return Ok(WebView2Status::Present(ver));
    }

    let temp_dir = tempfile::Builder::new()
        .prefix("scd-wv2-")
        .tempdir()
        .map_err(|e| WebView2Error {
            message: format!("temp dir failed: {e}"),
            offline_or_network: false,
        })?;
    let dest = temp_dir.path().join(WEBVIEW2_ASSET_NAME);

    let source = download_with_fallback(urls, &dest, &mut on_event)?;
    crate::log_line(format!("[webview2] downloaded from {source}"));

    on_event(WebView2Event::VerifyingSignature);
    if let Err(err) = verify_downloaded_installer(&dest) {
        let _ = fs::remove_file(&dest);
        return Err(WebView2Error {
            message: format!("Microsoft signature check failed: {err}"),
            offline_or_network: false,
        });
    }
    crate::log_line("[webview2] Microsoft Authenticode signature verified");

    if download_only {
        return Ok(WebView2Status::DownloadedOnly {
            source,
            verified: true,
        });
    }

    on_event(WebView2Event::Installing);
    crate::sys::run_webview2_installer(&dest).map_err(|err| WebView2Error {
        message: format!("WebView2 installer failed: {err}"),
        offline_or_network: false,
    })?;

    let version = detect_installed_version().unwrap_or_else(|| "Evergreen".to_owned());
    crate::log_line(format!("[webview2] installed: {version}"));
    Ok(WebView2Status::Installed(version))
}

pub fn download_with_fallback(
    urls: &[String],
    dest: &Path,
    on_event: &mut impl FnMut(WebView2Event),
) -> Result<String, WebView2Error> {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(12)))
        .timeout_recv_response(Some(Duration::from_secs(20)))
        .timeout_recv_body(Some(Duration::from_secs(120)))
        .build();
    let agent: ureq::Agent = config.into();
    let mut errors = Vec::new();

    for url in urls {
        crate::log_line(format!("[webview2] trying {url}"));
        let _ = fs::remove_file(dest);
        match download_one(&agent, url, dest, on_event) {
            Ok(()) => return Ok(url.clone()),
            Err(err) => {
                crate::log_line(format!("[webview2] download failed for {url}: {err}"));
                errors.push(format!("{url}: {err}"));
            }
        }
    }

    Err(WebView2Error {
        message: if errors.is_empty() {
            "no WebView2 download URL configured".to_owned()
        } else {
            errors.join("; ")
        },
        offline_or_network: true,
    })
}

fn download_one(
    agent: &ureq::Agent,
    url: &str,
    dest: &Path,
    on_event: &mut impl FnMut(WebView2Event),
) -> io::Result<()> {
    let response = agent
        .get(url)
        .call()
        .map_err(|e| io::Error::other(e.to_string()))?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());
    let mut body = response.into_body().into_reader();
    let mut out = File::create(dest)?;
    let mut buf = [0u8; 64 * 1024];
    let mut done = 0u64;
    let mut head = [0u8; 2];
    let mut head_len = 0usize;

    on_event(WebView2Event::Downloading {
        url: url.to_owned(),
        done: 0,
        total,
    });

    loop {
        let n = body.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if head_len < 2 {
            let take = (2 - head_len).min(n);
            head[head_len..head_len + take].copy_from_slice(&buf[..take]);
            head_len += take;
        }
        out.write_all(&buf[..n])?;
        done = done.saturating_add(n as u64);
        on_event(WebView2Event::Downloading {
            url: url.to_owned(),
            done,
            total,
        });
    }
    out.flush()?;
    if done == 0 || head != *b"MZ" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "downloaded file is not a Windows executable",
        ));
    }
    Ok(())
}

#[cfg(windows)]
fn verify_downloaded_installer(path: &Path) -> Result<(), String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 2];
    f.read_exact(&mut magic).map_err(|e| e.to_string())?;
    if &magic != b"MZ" {
        return Err("missing MZ header".to_owned());
    }
    crate::sys::verify_microsoft_signature(path)
}

pub fn format_short_version(raw: &str) -> String {
    let parts: Vec<&str> = raw.split('.').collect();
    if parts.len() >= 2 {
        format!("v{}.{}", parts[0], parts[1])
    } else if raw.starts_with('v') {
        raw.to_owned()
    } else {
        format!("v{raw}")
    }
}

pub fn temp_installer_path(dir: &Path) -> PathBuf {
    dir.join(WEBVIEW2_ASSET_NAME)
}
