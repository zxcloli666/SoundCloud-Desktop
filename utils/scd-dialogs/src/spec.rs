use std::path::PathBuf;

use sc_app::{FileFilter, OpenSpec, PickKind, SaveSpec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogMode {
    File,
    Files,
    Folder,
    Folders,
    Save,
}

impl DialogMode {
    pub fn is_multiple(self) -> bool {
        matches!(self, Self::Files | Self::Folders)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogFilter {
    pub label: String,
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogSpec {
    pub mode: DialogMode,
    pub title: Option<String>,
    pub filter: Option<DialogFilter>,
    pub directory: Option<PathBuf>,
    pub file_name: Option<String>,
}

impl DialogSpec {
    pub fn open(spec: OpenSpec) -> Self {
        let mode = match spec.kind {
            PickKind::File => DialogMode::File,
            PickKind::Files => DialogMode::Files,
            PickKind::Folder => DialogMode::Folder,
            PickKind::Folders => DialogMode::Folders,
        };
        let filter = match mode {
            DialogMode::Folder | DialogMode::Folders => None,
            _ => spec.filter.and_then(dialog_filter),
        };
        Self {
            mode,
            title: clean_text(spec.title.as_deref()),
            filter,
            directory: spec.directory,
            file_name: None,
        }
    }

    pub fn save(spec: SaveSpec) -> Self {
        Self {
            mode: DialogMode::Save,
            title: clean_text(spec.title.as_deref()),
            filter: spec.filter.and_then(dialog_filter),
            directory: spec.directory,
            file_name: clean_text(Some(&spec.name)),
        }
    }
}

fn dialog_filter(filter: FileFilter) -> Option<DialogFilter> {
    let extensions: Vec<String> = filter
        .extensions
        .iter()
        .filter_map(|ext| clean_text(Some(ext.trim_start_matches('.'))))
        .collect();
    if extensions.is_empty() {
        return None;
    }
    let label = clean_text(filter.label.as_deref()).unwrap_or_else(|| {
        extensions
            .iter()
            .map(|ext| format!("*.{ext}"))
            .collect::<Vec<_>>()
            .join(", ")
    });
    Some(DialogFilter { label, extensions })
}

fn clean_text(input: Option<&str>) -> Option<String> {
    let cleaned: String = input?.chars().filter(|&ch| ch != '\0').collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(kind: PickKind, filter: Option<FileFilter>) -> DialogSpec {
        DialogSpec::open(OpenSpec {
            kind,
            title: Some("Title".into()),
            filter,
            directory: Some(PathBuf::from("/music")),
        })
    }

    #[test]
    fn every_pick_kind_maps_to_its_mode() {
        let images = || Some(FileFilter::new(Some("Images".into()), &["png", "jpg"]));
        let cases = [
            (PickKind::File, DialogMode::File, false),
            (PickKind::Files, DialogMode::Files, true),
            (PickKind::Folder, DialogMode::Folder, false),
            (PickKind::Folders, DialogMode::Folders, true),
        ];
        for (kind, mode, multiple) in cases {
            let spec = open(kind, images());
            assert_eq!(spec.mode, mode, "{kind:?}");
            assert_eq!(spec.mode.is_multiple(), multiple, "{kind:?}");
            assert_eq!(spec.title.as_deref(), Some("Title"), "{kind:?}");
            assert_eq!(spec.directory, Some(PathBuf::from("/music")), "{kind:?}");
            assert_eq!(spec.file_name, None, "{kind:?}");
        }
        let file = open(PickKind::File, images());
        assert_eq!(
            file.filter,
            Some(DialogFilter {
                label: "Images".into(),
                extensions: vec!["png".into(), "jpg".into()],
            })
        );
        assert_eq!(open(PickKind::Folder, images()).filter, None);
        assert_eq!(open(PickKind::Files, None).filter, None);
    }

    #[test]
    fn a_save_keeps_its_name_and_filter() {
        let spec = DialogSpec::save(SaveSpec {
            title: None,
            name: "Artist - Song.m4a".into(),
            filter: Some(FileFilter::new(None, &["m4a"])),
            directory: None,
        });
        assert_eq!(spec.mode, DialogMode::Save);
        assert_eq!(spec.title, None);
        assert_eq!(spec.file_name.as_deref(), Some("Artist - Song.m4a"));
        assert_eq!(
            spec.filter,
            Some(DialogFilter {
                label: "*.m4a".into(),
                extensions: vec!["m4a".into()],
            })
        );
    }

    #[test]
    fn strips_nul_bytes_and_falls_back_to_a_glob_filter_label() {
        let spec = DialogSpec::open(OpenSpec {
            kind: PickKind::File,
            title: Some("  Pick\0File ".into()),
            filter: Some(FileFilter::new(Some(" \0 ".into()), &["txt", ".peace", ""])),
            directory: None,
        });
        assert_eq!(spec.title.as_deref(), Some("PickFile"));
        let filter = spec.filter.unwrap();
        assert_eq!(filter.label, "*.txt, *.peace");
        assert_eq!(filter.extensions, ["txt", "peace"]);
    }
}
