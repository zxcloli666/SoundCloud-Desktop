use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::{MAIN_BINARY, UNINSTALLER_BINARY, sys};

#[derive(Debug, Clone)]
pub struct UninstallConfig {
    pub install_dir: PathBuf,
    pub keep_data: bool,
    pub update_mode: bool,
    pub in_place: bool,
}

impl UninstallConfig {
    pub fn from_cli(cli: &crate::cli::CliOptions) -> Self {
        let install_dir = cli
            .install_dir
            .clone()
            .or_else(detect_uninstaller_dir)
            .unwrap_or_else(crate::default_install_dir);
        Self {
            install_dir,
            keep_data: !cli.delete_data,
            update_mode: cli.update,
            in_place: cli.in_place,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UninstallSizes {
    pub app_bytes: u64,
    pub data_bytes: u64,
}

#[derive(Debug, Clone)]
pub enum UninstallProgressEvent {
    ClosingApp,
    RemovingFiles,
    CleaningRegistry,
    RemovingData,
    Finished,
}

pub fn measure_uninstall_sizes(install_dir: &Path) -> UninstallSizes {
    let app_bytes = crate::dir_size_bytes(install_dir);
    let data_bytes = crate::app_data_dirs()
        .iter()
        .map(|d| crate::dir_size_bytes(d))
        .sum();
    UninstallSizes {
        app_bytes,
        data_bytes,
    }
}

pub fn run_uninstall(
    config: &UninstallConfig,
    mut on_event: impl FnMut(UninstallProgressEvent),
) -> Result<(), String> {
    let main_exe = config.install_dir.join(MAIN_BINARY);
    crate::log_line(format!(
        "[uninstall] starting dir={} keep_data={} update={}",
        config.install_dir.display(),
        config.keep_data,
        config.update_mode
    ));

    on_event(UninstallProgressEvent::ClosingApp);
    sys::stop_running_app(&main_exe, Duration::from_secs(4))?;

    on_event(UninstallProgressEvent::RemovingFiles);
    let uninst_path = config.install_dir.join(UNINSTALLER_BINARY);
    let self_exe = std::env::current_exe().ok();
    let running_from_target = self_exe.as_ref().is_some_and(|p| {
        p.to_string_lossy()
            .eq_ignore_ascii_case(&uninst_path.to_string_lossy())
    });

    remove_installed_files(&config.install_dir, running_from_target)?;

    on_event(UninstallProgressEvent::CleaningRegistry);
    let _ = sys::delete_protocol_if_matches(&main_exe);
    sys::delete_uninstall_key();

    if !config.update_mode {
        sys::delete_app_user_model_id();
        sys::remove_start_menu_shortcut(&main_exe);
        sys::remove_desktop_shortcut(&main_exe);
        sys::delete_autostart_entries();
        sys::delete_app_reg_keys();
    }

    if !config.keep_data && !config.update_mode {
        on_event(UninstallProgressEvent::RemovingData);
        for dir in crate::app_data_dirs() {
            if dir.exists() {
                let _ = fs::remove_dir_all(&dir);
            }
        }
    }

    if running_from_target && !config.in_place {
        sys::remove_self_and_dir(&uninst_path, &config.install_dir);
    } else if !running_from_target {
        let _ = fs::remove_file(&uninst_path);
        let _ = fs::remove_dir(&config.install_dir);
    }

    crate::log_line("[uninstall] finished");
    on_event(UninstallProgressEvent::Finished);
    Ok(())
}

fn remove_installed_files(dir: &Path, skip_uninstaller: bool) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        let is_uninst = path
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(UNINSTALLER_BINARY));
        if skip_uninstaller && is_uninst {
            continue;
        }
        if path.is_dir() {
            let _ = fs::remove_dir_all(&path);
        } else {
            let _ = fs::remove_file(&path);
        }
    }
    Ok(())
}

fn detect_uninstaller_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let name = exe.file_name()?.to_string_lossy().to_ascii_lowercase();
    if name == UNINSTALLER_BINARY {
        return exe.parent().map(Path::to_path_buf);
    }
    None
}
