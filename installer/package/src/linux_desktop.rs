use std::path::PathBuf;

use crate::{APP_NAME, BUNDLE_ID, DISPLAY_NAME, SUMMARY, icons_dir};

pub const DESKTOP_FILE_NAME: &str = "soundcloud-desktop.desktop";

pub fn render_desktop_entry() -> String {
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name={DISPLAY_NAME}\n\
Comment={SUMMARY}\n\
Comment[ru]=Быстрый нативный клиент SoundCloud для компьютера\n\
Exec={APP_NAME} %u\n\
Icon={APP_NAME}\n\
Terminal=false\n\
Categories=AudioVideo;Audio;Music;Player;\n\
MimeType=x-scheme-handler/sc;\n\
Keywords=soundcloud;music;audio;player;\n\
StartupWMClass={BUNDLE_ID}\n\
Actions=safe-render;\n\
\n\
[Desktop Action safe-render]\n\
Name=Safe render mode\n\
Name[ru]=Безопасный режим отрисовки\n\
Exec={APP_NAME} --safe-render\n"
    )
}

pub fn linux_icon_mappings() -> Vec<(PathBuf, &'static str)> {
    let dir = icons_dir();
    vec![
        (
            dir.join("32x32.png"),
            "usr/share/icons/hicolor/32x32/apps/soundcloud-desktop.png",
        ),
        (
            dir.join("64x64.png"),
            "usr/share/icons/hicolor/64x64/apps/soundcloud-desktop.png",
        ),
        (
            dir.join("128x128.png"),
            "usr/share/icons/hicolor/128x128/apps/soundcloud-desktop.png",
        ),
        (
            dir.join("128x128@2x.png"),
            "usr/share/icons/hicolor/256x256/apps/soundcloud-desktop.png",
        ),
        (
            dir.join("128x128@2x.png"),
            "usr/share/icons/hicolor/256x256@2/apps/soundcloud-desktop.png",
        ),
    ]
}
