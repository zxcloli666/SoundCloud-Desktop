use std::io;
use std::path::PathBuf;
use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_diag_app::BootConfig;
use scd_boot::BootState;
use scd_host::Setup;
use scd_hotkeys::HotkeysConfig;
use scd_shell_native::{RunOptions, run};
use scd_tray::TrayConfig;

const USAGE: &str = "usage: scd-native-dev [--data-dir <path>] [--theme-dir <path>] [--silent] [--no-tray] [--no-hotkeys] [extra args...]\nenv: SCD_DEV_UI, SCD_DEV_THEME_DIR, SC_DEV_API, SC_DEV_PAY, SC_DEV_CHAT, SC_DEV_HEALTH, SC_DEV_FFMPEG, SC_CHAT_DEV_OCK";

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();
    let mut data_dir = None;
    let mut theme_dir = None;
    let mut silent = false;
    let mut no_tray = false;
    let mut no_hotkeys = false;
    let mut forward_args = Vec::with_capacity(raw_args.len());
    let mut it = raw_args.into_iter();
    if let Some(bin) = it.next() {
        forward_args.push(bin);
    }
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--data-dir" => {
                let value = it.next().unwrap_or_else(|| fail(USAGE));
                data_dir = Some(PathBuf::from(value));
            }
            "--theme-dir" => {
                let value = it.next().unwrap_or_else(|| fail(USAGE));
                theme_dir = Some(PathBuf::from(value));
            }
            "--silent" => silent = true,
            "--no-tray" => no_tray = true,
            "--no-hotkeys" => no_hotkeys = true,
            "--help" | "-h" => fail(USAGE),
            other => forward_args.push(other.to_owned()),
        }
    }

    let data_dir = data_dir.unwrap_or_else(|| {
        fresh_dir().unwrap_or_else(|error| fail(&format!("no temp data dir: {error}")))
    });
    eprintln!("data dir {}", data_dir.display());

    let mut boot = BootState::init_early(forward_args.clone());
    let mut setup = Setup {
        health: true,
        ffmpeg: true,
        silent,
        news: Default::default(),
        ..Setup::in_dir(data_dir.clone())
    };
    if !no_tray {
        setup.tray = TrayConfig::system().with_data_dir(data_dir);
    }
    if !no_hotkeys {
        setup.hotkeys = HotkeysConfig::system();
    }
    setup.apply_dev_env();
    if let Some(dir) = theme_dir {
        setup.themes.dev_theme_dir = Some(dir);
    }

    boot.apply_render_mode(&setup.data_dir);
    let mut diag = BootConfig::new(
        setup.data_dir.clone(),
        setup.log_dir.clone(),
        env!("CARGO_PKG_VERSION"),
    );
    diag.stderr = true;
    match sc_diag_app::boot(diag) {
        Ok(sink) => setup.diag.log_sink = Some(sink),
        Err(error) => eprintln!("[Diagnostics] {error}"),
    }
    boot.log_deferred();
    let _ = rustls::crypto::ring::default_provider().install_default();

    match setup.acquire_instance(&forward_args) {
        Ok(true) => {}
        Ok(false) => return,
        Err(error) => fail(&format!("single instance failed: {error}")),
    }

    #[cfg(windows)]
    scd_shell_native::webview2::exit_if_runtime_missing();

    setup.boot = boot;
    let options = RunOptions {
        dev_ui: std::env::var("SCD_DEV_UI").ok(),
        print_url: true,
    };
    if let Err(error) = run(setup, options) {
        fail(&format!("native dev shell failed: {error}"));
    }
}

fn fresh_dir() -> io::Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("scd-native-dev-{stamp}"));
    std::fs::create_dir(&dir)?;
    Ok(dir)
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    exit(1)
}
