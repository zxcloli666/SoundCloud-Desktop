use scd_paint::ImageCache;

pub const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/128x128@2x.png");
pub const APP_ICON_KEY: &str = "setup:app-icon";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SetupIcon {
    Minimize,
    Close,
    Folder,
    Check,
    Download,
    Play,
    Trash,
    Spinner,
    Alert,
    ExternalLink,
    Retry,
}

impl SetupIcon {
    pub const ALL: [Self; 11] = [
        Self::Minimize,
        Self::Close,
        Self::Folder,
        Self::Check,
        Self::Download,
        Self::Play,
        Self::Trash,
        Self::Spinner,
        Self::Alert,
        Self::ExternalLink,
        Self::Retry,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Minimize => "setup:ic:minimize",
            Self::Close => "setup:ic:close",
            Self::Folder => "setup:ic:folder",
            Self::Check => "setup:ic:check",
            Self::Download => "setup:ic:download",
            Self::Play => "setup:ic:play",
            Self::Trash => "setup:ic:trash",
            Self::Spinner => "setup:ic:spinner",
            Self::Alert => "setup:ic:alert",
            Self::ExternalLink => "setup:ic:external-link",
            Self::Retry => "setup:ic:retry",
        }
    }

    pub const fn svg(self) -> &'static str {
        match self {
            Self::Minimize => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><path d="M5 12h14"/></svg>"##
            }
            Self::Close => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"##
            }
            Self::Folder => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"##
            }
            Self::Check => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"##
            }
            Self::Download => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 15V3"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/></svg>"##
            }
            Self::Play => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#fff"><path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"/></svg>"##
            }
            Self::Trash => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 11v6"/><path d="M14 11v6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M3 6h18"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>"##
            }
            Self::Spinner => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round"><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>"##
            }
            Self::Alert => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>"##
            }
            Self::ExternalLink => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/></svg>"##
            }
            Self::Retry => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg>"##
            }
        }
    }
}

pub fn register_setup_assets(cache: &mut ImageCache) {
    if cache.key_revision(APP_ICON_KEY) == 0 {
        let _ = cache.insert_encoded(APP_ICON_KEY, APP_ICON_PNG);
    }
    for icon in SetupIcon::ALL {
        let key = icon.key();
        if cache.key_revision(key) == 0 {
            let _ = cache.insert_svg(key, icon.svg().as_bytes());
        }
    }
}

#[cfg(windows)]
pub fn window_icon() -> Option<tao::window::Icon> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    tao::window::Icon::from_rgba(img.into_raw(), w, h).ok()
}
