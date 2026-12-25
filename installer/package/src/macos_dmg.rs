use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use scd_native_ui::dialog::setup_dialog_palette;
use scd_paint::{InteractionState, Renderer};

use crate::dmg_bg::{
    DMG_APP_POS, DMG_APPS_POS, DMG_HEIGHT, DMG_ICON_SIZE, DMG_WIDTH, build_dmg_scene,
};
use crate::macos::{codesign_dmg, detect_notarize_auth, notarize_path, staple_path};
use crate::{
    APP_NAME, DISPLAY_NAME, MAC_APP_BUNDLE_NAME, icons_dir, run_command, run_command_output,
};

pub fn render_dmg_backgrounds(version: &str, out_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;
    let mut renderer = Renderer::new();
    let palette = setup_dialog_palette();
    let bg_1x = out_dir.join("background.png");
    let bg_2x = out_dir.join("background@2x.png");
    let idle = InteractionState::default();
    for (scale, dest) in [(1.0_f32, &bg_1x), (2.0_f32, &bg_2x)] {
        renderer.invalidate();
        let png = renderer
            .render_to_png(
                &build_dmg_scene(version, scale),
                &palette,
                Duration::ZERO,
                &idle,
            )
            .map_err(|e| format!("render dmg background {scale}x: {e}"))?;
        fs::write(dest, png).map_err(|e| format!("write {}: {e}", dest.display()))?;
    }
    Ok((bg_1x, bg_2x))
}

pub struct MacDmgOptions<'a> {
    pub app_bundle: &'a Path,
    pub version: &'a str,
    pub arch: &'a str,
    pub out_dir: &'a Path,
    pub sign_identity: Option<&'a str>,
    pub notarize: bool,
}

pub fn build_dmg(opts: &MacDmgOptions<'_>) -> Result<PathBuf, String> {
    fs::create_dir_all(opts.out_dir)
        .map_err(|e| format!("mkdir {}: {e}", opts.out_dir.display()))?;
    let dmg_arch = match opts.arch {
        "aarch64" | "arm64" => "aarch64",
        "x86_64" | "x64" => "x64",
        other => return Err(format!("unsupported macOS dmg arch: {other}")),
    };
    let final_dmg = opts.out_dir.join(format!("{APP_NAME}_{dmg_arch}.dmg"));
    if final_dmg.exists() {
        fs::remove_file(&final_dmg).map_err(|e| format!("remove {}: {e}", final_dmg.display()))?;
    }

    let tmp = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let (bg_1x, bg_2x) = render_dmg_backgrounds(opts.version, &tmp.path().join("bg"))?;
    let bg_tiff = tmp.path().join("background.tiff");
    run_command(
        Command::new("tiffutil")
            .arg("-cathidpicheck")
            .arg(&bg_1x)
            .arg(&bg_2x)
            .arg("-out")
            .arg(&bg_tiff),
        "tiffutil",
    )?;

    let staging = tmp.path().join("staging");
    fs::create_dir_all(staging.join(".background")).map_err(|e| format!("mkdir staging: {e}"))?;
    run_command(
        Command::new("cp")
            .args(["-R"])
            .arg(opts.app_bundle)
            .arg(staging.join(MAC_APP_BUNDLE_NAME)),
        "cp app bundle",
    )?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("/Applications", staging.join("Applications"))
        .map_err(|e| format!("symlink Applications: {e}"))?;
    fs::copy(
        &bg_tiff,
        staging.join(".background").join("background.tiff"),
    )
    .map_err(|e| format!("copy background.tiff: {e}"))?;
    let _ = fs::write(staging.join(".metadata_never_index"), b"");

    let rw_dmg = tmp.path().join("rw.dmg");
    run_command(
        Command::new("hdiutil")
            .args(["create", "-srcfolder"])
            .arg(&staging)
            .args([
                "-volname",
                DISPLAY_NAME,
                "-fs",
                "HFS+",
                "-fsargs",
                "-c c=64,a=16,e=16",
                "-format",
                "UDRW",
                "-ov",
            ])
            .arg(&rw_dmg),
        "hdiutil create",
    )?;

    let attach_out = run_command_output(
        Command::new("hdiutil")
            .args(["attach", "-readwrite", "-noverify", "-noautoopen"])
            .arg(&rw_dmg),
        "hdiutil attach",
    )?;
    let (device, mount_dir) = parse_hdiutil_attach(&attach_out)?;
    let _ = Command::new("mdutil")
        .args(["-i", "off"])
        .arg(&mount_dir)
        .status();

    let volume_icon = opts.app_bundle.join("Contents/Resources/AppIcon.icns");
    let volume_icon = if volume_icon.is_file() {
        volume_icon
    } else {
        icons_dir().join("icon.icns")
    };
    let style_result = style_mounted_dmg(&mount_dir, &volume_icon);
    let detach_result = detach_dmg(&device, &mount_dir);
    style_result?;
    detach_result?;

    convert_dmg(&rw_dmg, &final_dmg)?;

    let auth = if opts.notarize {
        detect_notarize_auth()
    } else {
        None
    };
    if let Some(identity) = opts.sign_identity.filter(|s| !s.trim().is_empty()) {
        codesign_dmg(&final_dmg, identity, auth.is_some())?;
        if let Some(ref auth) = auth {
            notarize_path(&final_dmg, auth)?;
            staple_path(&final_dmg)?;
        }
    }
    Ok(final_dmg)
}

fn parse_hdiutil_attach(stdout: &str) -> Result<(String, PathBuf), String> {
    let mut device = None;
    let mut mount_dir = None;
    for line in stdout.lines() {
        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        if device.is_none()
            && let Some(first) = cols.first().filter(|c| c.starts_with("/dev/"))
        {
            device = Some((*first).to_owned());
        }
        if let Some(last) = cols.last().filter(|c| c.starts_with("/Volumes/")) {
            mount_dir = Some(PathBuf::from(last));
        }
    }
    match (device, mount_dir) {
        (Some(dev), Some(mnt)) => Ok((dev, mnt)),
        _ => Err(format!("failed to parse hdiutil attach output:\n{stdout}")),
    }
}

fn is_device_attached(device: &str) -> bool {
    let part_prefix = format!("{device}s");
    Command::new("hdiutil")
        .arg("info")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split_whitespace()
                .any(|tok| tok == device || tok.starts_with(&part_prefix))
        })
        .unwrap_or(false)
}

fn detach_dmg(device: &str, mount_dir: &Path) -> Result<(), String> {
    let _ = Command::new("sync").status();
    let mut last_err = String::new();
    for attempt in 0..8 {
        if !mount_dir.exists() && !is_device_attached(device) {
            return Ok(());
        }
        let mut cmd = Command::new("hdiutil");
        cmd.arg("detach");
        if attempt >= 3 {
            cmd.arg("-force");
        }
        cmd.arg(device);
        match run_command_output(&mut cmd, "hdiutil detach") {
            Ok(_) => {
                for _ in 0..20 {
                    if !mount_dir.exists() && !is_device_attached(device) {
                        return Ok(());
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
            Err(e) => {
                if !mount_dir.exists() && !is_device_attached(device) {
                    return Ok(());
                }
                last_err = e;
            }
        }
        let wait_ms = 500_u64 * (1_u64 << attempt.min(4));
        std::thread::sleep(Duration::from_millis(wait_ms));
    }
    Err(if last_err.is_empty() {
        format!(
            "hdiutil detach {device}: mount point {} still present",
            mount_dir.display()
        )
    } else {
        last_err
    })
}

fn convert_dmg(rw_dmg: &Path, final_dmg: &Path) -> Result<(), String> {
    let mut last_err = String::new();
    for attempt in 0..5 {
        let mut cmd = Command::new("hdiutil");
        cmd.args(["convert"])
            .arg(rw_dmg)
            .args(["-format", "UDZO", "-imagekey", "zlib-level=9", "-ov", "-o"])
            .arg(final_dmg);
        match run_command_output(&mut cmd, "hdiutil convert") {
            Ok(_) => return Ok(()),
            Err(e) => {
                let transient =
                    e.contains("Resource temporarily unavailable") || e.contains("Resource busy");
                last_err = e;
                if !transient || attempt == 4 {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1_u64 << attempt));
            }
        }
    }
    Err(last_err)
}

fn style_mounted_dmg(mount_dir: &Path, volume_icon: &Path) -> Result<(), String> {
    let _ = Command::new("chflags")
        .args(["hidden"])
        .arg(mount_dir.join(".background"))
        .status();
    let script = render_finder_applescript(mount_dir)?;
    let mut cmd = Command::new("osascript");
    cmd.arg("-e").arg(&script);
    run_command_output(&mut cmd, "osascript dmg style")?;
    fs::copy(volume_icon, mount_dir.join(".VolumeIcon.icns"))
        .map_err(|e| format!("copy VolumeIcon: {e}"))?;
    let _ = Command::new("chflags")
        .args(["hidden"])
        .arg(mount_dir.join(".VolumeIcon.icns"))
        .status();
    if Path::new("/usr/bin/SetFile").is_file() {
        let _ = Command::new("/usr/bin/SetFile")
            .args(["-a", "C"])
            .arg(mount_dir)
            .status();
    }
    Ok(())
}

fn render_finder_applescript(mount_dir: &Path) -> Result<String, String> {
    let vol_name = mount_dir
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("invalid mount dir: {}", mount_dir.display()))?
        .replace('"', "\\\"");
    let win_x = 200;
    let win_y = 120;
    let win_w = DMG_WIDTH as i32;
    let win_h = DMG_HEIGHT as i32 + 28;
    let right = win_x + win_w;
    let bottom = win_y + win_h;
    let ds_store = mount_dir.join(".DS_Store");
    let ds_store_str = ds_store.to_string_lossy().replace('"', "\\\"");
    Ok(format!(
        r#"tell application "Finder"
    tell disk "{vol_name}"
        open
        set current view of container window to icon view
        set toolbar visible of container window to false
        set statusbar visible of container window to false
        set the bounds of container window to {{{win_x}, {win_y}, {right}, {bottom}}}
        set viewOptions to the icon view options of container window
        set arrangement of viewOptions to not arranged
        set icon size of viewOptions to {DMG_ICON_SIZE}
        set text size of viewOptions to 12
        set background picture of viewOptions to file ".background:background.tiff"
        set position of item "{MAC_APP_BUNDLE_NAME}" of container window to {{{app_x}, {app_y}}}
        set position of item "Applications" of container window to {{{apps_x}, {apps_y}}}
        close
        open
        update without registering applications
        delay 2
        set waitTime to 0
        repeat while waitTime < 15
            if (do shell script "[ -f \"{ds_store_str}\" ]; echo $?") is "0" then exit repeat
            delay 1
            set waitTime to waitTime + 1
        end repeat
        close
    end tell
end tell
"#,
        app_x = DMG_APP_POS.0,
        app_y = DMG_APP_POS.1,
        apps_x = DMG_APPS_POS.0,
        apps_y = DMG_APPS_POS.1,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_1x_and_2x_dmg_backgrounds() {
        let dir = tempfile::tempdir().unwrap();
        let (p1, p2) = render_dmg_backgrounds("9.2.0", dir.path()).unwrap();
        let (img1, img2) = (image::open(&p1).unwrap(), image::open(&p2).unwrap());
        assert_eq!((img1.width(), img1.height()), (680, 440));
        assert_eq!((img2.width(), img2.height()), (1360, 880));
    }

    #[test]
    fn finder_applescript_positions_display_named_app_bundle() {
        let script = render_finder_applescript(Path::new("/Volumes/SoundCloud Desktop")).unwrap();
        assert!(script.contains(r#"set position of item "SoundCloud Desktop.app""#));
    }
}
