use std::path::Path;

use scd_host::Host;

use crate::main_window::MainWindowHost;
use crate::miniplayer::MiniPlayerState;
use crate::pay_page::PayPageState;
use crate::tray_menu::TrayMenuState;
use crate::visibility;

pub(crate) struct ShellWindows {
    pub main: Option<MainWindowHost>,
    pub miniplayer: MiniPlayerState,
    pub tray_menu: TrayMenuState,
    pub pay_page: PayPageState,
    shut_down: bool,
}

impl ShellWindows {
    pub(crate) fn new(data_dir: &Path) -> Self {
        Self {
            main: None,
            miniplayer: MiniPlayerState::new(data_dir),
            tray_menu: TrayMenuState::default(),
            pay_page: PayPageState::default(),
            shut_down: false,
        }
    }

    pub(crate) fn shutdown(&mut self, host: &Host) {
        if self.shut_down {
            return;
        }
        self.shut_down = true;
        if let Some(main_win) = self.main.as_mut() {
            main_win.save_bounds();
        }
        let hidden = visibility::pages_hidden(host);
        self.pay_page.close(None);
        self.miniplayer.close(host);
        self.tray_menu.close();
        if let Some(main_win) = self.main.as_mut() {
            main_win.drop_webview();
        }
        host.shutdown_for_exit(hidden);
    }
}
