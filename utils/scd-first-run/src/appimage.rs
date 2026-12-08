use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;

use crate::icons::APP_ICON_PNG;
use crate::prefs::load_prefs;

pub const DESKTOP_ENTRY_NAME: &str = "soundcloud-desktop.desktop";
pub const ICON_NAME: &str = "soundcloud-desktop";
pub const WM_CLASS: &str = "com.soundcloud.desktop";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppImagePlan {
    Nothing,
    RefreshInPlace {
        appimage_path: PathBuf,
        xdg_data_home: PathBuf,
    },
    PromptUser {
        appimage_path: PathBuf,
        xdg_data_home: PathBuf,
        display_desktop_path: String,
    },
}

pub fn desktop_entry_path(xdg_data_home: &Path) -> PathBuf {
    xdg_data_home.join("applications").join(DESKTOP_ENTRY_NAME)
}

pub fn resolve_xdg_data_home(xdg_env: Option<&str>, home_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(raw) = xdg_env {
        let trimmed = raw.trim();
        let path = PathBuf::from(trimmed);
        if !trimmed.is_empty() && path.is_absolute() {
            return Some(path);
        }
    }
    home_dir.map(|h| h.join(".local").join("share"))
}

pub fn compact_tilde_path(path: &Path, home_dir: Option<&Path>) -> String {
    if let Some(home) = home_dir
        && let Ok(rel) = path.strip_prefix(home)
    {
        return format!("~/{}", rel.display());
    }
    path.display().to_string()
}

pub fn inspect_appimage_state(
    appimage_path: Option<&Path>,
    xdg_data_home: &Path,
    data_dir: &Path,
    home_dir: Option<&Path>,
) -> AppImagePlan {
    let Some(appimage) = appimage_path.filter(|p| !p.as_os_str().is_empty()) else {
        return AppImagePlan::Nothing;
    };
    let entry_path = desktop_entry_path(xdg_data_home);
    if let Ok(existing) = fs::read_to_string(&entry_path) {
        if parse_desktop_exec_path(&existing).as_deref() == Some(appimage) {
            return AppImagePlan::Nothing;
        }
        return AppImagePlan::RefreshInPlace {
            appimage_path: appimage.to_path_buf(),
            xdg_data_home: xdg_data_home.to_path_buf(),
        };
    }

    if load_prefs(data_dir).skip_appimage_integration {
        return AppImagePlan::Nothing;
    }

    AppImagePlan::PromptUser {
        appimage_path: appimage.to_path_buf(),
        xdg_data_home: xdg_data_home.to_path_buf(),
        display_desktop_path: compact_tilde_path(&entry_path, home_dir),
    }
}

pub fn render_desktop_entry(appimage_path: &Path) -> String {
    let exec_target = quote_desktop_exec_arg(&appimage_path.to_string_lossy());
    let try_exec = appimage_path.to_string_lossy();
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name=SoundCloud Desktop\n\
Comment=SoundCloud music player\n\
Comment[ru]=Плеер SoundCloud для компьютера\n\
Exec={exec_target} %u\n\
TryExec={try_exec}\n\
Icon={ICON_NAME}\n\
Terminal=false\n\
Categories=AudioVideo;Audio;Music;Player;\n\
MimeType=x-scheme-handler/sc;\n\
Keywords=soundcloud;music;player;\n\
StartupWMClass={WM_CLASS}\n\
Actions=safe-render;\n\
\n\
[Desktop Action safe-render]\n\
Name=Safe render mode\n\
Name[ru]=Безопасный режим отрисовки\n\
Exec={exec_target} --safe-render\n"
    )
}

pub fn install_appimage_integration(
    appimage_path: &Path,
    xdg_data_home: &Path,
) -> io::Result<PathBuf> {
    let apps_dir = xdg_data_home.join("applications");
    fs::create_dir_all(&apps_dir)?;
    install_hicolor_icons(xdg_data_home)?;

    let entry_path = desktop_entry_path(xdg_data_home);
    let content = render_desktop_entry(appimage_path);
    let tmp = apps_dir.join(format!("{DESKTOP_ENTRY_NAME}.tmp.{}", std::process::id()));
    fs::write(&tmp, content)?;
    fs::rename(&tmp, &entry_path)?;

    #[cfg(target_os = "linux")]
    refresh_linux_caches(xdg_data_home);

    Ok(entry_path)
}

fn install_hicolor_icons(xdg_data_home: &Path) -> io::Result<()> {
    let icon_256 = xdg_data_home
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps")
        .join(format!("{ICON_NAME}.png"));
    if let Some(parent) = icon_256.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&icon_256, APP_ICON_PNG)?;

    if let Ok(decoded) = image::load_from_memory(APP_ICON_PNG) {
        for size in [128u32, 64, 48] {
            let dir = xdg_data_home
                .join("icons")
                .join("hicolor")
                .join(format!("{size}x{size}"))
                .join("apps");
            fs::create_dir_all(&dir)?;
            let resized = decoded.resize_exact(size, size, FilterType::Lanczos3);
            let _ = resized.save(dir.join(format!("{ICON_NAME}.png")));
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn refresh_linux_caches(xdg_data_home: &Path) {
    use std::process::{Command, Stdio};

    let apps_dir = xdg_data_home.join("applications");
    let _ = Command::new("update-desktop-database")
        .arg(&apps_dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let hicolor = xdg_data_home.join("icons").join("hicolor");
    let _ = Command::new("gtk-update-icon-cache")
        .args(["-f", "-t"])
        .arg(&hicolor)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = Command::new("xdg-mime")
        .args(["default", DESKTOP_ENTRY_NAME, "x-scheme-handler/sc"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn quote_desktop_exec_arg(raw: &str) -> String {
    let needs_quote = raw.is_empty()
        || raw.chars().any(|c| {
            matches!(
                c,
                ' ' | '\t'
                    | '\n'
                    | '"'
                    | '\''
                    | '\\'
                    | '>'
                    | '<'
                    | '~'
                    | '|'
                    | '&'
                    | ';'
                    | '$'
                    | '*'
                    | '?'
                    | '#'
                    | '('
                    | ')'
                    | '`'
            )
        });
    let escaped_pct = raw.replace('%', "%%");
    if !needs_quote {
        return escaped_pct;
    }
    let mut out = String::with_capacity(escaped_pct.len() + 2);
    out.push('"');
    for ch in escaped_pct.chars() {
        if matches!(ch, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

pub fn parse_desktop_exec_path(content: &str) -> Option<PathBuf> {
    let mut in_main = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_main = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("Exec=") {
            return parse_first_exec_token(rest.trim()).map(PathBuf::from);
        }
    }
    None
}

fn parse_first_exec_token(exec: &str) -> Option<String> {
    let mut chars = exec.chars().peekable();
    let first = *chars.peek()?;
    let mut out = String::new();
    if first == '"' {
        chars.next();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if ch == '"' {
                break;
            } else {
                out.push(ch);
            }
        }
    } else {
        for ch in chars {
            if ch.is_whitespace() {
                break;
            }
            out.push(ch);
        }
    }
    let unescaped = out.replace("%%", "%");
    (!unescaped.is_empty()).then_some(unescaped)
}
