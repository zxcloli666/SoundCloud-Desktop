#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use scd_installer_windows::cli::{AppMode, CliOptions, UiMode};
    use scd_installer_windows::i18n::system_lang;
    use scd_installer_windows::ui::window::run_uninstall_gui;
    use scd_installer_windows::uninstall::{UninstallConfig, run_uninstall};
    use scd_installer_windows::{init_log, log_line, sys};

    sys::enable_dpi_awareness();
    let cli = CliOptions::from_env(AppMode::Uninstall);
    init_log(cli.log_file.clone());
    let lang = cli.lang.unwrap_or_else(system_lang);

    let code = match cli.ui_mode {
        UiMode::Silent => {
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
        UiMode::Interactive | UiMode::Passive => run_uninstall_gui(cli, lang),
    };
    ExitCode::from(code as u8)
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("runs on Windows only");
    ExitCode::from(2)
}
