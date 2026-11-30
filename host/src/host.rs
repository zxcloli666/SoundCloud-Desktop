use std::fmt;
use std::io;
use std::sync::Arc;

use sc_app::{App, Config, Ports, Window};
use scd_http::{Server, Ui};
use tokio::runtime::Handle;

use crate::paths;
use crate::system_opener::SystemOpener;

pub struct Host {
    app: App,
    server: Server,
}

#[derive(Debug)]
pub enum StartError {
    NoDataDir,
    Server(io::Error),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDataDir => f.write_str("this os has no user data directory"),
            Self::Server(error) => write!(f, "local server did not start: {error}"),
        }
    }
}

impl std::error::Error for StartError {}

impl Host {
    pub async fn start(window: Arc<dyn Window>, dev_ui: Option<&str>) -> Result<Self, StartError> {
        let config = Config {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            data_dir: paths::data_dir().ok_or(StartError::NoDataDir)?,
            cache_dir: paths::cache_dir().ok_or(StartError::NoDataDir)?,
        };
        let ports = Ports {
            window,
            opener: Arc::new(SystemOpener),
        };
        let app = App::builder(config, Handle::current(), ports).build();
        let ui = match dev_ui {
            Some(url) => Ui::dev(url),
            None => Ok(Ui::Embedded),
        }
        .map_err(StartError::Server)?;
        let server = Server::start(app.clone(), ui)
            .await
            .map_err(StartError::Server)?;
        Ok(Self { app, server })
    }

    pub fn app(&self) -> &App {
        &self.app
    }

    pub fn issue_url(&self) -> String {
        self.server.issue_url()
    }
}
