use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=windows-app-manifest.xml");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "linux" {
        println!("cargo::rustc-link-arg-bins=-Wl,--exclude-libs,ALL");
    }
    if target_os == "windows" {
        if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
            let manifest = Path::new(&manifest_dir).join("windows-app-manifest.xml");
            println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
            println!(
                "cargo::rustc-link-arg=/MANIFESTINPUT:{}",
                manifest.display()
            );
        }
        embed_windows_icon_and_version();
    }
}

fn embed_windows_icon_and_version() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_owned());
    let icon_path = manifest_dir
        .join("..")
        .join("..")
        .join("assets")
        .join("icons")
        .join("icon.ico");
    println!("cargo::rerun-if-changed={}", icon_path.display());
    assert!(
        icon_path.is_file(),
        "missing Windows app icon at {}",
        icon_path.display()
    );

    let ver_quad = version_quad(&version);
    let icon_escaped = icon_path.display().to_string().replace('\\', "\\\\");
    let rc_path = out_dir.join("soundcloud-desktop.rc");
    let res_path = out_dir.join("soundcloud-desktop.res");
    let rc = format!(
        "1 ICON \"{icon_escaped}\"\n\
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
               VALUE \"FileDescription\", \"SoundCloud Desktop\"\n\
               VALUE \"FileVersion\", \"{version}\"\n\
               VALUE \"InternalName\", \"soundcloud-desktop\"\n\
               VALUE \"OriginalFilename\", \"soundcloud-desktop.exe\"\n\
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
    fs::write(&rc_path, rc).expect("write soundcloud-desktop.rc");
    assert!(
        compile_rc(&rc_path, &res_path),
        "failed to compile Windows resource file with rc.exe or llvm-rc"
    );
    for bin in ["soundcloud-desktop", "scd-native-dev"] {
        println!("cargo::rustc-link-arg-bin={bin}={}", res_path.display());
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
