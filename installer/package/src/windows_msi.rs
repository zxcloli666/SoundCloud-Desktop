use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use uuid::Uuid;

use crate::{
    APP_NAME, BUNDLE_ID, HOMEPAGE, MANUFACTURER, download_cached, icons_dir, run_command,
    strip_v_prefix, tools_cache_dir,
};

const WIX_URL: &str =
    "https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip";
const WIX_SHA256: &str = "6ac824e1642d6f7277d0ed7ea09411a508f6116ba6fae0aa5f2c7daa2ff43d31";

const TAURI_UUID_NAMESPACE: [u8; 16] = [
    0xfd, 0x85, 0x95, 0xa8, 0x17, 0xa3, 0x47, 0x4e, 0xa6, 0x16, 0x76, 0x14, 0x8d, 0xfa, 0x0c, 0x7b,
];

const MAIN_WXS_TEMPLATE: &str = include_str!("../assets/main.wxs");
const AUTOSTART_WXS: &str = include_str!("../assets/autostart.wxs");
const LOCALE_WXL: &str = include_str!("../assets/locale-en-US.wxl");

pub fn upgrade_code() -> Uuid {
    let seed = format!("{APP_NAME}.exe.app.x64");
    Uuid::new_v5(&Uuid::NAMESPACE_DNS, seed.as_bytes())
}

pub fn path_component_guid() -> Uuid {
    let ns = Uuid::from_bytes(TAURI_UUID_NAMESPACE);
    Uuid::new_v5(&ns, BUNDLE_ID.as_bytes())
}

pub fn normalize_msi_version(version: &str) -> String {
    let clean = strip_v_prefix(version);
    let base = clean.split(['-', '+']).next().unwrap_or(clean);
    let mut parts: Vec<u32> = base
        .split('.')
        .take(3)
        .map(|s| s.parse::<u32>().unwrap_or(0))
        .collect();
    while parts.len() < 3 {
        parts.push(0);
    }
    format!("{}.{}.{}", parts[0], parts[1], parts[2])
}

pub fn render_main_wxs(
    app_exe: &Path,
    icon_ico: &Path,
    version: &str,
    webview2_bootstrapper: Option<&Path>,
) -> String {
    let webview_block = match webview2_bootstrapper {
        Some(path) => format!(
            "<Binary Id=\"MicrosoftEdgeWebview2Setup.exe\" SourceFile=\"{}\"/>\n\
             <CustomAction Id=\"InvokeBootstrapper\" BinaryKey=\"MicrosoftEdgeWebview2Setup.exe\" Execute=\"deferred\" Impersonate=\"no\" ExeCommand=\"/silent /install\" Return=\"check\" />\n\
             <InstallExecuteSequence>\n\
                 <Custom Action=\"InvokeBootstrapper\" Before=\"InstallFinalize\"><![CDATA[NOT(REMOVE OR INSTALLED_WEBVIEW2_VERSION)]]></Custom>\n\
             </InstallExecuteSequence>",
            xml_escape(&path.display().to_string())
        ),
        None => String::from(
            "<CustomAction Id=\"DownloadAndInvokeBootstrapper\" Directory=\"INSTALLDIR\" Execute=\"deferred\" Impersonate=\"no\" ExeCommand=\"powershell.exe -NoProfile -windowstyle hidden try [\\{] [\\[]Net.ServicePointManager[\\]]::SecurityProtocol = [\\[]Net.SecurityProtocolType[\\]]::Tls12 [\\}] catch [\\{][\\}]; Invoke-WebRequest -Uri &quot;https://go.microsoft.com/fwlink/p/?LinkId=2124703&quot; -OutFile &quot;$env:TEMP\\MicrosoftEdgeWebview2Setup.exe&quot; ; Start-Process -FilePath &quot;$env:TEMP\\MicrosoftEdgeWebview2Setup.exe&quot; -ArgumentList (&apos;/silent&apos;,&apos;/install&apos;) -Wait\" Return=\"check\"/>\n\
             <InstallExecuteSequence>\n\
                 <Custom Action=\"DownloadAndInvokeBootstrapper\" Before=\"InstallFinalize\"><![CDATA[NOT(REMOVE OR INSTALLED_WEBVIEW2_VERSION)]]></Custom>\n\
             </InstallExecuteSequence>",
        ),
    };

    MAIN_WXS_TEMPLATE
        .replace("{{PRODUCT_NAME}}", APP_NAME)
        .replace("{{UPGRADE_CODE}}", &upgrade_code().to_string())
        .replace("{{MANUFACTURER}}", MANUFACTURER)
        .replace("{{BUNDLE_ID}}", BUNDLE_ID)
        .replace("{{VERSION}}", &normalize_msi_version(version))
        .replace("{{HOMEPAGE}}", HOMEPAGE)
        .replace(
            "{{ICON_PATH}}",
            &xml_escape(&icon_ico.display().to_string()),
        )
        .replace(
            "{{PATH_COMPONENT_GUID}}",
            &path_component_guid().to_string(),
        )
        .replace(
            "{{MAIN_BINARY_PATH}}",
            &xml_escape(&app_exe.display().to_string()),
        )
        .replace("{{WEBVIEW2_ACTION}}", &webview_block)
}

pub fn build_windows_msi(
    app_exe: &Path,
    version: &str,
    out_dir: &Path,
    webview2_bootstrapper: Option<&Path>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;
    let app_abs = fs::canonicalize(app_exe)
        .map_err(|e| format!("canonicalize {}: {e}", app_exe.display()))?;
    let icon_abs = fs::canonicalize(icons_dir().join("icon.ico"))
        .map_err(|e| format!("canonicalize icon.ico: {e}"))?;
    let wv2_abs = match webview2_bootstrapper {
        Some(p) => {
            Some(fs::canonicalize(p).map_err(|e| format!("canonicalize {}: {e}", p.display()))?)
        }
        None => None,
    };

    let work = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let main_wxs = work.path().join("main.wxs");
    let autostart_wxs = work.path().join("autostart.wxs");
    let locale_wxl = work.path().join("locale-en-US.wxl");

    let rendered = render_main_wxs(&app_abs, &icon_abs, version, wv2_abs.as_deref());
    fs::write(&main_wxs, rendered).map_err(|e| format!("write main.wxs: {e}"))?;
    fs::write(&autostart_wxs, AUTOSTART_WXS).map_err(|e| format!("write autostart.wxs: {e}"))?;
    fs::write(&locale_wxl, LOCALE_WXL).map_err(|e| format!("write locale-en-US.wxl: {e}"))?;

    let (candle, light) = resolve_wix_tools()?;
    let main_obj = work.path().join("main.wixobj");
    let autostart_obj = work.path().join("autostart.wixobj");

    run_command(
        Command::new(&candle)
            .current_dir(work.path())
            .args([
                "-nologo",
                "-arch",
                "x64",
                "-ext",
                "WixUIExtension",
                "-ext",
                "WixUtilExtension",
                "-out",
            ])
            .arg(&main_obj)
            .arg(&main_wxs),
        "candle main.wxs",
    )?;
    run_command(
        Command::new(&candle)
            .current_dir(work.path())
            .args([
                "-nologo",
                "-arch",
                "x64",
                "-ext",
                "WixUIExtension",
                "-ext",
                "WixUtilExtension",
                "-out",
            ])
            .arg(&autostart_obj)
            .arg(&autostart_wxs),
        "candle autostart.wxs",
    )?;

    let out_path = out_dir.join(format!("{APP_NAME}_x64_en-US.msi"));
    run_command(
        Command::new(&light)
            .current_dir(work.path())
            .args([
                "-nologo",
                "-ext",
                "WixUIExtension",
                "-ext",
                "WixUtilExtension",
                "-cultures:en-US",
                "-sice:ICE61",
                "-loc",
            ])
            .arg(&locale_wxl)
            .arg("-out")
            .arg(&out_path)
            .arg(&main_obj)
            .arg(&autostart_obj),
        "light msi",
    )?;
    Ok(out_path)
}

fn resolve_wix_tools() -> Result<(PathBuf, PathBuf), String> {
    if let Some(dir) = std::env::var_os("WIX").map(PathBuf::from) {
        let bin = dir.join("bin");
        let c = bin.join("candle.exe");
        let l = bin.join("light.exe");
        if c.is_file() && l.is_file() {
            return Ok((c, l));
        }
    }
    if Command::new("candle.exe").arg("-?").output().is_ok()
        && Command::new("light.exe").arg("-?").output().is_ok()
    {
        return Ok((PathBuf::from("candle.exe"), PathBuf::from("light.exe")));
    }
    let cache = tools_cache_dir().join("wix-3.14.1");
    let candle = cache.join("candle.exe");
    let light = cache.join("light.exe");
    if candle.is_file() && light.is_file() {
        return Ok((candle, light));
    }
    let zip_path = download_cached(
        &tools_cache_dir(),
        "wix314-binaries.zip",
        WIX_URL,
        Some(WIX_SHA256),
    )?;
    extract_zip(&zip_path, &cache)?;
    if !candle.is_file() || !light.is_file() {
        return Err(format!("WiX binaries missing in {}", cache.display()));
    }
    Ok((candle, light))
}

fn extract_zip(archive_path: &Path, dest: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| format!("mkdir {}: {e}", dest.display()))?;
    let file =
        File::open(archive_path).map_err(|e| format!("open {}: {e}", archive_path.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("zip open: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("zip entry {i}: {e}"))?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let target = dest.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|e| format!("mkdir {}: {e}", target.display()))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
            }
            let mut out =
                File::create(&target).map_err(|e| format!("create {}: {e}", target.display()))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("extract {}: {e}", target.display()))?;
        }
    }
    Ok(())
}

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_tauri_bundler_wix_guids_and_template() {
        assert_eq!(
            upgrade_code().to_string(),
            "5e23877d-0e60-5d30-aeff-742d7947f24a"
        );
        assert_eq!(
            path_component_guid().to_string(),
            "0cfecc5e-da25-5682-b0e6-485912204c90"
        );
        assert_eq!(normalize_msi_version("v9.2.0-rc.1"), "9.2.0");

        let rendered = render_main_wxs(
            Path::new(r"C:\build\soundcloud-desktop.exe"),
            Path::new(r"C:\build\icon.ico"),
            "9.2.0",
            Some(Path::new(r"C:\build\MicrosoftEdgeWebview2Setup.exe")),
        );
        assert!(rendered.contains("UpgradeCode=\"5e23877d-0e60-5d30-aeff-742d7947f24a\""));
        assert!(rendered.contains("Guid=\"0cfecc5e-da25-5682-b0e6-485912204c90\""));
        assert!(rendered.contains("Key=\"Software\\Classes\\sc\""));
        assert!(rendered.contains("ComponentGroupRef Id=\"AutostartCleanup\""));
        assert!(rendered.contains("AUTOLAUNCHAPP"));
        assert!(rendered.contains("LAUNCHAPPARGS"));
        assert!(rendered.contains("MicrosoftEdgeWebview2Setup.exe"));
    }
}
