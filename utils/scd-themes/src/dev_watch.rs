use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, Weak};
use std::time::{Duration, UNIX_EPOCH};

use sc_app::Builder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::watch;

use crate::files::{InstalledVersion, ThemeFiles};
use crate::manager::ThemesManager;
use crate::mini_player::limits::MINI_PLAYER_FILE_NAME;
use crate::rules::{THEME_FONTS, ThemeScheme, is_hex_color, is_theme_asset_name, is_theme_id};

const POLL_INTERVAL: Duration = Duration::from_millis(350);

#[derive(Debug, Clone)]
pub(crate) struct DevThemeSnapshot {
    pub fingerprint: String,
    pub id: String,
    pub version: InstalledVersion,
    pub css_raw: String,
    pub mini_player_bytes: Option<Vec<u8>>,
    pub assets_dir: PathBuf,
    pub revision: u64,
}

pub(crate) fn fingerprint_dev_dir(dir: &Path) -> String {
    let mut entries: Vec<(String, u64, u128)> = Vec::new();
    for name in ["theme.json", "theme.css", MINI_PLAYER_FILE_NAME] {
        if let Some((len, nanos)) = file_stamp(&dir.join(name)) {
            entries.push((name.to_owned(), len, nanos));
        }
    }
    let assets_dir = dir.join("assets");
    if let Ok(read) = std::fs::read_dir(&assets_dir) {
        for item in read.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            if is_theme_asset_name(&name)
                && let Some((len, nanos)) = file_stamp(&item.path())
            {
                entries.push((format!("assets/{name}"), len, nanos));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut hasher = Sha256::new();
    for (name, len, nanos) in entries {
        hasher.update(name.as_bytes());
        hasher.update(b":");
        hasher.update(len.to_le_bytes());
        hasher.update(nanos.to_le_bytes());
        hasher.update(b";");
    }
    hex::encode(hasher.finalize())
}

fn file_stamp(path: &Path) -> Option<(u64, u128)> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some((meta.len(), nanos))
}

pub(crate) fn load_dev_theme_snapshot(dir: &Path, revision: u64) -> Option<DevThemeSnapshot> {
    if !dir.is_dir() {
        return None;
    }
    let fingerprint = fingerprint_dev_dir(dir);
    let fallback_id = dir
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_ascii_lowercase())
        .filter(|s| is_theme_id(s))
        .unwrap_or_else(|| "dev-theme".to_owned());

    let meta_bytes = std::fs::read(dir.join("theme.json")).unwrap_or_default();
    let meta: Option<Value> = serde_json::from_slice(&meta_bytes).ok();
    let obj = meta.as_ref().and_then(Value::as_object);

    let id = obj
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
        .filter(|s| is_theme_id(s))
        .map(str::to_owned)
        .unwrap_or(fallback_id);
    let name = obj
        .and_then(|o| o.get("name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| id.clone());
    let version = obj
        .and_then(|o| o.get("version"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "0.0.0-dev".to_owned());
    let accent = obj
        .and_then(|o| o.get("accent"))
        .and_then(Value::as_str)
        .filter(|s| is_hex_color(s))
        .map(str::to_owned);
    let background = obj
        .and_then(|o| o.get("background"))
        .and_then(Value::as_str)
        .filter(|s| is_hex_color(s))
        .map(str::to_owned);
    let font = obj
        .and_then(|o| o.get("font"))
        .and_then(Value::as_str)
        .filter(|s| THEME_FONTS.contains(s))
        .map(str::to_owned);
    let scheme = obj
        .and_then(|o| o.get("scheme"))
        .and_then(Value::as_str)
        .and_then(ThemeScheme::parse);

    let css_raw = std::fs::read_to_string(dir.join("theme.css")).unwrap_or_default();
    let css_sha = hex::encode(Sha256::digest(css_raw.as_bytes()));
    let mp_path = dir.join(MINI_PLAYER_FILE_NAME);
    let mini_player_bytes = mp_path
        .is_file()
        .then(|| std::fs::read(&mp_path).unwrap_or_default());
    let mini_player_local = mini_player_bytes
        .as_ref()
        .map(|b| format!("{}.json", hex::encode(Sha256::digest(b))));

    let assets_dir = dir.join("assets");
    let mut assets = BTreeMap::new();
    if let Ok(read) = std::fs::read_dir(&assets_dir) {
        for item in read.flatten() {
            let file_name = item.file_name().to_string_lossy().into_owned();
            if is_theme_asset_name(&file_name) && item.path().is_file() {
                assets.insert(file_name.clone(), file_name);
            }
        }
    }

    let mut hash_in = Sha256::new();
    hash_in.update(&meta_bytes);
    hash_in.update(css_raw.as_bytes());
    if let Some(mp) = &mini_player_bytes {
        hash_in.update(mp);
    }
    hash_in.update(fingerprint.as_bytes());
    let hash = hex::encode(hash_in.finalize());

    Some(DevThemeSnapshot {
        fingerprint,
        id,
        version: InstalledVersion {
            version,
            hash,
            rev: "0000000000000000000000000000000000000000".to_owned(),
            name,
            accent,
            background,
            font,
            scheme,
            files: ThemeFiles {
                css: format!("{css_sha}.css"),
                mini_player: mini_player_local,
                assets,
            },
        },
        css_raw,
        mini_player_bytes,
        assets_dir,
        revision,
    })
}

pub(crate) fn spawn_dev_watcher(
    app: &Builder,
    weak: Weak<ThemesManager>,
    dir: PathBuf,
    mut stop: watch::Receiver<bool>,
) {
    app.runtime().spawn(async move {
        let mut tick = tokio::time::interval(POLL_INTERVAL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        tick.tick().await;
        loop {
            tokio::select! {
                _ = stop.wait_for(|&stopped| stopped) => return,
                _ = tick.tick() => {}
            }
            let Some(manager) = weak.upgrade() else {
                return;
            };
            let check_dir = dir.clone();
            let fp = tokio::task::spawn_blocking(move || fingerprint_dev_dir(&check_dir))
                .await
                .unwrap_or_default();
            let unchanged = {
                let state = manager.state.lock().unwrap_or_else(PoisonError::into_inner);
                state
                    .dev_theme
                    .as_ref()
                    .is_some_and(|snap| snap.fingerprint == fp)
            };
            if !unchanged {
                manager.reload_dev_theme();
            }
        }
    });
}

impl ThemesManager {
    pub(crate) fn reload_dev_theme(&self) -> bool {
        let Some(dir) = self.dev_theme_dir.as_ref() else {
            return false;
        };
        let next_rev = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.dev_theme.as_ref().map_or(1, |s| s.revision + 1)
        };
        let next = load_dev_theme_snapshot(dir, next_rev);
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let same = match (&state.dev_theme, &next) {
                (Some(a), Some(b)) => a.fingerprint == b.fingerprint,
                (None, None) => true,
                _ => false,
            };
            if !same {
                state.dev_theme = next;
                true
            } else {
                false
            }
        };
        if changed {
            self.publish_active_and_look();
        }
        changed
    }
}
