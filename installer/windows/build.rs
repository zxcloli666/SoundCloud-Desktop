use std::env;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=SCD_SETUP_PAYLOAD_DIR");
    println!("cargo:rerun-if-env-changed=SCD_SETUP_APP_EXE");
    println!("cargo:rerun-if-env-changed=SCD_SETUP_VERSION");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let version = env::var("SCD_SETUP_VERSION")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_owned()));
    println!("cargo:rustc-env=SCD_INSTALLER_VERSION={version}");

    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "Windows x64",
        Ok("aarch64") => "Windows ARM64",
        Ok("x86") => "Windows x86",
        _ => "Windows x64",
    };
    println!("cargo:rustc-env=SCD_INSTALLER_ARCH={arch}");

    let payload_out = out_dir.join("payload.tar.zst");
    let raw_bytes = pack_payload(&payload_out).expect("pack installer payload");
    println!("cargo:rustc-env=SCD_PAYLOAD_UNCOMPRESSED_BYTES={raw_bytes}");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_resources(&out_dir, &version);
    }
}

fn pack_payload(dest: &Path) -> io::Result<u64> {
    if let Ok(dir) = env::var("SCD_SETUP_PAYLOAD_DIR") {
        let dir = PathBuf::from(dir);
        println!("cargo:rerun-if-changed={}", dir.display());
        return pack_directory(&dir, dest);
    }
    if let Ok(exe) = env::var("SCD_SETUP_APP_EXE") {
        let exe = PathBuf::from(exe);
        println!("cargo:rerun-if-changed={}", exe.display());
        return pack_single_exe(&exe, dest);
    }
    fs::write(dest, [])?;
    Ok(0)
}

fn compression_level() -> i32 {
    if env::var("PROFILE").as_deref() == Ok("release") {
        19
    } else {
        1
    }
}

fn pack_single_exe(exe: &Path, dest: &Path) -> io::Result<u64> {
    let size = fs::metadata(exe)?.len();
    let file = File::create(dest)?;
    let encoder = zstd::Encoder::new(file, compression_level())?.auto_finish();
    let mut builder = tar::Builder::new(encoder);
    builder.append_path_with_name(exe, "soundcloud-desktop.exe")?;
    builder.finish()?;
    Ok(size)
}

fn pack_directory(root: &Path, dest: &Path) -> io::Result<u64> {
    let mut files = Vec::new();
    collect_files(root, root, &mut files)?;
    files.sort();
    let mut total = 0u64;
    let file = File::create(dest)?;
    let encoder = zstd::Encoder::new(file, compression_level())?.auto_finish();
    let mut builder = tar::Builder::new(encoder);
    for (rel, full) in &files {
        println!("cargo:rerun-if-changed={}", full.display());
        total = total.saturating_add(fs::metadata(full)?.len());
        builder.append_path_with_name(full, rel)?;
    }
    builder.finish()?;
    Ok(total)
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> io::Result<()> {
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

fn embed_windows_resources(out_dir: &Path, version: &str) {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon_path = manifest_dir
        .join("..")
        .join("..")
        .join("assets")
        .join("icons")
        .join("icon.ico");
    println!("cargo:rerun-if-changed={}", icon_path.display());

    let manifest_file = out_dir.join("installer.manifest");
    fs::write(&manifest_file, windows_manifest()).expect("write manifest");

    let ver_quad = version_quad(version);
    let icon_escaped = icon_path.display().to_string().replace('\\', "\\\\");
    let manifest_escaped = manifest_file.display().to_string().replace('\\', "\\\\");

    for (bin, desc, orig) in [
        (
            "soundcloud-setup",
            "SoundCloud Desktop Setup",
            "soundcloud-desktop-setup.exe",
        ),
        (
            "soundcloud-uninstall",
            "SoundCloud Desktop Uninstaller",
            "uninstall.exe",
        ),
    ] {
        let rc_path = out_dir.join(format!("{bin}.rc"));
        let res_path = out_dir.join(format!("{bin}.res"));
        let rc = format!(
            "1 ICON \"{icon_escaped}\"\n\
             1 24 \"{manifest_escaped}\"\n\
             1 VERSIONINFO\n\
             FILEVERSION {ver_quad}\n\
             PRODUCTVERSION {ver_quad}\n\
             FILEOS 0x40004\n\
             FILETYPE 0x1\n\
             BEGIN\n\
               BLOCK \"StringFileInfo\"\n\
               BEGIN\n\
                 BLOCK \"040904B0\"\n\
                 BEGIN\n\
                   VALUE \"CompanyName\", \"soundcloud\"\n\
                   VALUE \"FileDescription\", \"{desc}\"\n\
                   VALUE \"FileVersion\", \"{version}\"\n\
                   VALUE \"InternalName\", \"{bin}\"\n\
                   VALUE \"OriginalFilename\", \"{orig}\"\n\
                   VALUE \"ProductName\", \"soundcloud-desktop\"\n\
                   VALUE \"ProductVersion\", \"{version}\"\n\
                 END\n\
               END\n\
               BLOCK \"VarFileInfo\"\n\
               BEGIN\n\
                 VALUE \"Translation\", 0x0409, 1200\n\
               END\n\
             END\n"
        );
        fs::write(&rc_path, rc).expect("write rc");
        assert!(
            compile_rc(&rc_path, &res_path),
            "failed to compile Windows resource file for {bin}"
        );
        println!("cargo:rustc-link-arg-bin={bin}={}", res_path.display());
    }
}

fn compile_rc(rc_path: &Path, res_path: &Path) -> bool {
    if let Some(rc_exe) = find_rc_exe() {
        let status = Command::new(rc_exe)
            .args(["/nologo", "/fo"])
            .arg(res_path)
            .arg(rc_path)
            .status();
        if status.is_ok_and(|s| s.success()) {
            return true;
        }
    }
    let status = Command::new("llvm-rc")
        .arg("/fo")
        .arg(res_path)
        .arg(rc_path)
        .status();
    status.is_ok_and(|s| s.success())
}

fn find_rc_exe() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(kits).ok()?;
    let mut versions: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    for dir in versions.into_iter().rev() {
        for arch in ["x64", "arm64", "x86"] {
            let candidate = dir.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn version_quad(version: &str) -> String {
    let core = version.split('-').next().unwrap_or(version);
    let mut nums = core
        .split('.')
        .take(4)
        .map(|part| part.parse::<u16>().unwrap_or(0))
        .collect::<Vec<_>>();
    while nums.len() < 4 {
        nums.push(0);
    }
    format!("{},{},{},{}", nums[0], nums[1], nums[2], nums[3])
}

fn windows_manifest() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#
}
