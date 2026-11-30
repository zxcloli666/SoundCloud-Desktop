use std::path::PathBuf;

use scd_instance::{Acquire, InstanceConfig, InstanceError, InstanceLock};

use crate::host::StartError;

const IDENTIFIER: &str = "com.soundcloud.desktop";
const CACHE_DIR: &str = "cache";

pub struct Setup {
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub autostart: scd_autostart::AutostartConfig,
    pub instance: InstanceConfig,
    pub api: sc_api::Endpoints,
    pub scrobble: sc_scrobble::Endpoints,
    pub bases: sc_cache::Bases,
    pub health: bool,
    pub ffmpeg: bool,
    pub silent: bool,
    pub lock: Option<InstanceLock>,
}

impl Setup {
    pub fn installed() -> Result<Self, StartError> {
        let data_dir = dirs::data_dir().ok_or(StartError::NoDataDir)?;
        let cache_dir = dirs::cache_dir().ok_or(StartError::NoDataDir)?;
        Ok(Self {
            autostart: scd_autostart::AutostartConfig::system(),
            instance: InstanceConfig::system(),
            health: true,
            ffmpeg: true,
            ..Self::with_dirs(data_dir.join(IDENTIFIER), cache_dir.join(IDENTIFIER))
        })
    }

    pub fn in_dir(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let autostart = scd_autostart::AutostartConfig::in_dir(root.join("autostart"));
        let instance = InstanceConfig::in_dir(root.join("scheme"));
        Self {
            autostart,
            instance,
            ..Self::with_dirs(root.clone(), root.join(CACHE_DIR))
        }
    }

    pub fn acquire_instance(&mut self, args: &[String]) -> Result<bool, InstanceError> {
        self.instance.launch_args = args.to_vec();
        match scd_instance::acquire(&self.data_dir, args)? {
            Acquire::Primary(lock) => {
                self.lock = Some(lock);
                Ok(true)
            }
            Acquire::Secondary => Ok(false),
        }
    }

    fn with_dirs(data_dir: PathBuf, cache_dir: PathBuf) -> Self {
        Self {
            data_dir,
            cache_dir,
            autostart: scd_autostart::AutostartConfig::system(),
            instance: InstanceConfig::system(),
            api: sc_api::Endpoints::default(),
            scrobble: sc_scrobble::Endpoints::default(),
            bases: sc_cache::Bases::default(),
            health: false,
            ffmpeg: false,
            silent: false,
            lock: None,
        }
    }
}
