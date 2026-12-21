#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use sc_diag_app::BootConfig;
use scd_boot::BootState;
use scd_host::Setup;
use scd_shell_native::{RunOptions, run};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut boot = BootState::init_early(args.clone());
    let mut setup = Setup::installed().expect("failed to resolve app directories");
    setup.version = env!("CARGO_PKG_VERSION").to_owned();
    boot.apply_render_mode(&setup.data_dir);

    match sc_diag_app::boot(BootConfig::new(
        setup.data_dir.clone(),
        setup.log_dir.clone(),
        env!("CARGO_PKG_VERSION"),
    )) {
        Ok(sink) => setup.diag.log_sink = Some(sink),
        Err(error) => eprintln!("[Diagnostics] {error}"),
    }
    boot.log_deferred();
    let _ = rustls::crypto::ring::default_provider().install_default();

    #[cfg(target_os = "macos")]
    if scd_first_run::maybe_run_macos_move(&setup.data_dir, &args)
        == scd_first_run::FirstRunOutcome::ExitForRelaunch
    {
        return;
    }

    match setup.acquire_instance(&args) {
        Ok(true) => {}
        Ok(false) => return,
        Err(error) => panic!("single instance failed: {error}"),
    }
    #[cfg(target_os = "linux")]
    scd_first_run::maybe_run_appimage_integration(&setup.data_dir);

    let _ = scd_boot::webview_data::wipe_before_launch(
        &setup.cache_dir,
        &setup.local_data_dir,
        dirs::home_dir().as_deref(),
        Setup::app_identifier(),
    );
    #[cfg(windows)]
    scd_shell_native::webview2::exit_if_runtime_missing();

    setup.boot = boot;
    let options = RunOptions {
        dev_ui: std::env::var("SCD_DEV_UI").ok(),
        print_url: false,
    };
    if let Err(error) = run(setup, options) {
        panic!("native shell failed: {error}");
    }
}
