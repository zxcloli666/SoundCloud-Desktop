use scd_paint::ImageCache;

pub const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/128x128@2x.png");
pub const APP_ICON_KEY: &str = "firstrun:app-icon";
pub const MAC_FOLDER_KEY: &str = "firstrun:mac-applications-folder";

const MAC_APPLICATIONS_FOLDER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">
  <defs>
    <linearGradient id="back" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#69c2ff"/>
      <stop offset="100%" stop-color="#308be8"/>
    </linearGradient>
    <linearGradient id="front" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#7fd0ff"/>
      <stop offset="28%" stop-color="#53b3fb"/>
      <stop offset="100%" stop-color="#227de0"/>
    </linearGradient>
    <linearGradient id="edge" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#ffffff" stop-opacity="0.58"/>
      <stop offset="100%" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
  </defs>
  <path d="M12 29 C12 23.5 16.5 19 22 19 L46 19 C50 19 53 20.8 55.6 24 L59.4 28.5 C61 30.2 63.2 31 65.5 31 L106 31 C111.5 31 116 35.5 116 41 L116 98 C116 103.5 111.5 108 106 108 L22 108 C16.5 108 12 103.5 12 98 Z" fill="url(#back)"/>
  <rect x="12" y="37" width="104" height="71" rx="10" fill="url(#front)"/>
  <rect x="12.75" y="37.75" width="102.5" height="69.5" rx="9.25" fill="none" stroke="url(#edge)" stroke-width="1.5"/>
  <rect x="12" y="102" width="104" height="6" rx="3" fill="#124e9c" opacity="0.22"/>
  <g transform="translate(64 73)" stroke-linecap="round" stroke-linejoin="round">
    <path d="M0 -20 L-16 15" stroke="#1557ad" stroke-opacity="0.48" stroke-width="5"/>
    <path d="M0 -20 L16 15" stroke="#1557ad" stroke-opacity="0.48" stroke-width="5"/>
    <path d="M-20 5 L20 5" stroke="#1557ad" stroke-opacity="0.48" stroke-width="4.6"/>
    <path d="M0 -19 L-16 16" stroke="#a6e0ff" stroke-opacity="0.34" stroke-width="1.3"/>
    <path d="M0 -19 L16 16" stroke="#a6e0ff" stroke-opacity="0.34" stroke-width="1.3"/>
    <path d="M-19 6.5 L19 6.5" stroke="#a6e0ff" stroke-opacity="0.32" stroke-width="1.2"/>
  </g>
</svg>"##;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FirstRunIcon {
    ArrowRight,
    Check,
    Alert,
    Lock,
    AppGrid,
    Folder,
    Close,
}

impl FirstRunIcon {
    pub const ALL: [Self; 7] = [
        Self::ArrowRight,
        Self::Check,
        Self::Alert,
        Self::Lock,
        Self::AppGrid,
        Self::Folder,
        Self::Close,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ArrowRight => "firstrun:ic:arrow-right",
            Self::Check => "firstrun:ic:check",
            Self::Alert => "firstrun:ic:alert",
            Self::Lock => "firstrun:ic:lock",
            Self::AppGrid => "firstrun:ic:app-grid",
            Self::Folder => "firstrun:ic:folder",
            Self::Close => "firstrun:ic:close",
        }
    }

    pub const fn svg(self) -> &'static str {
        match self {
            Self::ArrowRight => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"##
            }
            Self::Check => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"##
            }
            Self::Alert => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>"##
            }
            Self::Lock => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"##
            }
            Self::AppGrid => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/></svg>"##
            }
            Self::Folder => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"##
            }
            Self::Close => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"##
            }
        }
    }
}

pub fn register_first_run_assets(cache: &mut ImageCache) {
    if cache.key_revision(APP_ICON_KEY) == 0 {
        let _ = cache.insert_encoded(APP_ICON_KEY, APP_ICON_PNG);
    }
    if cache.key_revision(MAC_FOLDER_KEY) == 0 {
        let _ = cache.insert_svg(MAC_FOLDER_KEY, MAC_APPLICATIONS_FOLDER_SVG.as_bytes());
    }
    for icon in FirstRunIcon::ALL {
        let key = icon.key();
        if cache.key_revision(key) == 0 {
            let _ = cache.insert_svg(key, icon.svg().as_bytes());
        }
    }
}
