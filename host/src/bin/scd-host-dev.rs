use std::sync::Arc;

use sc_app::{PortError, Window};
use scd_host::Host;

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
    let dev_ui = std::env::var("SCD_DEV_UI").ok();
    let host = match Host::start(Arc::new(BrowserWindow), dev_ui.as_deref()).await {
        Ok(host) => host,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    println!("{}", host.issue_url());
    let _ = tokio::signal::ctrl_c().await;
}
