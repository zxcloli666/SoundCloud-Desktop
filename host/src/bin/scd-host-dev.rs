use std::io;
use std::path::PathBuf;
use std::process::exit;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{PortError, Window};
use sc_diag_app::BootConfig;
use scd_host::{Host, Setup};

const USAGE: &str = "usage: scd-host-dev [--data-dir <path>] [--silent]\nenv: SCD_DEV_UI, SC_DEV_API (full api url), SC_DEV_CHAT (chat origin), SC_CHAT_DEV_OCK (version:hex public key)";

struct BrowserWindow;

impl BrowserWindow {
    fn missing() -> PortError {
        PortError::new("the browser has no native window")
    }
}

impl Window for BrowserWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Err(Self::missing())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Err(Self::missing())
    }

    fn close(&self) -> Result<(), PortError> {
        Err(Self::missing())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Err(Self::missing())
    }

    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Err(Self::missing())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Err(Self::missing())
    }
}

#[tokio::main]
async fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut data_dir = None;
    let mut silent = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data-dir" => {
                data_dir = Some(PathBuf::from(args.next().unwrap_or_else(|| fail(USAGE))))
            }
            "--silent" => silent = true,
            _ => fail(USAGE),
        }
    }
    let data_dir = data_dir.unwrap_or_else(|| {
        fresh_dir().unwrap_or_else(|error| fail(&format!("no temp data dir: {error}")))
    });
    eprintln!("data dir {}", data_dir.display());
    let dev_ui = std::env::var("SCD_DEV_UI").ok();
    let mut setup = Setup {
        health: true,
        ffmpeg: true,
        silent,
        ..Setup::in_dir(data_dir)
    };
    let mut boot = BootConfig::new(
        setup.data_dir.clone(),
        setup.log_dir.clone(),
        env!("CARGO_PKG_VERSION"),
    );
    boot.stderr = true;
    match sc_diag_app::boot(boot) {
        Ok(sink) => setup.diag.log_sink = Some(sink),
        Err(error) => eprintln!("[Diagnostics] {error}"),
    }
    if let Ok(api) = std::env::var("SC_DEV_API") {
        setup.dev_api(&api);
    }
    if let Ok(chat) = std::env::var("SC_DEV_CHAT") {
        setup.dev_chat(&chat);
    }
    let host = match Host::start(setup, Arc::new(BrowserWindow), dev_ui.as_deref()).await {
        Ok(host) => host,
        Err(error) => fail(&error.to_string()),
    };
    println!("{}", host.issue_url());
    let _ = tokio::signal::ctrl_c().await;
}

fn fresh_dir() -> io::Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("scd-host-dev-{stamp}"));
    std::fs::create_dir(&dir)?;
    Ok(dir)
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    exit(1)
}
