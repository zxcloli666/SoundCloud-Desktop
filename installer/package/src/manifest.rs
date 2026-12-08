use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::sign::verify_file;
use crate::{GITHUB_REPO, MIRROR_BASE, rfc3339_now, strip_v_prefix};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformEntry {
    pub signature: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    pub pub_date: String,
    pub platforms: BTreeMap<String, PlatformEntry>,
}

pub struct ManifestOptions<'a> {
    pub dir: &'a Path,
    pub version: &'a str,
    pub tag: Option<&'a str>,
    pub repo: &'a str,
    pub mirror: &'a str,
    pub pubkey: Option<&'a str>,
}

impl<'a> ManifestOptions<'a> {
    pub fn new(dir: &'a Path, version: &'a str) -> Self {
        Self {
            dir,
            version,
            tag: None,
            repo: GITHUB_REPO,
            mirror: MIRROR_BASE,
            pubkey: None,
        }
    }
}

pub fn mirrored_url(mirror: &str, origin: &str) -> String {
    format!(
        "{}/x-target/{}",
        mirror.trim_end_matches('/'),
        STANDARD.encode(origin)
    )
}

pub fn target_keys_for_file(file_name: &str) -> Option<&'static [&'static str]> {
    if file_name.ends_with("_x64-setup.exe") {
        return Some(&["windows-x86_64", "windows-x86_64-nsis"]);
    }
    if is_x64_msi(file_name) {
        return Some(&["windows-x86_64-msi"]);
    }
    if file_name.ends_with("_amd64.AppImage") {
        return Some(&["linux-x86_64", "linux-x86_64-appimage"]);
    }
    if file_name.ends_with("_aarch64.AppImage") {
        return Some(&["linux-aarch64", "linux-aarch64-appimage"]);
    }
    if file_name.ends_with("_arm64.app.tar.gz") {
        return Some(&["darwin-aarch64", "darwin-aarch64-app"]);
    }
    if file_name.ends_with("_x64.app.tar.gz") {
        return Some(&["darwin-x86_64", "darwin-x86_64-app"]);
    }
    None
}

fn is_x64_msi(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".msi") else {
        return false;
    };
    let Some((_, tail)) = stem.rsplit_once("_x64_") else {
        return false;
    };
    !tail.is_empty()
        && tail
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn write_manifest(opts: &ManifestOptions<'_>) -> Result<Option<PathBuf>, String> {
    let clean_version = strip_v_prefix(opts.version);
    let tag = opts.tag.unwrap_or(clean_version);
    let tag_base = format!(
        "https://github.com/{}/releases/download/{}",
        opts.repo,
        encode_url_segment(tag)
    );
    let mut entries: Vec<PathBuf> = fs::read_dir(opts.dir)
        .map_err(|e| format!("read {}: {e}", opts.dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    entries.sort();

    let mut platforms = BTreeMap::new();
    for path in entries {
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(keys) = target_keys_for_file(file_name) else {
            continue;
        };
        let sig_path = PathBuf::from(format!("{}.sig", path.display()));
        if !sig_path.is_file() {
            continue;
        }
        let signature = fs::read_to_string(&sig_path)
            .map_err(|e| format!("read {}: {e}", sig_path.display()))?
            .trim()
            .to_owned();
        if let Some(pubkey) = opts.pubkey {
            verify_file(&path, &signature, pubkey, clean_version)?;
        }
        let origin_url = format!("{tag_base}/{}", encode_url_segment(file_name));
        let url = if opts.mirror.trim().is_empty() {
            origin_url
        } else {
            mirrored_url(opts.mirror, &origin_url)
        };
        let entry = PlatformEntry { signature, url };
        for key in keys {
            platforms.insert((*key).to_owned(), entry.clone());
        }
    }

    if platforms.is_empty() {
        return Ok(None);
    }

    let manifest = UpdateManifest {
        version: clean_version.to_owned(),
        pub_date: rfc3339_now(),
        platforms,
    };
    let out_path = opts.dir.join("latest.json");
    let mut json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("serialize latest.json: {e}"))?;
    json.push('\n');
    fs::write(&out_path, json).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    Ok(Some(out_path))
}

fn encode_url_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::{decode_secret_key, sign_file};
    use minisign::KeyPair;

    #[test]
    fn generates_tag_pinned_mirrored_manifest_with_all_platforms() {
        let dir = tempfile::tempdir().unwrap();
        let kp = KeyPair::generate_encrypted_keypair(Some(String::new())).unwrap();
        let sk_b64 = STANDARD.encode(kp.sk.to_box(None).unwrap().to_string());
        let pk_b64 = STANDARD.encode(kp.pk.to_box().unwrap().to_string());
        let sk = decode_secret_key(&sk_b64, Some(String::new())).unwrap();

        let files = [
            "soundcloud-desktop_x64-setup.exe",
            "soundcloud-desktop_x64_en-US.msi",
            "soundcloud-desktop_amd64.AppImage",
            "soundcloud-desktop_aarch64.AppImage",
            "soundcloud-desktop_arm64.app.tar.gz",
            "soundcloud-desktop_x64.app.tar.gz",
        ];
        for name in files {
            let p = dir.path().join(name);
            fs::write(&p, name.as_bytes()).unwrap();
            sign_file(&sk, &p, "9.2.0").unwrap();
        }

        let mut opts = ManifestOptions::new(dir.path(), "9.2.0");
        opts.pubkey = Some(&pk_b64);
        let out = write_manifest(&opts).unwrap().unwrap();
        let parsed: UpdateManifest = serde_json::from_slice(&fs::read(out).unwrap()).unwrap();
        assert_eq!(parsed.version, "9.2.0");
        for key in [
            "windows-x86_64",
            "windows-x86_64-nsis",
            "windows-x86_64-msi",
            "linux-x86_64",
            "linux-x86_64-appimage",
            "linux-aarch64",
            "linux-aarch64-appimage",
            "darwin-aarch64",
            "darwin-aarch64-app",
            "darwin-x86_64",
            "darwin-x86_64-app",
        ] {
            let entry = parsed.platforms.get(key).expect(key);
            let encoded = entry
                .url
                .strip_prefix("https://images.scnative.dev/x-target/")
                .unwrap();
            let decoded = String::from_utf8(STANDARD.decode(encoded).unwrap()).unwrap();
            assert!(decoded.starts_with(
                "https://github.com/zxcloli666/SoundCloud-Desktop/releases/download/9.2.0/"
            ));
        }
    }
}
