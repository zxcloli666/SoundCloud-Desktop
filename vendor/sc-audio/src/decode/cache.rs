use std::path::PathBuf;

use sha2::{Digest, Sha256};

#[derive(Clone, Debug)]
pub struct AnalysisCache {
    dir: PathBuf,
    key: String,
}

impl AnalysisCache {
    pub fn new(dir: PathBuf, key: String) -> Self {
        Self { dir, key }
    }

    fn file(&self, extension: &str) -> PathBuf {
        let hash = hex::encode(Sha256::digest(self.key.as_bytes()));
        self.dir.join(format!("{hash}.{extension}"))
    }

    pub fn read(&self, extension: &str) -> Option<String> {
        std::fs::read_to_string(self.file(extension)).ok()
    }

    pub fn write(&self, extension: &str, text: &str) {
        if !self.dir.is_dir() {
            if !self.dir.parent().is_some_and(std::path::Path::is_dir) {
                return;
            }
            if let Err(error) = std::fs::create_dir(&self.dir)
                && error.kind() != std::io::ErrorKind::AlreadyExists
            {
                return;
            }
        }
        let _ = std::fs::write(self.file(extension), text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sc-audio-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn written_text_reads_back_per_extension() {
        let dir = temp_dir("cache");
        let cache = AnalysisCache::new(dir.clone(), "track:1".into());
        assert_eq!(cache.read("gain"), None);
        cache.write("gain", "3:1.5");
        cache.write("silence", "1:2.000:");
        assert_eq!(cache.read("gain").as_deref(), Some("3:1.5"));
        assert_eq!(cache.read("silence").as_deref(), Some("1:2.000:"));
        let other = AnalysisCache::new(dir.clone(), "track:2".into());
        assert_eq!(other.read("gain"), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_file_name_does_not_leak_the_key() {
        let cache = AnalysisCache::new(PathBuf::from("dir"), "secret/key".into());
        let name = cache.file("gain");
        assert!(!name.to_string_lossy().contains("secret"));
        assert_eq!(name.extension().unwrap(), "gain");
    }

    #[test]
    fn does_not_recreate_a_deleted_root() {
        let root = temp_dir("deleted-root");
        std::fs::create_dir_all(&root).unwrap();
        let dir = root.join("audio-normalization");
        let cache = AnalysisCache::new(dir.clone(), "track:1".into());
        std::fs::remove_dir_all(&root).unwrap();
        cache.write("gain", "3:1.5");
        assert!(!root.exists());
        assert!(!dir.exists());
    }
}
