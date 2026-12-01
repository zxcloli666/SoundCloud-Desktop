use std::path::{Path, PathBuf};
use std::sync::Arc;

pub type LocalCovers = Arc<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

#[cfg(windows)]
pub(crate) fn file_cover_url(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    let plain = text.strip_prefix(r"\\?\").unwrap_or(text);
    let drive = plain.as_bytes();
    let local =
        drive.len() > 3 && drive[0].is_ascii_alphabetic() && drive[1] == b':' && drive[2] == b'\\';
    local.then(|| format!("file://{plain}"))
}

#[cfg(not(windows))]
pub(crate) fn file_cover_url(path: &Path) -> Option<String> {
    url::Url::from_file_path(path).ok().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_path_becomes_an_escaped_file_url() {
        let url = file_cover_url(Path::new("/data/local covers/a b.png")).unwrap();
        assert_eq!(url, "file:///data/local%20covers/a%20b.png");
        assert_eq!(file_cover_url(Path::new("relative.png")), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_verbatim_drive_path_becomes_a_plain_file_url() {
        let url = file_cover_url(Path::new(r"\\?\C:\Users\a b\covers\x.png")).unwrap();
        assert_eq!(url, r"file://C:\Users\a b\covers\x.png");
        assert_eq!(file_cover_url(Path::new(r"\\?\UNC\host\share\x.png")), None);
        assert_eq!(file_cover_url(Path::new("relative.png")), None);
    }
}
