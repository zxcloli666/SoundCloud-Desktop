use std::path::PathBuf;

const IDENTIFIER: &str = "com.soundcloud.desktop";

pub fn data_dir() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join(IDENTIFIER))
}

pub fn cache_dir() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join(IDENTIFIER))
}
