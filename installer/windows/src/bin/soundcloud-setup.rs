#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
const EMBEDDED_ARCHIVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.tar.zst"));
#[cfg(windows)]
const EMBEDDED_RAW_BYTES: &str = env!("SCD_PAYLOAD_UNCOMPRESSED_BYTES");

#[cfg(windows)]
fn main() -> ExitCode {
    use scd_installer_windows::cli::{AppMode, CliOptions, UiMode};
    use scd_installer_windows::i18n::system_lang;
    use scd_installer_windows::install::{InstallConfig, run_install};
    use scd_installer_windows::ui::window::{run_setup_gui, run_uninstall_gui};
    use scd_installer_windows::uninstall::{UninstallConfig, run_uninstall};
    use scd_installer_windows::{init_log, log_line, sys};

    sys::enable_dpi_awareness();
    let cli = CliOptions::from_env(AppMode::Install);
    init_log(cli.log_file.clone());
    let lang = cli.lang.unwrap_or_else(system_lang);
    let raw_bytes = EMBEDDED_RAW_BYTES.parse::<u64>().unwrap_or(0);

    let code = match (cli.app_mode, cli.ui_mode) {
        (AppMode::Install, UiMode::Silent) => {
            sys::attach_parent_console();
            let cfg = InstallConfig::from_cli(&cli, EMBEDDED_ARCHIVE, raw_bytes);
            match run_install(&cfg, |_| {}) {
                Ok(outcome) => {
                    if cli.should_relaunch_after_install() {
                        let _ = sys::launch_app(&outcome.main_exe, &cli.relaunch_args);
                    }
                    0
                }
                Err(err) => {
                    log_line(format!("[setup] silent install failed: {err}"));
                    eprintln!("SoundCloud setup failed: {err}");
                    1
                }
            }
        }
        (AppMode::Uninstall, UiMode::Silent) => {
            sys::attach_parent_console();
            let cfg = UninstallConfig::from_cli(&cli);
            match run_uninstall(&cfg, |_| {}) {
                Ok(()) => 0,
                Err(err) => {
                    log_line(format!("[uninstall] silent uninstall failed: {err}"));
                    eprintln!("SoundCloud uninstall failed: {err}");
                    1
                }
            }
        }
        (AppMode::Install, UiMode::Interactive | UiMode::Passive) => {
            run_setup_gui(cli, lang, EMBEDDED_ARCHIVE, raw_bytes)
        }
        (AppMode::Uninstall, UiMode::Interactive | UiMode::Passive) => run_uninstall_gui(cli, lang),
    };
    ExitCode::from(code as u8)
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("runs on Windows only");
    ExitCode::from(2)
}
