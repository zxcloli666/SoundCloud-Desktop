use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::GzEncoder;
use md5::{Digest, Md5};
use tar::{Builder, EntryType, Header};

use crate::linux_desktop::{DESKTOP_FILE_NAME, linux_icon_mappings, render_desktop_entry};
use crate::metainfo::{SOURCE_METAINFO_REL, render_metainfo};
use crate::{
    APP_NAME, BUNDLE_ID, DESCRIPTION, HOMEPAGE, MAINTAINER, SUMMARY, repo_root, strip_v_prefix,
};

const DEB_DEPENDS: &str =
    "libasound2 | libasound2t64, libwebkit2gtk-4.1-0, libgtk-3-0 | libgtk-3-0t64";

pub fn to_deb_version(version: &str) -> String {
    let clean = strip_v_prefix(version);
    if let Some((base, rest)) = clean.split_once('-') {
        format!("{base}~{rest}")
    } else {
        clean.to_owned()
    }
}

struct FileEntry {
    rel_path: String,
    bytes: Vec<u8>,
    mode: u32,
}

pub fn build_deb(
    binary: &Path,
    version: &str,
    arch: &str,
    out_dir: &Path,
    tag: Option<&str>,
) -> Result<PathBuf, String> {
    let deb_arch = match arch {
        "x86_64" | "amd64" => "amd64",
        "aarch64" | "arm64" => "arm64",
        other => return Err(format!("unsupported deb arch: {other}")),
    };
    let clean_ver = strip_v_prefix(version);
    let deb_ver = to_deb_version(clean_ver);
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;

    let mut entries = Vec::new();
    let bin_bytes = fs::read(binary).map_err(|e| format!("read {}: {e}", binary.display()))?;
    entries.push(FileEntry {
        rel_path: format!("usr/bin/{APP_NAME}"),
        bytes: bin_bytes,
        mode: 0o755,
    });
    entries.push(FileEntry {
        rel_path: format!("usr/share/applications/{DESKTOP_FILE_NAME}"),
        bytes: render_desktop_entry().into_bytes(),
        mode: 0o644,
    });
    for (src, rel) in linux_icon_mappings() {
        let bytes = fs::read(&src).map_err(|e| format!("read {}: {e}", src.display()))?;
        entries.push(FileEntry {
            rel_path: rel.to_owned(),
            bytes,
            mode: 0o644,
        });
    }
    let meta_tpl = fs::read_to_string(repo_root().join(SOURCE_METAINFO_REL))
        .map_err(|e| format!("read metainfo: {e}"))?;
    let meta_xml = render_metainfo(&meta_tpl, clean_ver, tag, None, None)?;
    entries.push(FileEntry {
        rel_path: format!("usr/share/metainfo/{BUNDLE_ID}.metainfo.xml"),
        bytes: meta_xml.into_bytes(),
        mode: 0o644,
    });
    entries.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    let total_bytes: usize = entries.iter().map(|e| e.bytes.len()).sum();
    let installed_kb = total_bytes.div_ceil(1024).max(1);
    let control = format!(
        "Package: {APP_NAME}\n\
Version: {deb_ver}\n\
Architecture: {deb_arch}\n\
Maintainer: {MAINTAINER}\n\
Section: sound\n\
Priority: optional\n\
Homepage: {HOMEPAGE}\n\
Installed-Size: {installed_kb}\n\
Depends: {DEB_DEPENDS}\n\
Description: {SUMMARY}\n \
{DESCRIPTION}\n"
    );
    let md5sums = build_md5sums(&entries);

    let control_tar = pack_tar_gz(&[
        ("./control", control.as_bytes(), 0o644),
        ("./md5sums", md5sums.as_bytes(), 0o644),
    ])?;
    let data_tar = pack_data_tar_gz(&entries)?;

    let out_path = out_dir.join(format!("{APP_NAME}_{deb_arch}.deb"));
    let mut out =
        File::create(&out_path).map_err(|e| format!("create {}: {e}", out_path.display()))?;
    out.write_all(b"!<arch>\n")
        .map_err(|e| format!("write ar magic: {e}"))?;
    write_ar_member(&mut out, "debian-binary", b"2.0\n")?;
    write_ar_member(&mut out, "control.tar.gz", &control_tar)?;
    write_ar_member(&mut out, "data.tar.gz", &data_tar)?;
    out.flush().map_err(|e| format!("flush deb: {e}"))?;
    Ok(out_path)
}

fn build_md5sums(entries: &[FileEntry]) -> String {
    let mut out = String::new();
    for entry in entries {
        let digest = Md5::digest(&entry.bytes);
        for b in digest {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "{b:02x}");
        }
        out.push_str("  ");
        out.push_str(&entry.rel_path);
        out.push('\n');
    }
    out
}

fn pack_tar_gz(files: &[(&str, &[u8], u32)]) -> Result<Vec<u8>, String> {
    let encoder = GzEncoder::new(Vec::new(), Compression::default());
    let mut builder = Builder::new(encoder);
    for (name, bytes, mode) in files {
        let mut header = Header::new_gnu();
        header.set_entry_type(EntryType::Regular);
        header.set_size(bytes.len() as u64);
        header.set_mode(*mode);
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(0);
        header.set_cksum();
        builder
            .append_data(&mut header, *name, *bytes)
            .map_err(|e| format!("tar append {name}: {e}"))?;
    }
    let encoder = builder
        .into_inner()
        .map_err(|e| format!("tar finish: {e}"))?;
    encoder.finish().map_err(|e| format!("gzip finish: {e}"))
}

fn pack_data_tar_gz(entries: &[FileEntry]) -> Result<Vec<u8>, String> {
    let encoder = GzEncoder::new(Vec::new(), Compression::default());
    let mut builder = Builder::new(encoder);
    let mut dirs = std::collections::BTreeSet::new();
    for entry in entries {
        let mut cur = Path::new(&entry.rel_path).parent();
        while let Some(dir) = cur {
            let s = dir.to_string_lossy();
            if s.is_empty() {
                break;
            }
            dirs.insert(format!("./{s}/"));
            cur = dir.parent();
        }
    }
    for dir in dirs {
        let mut header = Header::new_gnu();
        header.set_entry_type(EntryType::Directory);
        header.set_size(0);
        header.set_mode(0o755);
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(0);
        header.set_cksum();
        builder
            .append_data(&mut header, &dir, std::io::empty())
            .map_err(|e| format!("tar dir {dir}: {e}"))?;
    }
    for entry in entries {
        let tar_path = format!("./{}", entry.rel_path);
        let mut header = Header::new_gnu();
        header.set_entry_type(EntryType::Regular);
        header.set_size(entry.bytes.len() as u64);
        header.set_mode(entry.mode);
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(0);
        header.set_cksum();
        builder
            .append_data(&mut header, &tar_path, entry.bytes.as_slice())
            .map_err(|e| format!("tar file {tar_path}: {e}"))?;
    }
    let encoder = builder
        .into_inner()
        .map_err(|e| format!("tar finish: {e}"))?;
    encoder.finish().map_err(|e| format!("gzip finish: {e}"))
}

fn write_ar_member(out: &mut File, name: &str, data: &[u8]) -> Result<(), String> {
    let header = format!(
        "{name:<16}{mtime:<12}{uid:<6}{gid:<6}{mode:<8}{size:<10}`\n",
        mtime = 0,
        uid = 0,
        gid = 0,
        mode = "100644",
        size = data.len()
    );
    if header.len() != 60 {
        return Err(format!(
            "invalid ar header size for {name}: {}",
            header.len()
        ));
    }
    out.write_all(header.as_bytes())
        .map_err(|e| format!("write ar header {name}: {e}"))?;
    out.write_all(data)
        .map_err(|e| format!("write ar body {name}: {e}"))?;
    if !data.len().is_multiple_of(2) {
        out.write_all(b"\n")
            .map_err(|e| format!("write ar pad {name}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_deb_archive_layout() {
        let dir = tempfile::tempdir().unwrap();
        let fake_bin = dir.path().join("soundcloud-desktop");
        fs::write(&fake_bin, b"\x7fELFfake-binary").unwrap();

        let deb = build_deb(&fake_bin, "9.2.0", "amd64", dir.path(), None).unwrap();
        assert_eq!(
            deb.file_name().unwrap().to_str().unwrap(),
            "soundcloud-desktop_amd64.deb"
        );
        let bytes = fs::read(&deb).unwrap();
        assert!(bytes.starts_with(b"!<arch>\ndebian-binary   "));
        assert!(bytes.windows(14).any(|w| w == b"control.tar.gz"));
        assert!(bytes.windows(11).any(|w| w == b"data.tar.gz"));
    }
}
