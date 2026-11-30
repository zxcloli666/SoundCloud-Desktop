use std::path::PathBuf;

use crate::purpose::COVER_IMAGE_EXTENSIONS;

const MAX_NAME_LENGTH: usize = 120;

const RESERVED_DEVICES: &[&str] = &[
    "con", "prn", "aux", "nul", "com0", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
    "com8", "com9", "lpt0", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

pub fn normalize_cover_extension(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim().trim_start_matches('.');
    COVER_IMAGE_EXTENSIONS
        .iter()
        .copied()
        .find(|ext| ext.eq_ignore_ascii_case(trimmed))
}

pub fn default_save_name(raw_name: Option<&str>, fallback_stem: &str, ext: &str) -> String {
    let stem = raw_name
        .and_then(|raw| sanitize_stem(strip_matching_ext(raw.trim(), ext)))
        .and_then(|cleaned| sanitize_stem(strip_matching_ext(&cleaned, ext)))
        .unwrap_or_else(|| fallback_stem.to_owned());
    format!("{stem}.{ext}")
}

pub fn enforce_extension(path: PathBuf, ext: &str) -> PathBuf {
    if path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(ext))
    {
        return path;
    }
    let mut raw = path.into_os_string();
    if !raw.as_encoded_bytes().ends_with(b".") {
        raw.push(".");
    }
    raw.push(ext);
    PathBuf::from(raw)
}

pub fn sanitize_stem(raw: &str) -> Option<String> {
    let mut replaced = String::with_capacity(raw.len());
    let mut last_space = false;
    for ch in raw.chars() {
        if is_invalid_char(ch) {
            replaced.push('_');
            last_space = false;
        } else if ch.is_whitespace() {
            if !replaced.is_empty() && !last_space {
                replaced.push(' ');
                last_space = true;
            }
        } else {
            replaced.push(ch);
            last_space = false;
        }
    }
    let clipped: String = replaced.trim().chars().take(MAX_NAME_LENGTH).collect();
    let tidy = clipped.trim_end_matches(['.', ' ']);
    if tidy.is_empty() {
        return None;
    }
    if is_reserved_name(tidy) {
        Some(format!("_{tidy}"))
    } else {
        Some(tidy.to_owned())
    }
}

fn strip_matching_ext<'a>(raw: &'a str, ext: &str) -> &'a str {
    let suffix_len = ext.len() + 1;
    if raw.len() > suffix_len {
        let split = raw.len() - suffix_len;
        if raw.is_char_boundary(split) {
            let (head, tail) = raw.split_at(split);
            if let Some(found) = tail.strip_prefix('.')
                && found.eq_ignore_ascii_case(ext)
            {
                return head;
            }
        }
    }
    raw
}

fn is_invalid_char(ch: char) -> bool {
    matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
        || (ch as u32) < 32
        || ch == '\x7f'
}

fn is_reserved_name(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or(name);
    RESERVED_DEVICES
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(base))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_validates_cover_extensions() {
        assert_eq!(normalize_cover_extension("jpg"), Some("jpg"));
        assert_eq!(normalize_cover_extension(" .PNG "), Some("png"));
        assert_eq!(normalize_cover_extension("JPEG"), Some("jpeg"));
        assert_eq!(normalize_cover_extension("webp"), Some("webp"));
        assert_eq!(normalize_cover_extension("gif"), Some("gif"));
        assert_eq!(normalize_cover_extension(""), None);
        assert_eq!(normalize_cover_extension("exe"), None);
        assert_eq!(normalize_cover_extension("jpg/png"), None);
    }

    #[test]
    fn sanitizes_names_and_handles_reserved_and_unicode() {
        assert_eq!(
            default_save_name(Some("Artist / Song: Live?"), "track", "m4a"),
            "Artist _ Song_ Live_.m4a"
        );
        assert_eq!(
            default_save_name(Some("Artist - Song.M4A"), "track", "m4a"),
            "Artist - Song.m4a"
        );
        assert_eq!(default_save_name(Some("CON"), "track", "m4a"), "_CON.m4a");
        assert_eq!(
            default_save_name(Some("nul.backup"), "track", "m4a"),
            "_nul.backup.m4a"
        );
        assert_eq!(
            default_save_name(Some("   ...  "), "track", "m4a"),
            "track.m4a"
        );
        assert_eq!(
            default_save_name(None, "now-playing", "txt"),
            "now-playing.txt"
        );
        assert_eq!(
            default_save_name(Some("../../etc/passwd"), "track", "m4a"),
            ".._.._etc_passwd.m4a"
        );
        let long = "я".repeat(150);
        let result = default_save_name(Some(&long), "track", "m4a");
        assert_eq!(result.chars().count(), MAX_NAME_LENGTH + 4);
    }

    #[test]
    fn enforces_extension_without_clobbering_dots() {
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/song.m4a"), "m4a"),
            PathBuf::from("/tmp/song.m4a")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/song.M4A"), "m4a"),
            PathBuf::from("/tmp/song.M4A")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/song"), "m4a"),
            PathBuf::from("/tmp/song.m4a")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/Artist - Pt. 2"), "m4a"),
            PathBuf::from("/tmp/Artist - Pt. 2.m4a")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/song."), "m4a"),
            PathBuf::from("/tmp/song.m4a")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/preset.backup"), "txt"),
            PathBuf::from("/tmp/preset.backup.txt")
        );
    }
}
