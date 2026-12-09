use std::sync::PoisonError;

use crate::dev_watch::DevThemeSnapshot;
use crate::files::InstalledVersion;
use crate::manager::ThemesManager;
use crate::mini_player::{
    ActiveMiniPlayerSlice, LoadedMiniPlayerTheme, load_validated_mini_player,
};

impl ThemesManager {
    pub(crate) fn sync_mini_player_theme(
        &self,
        effective: Option<&(String, InstalledVersion)>,
        dev: Option<&DevThemeSnapshot>,
    ) {
        let source_key = effective.map(|(id, ver)| {
            (
                id.clone(),
                ver.hash.clone(),
                ver.files.mini_player.clone(),
                dev.map_or(0, |d| d.revision),
            )
        });
        {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.mini_player_source == source_key {
                return;
            }
        }
        let Some((id, ver)) = effective else {
            let rev = self.store_mini_player(source_key, None);
            self.clear_mini_player_error_if_active();
            self.slices
                .mini_player
                .set_if_changed(ActiveMiniPlayerSlice {
                    theme_id: None,
                    hash: None,
                    revision: rev,
                    active: false,
                    error: None,
                });
            return;
        };
        let raw_bytes = if let Some(d) = dev {
            d.mini_player_bytes.clone()
        } else if let Some(mp_local) = &ver.files.mini_player {
            match self.files.read_mini_player_json(mp_local) {
                Ok(b) => Some(b),
                Err(err) => {
                    let reason = format!("cannot read mini-player.json: {err}");
                    let rev = self.store_mini_player(source_key, None);
                    self.emit_mini_player_fallback(id.clone(), ver.name.clone(), reason.clone());
                    self.slices
                        .mini_player
                        .set_if_changed(ActiveMiniPlayerSlice {
                            theme_id: Some(id.clone()),
                            hash: Some(ver.hash.clone()),
                            revision: rev,
                            active: false,
                            error: Some(reason),
                        });
                    return;
                }
            }
        } else {
            None
        };
        let Some(bytes) = raw_bytes else {
            let rev = self.store_mini_player(source_key, None);
            self.clear_mini_player_error_if_active();
            self.slices
                .mini_player
                .set_if_changed(ActiveMiniPlayerSlice {
                    theme_id: Some(id.clone()),
                    hash: Some(ver.hash.clone()),
                    revision: rev,
                    active: false,
                    error: None,
                });
            return;
        };
        let next_rev = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.mini_player_rev + 1
        };
        let result = load_validated_mini_player(
            id.clone(),
            ver.hash.clone(),
            next_rev,
            &bytes,
            |asset_name| {
                if let Some(d) = dev {
                    std::fs::read(d.assets_dir.join(asset_name)).ok()
                } else {
                    let local = ver.files.assets.get(asset_name)?;
                    self.files.read_asset_bytes(local)
                }
            },
        );
        match result {
            Ok(loaded) => {
                let rev = self.store_mini_player(source_key, Some(loaded));
                self.clear_mini_player_error_if_active();
                self.slices
                    .mini_player
                    .set_if_changed(ActiveMiniPlayerSlice {
                        theme_id: Some(id.clone()),
                        hash: Some(ver.hash.clone()),
                        revision: rev,
                        active: true,
                        error: None,
                    });
            }
            Err(reason) => {
                let rev = self.store_mini_player(source_key, None);
                self.emit_mini_player_fallback(id.clone(), ver.name.clone(), reason.clone());
                self.slices
                    .mini_player
                    .set_if_changed(ActiveMiniPlayerSlice {
                        theme_id: Some(id.clone()),
                        hash: Some(ver.hash.clone()),
                        revision: rev,
                        active: false,
                        error: Some(reason),
                    });
            }
        }
    }

    fn store_mini_player(
        &self,
        source: Option<(String, String, Option<String>, u64)>,
        loaded: Option<LoadedMiniPlayerTheme>,
    ) -> u64 {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.mini_player_rev += 1;
        let rev = state.mini_player_rev;
        state.mini_player_source = source;
        state.mini_player = loaded;
        rev
    }
}
