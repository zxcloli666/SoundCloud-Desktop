use std::path::Path;

use sc_app::{Opener, PortError};

pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open_url(&self, url: &str) -> Result<(), PortError> {
        opener::open(url).map_err(|error| PortError::new(error.to_string()))
    }

    fn reveal_path(&self, path: &Path) -> Result<(), PortError> {
        opener::reveal(path).map_err(|error| PortError::new(error.to_string()))
    }
}
