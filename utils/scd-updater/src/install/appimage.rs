use std::fs::{self, File};
use std::io;
use std::path::Path;

pub(crate) fn install(file: &Path, target: &Path) -> io::Result<()> {
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::other("the AppImage has no folder"))?;
    let permissions = fs::metadata(target)?.permissions();
    let mut staged = tempfile::Builder::new()
        .prefix(".update-")
        .tempfile_in(dir)?;
    io::copy(&mut File::open(file)?, staged.as_file_mut())?;
    staged.as_file().sync_all()?;
    fs::set_permissions(staged.path(), permissions)?;
    staged.persist(target).map_err(|error| error.error)?;
    Ok(())
}
