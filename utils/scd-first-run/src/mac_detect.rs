use std::path::{Path, PathBuf};

use sc_i18n::Lang;

use crate::i18n::{t, t_args};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveOrigin {
    DmgVolume {
        volume_name: String,
        mount_point: PathBuf,
    },
    Downloads,
    AppTranslocation {
        dmg_mount_point: Option<PathBuf>,
    },
}

impl MoveOrigin {
    pub fn pill_label(&self, lang: Lang) -> String {
        match self {
            Self::DmgVolume { volume_name, .. } => {
                t_args(lang, "mac_origin_dmg", &[("volume", volume_name)])
            }
            Self::Downloads => t(lang, "mac_origin_downloads"),
            Self::AppTranslocation { .. } => t(lang, "mac_origin_translocation"),
        }
    }

    pub fn dmg_mount_point(&self) -> Option<&Path> {
        match self {
            Self::DmgVolume { mount_point, .. } => Some(mount_point.as_path()),
            Self::AppTranslocation { dmg_mount_point } => dmg_mount_point.as_deref(),
            Self::Downloads => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveContext {
    pub source_bundle: PathBuf,
    pub target_dir: PathBuf,
    pub bundle_name: String,
    pub bundle_id: String,
    pub origin: MoveOrigin,
    pub needs_admin: bool,
}

impl MoveContext {
    pub fn destination_bundle(&self) -> PathBuf {
        self.target_dir.join(&self.bundle_name)
    }
}

pub fn enclosing_app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    if macos.file_name()?.to_str()? != "MacOS" {
        return None;
    }
    let contents = macos.parent()?;
    if contents.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let bundle = contents.parent()?;
    if bundle.extension().and_then(|e| e.to_str()) != Some("app") {
        return None;
    }
    Some(bundle.to_path_buf())
}

pub fn classify_bundle_origin(
    bundle: &Path,
    original_bundle: Option<&Path>,
    home_dir: Option<&Path>,
    target_dir: &Path,
    dmg_mounts: &[PathBuf],
) -> Option<MoveOrigin> {
    if is_inside_dir(bundle, target_dir) {
        return None;
    }
    if let Some(home) = home_dir
        && is_inside_dir(bundle, &home.join("Applications"))
    {
        return None;
    }

    let raw = bundle.to_string_lossy();
    let is_translocated = raw.contains("/AppTranslocation/") || original_bundle.is_some();
    if is_translocated {
        let dmg_mount_point = original_bundle.and_then(|orig| match_dmg_mount(orig, dmg_mounts));
        return Some(MoveOrigin::AppTranslocation { dmg_mount_point });
    }

    if let Some(mount) = match_dmg_mount(bundle, dmg_mounts) {
        let volume_name = mount
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "DMG".to_owned());
        return Some(MoveOrigin::DmgVolume {
            volume_name,
            mount_point: mount,
        });
    }

    if let Some(home) = home_dir
        && is_inside_dir(bundle, &home.join("Downloads"))
    {
        return Some(MoveOrigin::Downloads);
    }

    if let Some(vol) = volumes_mount_point(bundle) {
        let volume_name = vol
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "DMG".to_owned());
        return Some(MoveOrigin::DmgVolume {
            volume_name,
            mount_point: vol,
        });
    }

    None
}

fn match_dmg_mount(bundle: &Path, mounts: &[PathBuf]) -> Option<PathBuf> {
    mounts
        .iter()
        .filter(|mount| is_inside_dir(bundle, mount))
        .max_by_key(|mount| mount.as_os_str().len())
        .cloned()
}

fn volumes_mount_point(bundle: &Path) -> Option<PathBuf> {
    let rel = bundle.strip_prefix("/Volumes").ok()?;
    let first = rel.components().next()?;
    let name = first.as_os_str().to_str()?;
    if name.is_empty() {
        return None;
    }
    Some(PathBuf::from("/Volumes").join(name))
}

pub fn is_inside_dir(path: &Path, dir: &Path) -> bool {
    path == dir || path.starts_with(dir)
}

pub fn parse_hdiutil_mount_points(stdout: &str) -> Vec<PathBuf> {
    let mut mounts = Vec::new();
    for line in stdout.lines() {
        if let Some((_, right)) = line.split_once('\t') {
            for field in right.split('\t') {
                let trimmed = field.trim();
                if trimmed.starts_with('/') {
                    let path = PathBuf::from(trimmed);
                    if !mounts.contains(&path) {
                        mounts.push(path);
                    }
                }
            }
        }
    }
    mounts
}

pub fn strip_psn_args(args: &[String]) -> Vec<String> {
    args.iter()
        .skip(1)
        .filter(|arg| !arg.starts_with("-psn_"))
        .cloned()
        .collect()
}

pub fn plist_string_value(plist: &str, key: &str) -> Option<String> {
    let marker = format!("<key>{key}</key>");
    let after = &plist[plist.find(&marker)? + marker.len()..];
    let rest = after.trim_start().strip_prefix("<string>")?;
    let val = rest[..rest.find("</string>")?].trim();
    (!val.is_empty()).then(|| val.to_owned())
}
