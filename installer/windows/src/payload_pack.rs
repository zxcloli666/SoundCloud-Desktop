use std::fs::{self, File};
use std::io;
use std::path::{Component, Path, PathBuf};

pub fn pack_directory_to_archive(root: &Path, dest: &Path, level: i32) -> io::Result<u64> {
    let mut files = Vec::new();
    collect_files(root, root, &mut files)?;
    files.sort();
    let mut total = 0u64;
    let file = File::create(dest)?;
    let encoder = zstd::Encoder::new(file, level)?.auto_finish();
    let mut builder = tar::Builder::new(encoder);
    for (rel, full) in &files {
        total = total.saturating_add(fs::metadata(full)?.len());
        builder.append_path_with_name(full, rel)?;
    }
    builder.finish()?;
    Ok(total)
}

pub fn sanitize_relative(path: &Path) -> io::Result<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unsafe payload path: {}", path.display()),
                ));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty payload entry path",
        ));
    }
    Ok(clean)
}

pub(crate) fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(PathBuf, PathBuf)>,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| io::Error::other(e.to_string()))?
                .to_path_buf();
            out.push((rel, path));
        }
    }
    Ok(())
}
