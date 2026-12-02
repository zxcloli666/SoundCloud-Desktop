use std::ffi::c_void;
use std::ptr::null_mut;

use scd_opener::{OpenerConfig, SystemOpener};

const GUIDE_RU: &str = "https://docs.getsoundcloud.app/webview2";
const GUIDE_EN: &str = "https://docs.getsoundcloud.app/en/webview2";
const LANG_RUSSIAN: u16 = 0x19;
const CAPTION: &str = "SoundCloud Desktop";

const MESSAGE: &str = r"Microsoft Edge WebView2 Runtime не найден или повреждён, без него SoundCloud Desktop не запустится.

Скачайте Evergreen Standalone Installer со страницы Microsoft и запустите его от имени администратора, Edge для этого не нужен. Если установщик пишет, что Runtime уже установлен, удалите ключи реестра Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5} в HKLM\SOFTWARE\WOW6432Node, HKLM\SOFTWARE и HKCU\Software и установите заново.

Microsoft Edge WebView2 Runtime is missing or broken, SoundCloud Desktop cannot start without it.

Download the Evergreen Standalone Installer from the Microsoft page and run it as administrator, Edge itself is not needed. If the installer says the Runtime is already installed, delete the Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5} registry keys in HKLM\SOFTWARE\WOW6432Node, HKLM\SOFTWARE and HKCU\Software and install again.

Открыть инструкцию? / Open the guide?";

const MB_YESNO: u32 = 0x04;
const MB_ICONERROR: u32 = 0x10;
const IDYES: i32 = 6;

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn exit_if_runtime_missing() {
    if tauri::webview_version().is_ok_and(|version| version != "0.0.0") {
        return;
    }
    exit_with_runtime_error();
}

pub fn exit_with_runtime_error() -> ! {
    let text = wide(MESSAGE);
    let caption = wide(CAPTION);
    let answer = unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_YESNO | MB_ICONERROR,
        )
    };
    if answer == IDYES {
        let opener = SystemOpener::new(OpenerConfig::default());
        let _ = opener.open_url(guide());
    }
    std::process::exit(1);
}

fn guide() -> &'static str {
    let language = unsafe { GetUserDefaultUILanguage() };
    if language & 0x3ff == LANG_RUSSIAN {
        GUIDE_RU
    } else {
        GUIDE_EN
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
