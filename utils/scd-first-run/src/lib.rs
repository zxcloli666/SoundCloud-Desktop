pub mod appimage;
pub mod i18n;
pub mod icons;
pub mod mac_detect;
#[cfg(target_os = "macos")]
pub mod mac_ops;
#[cfg(target_os = "macos")]
pub mod mac_process;
#[cfg(target_os = "macos")]
mod mac_translocate;
pub mod prefs;
pub mod ui;

pub const MAC_BUNDLE_NAME: &str = "soundcloud-desktop.app";
pub const MAC_BUNDLE_ID: &str = "com.soundcloud.desktop";
pub const MAC_APPLICATIONS_DIR: &str = "/Applications";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstRunOutcome {
    Continue,
    ExitForRelaunch,
}

#[cfg(target_os = "macos")]
pub fn maybe_run_macos_move(data_dir: &std::path::Path, launch_args: &[String]) -> FirstRunOutcome {
    let config = mac_ops::MoveConfig::system(data_dir.to_path_buf(), launch_args.to_vec());
    run_macos_move_with_config(config)
}

#[cfg(target_os = "macos")]
pub fn run_macos_move_with_config(config: mac_ops::MoveConfig) -> FirstRunOutcome {
    let prefs = prefs::load_prefs(&config.data_dir);
    if prefs.skip_move_to_applications {
        return FirstRunOutcome::Continue;
    }
    let Ok(exe) = std::env::current_exe() else {
        return FirstRunOutcome::Continue;
    };
    let Some(ctx) = mac_ops::detect_live_context(&exe, &config) else {
        return FirstRunOutcome::Continue;
    };
    let lang = i18n::system_lang();
    ui::mac_loop::run_mac_move_dialog(ctx, config, lang)
}

#[cfg(target_os = "linux")]
pub fn maybe_run_appimage_integration(data_dir: &std::path::Path) {
    let appimage_env = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
    let home = dirs::home_dir();
    let xdg_env = std::env::var("XDG_DATA_HOME").ok();
    let Some(xdg_data_home) = appimage::resolve_xdg_data_home(xdg_env.as_deref(), home.as_deref())
    else {
        return;
    };
    match appimage::inspect_appimage_state(
        appimage_env.as_deref(),
        &xdg_data_home,
        data_dir,
        home.as_deref(),
    ) {
        appimage::AppImagePlan::Nothing => {}
        appimage::AppImagePlan::RefreshInPlace {
            appimage_path,
            xdg_data_home,
        } => {
            if let Err(err) = appimage::install_appimage_integration(&appimage_path, &xdg_data_home)
            {
                tracing::warn!(%err, "failed to refresh AppImage desktop entry");
            }
        }
        appimage::AppImagePlan::PromptUser {
            appimage_path,
            xdg_data_home,
            display_desktop_path,
        } => {
            let lang = i18n::system_lang();
            ui::appimage_loop::run_appimage_dialog(
                &appimage_path,
                &xdg_data_home,
                data_dir,
                display_desktop_path,
                lang,
            );
        }
    }
}
