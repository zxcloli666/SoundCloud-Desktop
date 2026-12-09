use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::linux_desktop::{DESKTOP_FILE_NAME, linux_icon_mappings, render_desktop_entry};
use crate::metainfo::{SOURCE_METAINFO_REL, render_metainfo};
use crate::{
    APP_NAME, BUNDLE_ID, copy_file_mode, download_cached, icons_dir, repo_root, run_command,
    strip_v_prefix, tools_cache_dir,
};

const LINUXDEPLOY_COMMIT: &str = "07333c6";
const GTK_PLUGIN_URL: &str = "https://raw.githubusercontent.com/tauri-apps/tauri/4d6afebc6b90d1390b136d32b4a527ef019593e4/crates/tauri-bundler/src/bundle/linux/appimage/linuxdeploy-plugin-gtk.sh";
const GTK_PLUGIN_SHA256: &str = "ef6b9a980417243bc62e0241b51dc49876032afd1bab9b4762389f961b406d9b";

pub fn build_appimage(
    binary: &Path,
    version: &str,
    arch: &str,
    out_dir: &Path,
    tag: Option<&str>,
) -> Result<PathBuf, String> {
    let (file_arch, tools_arch, multiarch_lib) = match arch {
        "x86_64" | "amd64" => ("amd64", "x86_64", "/usr/lib/x86_64-linux-gnu"),
        "aarch64" | "arm64" => ("aarch64", "aarch64", "/usr/lib/aarch64-linux-gnu"),
        other => return Err(format!("unsupported AppImage arch: {other}")),
    };
    let clean_ver = strip_v_prefix(version);
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;

    let tmp = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let app_dir = tmp.path().join(format!("{APP_NAME}.AppDir"));
    stage_appdir(&app_dir, binary, clean_ver, tag, multiarch_lib)?;

    let tools_dir = tmp.path().join("tools");
    let linuxdeploy = prepare_tools(&tools_dir, tools_arch)?;
    copy_file_mode(
        &tools_dir.join(format!("AppRun-{tools_arch}")),
        &app_dir.join("AppRun"),
        true,
    )
    .map_err(|e| format!("copy AppRun: {e}"))?;

    let out_path = out_dir.join(format!("{APP_NAME}_{file_arch}.AppImage"));
    if out_path.exists() {
        fs::remove_file(&out_path).map_err(|e| format!("remove {}: {e}", out_path.display()))?;
    }

    let mut cmd = Command::new(&linuxdeploy);
    cmd.env("OUTPUT", &out_path)
        .env("ARCH", tools_arch)
        .env("APPIMAGE_EXTRACT_AND_RUN", "1")
        .env("NO_STRIP", "1")
        .args(["--appimage-extract-and-run", "--verbosity", "1", "--appdir"])
        .arg(&app_dir)
        .args(["--plugin", "gtk", "--output", "appimage"]);
    run_command(&mut cmd, "linuxdeploy")?;
    Ok(out_path)
}

fn stage_appdir(
    app_dir: &Path,
    binary: &Path,
    version: &str,
    tag: Option<&str>,
    multiarch_lib: &str,
) -> Result<(), String> {
    copy_file_mode(binary, &app_dir.join("usr/bin").join(APP_NAME), true)
        .map_err(|e| format!("copy binary: {e}"))?;
    fs::create_dir_all(app_dir.join("usr/lib")).map_err(|e| format!("mkdir usr/lib: {e}"))?;

    let desktop_rel = format!("usr/share/applications/{DESKTOP_FILE_NAME}");
    let desktop_abs = app_dir.join(&desktop_rel);
    if let Some(parent) = desktop_abs.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir desktop: {e}"))?;
    }
    fs::write(&desktop_abs, render_desktop_entry())
        .map_err(|e| format!("write desktop entry: {e}"))?;

    for (src, rel) in linux_icon_mappings() {
        copy_file_mode(&src, &app_dir.join(rel), false)
            .map_err(|e| format!("copy icon {rel}: {e}"))?;
    }

    let meta_tpl = fs::read_to_string(repo_root().join(SOURCE_METAINFO_REL))
        .map_err(|e| format!("read metainfo: {e}"))?;
    let meta_xml = render_metainfo(&meta_tpl, version, tag, None, None)?;
    let meta_dest = app_dir.join(format!("usr/share/metainfo/{BUNDLE_ID}.metainfo.xml"));
    if let Some(parent) = meta_dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir metainfo: {e}"))?;
    }
    fs::write(&meta_dest, meta_xml).map_err(|e| format!("write metainfo: {e}"))?;

    copy_file_mode(
        &icons_dir().join("128x128@2x.png"),
        &app_dir.join(format!("{APP_NAME}.png")),
        false,
    )
    .map_err(|e| format!("copy root icon: {e}"))?;

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(format!("{APP_NAME}.png"), app_dir.join(".DirIcon"))
            .map_err(|e| format!("symlink .DirIcon: {e}"))?;
        std::os::unix::fs::symlink(&desktop_rel, app_dir.join(DESKTOP_FILE_NAME))
            .map_err(|e| format!("symlink root desktop: {e}"))?;
    }

    copy_webkit_helpers(app_dir, multiarch_lib)?;
    Ok(())
}

fn copy_webkit_helpers(app_dir: &Path, multiarch_lib: &str) -> Result<(), String> {
    let search_dirs = [multiarch_lib, "/usr/lib64", "/usr/lib", "/usr/libexec"];
    for rel in [
        "WebKitNetworkProcess",
        "WebKitWebProcess",
        "injected-bundle/libwebkit2gtkinjectedbundle.so",
    ] {
        for base in search_dirs {
            let src = Path::new(base).join("webkit2gtk-4.1").join(rel);
            if src.is_file() {
                let stripped = src
                    .strip_prefix("/")
                    .map_err(|e| format!("strip prefix {}: {e}", src.display()))?;
                let executable = !rel.ends_with(".so");
                copy_file_mode(&src, &app_dir.join(stripped), executable)
                    .map_err(|e| format!("copy {}: {e}", src.display()))?;
            }
        }
    }
    Ok(())
}

fn prepare_tools(work_tools: &Path, arch: &str) -> Result<PathBuf, String> {
    let cache = tools_cache_dir().join("appimage").join(arch);
    fs::create_dir_all(work_tools).map_err(|e| format!("mkdir {}: {e}", work_tools.display()))?;

    let apprun_name = format!("AppRun-{arch}");
    let apprun_url = format!(
        "https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/{apprun_name}"
    );
    let cached_apprun = download_cached(&cache, &apprun_name, &apprun_url, None)?;
    copy_file_mode(&cached_apprun, &work_tools.join(&apprun_name), true)
        .map_err(|e| format!("copy AppRun: {e}"))?;

    let ld_name = format!("linuxdeploy-{LINUXDEPLOY_COMMIT}-{arch}.AppImage");
    let ld_url = format!(
        "https://github.com/tauri-apps/binary-releases/releases/download/linuxdeploy-{LINUXDEPLOY_COMMIT}/linuxdeploy-{arch}.AppImage"
    );
    let cached_ld = download_cached(&cache, &ld_name, &ld_url, None)?;
    let work_ld = work_tools.join(&ld_name);
    copy_file_mode(&cached_ld, &work_ld, true).map_err(|e| format!("copy linuxdeploy: {e}"))?;
    zero_appimage_magic(&work_ld)?;

    let cached_gtk = download_cached(
        &cache,
        "linuxdeploy-plugin-gtk.sh",
        GTK_PLUGIN_URL,
        Some(GTK_PLUGIN_SHA256),
    )?;
    copy_file_mode(
        &cached_gtk,
        &work_tools.join("linuxdeploy-plugin-gtk.sh"),
        true,
    )
    .map_err(|e| format!("copy gtk plugin: {e}"))?;

    let plugin_name = format!("linuxdeploy-plugin-appimage-{arch}.AppImage");
    let plugin_url = format!(
        "https://github.com/linuxdeploy/linuxdeploy-plugin-appimage/releases/download/continuous/{plugin_name}"
    );
    if let Ok(cached_plugin) = download_cached(&cache, &plugin_name, &plugin_url, None) {
        let dest = work_tools.join("linuxdeploy-plugin-appimage.AppImage");
        copy_file_mode(&cached_plugin, &dest, true)
            .map_err(|e| format!("copy appimage plugin: {e}"))?;
        zero_appimage_magic(&dest)?;
    }

    Ok(work_ld)
}

fn zero_appimage_magic(path: &Path) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("open {} for magic patch: {e}", path.display()))?;
    file.seek(SeekFrom::Start(8))
        .map_err(|e| format!("seek {}: {e}", path.display()))?;
    file.write_all(&[0, 0, 0])
        .map_err(|e| format!("write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_appdir_with_metainfo_desktop_and_icons() {
        let dir = tempfile::tempdir().unwrap();
        let fake_bin = dir.path().join("soundcloud-desktop");
        fs::write(&fake_bin, b"\x7fELFfake-binary").unwrap();
        let app_dir = dir.path().join("soundcloud-desktop.AppDir");
        stage_appdir(&app_dir, &fake_bin, "9.2.0", None, "/nonexistent").unwrap();

        assert!(app_dir.join("usr/bin/soundcloud-desktop").is_file());
        assert!(
            app_dir
                .join("usr/share/applications/soundcloud-desktop.desktop")
                .is_file()
        );
        assert!(
            app_dir
                .join("usr/share/metainfo/com.soundcloud.desktop.metainfo.xml")
                .is_file()
        );
        assert!(app_dir.join("soundcloud-desktop.png").is_file());
    }
}
