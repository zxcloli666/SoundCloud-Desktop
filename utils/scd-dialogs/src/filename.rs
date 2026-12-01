use std::path::PathBuf;

pub fn enforce_extension(path: PathBuf, extensions: &[String]) -> PathBuf {
    let Some(first) = extensions.first() else {
        return path;
    };
    let current = path.extension().and_then(|value| value.to_str());
    if current.is_some_and(|current| {
        extensions
            .iter()
            .any(|ext| ext.eq_ignore_ascii_case(current))
    }) {
        return path;
    }
    let mut raw = path.into_os_string();
    if !raw.as_encoded_bytes().ends_with(b".") {
        raw.push(".");
    }
    raw.push(first);
    PathBuf::from(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exts(list: &[&str]) -> Vec<String> {
        list.iter().map(|ext| (*ext).to_owned()).collect()
    }

    #[test]
    fn enforces_extension_without_clobbering_dots() {
        let m4a = exts(&["m4a"]);
        let cases = [
            ("/tmp/song.m4a", "/tmp/song.m4a"),
            ("/tmp/song.M4A", "/tmp/song.M4A"),
            ("/tmp/song", "/tmp/song.m4a"),
            ("/tmp/Artist - Pt. 2", "/tmp/Artist - Pt. 2.m4a"),
            ("/tmp/song.", "/tmp/song.m4a"),
            ("/tmp/preset.backup", "/tmp/preset.backup.m4a"),
        ];
        for (input, output) in cases {
            assert_eq!(
                enforce_extension(PathBuf::from(input), &m4a),
                PathBuf::from(output)
            );
        }
    }

    #[test]
    fn any_listed_extension_is_kept_and_no_list_changes_nothing() {
        let images = exts(&["jpg", "jpeg"]);
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/cover.JPEG"), &images),
            PathBuf::from("/tmp/cover.JPEG")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/cover.png"), &images),
            PathBuf::from("/tmp/cover.png.jpg")
        );
        assert_eq!(
            enforce_extension(PathBuf::from("/tmp/free"), &[]),
            PathBuf::from("/tmp/free")
        );
    }
}
