use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

use flate2::Compression;
use flate2::write::GzEncoder;

use crate::{
    APP_NAME, BUNDLE_ID, DISPLAY_NAME, MAC_APP_BUNDLE_NAME, copy_file_mode, icons_dir, repo_root,
    run_command, run_command_output, strip_v_prefix,
};

const MIC_USAGE: &str = "Микрофон нужен для голосовых команд, пока вы держите или нажимаете кнопку. The microphone is used for voice commands while you hold or press the voice key.";
const AUDIO_CAPTURE_USAGE: &str = "Доступ к системному аудио нужен для распознавания играющих треков. System audio access is used to recognize playing tracks.";
const MIN_MACOS_VERSION: &str = "10.15";
const APP_ICON_NAME: &str = "AppIcon";
const APP_ICON_BUNDLE: &str = "AppIcon.icon";

pub struct MacAppOptions<'a> {
    pub binary: &'a Path,
    pub version: &'a str,
    pub arch: &'a str,
    pub out_dir: &'a Path,
    pub sign_identity: Option<&'a str>,
    pub notarize: bool,
}

pub enum NotarizeAuth {
    AppleId {
        apple_id: String,
        password: String,
        team_id: String,
    },
    ApiKey {
        key_path: PathBuf,
        key_id: String,
        issuer: String,
    },
}

pub fn render_info_plist(version: &str) -> String {
    render_info_plist_with_icon(version, APP_ICON_NAME, Some(APP_ICON_NAME))
}

pub fn render_info_plist_with_icon(
    version: &str,
    icon_file: &str,
    icon_name: Option<&str>,
) -> String {
    let ver = strip_v_prefix(version);
    let icon_name_entry = match icon_name {
        Some(name) => format!("\n\t<key>CFBundleIconName</key>\n\t<string>{name}</string>"),
        None => String::new(),
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key>
	<string>English</string>
	<key>CFBundleDisplayName</key>
	<string>{DISPLAY_NAME}</string>
	<key>CFBundleExecutable</key>
	<string>{APP_NAME}</string>
	<key>CFBundleIdentifier</key>
	<string>{BUNDLE_ID}</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleName</key>
	<string>{DISPLAY_NAME}</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>{ver}</string>
	<key>CFBundleVersion</key>
	<string>{ver}</string>
	<key>CSResourcesFileMapped</key>
	<true/>
	<key>LSMinimumSystemVersion</key>
	<string>{MIN_MACOS_VERSION}</string>
	<key>CFBundleIconFile</key>
	<string>{icon_file}</string>{icon_name_entry}
	<key>CFBundleURLTypes</key>
	<array>
		<dict>
			<key>CFBundleURLSchemes</key>
			<array>
				<string>sc</string>
			</array>
			<key>CFBundleURLName</key>
			<string>{BUNDLE_ID}</string>
			<key>CFBundleTypeRole</key>
			<string>Viewer</string>
		</dict>
	</array>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSMicrophoneUsageDescription</key>
	<string>{MIC_USAGE}</string>
	<key>NSAudioCaptureUsageDescription</key>
	<string>{AUDIO_CAPTURE_USAGE}</string>
</dict>
</plist>
"#
    )
}

pub fn compile_app_icon(icon_bundle: &Path, resources_dir: &Path) -> Result<(), String> {
    let tmp = tempfile::tempdir().map_err(|e| format!("tempdir for actool: {e}"))?;
    let partial_plist = tmp.path().join("assetcatalog_generated_info.plist");
    let mut cmd = Command::new("xcrun");
    cmd.arg("actool")
        .arg(icon_bundle)
        .arg("--compile")
        .arg(resources_dir)
        .args(["--app-icon", APP_ICON_NAME])
        .args(["--platform", "macosx"])
        .args(["--minimum-deployment-target", MIN_MACOS_VERSION])
        .args(["--standalone-icon-behavior", "all"])
        .arg("--output-partial-info-plist")
        .arg(&partial_plist)
        .args(["--warnings", "--errors", "--notices"]);
    run_command_output(&mut cmd, "xcrun actool")?;
    let assets_car = resources_dir.join("Assets.car");
    let icns = resources_dir.join(format!("{APP_ICON_NAME}.icns"));
    if !assets_car.is_file() {
        return Err(format!(
            "xcrun actool did not produce {}",
            assets_car.display()
        ));
    }
    if !icns.is_file() {
        return Err(format!("xcrun actool did not produce {}", icns.display()));
    }
    Ok(())
}

pub fn detect_notarize_auth() -> Option<NotarizeAuth> {
    let env_nonempty = |k: &str| {
        std::env::var(k)
            .ok()
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };
    if let (Some(apple_id), Some(password), Some(team_id)) = (
        env_nonempty("APPLE_ID"),
        env_nonempty("APPLE_PASSWORD"),
        env_nonempty("APPLE_TEAM_ID"),
    ) {
        return Some(NotarizeAuth::AppleId {
            apple_id,
            password,
            team_id,
        });
    }
    if let (Some(key_path), Some(key_id), Some(issuer)) = (
        env_nonempty("APPLE_API_KEY_PATH"),
        env_nonempty("APPLE_API_KEY"),
        env_nonempty("APPLE_API_ISSUER"),
    ) {
        return Some(NotarizeAuth::ApiKey {
            key_path: PathBuf::from(key_path),
            key_id,
            issuer,
        });
    }
    None
}

pub fn build_app_and_archive(opts: &MacAppOptions<'_>) -> Result<(PathBuf, PathBuf), String> {
    fs::create_dir_all(opts.out_dir)
        .map_err(|e| format!("mkdir {}: {e}", opts.out_dir.display()))?;
    let app_dir = opts.out_dir.join(MAC_APP_BUNDLE_NAME);
    if app_dir.exists() {
        fs::remove_dir_all(&app_dir).map_err(|e| format!("clean {}: {e}", app_dir.display()))?;
    }
    let contents = app_dir.join("Contents");
    let macos_dir = contents.join("MacOS");
    let resources_dir = contents.join("Resources");
    fs::create_dir_all(&macos_dir).map_err(|e| format!("mkdir {}: {e}", macos_dir.display()))?;
    fs::create_dir_all(&resources_dir)
        .map_err(|e| format!("mkdir {}: {e}", resources_dir.display()))?;

    copy_file_mode(opts.binary, &macos_dir.join(APP_NAME), true)
        .map_err(|e| format!("copy binary: {e}"))?;

    let icon_bundle = icons_dir().join(APP_ICON_BUNDLE);
    let compiled_icon = if cfg!(target_os = "macos") && icon_bundle.is_dir() {
        match compile_app_icon(&icon_bundle, &resources_dir) {
            Ok(()) => true,
            Err(err) if std::env::var_os("CI").is_some() => return Err(err),
            Err(err) => {
                eprintln!(
                    "warning: failed to compile {APP_ICON_BUNDLE} with actool, falling back to icon.icns: {err}"
                );
                false
            }
        }
    } else {
        false
    };

    let info_plist = if compiled_icon {
        render_info_plist(opts.version)
    } else {
        copy_file_mode(
            &icons_dir().join("icon.icns"),
            &resources_dir.join("icon.icns"),
            false,
        )
        .map_err(|e| format!("copy icon.icns: {e}"))?;
        render_info_plist_with_icon(opts.version, "icon.icns", None)
    };

    fs::write(contents.join("Info.plist"), info_plist)
        .map_err(|e| format!("write Info.plist: {e}"))?;

    let auth = if opts.notarize {
        detect_notarize_auth()
    } else {
        None
    };

    if let Some(identity) = opts.sign_identity.filter(|s| !s.trim().is_empty()) {
        codesign_app(&app_dir, identity, auth.is_some())?;
        if let Some(ref auth) = auth {
            notarize_app(&app_dir, auth)?;
        }
    } else if cfg!(target_os = "macos") {
        codesign_app_adhoc(&app_dir)?;
    }

    let archive_arch = match opts.arch {
        "aarch64" | "arm64" => "arm64",
        "x86_64" | "x64" => "x64",
        other => return Err(format!("unsupported macOS arch: {other}")),
    };
    let archive_path = opts
        .out_dir
        .join(format!("{APP_NAME}_{archive_arch}.app.tar.gz"));
    pack_app_tar_gz(&app_dir, &archive_path)?;
    Ok((app_dir, archive_path))
}

pub fn pack_app_tar_gz(app_dir: &Path, dest: &Path) -> Result<(), String> {
    let file = File::create(dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
    let encoder = GzEncoder::new(file, Compression::best());
    let mut builder = tar::Builder::new(encoder);
    builder.follow_symlinks(false);
    let root_name = app_dir
        .file_name()
        .ok_or_else(|| format!("{} has no file name", app_dir.display()))?;
    builder
        .append_dir_all(root_name, app_dir)
        .map_err(|e| format!("tar {}: {e}", app_dir.display()))?;
    let encoder = builder
        .into_inner()
        .map_err(|e| format!("finish tar {}: {e}", dest.display()))?;
    encoder
        .finish()
        .map_err(|e| format!("finish gzip {}: {e}", dest.display()))?;
    Ok(())
}

pub fn codesign_app_adhoc(app_dir: &Path) -> Result<(), String> {
    let entitlements = repo_root()
        .join("shell")
        .join("native")
        .join("entitlements.plist");
    let mut cmd = Command::new("codesign");
    cmd.args(["--force", "-s", "-"])
        .arg("--entitlements")
        .arg(&entitlements)
        .arg(app_dir);
    run_command(&mut cmd, "codesign app adhoc")
}

pub fn codesign_app(app_dir: &Path, identity: &str, timestamp: bool) -> Result<(), String> {
    let entitlements = repo_root()
        .join("shell")
        .join("native")
        .join("entitlements.plist");
    let mut cmd = Command::new("codesign");
    cmd.args(["--force", "--options", "runtime", "-s", identity]);
    if timestamp {
        cmd.arg("--timestamp");
    }
    cmd.arg("--entitlements").arg(&entitlements).arg(app_dir);
    run_command(&mut cmd, "codesign app")
}

pub fn codesign_dmg(dmg_path: &Path, identity: &str, timestamp: bool) -> Result<(), String> {
    let mut cmd = Command::new("codesign");
    cmd.args(["--force", "-s", identity]);
    if timestamp {
        cmd.arg("--timestamp");
    }
    cmd.arg(dmg_path);
    run_command(&mut cmd, "codesign dmg")
}

pub fn notarize_app(app_dir: &Path, auth: &NotarizeAuth) -> Result<(), String> {
    let tmp = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let zip_path = tmp.path().join("app-notarize.zip");
    run_command(
        Command::new("ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(app_dir)
            .arg(&zip_path),
        "ditto zip for notarytool",
    )?;
    notarize_path(&zip_path, auth)?;
    staple_path(app_dir)
}

pub fn notarize_path(path: &Path, auth: &NotarizeAuth) -> Result<(), String> {
    let mut cmd = Command::new("xcrun");
    cmd.args(["notarytool", "submit"]).arg(path).arg("--wait");
    match auth {
        NotarizeAuth::AppleId {
            apple_id,
            password,
            team_id,
        } => {
            cmd.args([
                "--apple-id",
                apple_id,
                "--password",
                password,
                "--team-id",
                team_id,
            ]);
        }
        NotarizeAuth::ApiKey {
            key_path,
            key_id,
            issuer,
        } => {
            cmd.arg("--key")
                .arg(key_path)
                .args(["--key-id", key_id, "--issuer", issuer]);
        }
    }
    run_command(&mut cmd, "xcrun notarytool submit")
}

pub fn staple_path(path: &Path) -> Result<(), String> {
    run_command(
        Command::new("xcrun").args(["stapler", "staple"]).arg(path),
        "xcrun stapler staple",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_plist_contains_bundle_id_and_sc_scheme() {
        let plist = render_info_plist("v9.2.0");
        assert!(plist.contains("<string>com.soundcloud.desktop</string>"));
        assert!(
            plist.contains("<key>CFBundleDisplayName</key>\n\t<string>SoundCloud Desktop</string>")
        );
        assert!(plist.contains("<key>CFBundleName</key>\n\t<string>SoundCloud Desktop</string>"));
        assert!(
            plist.contains("<key>CFBundleExecutable</key>\n\t<string>soundcloud-desktop</string>")
        );
        assert!(plist.contains("<key>CFBundleIconFile</key>\n\t<string>AppIcon</string>"));
        assert!(plist.contains("<key>CFBundleIconName</key>\n\t<string>AppIcon</string>"));
        assert!(plist.contains("<string>9.2.0</string>"));
        assert!(plist.contains("<string>sc</string>"));
        assert!(plist.contains("NSMicrophoneUsageDescription"));
        assert!(plist.contains("NSAudioCaptureUsageDescription"));

        let fallback = render_info_plist_with_icon("v9.2.0", "icon.icns", None);
        assert!(fallback.contains("<key>CFBundleIconFile</key>\n\t<string>icon.icns</string>"));
        assert!(!fallback.contains("CFBundleIconName"));
    }

    #[test]
    fn icon_composer_bundle_has_valid_manifest_and_vector_layer() {
        let icon_dir = icons_dir().join(APP_ICON_BUNDLE);
        let manifest_raw = fs::read_to_string(icon_dir.join("icon.json")).unwrap();
        let manifest: serde_json::Value = serde_json::from_str(&manifest_raw).unwrap();
        let layer = &manifest["groups"][0]["layers"][0];
        let image_name = layer["image-name"].as_str().unwrap();
        assert!(icon_dir.join("Assets").join(image_name).is_file());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn compiles_icon_composer_bundle_when_actool_supports_it() {
        let icon_dir = icons_dir().join(APP_ICON_BUNDLE);
        let out = tempfile::tempdir().unwrap();
        match compile_app_icon(&icon_dir, out.path()) {
            Ok(()) => {
                assert!(out.path().join("Assets.car").is_file());
                assert!(out.path().join("AppIcon.icns").is_file());
            }
            Err(err) if std::env::var_os("CI").is_none() => {
                eprintln!("skipping actool assertion on non-CI host: {err}");
            }
            Err(err) => panic!("compile_app_icon failed in CI: {err}"),
        }
    }
}
