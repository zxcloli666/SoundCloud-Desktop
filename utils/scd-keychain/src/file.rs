use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use sc_chat::{ChatError, ChatResult, Zeroizing};
use uuid::Uuid;

use crate::vault::Vault;

const DIR: &str = "keys";

pub struct FileVault {
    dir: PathBuf,
}

impl FileVault {
    pub fn new(base_dir: &Path) -> Self {
        Self {
            dir: base_dir.join(DIR),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn exists(&self) -> bool {
        self.dir.is_dir()
    }

    pub fn create(&self) -> ChatResult<()> {
        fs::create_dir_all(&self.dir).map_err(|error| failed("create", error))?;
        private_dir(&self.dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn staged_path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.{}.new", Uuid::new_v4()))
    }
}

impl Vault for FileVault {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        let mut file = match File::open(self.path(name)) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(failed("open", error)),
        };
        let mut secret = Zeroizing::new(Vec::new());
        file.read_to_end(&mut secret)
            .map_err(|error| failed("read", error))?;
        Ok(Some(secret))
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        self.create()?;
        let path = self.path(name);
        let staged = self.staged_path(name);
        if let Err(error) = write_private(&staged, secret) {
            let _ = fs::remove_file(&staged);
            return Err(error);
        }
        fs::rename(&staged, &path).map_err(|error| {
            let _ = fs::remove_file(&staged);
            failed("rename", error)
        })
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        match fs::remove_file(self.path(name)) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(failed("delete", error)),
            _ => Ok(()),
        }
    }
}

fn write_private(path: &Path, secret: &[u8]) -> ChatResult<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| failed("create", error))?;
    file.write_all(secret)
        .map_err(|error| failed("write", error))?;
    file.sync_all().map_err(|error| failed("sync", error))
}

#[cfg(unix)]
fn private_dir(dir: &Path) -> ChatResult<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
        .map_err(|error| failed("chmod", error))
}

#[cfg(not(unix))]
fn private_dir(_dir: &Path) -> ChatResult<()> {
    Ok(())
}

fn failed(op: &str, error: std::io::Error) -> ChatError {
    tracing::warn!(op, %error, "file vault operation failed");
    ChatError::Keychain
}
