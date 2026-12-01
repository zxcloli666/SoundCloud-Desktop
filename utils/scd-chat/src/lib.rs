mod dock;
mod relocate;
mod rpc;

use std::path::{Path, PathBuf};

use sc_app::Builder;
use sc_store::{Error as StoreError, Store};

pub use dock::{DockHandle, DockLayout};
pub use relocate::{Disk, Moved, RealDisk, relocate, settle};
pub use rpc::{DockOpenArg, DockSetHotkeyArg, DockShowArg, DockTabsArg, DockWidthArg};

pub const DIR: &str = scd_keychain::CHAT_DIR;
pub const DOCK_KEY: &str = "chat.dock";

const DOCK_DOC: &str = "chat-dock";

pub fn home(roaming: &Path, local: Option<&Path>) -> PathBuf {
    let old = roaming.join(DIR);
    match local {
        Some(local) => settle(&old, &local.join(DIR), &RealDisk),
        None => old,
    }
}

pub fn register(app: &mut Builder, store: &Store) -> Result<DockHandle, StoreError> {
    let doc = dock::open(store, &app.config().data_dir, DOCK_DOC)?;
    let slice = app.slice(DOCK_KEY, doc.get());
    let handle = DockHandle::new(doc, slice);
    app.provide(handle.clone());
    rpc::register(app);
    Ok(handle)
}

#[cfg(test)]
mod tests;
