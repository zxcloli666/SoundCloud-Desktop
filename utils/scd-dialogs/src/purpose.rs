use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::DialogError;
use crate::filename::{default_save_name, normalize_cover_extension};

pub const UPLOAD_AUDIO_EXTENSIONS: &[&str] = &sc_library::AUDIO_EXTENSIONS;
pub const UPLOAD_ARTWORK_EXTENSIONS: &[&str] = &sc_library::ARTWORK_EXTENSIONS;
pub const LOCAL_AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "m4a", "mp4", "aac", "flac", "ogg", "oga", "opus", "wav",
];
pub const EQ_OPEN_EXTENSIONS: &[&str] = &["txt", "peace"];
pub const TEXT_EXTENSIONS: &[&str] = &["txt"];
pub const TRACK_AUDIO_EXTENSIONS: &[&str] = &["m4a"];
pub const CHAT_IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif"];
pub const CHAT_BACKDROP_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];
pub const APP_ICON_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];
pub const COVER_IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PickPurpose {
    UploadAudio,
    UploadArtwork,
    LocalFiles,
    LocalFolders,
    ExportFolder,
    StorageFolder,
    EqPreset,
    ChatImages,
    ChatAvatar,
    ChatBackdrop,
    AppIcon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EqSaveFormat {
    Apo,
    GraphicEq,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SavePurpose {
    EqPreset { format: EqSaveFormat },
    ObsText,
    TrackAudio,
    Cover { extension: String },
}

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
    pub enforce_extension: Option<String>,
}

pub fn build_pick_spec(
    purpose: PickPurpose,
    title: Option<&str>,
    label: Option<&str>,
    storage_dir: Option<&Path>,
) -> DialogSpec {
    let (mode, extensions, directory) = match purpose {
        PickPurpose::UploadAudio => (DialogMode::File, Some(UPLOAD_AUDIO_EXTENSIONS), None),
        PickPurpose::UploadArtwork => (DialogMode::File, Some(UPLOAD_ARTWORK_EXTENSIONS), None),
        PickPurpose::LocalFiles => (DialogMode::Files, Some(LOCAL_AUDIO_EXTENSIONS), None),
        PickPurpose::LocalFolders => (DialogMode::Folders, None, None),
        PickPurpose::ExportFolder => (DialogMode::Folder, None, None),
        PickPurpose::StorageFolder => {
            (DialogMode::Folder, None, storage_dir.map(Path::to_path_buf))
        }
        PickPurpose::EqPreset => (DialogMode::File, Some(EQ_OPEN_EXTENSIONS), None),
        PickPurpose::ChatImages => (DialogMode::Files, Some(CHAT_IMAGE_EXTENSIONS), None),
        PickPurpose::ChatAvatar => (DialogMode::File, Some(CHAT_IMAGE_EXTENSIONS), None),
        PickPurpose::ChatBackdrop => (DialogMode::File, Some(CHAT_BACKDROP_EXTENSIONS), None),
        PickPurpose::AppIcon => (DialogMode::File, Some(APP_ICON_EXTENSIONS), None),
    };
    DialogSpec {
        mode,
        title: clean_text(title),
        filter: extensions.map(|exts| make_filter(label, exts)),
        directory,
        file_name: None,
        enforce_extension: None,
    }
}

pub fn build_save_spec(
    purpose: &SavePurpose,
    name: Option<&str>,
    title: Option<&str>,
    label: Option<&str>,
) -> Result<DialogSpec, DialogError> {
    let (ext, fallback_stem) = match purpose {
        SavePurpose::EqPreset {
            format: EqSaveFormat::Apo,
        } => (TEXT_EXTENSIONS[0], "soundcloud-eq"),
        SavePurpose::EqPreset {
            format: EqSaveFormat::GraphicEq,
        } => (TEXT_EXTENSIONS[0], "soundcloud-graphiceq"),
        SavePurpose::ObsText => (TEXT_EXTENSIONS[0], "now-playing"),
        SavePurpose::TrackAudio => (TRACK_AUDIO_EXTENSIONS[0], "track"),
        SavePurpose::Cover { extension } => {
            let ext = normalize_cover_extension(extension).ok_or_else(|| {
                DialogError::BadArgs(format!("unsupported cover extension: {extension}"))
            })?;
            (ext, "cover")
        }
    };
    let exts = [ext];
    Ok(DialogSpec {
        mode: DialogMode::Save,
        title: clean_text(title),
        filter: Some(make_filter(label, &exts)),
        directory: None,
        file_name: Some(default_save_name(name, fallback_stem, ext)),
        enforce_extension: Some(ext.to_owned()),
    })
}

fn make_filter(label: Option<&str>, extensions: &[&str]) -> DialogFilter {
    let label = clean_text(label).unwrap_or_else(|| {
        extensions
            .iter()
            .map(|ext| format!("*.{ext}"))
            .collect::<Vec<_>>()
            .join(", ")
    });
    DialogFilter {
        label,
        extensions: extensions.iter().map(|ext| (*ext).to_owned()).collect(),
    }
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

    fn ext_list(spec: &DialogSpec) -> Vec<&str> {
        spec.filter
            .as_ref()
            .map(|f| f.extensions.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    #[test]
    fn maps_every_pick_purpose() {
        let storage = PathBuf::from("/data/soundcloud");
        let cases: Vec<(PickPurpose, DialogMode, &[&str], Option<&Path>)> = vec![
            (
                PickPurpose::UploadAudio,
                DialogMode::File,
                UPLOAD_AUDIO_EXTENSIONS,
                None,
            ),
            (
                PickPurpose::UploadArtwork,
                DialogMode::File,
                UPLOAD_ARTWORK_EXTENSIONS,
                None,
            ),
            (
                PickPurpose::LocalFiles,
                DialogMode::Files,
                LOCAL_AUDIO_EXTENSIONS,
                None,
            ),
            (PickPurpose::LocalFolders, DialogMode::Folders, &[], None),
            (PickPurpose::ExportFolder, DialogMode::Folder, &[], None),
            (
                PickPurpose::StorageFolder,
                DialogMode::Folder,
                &[],
                Some(storage.as_path()),
            ),
            (
                PickPurpose::EqPreset,
                DialogMode::File,
                EQ_OPEN_EXTENSIONS,
                None,
            ),
            (
                PickPurpose::ChatImages,
                DialogMode::Files,
                CHAT_IMAGE_EXTENSIONS,
                None,
            ),
            (
                PickPurpose::ChatAvatar,
                DialogMode::File,
                CHAT_IMAGE_EXTENSIONS,
                None,
            ),
            (
                PickPurpose::ChatBackdrop,
                DialogMode::File,
                CHAT_BACKDROP_EXTENSIONS,
                None,
            ),
            (
                PickPurpose::AppIcon,
                DialogMode::File,
                APP_ICON_EXTENSIONS,
                None,
            ),
        ];

        for (purpose, mode, exts, dir) in cases {
            let spec = build_pick_spec(purpose, Some("Title"), Some("Label"), Some(&storage));
            assert_eq!(spec.mode, mode, "{purpose:?}");
            assert_eq!(spec.title.as_deref(), Some("Title"), "{purpose:?}");
            assert_eq!(ext_list(&spec), exts, "{purpose:?}");
            assert_eq!(spec.directory.as_deref(), dir, "{purpose:?}");
            assert_eq!(spec.file_name, None, "{purpose:?}");
            assert_eq!(spec.enforce_extension, None, "{purpose:?}");
            if exts.is_empty() {
                assert!(spec.filter.is_none(), "{purpose:?}");
            } else {
                assert_eq!(spec.filter.as_ref().unwrap().label, "Label", "{purpose:?}");
            }
        }
    }

    #[test]
    fn maps_every_save_purpose() {
        let apo = build_save_spec(
            &SavePurpose::EqPreset {
                format: EqSaveFormat::Apo,
            },
            None,
            Some("Save EQ"),
            Some("EQ Preset"),
        )
        .unwrap();
        assert_eq!(apo.mode, DialogMode::Save);
        assert_eq!(apo.file_name.as_deref(), Some("soundcloud-eq.txt"));
        assert_eq!(apo.enforce_extension.as_deref(), Some("txt"));
        assert_eq!(ext_list(&apo), ["txt"]);
        assert_eq!(apo.filter.as_ref().unwrap().label, "EQ Preset");

        let graphic = build_save_spec(
            &SavePurpose::EqPreset {
                format: EqSaveFormat::GraphicEq,
            },
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(
            graphic.file_name.as_deref(),
            Some("soundcloud-graphiceq.txt")
        );
        assert_eq!(graphic.filter.as_ref().unwrap().label, "*.txt");

        let obs = build_save_spec(&SavePurpose::ObsText, None, None, Some("Text")).unwrap();
        assert_eq!(obs.file_name.as_deref(), Some("now-playing.txt"));
        assert_eq!(obs.enforce_extension.as_deref(), Some("txt"));
        assert_eq!(ext_list(&obs), ["txt"]);

        let track = build_save_spec(
            &SavePurpose::TrackAudio,
            Some("Artist - Song: Remix"),
            None,
            Some("Audio"),
        )
        .unwrap();
        assert_eq!(track.file_name.as_deref(), Some("Artist - Song_ Remix.m4a"));
        assert_eq!(track.enforce_extension.as_deref(), Some("m4a"));
        assert_eq!(ext_list(&track), ["m4a"]);

        let cover = build_save_spec(
            &SavePurpose::Cover {
                extension: ".PNG".into(),
            },
            Some("Artist - Cover"),
            None,
            Some("Image"),
        )
        .unwrap();
        assert_eq!(cover.file_name.as_deref(), Some("Artist - Cover.png"));
        assert_eq!(cover.enforce_extension.as_deref(), Some("png"));
        assert_eq!(ext_list(&cover), ["png"]);

        let bad_cover = build_save_spec(
            &SavePurpose::Cover {
                extension: "exe".into(),
            },
            Some("cover"),
            None,
            None,
        );
        assert!(matches!(bad_cover, Err(DialogError::BadArgs(_))));
    }

    #[test]
    fn strips_nul_bytes_and_falls_back_to_glob_filter_label() {
        let spec = build_pick_spec(
            PickPurpose::EqPreset,
            Some("  Pick\0File "),
            Some(" \0 "),
            None,
        );
        assert_eq!(spec.title.as_deref(), Some("PickFile"));
        assert_eq!(spec.filter.as_ref().unwrap().label, "*.txt, *.peace");
    }
}
