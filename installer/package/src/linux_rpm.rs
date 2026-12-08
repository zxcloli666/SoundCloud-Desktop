use std::fs::{self, File};
use std::path::{Path, PathBuf};

use rpm::{BuildConfig, CompressionWithLevel, Dependency, FileOptions, PackageBuilder};

use crate::linux_desktop::{DESKTOP_FILE_NAME, linux_icon_mappings, render_desktop_entry};
use crate::metainfo::{SOURCE_METAINFO_REL, render_metainfo};
use crate::{
    APP_NAME, BUNDLE_ID, DESCRIPTION, HOMEPAGE, LICENSE, SUMMARY, repo_root, strip_v_prefix,
};

const RPM_REQUIRES: &[&str] = &["alsa-lib", "gtk3", "webkit2gtk4.1"];

pub fn to_rpm_version(version: &str) -> String {
    let clean = strip_v_prefix(version);
    if let Some((base, rest)) = clean.split_once('-') {
        format!("{base}~{}", rest.replace('-', "."))
    } else {
        clean.to_owned()
    }
}

pub fn build_rpm(
    binary: &Path,
    version: &str,
    arch: &str,
    out_dir: &Path,
    tag: Option<&str>,
) -> Result<PathBuf, String> {
    let rpm_arch = match arch {
        "x86_64" | "amd64" => "x86_64",
        "aarch64" | "arm64" => "aarch64",
        other => return Err(format!("unsupported rpm arch: {other}")),
    };
    let clean_ver = strip_v_prefix(version);
    let rpm_ver = to_rpm_version(clean_ver);
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;

    let tmp = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let desktop_file = tmp.path().join(DESKTOP_FILE_NAME);
    fs::write(&desktop_file, render_desktop_entry())
        .map_err(|e| format!("write desktop entry: {e}"))?;

    let meta_tpl = fs::read_to_string(repo_root().join(SOURCE_METAINFO_REL))
        .map_err(|e| format!("read metainfo: {e}"))?;
    let meta_xml = render_metainfo(&meta_tpl, clean_ver, tag, None, None)?;
    let meta_file = tmp.path().join(format!("{BUNDLE_ID}.metainfo.xml"));
    fs::write(&meta_file, meta_xml).map_err(|e| format!("write metainfo: {e}"))?;

    let config = BuildConfig::default().compression(CompressionWithLevel::Gzip(6));
    let mut builder = PackageBuilder::new(APP_NAME, &rpm_ver, LICENSE, rpm_arch, SUMMARY);
    builder
        .using_config(config)
        .release("1")
        .description(DESCRIPTION)
        .url(HOMEPAGE);
    for dep in RPM_REQUIRES {
        builder.requires(Dependency::any(*dep));
    }
    builder
        .with_file(
            binary,
            FileOptions::new(format!("/usr/bin/{APP_NAME}")).permissions(0o755),
        )
        .map_err(|e| format!("rpm add binary: {e}"))?;
    builder
        .with_file(
            &desktop_file,
            FileOptions::new(format!("/usr/share/applications/{DESKTOP_FILE_NAME}"))
                .permissions(0o644),
        )
        .map_err(|e| format!("rpm add desktop: {e}"))?;
    builder
        .with_file(
            &meta_file,
            FileOptions::new(format!("/usr/share/metainfo/{BUNDLE_ID}.metainfo.xml"))
                .permissions(0o644),
        )
        .map_err(|e| format!("rpm add metainfo: {e}"))?;
    for (src, rel) in linux_icon_mappings() {
        builder
            .with_file(&src, FileOptions::new(format!("/{rel}")).permissions(0o644))
            .map_err(|e| format!("rpm add icon {rel}: {e}"))?;
    }

    let pkg = builder.build().map_err(|e| format!("rpm build: {e}"))?;
    let out_path = out_dir.join(format!("{APP_NAME}.{rpm_arch}.rpm"));
    let mut out =
        File::create(&out_path).map_err(|e| format!("create {}: {e}", out_path.display()))?;
    pkg.write(&mut out)
        .map_err(|e| format!("write rpm {}: {e}", out_path.display()))?;
    Ok(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_rpm_package() {
        let dir = tempfile::tempdir().unwrap();
        let fake_bin = dir.path().join("soundcloud-desktop");
        fs::write(&fake_bin, b"\x7fELFfake-binary").unwrap();

        let rpm_path = build_rpm(&fake_bin, "9.2.0", "x86_64", dir.path(), None).unwrap();
        assert_eq!(
            rpm_path.file_name().unwrap().to_str().unwrap(),
            "soundcloud-desktop.x86_64.rpm"
        );
        let bytes = fs::read(&rpm_path).unwrap();
        assert_eq!(&bytes[..4], &[0xed, 0xab, 0xee, 0xdb]);
        assert_eq!(to_rpm_version("9.2.0-rc.1"), "9.2.0~rc.1");
    }
}
