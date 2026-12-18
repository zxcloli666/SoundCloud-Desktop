use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::payload::{ExtractProgress, PayloadSource, extract_payload};
use crate::webview2::{
    WebView2Error, WebView2Event, WebView2Status, default_candidate_urls, ensure_webview2,
    format_short_version,
};
use crate::{INSTALLER_VERSION, MAIN_BINARY, UNINSTALLER_BINARY, sys};

#[derive(Debug, Clone)]
pub struct InstallConfig {
    pub install_dir: PathBuf,
    pub create_desktop_shortcut: bool,
    pub start_with_windows: bool,
    pub update_mode: bool,
    pub no_shortcuts: bool,
    pub force_webview2_missing: bool,
    pub webview2_download_only: bool,
    pub webview2_urls: Vec<String>,
    pub payload: PayloadSource,
    pub version: String,
}

impl InstallConfig {
    pub fn from_cli(
        cli: &crate::cli::CliOptions,
        embedded_archive: &'static [u8],
        embedded_raw_bytes: u64,
    ) -> Self {
        Self {
            install_dir: cli
                .install_dir
                .clone()
                .unwrap_or_else(crate::default_install_dir),
            create_desktop_shortcut: !cli.no_shortcuts && !cli.update,
            start_with_windows: !cli.update,
            update_mode: cli.update,
            no_shortcuts: cli.no_shortcuts,
            force_webview2_missing: cli.force_webview2_missing,
            webview2_download_only: cli.webview2_download_only,
            webview2_urls: default_candidate_urls(),
            payload: PayloadSource::resolve(
                cli.payload_dir.clone(),
                cli.payload_archive.clone(),
                embedded_archive,
                embedded_raw_bytes,
            ),
            version: INSTALLER_VERSION.to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum InstallProgressEvent {
    ClosingApp,
    Extracting(ExtractProgress),
    ExtractDone { bytes: u64 },
    CheckingWebView2,
    WebView2(WebView2Event),
    WebView2Done { detail: String },
    Shortcuts,
    Finished(InstallOutcome),
}

#[derive(Debug, Clone)]
pub struct InstallOutcome {
    pub install_dir: PathBuf,
    pub main_exe: PathBuf,
    pub elapsed: Duration,
    pub webview2: WebView2Status,
    pub desktop_shortcut: bool,
    pub autostart: bool,
}

#[derive(Debug, Clone)]
pub struct InstallError {
    pub message: String,
    pub webview2_related: bool,
    pub offline: bool,
}

impl From<WebView2Error> for InstallError {
    fn from(err: WebView2Error) -> Self {
        Self {
            message: err.message,
            webview2_related: true,
            offline: err.offline_or_network,
        }
    }
}

impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

pub fn run_install(
    config: &InstallConfig,
    mut on_event: impl FnMut(InstallProgressEvent),
) -> Result<InstallOutcome, InstallError> {
    let started = Instant::now();
    let main_exe = config.install_dir.join(MAIN_BINARY);
    crate::log_line(format!(
        "[install] starting version={} dir={} update={}",
        config.version,
        config.install_dir.display(),
        config.update_mode
    ));

    on_event(InstallProgressEvent::ClosingApp);
    let grace = if config.update_mode {
        Duration::from_secs(6)
    } else {
        Duration::from_secs(2)
    };
    sys::stop_running_app(&main_exe, grace).map_err(|msg| InstallError {
        message: format!("failed to stop running SoundCloud: {msg}"),
        webview2_related: false,
        offline: false,
    })?;

    let old_binary = sys::read_old_main_binary();

    let report = extract_payload(&config.payload, &config.install_dir, |prog| {
        on_event(InstallProgressEvent::Extracting(prog));
    })
    .map_err(|e| InstallError {
        message: format!("failed to extract application files: {e}"),
        webview2_related: false,
        offline: false,
    })?;
    crate::log_line(format!(
        "[install] extracted {} files ({} bytes)",
        report.files.len(),
        report.bytes_written
    ));

    if !report.has_uninstaller {
        install_self_as_uninstaller(&config.install_dir)?;
    }

    if let Some(old_name) = &old_binary
        && !old_name.eq_ignore_ascii_case(MAIN_BINARY)
    {
        let _ = fs::remove_file(config.install_dir.join(old_name));
    }

    on_event(InstallProgressEvent::ExtractDone {
        bytes: report.bytes_written,
    });

    let webview2 = if config.update_mode && !config.force_webview2_missing {
        on_event(InstallProgressEvent::WebView2Done {
            detail: String::new(),
        });
        WebView2Status::Skipped
    } else {
        on_event(InstallProgressEvent::CheckingWebView2);
        let status = ensure_webview2(
            config.force_webview2_missing,
            config.webview2_download_only,
            &config.webview2_urls,
            |ev| on_event(InstallProgressEvent::WebView2(ev)),
        )?;
        let detail = match &status {
            WebView2Status::Present(v) | WebView2Status::Installed(v) => format_short_version(v),
            WebView2Status::DownloadedOnly { .. } => "verified".to_owned(),
            WebView2Status::Skipped => String::new(),
        };
        on_event(InstallProgressEvent::WebView2Done { detail });
        status
    };

    on_event(InstallProgressEvent::Shortcuts);
    crate::log_line("[install] app and protocol keys");
    sys::write_app_reg_key(&config.install_dir).map_err(generic_err)?;
    sys::write_protocol_keys(&main_exe).map_err(generic_err)?;

    crate::log_line("[install] uninstall entry");
    let installed_kb = (crate::dir_size_bytes(&config.install_dir) / 1024).max(1) as u32;
    sys::write_uninstall_key(&config.install_dir, &config.version, installed_kb)
        .map_err(generic_err)?;

    apply_shortcuts(config, &main_exe, old_binary.as_deref())?;

    if !config.update_mode {
        crate::log_line("[install] autostart");
        sys::set_autostart_enabled(&main_exe, config.start_with_windows).map_err(generic_err)?;
    }

    let outcome = InstallOutcome {
        install_dir: config.install_dir.clone(),
        main_exe,
        elapsed: started.elapsed(),
        webview2,
        desktop_shortcut: config.create_desktop_shortcut && !config.no_shortcuts,
        autostart: config.start_with_windows && !config.update_mode,
    };
    crate::log_line(format!(
        "[install] completed in {:.2}s",
        outcome.elapsed.as_secs_f64()
    ));
    on_event(InstallProgressEvent::Finished(outcome.clone()));
    Ok(outcome)
}

fn install_self_as_uninstaller(install_dir: &std::path::Path) -> Result<(), InstallError> {
    let self_exe = std::env::current_exe().map_err(|e| generic_err(e.to_string()))?;
    let dest = install_dir.join(UNINSTALLER_BINARY);
    if !same_path(&self_exe, &dest) {
        fs::copy(&self_exe, &dest).map_err(|e| {
            generic_err(format!(
                "failed to copy uninstaller to {}: {e}",
                dest.display()
            ))
        })?;
    }
    Ok(())
}

fn apply_shortcuts(
    config: &InstallConfig,
    main_exe: &std::path::Path,
    old_binary: Option<&str>,
) -> Result<(), InstallError> {
    if let Some(old_name) = old_binary
        && !old_name.eq_ignore_ascii_case(MAIN_BINARY)
    {
        let old_exe = config.install_dir.join(old_name);
        if let Some(sm) = sys::start_menu_shortcut_path() {
            let _ = sys::update_shortcut_target_if_matches(&sm, &old_exe, main_exe);
        }
        if let Some(desk) = sys::desktop_shortcut_path() {
            let _ = sys::update_shortcut_target_if_matches(&desk, &old_exe, main_exe);
        }
    }

    if !config.update_mode && !config.no_shortcuts {
        sys::create_start_menu_shortcut(main_exe).map_err(generic_err)?;
        if config.create_desktop_shortcut {
            sys::create_desktop_shortcut(main_exe).map_err(generic_err)?;
        }
    }

    let mut refresh = vec![main_exe.to_path_buf()];
    if let Some(sm) = sys::start_menu_shortcut_path() {
        refresh.push(sm);
    }
    if let Some(desk) = sys::desktop_shortcut_path() {
        refresh.push(desk);
    }
    sys::notify_shell_icon_change(&refresh);
    Ok(())
}

fn generic_err(message: String) -> InstallError {
    InstallError {
        message,
        webview2_related: false,
        offline: false,
    }
}

fn same_path(a: &std::path::Path, b: &std::path::Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}
