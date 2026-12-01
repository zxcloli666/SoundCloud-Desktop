use sc_app::{FileFilter, OpenSpec, PickError, PickKind, PickText};

use crate::custom_assets::{
    CSS_ASSET_EXTENSIONS, CSS_ASSET_MAX_BYTES, CssAssetError, CssAssetItem, add_asset_from_path,
    assets_dir, remove_asset,
};
use crate::fonts::{
    FONT_EXTENSIONS, FontSlice, fonts_dir, import_font_from_path, remove_font_file,
};
use crate::manager::ThemesManager;
use crate::slices::ThemeNoticeKind;

impl ThemesManager {
    pub(crate) async fn pick_css_asset(
        &self,
        pick: PickText,
    ) -> Result<Option<CssAssetItem>, String> {
        let title = pick
            .title
            .or_else(|| Some(self.text("themes.pick_asset_title", &[])));
        let label = pick
            .label
            .or_else(|| Some(self.text("themes.pick_asset_label", &[])));
        let spec = OpenSpec {
            kind: PickKind::File,
            title,
            filter: Some(FileFilter::new(label, &CSS_ASSET_EXTENSIONS)),
            directory: None,
        };
        let paths = self
            .picker
            .open(spec)
            .await
            .map_err(|err: PickError| err.to_string())?;
        let Some(path) = paths.into_iter().next() else {
            return Ok(None);
        };
        let dir = assets_dir(&self.data_dir);
        let outcome = self
            .runtime
            .spawn_blocking(move || add_asset_from_path(&dir, &path))
            .await
            .map_err(|err| err.to_string())?;
        match outcome {
            Ok(item) => {
                self.publish_css_assets();
                Ok(Some(item))
            }
            Err(CssAssetError::Type) => {
                self.emit_notice(ThemeNoticeKind::CssAssetType, None, None, None, &[]);
                Err("unsupported image format".to_owned())
            }
            Err(CssAssetError::Size) => {
                let mb = (CSS_ASSET_MAX_BYTES / (1024 * 1024)).to_string();
                self.emit_notice(
                    ThemeNoticeKind::CssAssetSize,
                    None,
                    None,
                    None,
                    &[("mb", &mb)],
                );
                Err("image exceeds 10 MB limit".to_owned())
            }
            Err(CssAssetError::Failed) => {
                self.emit_notice(ThemeNoticeKind::CssAssetFailed, None, None, None, &[]);
                Err("failed to save css asset".to_owned())
            }
        }
    }

    pub(crate) fn remove_css_asset(&self, name: &str) -> Result<(), String> {
        remove_asset(&assets_dir(&self.data_dir), name)
            .map_err(|_| "invalid css asset name".to_owned())?;
        self.publish_css_assets();
        Ok(())
    }

    pub(crate) async fn pick_font(&self, pick: PickText) -> Result<Option<FontSlice>, String> {
        let title = pick
            .title
            .or_else(|| Some(self.text("themes.pick_font_title", &[])));
        let label = pick
            .label
            .or_else(|| Some(self.text("themes.pick_font_label", &[])));
        let spec = OpenSpec {
            kind: PickKind::File,
            title,
            filter: Some(FileFilter::new(label, &FONT_EXTENSIONS)),
            directory: None,
        };
        let paths = self
            .picker
            .open(spec)
            .await
            .map_err(|err: PickError| err.to_string())?;
        let Some(path) = paths.into_iter().next() else {
            return Ok(None);
        };
        let dir = fonts_dir(&self.data_dir);
        let outcome = self
            .runtime
            .spawn_blocking(move || import_font_from_path(&dir, &path))
            .await
            .map_err(|err| err.to_string())?;
        match outcome {
            Ok(imported) => {
                let prev = self.desktop.read(|s| s.custom_font_file.clone());
                if !prev.is_empty() && prev != imported.file_name {
                    remove_font_file(&fonts_dir(&self.data_dir), &prev);
                }
                self.desktop
                    .set_custom_font(&imported.family, &imported.file_name);
                self.publish_active_and_look();
                Ok(Some(self.slices.font.get()))
            }
            Err(_) => {
                self.emit_notice(ThemeNoticeKind::FontUploadFailed, None, None, None, &[]);
                Err("could not read font file".to_owned())
            }
        }
    }

    pub(crate) fn remove_font(&self) -> FontSlice {
        let prev = self.desktop.read(|s| s.custom_font_file.clone());
        if !prev.is_empty() {
            remove_font_file(&fonts_dir(&self.data_dir), &prev);
        }
        self.desktop.clear_custom_font();
        self.publish_active_and_look();
        self.slices.font.get()
    }
}
