use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(crate) struct TextFile {
    path: Option<PathBuf>,
    written: Option<String>,
    failure: Option<String>,
}

impl TextFile {
    pub(crate) fn sync(&mut self, wanted: Option<&Path>, text: &str) -> Option<String> {
        if self.path.as_deref() != wanted {
            self.leave();
            self.path = wanted.map(Path::to_path_buf);
        }
        let path = self.path.as_deref()?;
        if self.written.as_deref() == Some(text) {
            return None;
        }
        match write_atomic(path, text) {
            Ok(()) => {
                self.written = Some(text.to_owned());
                self.failure = None;
                None
            }
            Err(error) => {
                let message = error.to_string();
                if self.failure.as_ref() != Some(&message) {
                    tracing::warn!(path = %path.display(), %error, "obs text file was not written");
                }
                self.failure = Some(message.clone());
                Some(message)
            }
        }
    }

    pub(crate) fn leave(&mut self) {
        let written = self.written.take();
        self.failure = None;
        let Some(path) = self.path.take() else {
            return;
        };
        if written.is_none_or(|text| text.is_empty()) {
            return;
        }
        if let Err(error) = write_atomic(&path, "") {
            tracing::warn!(path = %path.display(), %error, "obs text file was not cleared");
        }
    }
}

fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    let temp = PathBuf::from(temp);
    fs::write(&temp, text)?;
    fs::rename(&temp, path).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })
}
