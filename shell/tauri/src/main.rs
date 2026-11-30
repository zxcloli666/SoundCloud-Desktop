#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod main_window;

use std::sync::Arc;

use scd_host::{Host, Setup};
use tauri::{Manager, Url, WebviewUrl, WebviewWindowBuilder};

use main_window::{MAIN, MainWindow};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = Arc::new(MainWindow::new(app.handle().clone()));
            let dev_ui = std::env::var("SCD_DEV_UI").ok();
            let setup = Setup::installed()?;
            let host =
                tauri::async_runtime::block_on(Host::start(setup, window, dev_ui.as_deref()))?;
            let url: Url = host.issue_url().parse()?;
            WebviewWindowBuilder::new(app, MAIN, WebviewUrl::External(url))
                .title("SoundCloud Desktop")
                .inner_size(1200.0, 800.0)
                .min_inner_size(800.0, 470.0)
                .decorations(false)
                .visible(!host.starts_hidden())
                .build()?;
            app.manage(host);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the tauri shell failed");
}
