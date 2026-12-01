use std::fmt;

use sc_app::PickError;
use scd_keychain::ChatError;

use crate::types::SearchError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WallpaperError {
    Empty,
    TooLarge,
    UnsupportedFormat,
    InvalidName,
    InvalidUrl,
    NotFound,
    DesktopUnavailable,
    Unauthorized,
    RateLimited,
    BadResponse(String),
    Network(String),
    Io(String),
    Pick(PickError),
    Keychain(ChatError),
}

impl WallpaperError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooLarge => "too_large",
            Self::UnsupportedFormat => "unsupported_format",
            Self::InvalidName => "invalid_name",
            Self::InvalidUrl => "invalid_url",
            Self::NotFound => "not_found",
            Self::DesktopUnavailable => "desktop_unavailable",
            Self::Unauthorized => "unauthorized",
            Self::RateLimited => "rate_limited",
            Self::BadResponse(_) => "bad_response",
            Self::Network(_) => "network",
            Self::Io(_) => "io",
            Self::Pick(PickError::Busy) => PickError::BUSY,
            Self::Pick(PickError::Unavailable(_)) => PickError::UNAVAILABLE,
            Self::Keychain(ChatError::KeychainDenied) => "keychain_denied",
            Self::Keychain(_) => "keychain",
        }
    }

    pub fn search_error(&self) -> SearchError {
        match self {
            Self::InvalidUrl => SearchError::InvalidUrl,
            Self::Unauthorized => SearchError::Unauthorized,
            Self::RateLimited => SearchError::RateLimited,
            Self::BadResponse(_) => SearchError::BadResponse,
            _ => SearchError::Network,
        }
    }
}

impl fmt::Display for WallpaperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("wallpaper file is empty"),
            Self::TooLarge => f.write_str("wallpaper exceeds maximum allowed size"),
            Self::UnsupportedFormat => f.write_str("unsupported wallpaper image format"),
            Self::InvalidName => f.write_str("invalid wallpaper filename"),
            Self::InvalidUrl => f.write_str("invalid wallpaper url"),
            Self::NotFound => f.write_str("wallpaper not found"),
            Self::DesktopUnavailable => f.write_str("desktop wallpaper is unavailable"),
            Self::Unauthorized => f.write_str("wallpaper provider rejected credentials"),
            Self::RateLimited => f.write_str("wallpaper provider rate limit reached"),
            Self::BadResponse(message) => write!(f, "invalid wallpaper response: {message}"),
            Self::Network(message) => write!(f, "wallpaper network error: {message}"),
            Self::Io(message) => write!(f, "wallpaper io error: {message}"),
            Self::Pick(error) => write!(f, "{error}"),
            Self::Keychain(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for WallpaperError {}
