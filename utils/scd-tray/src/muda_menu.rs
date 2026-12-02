#[cfg(any(target_os = "macos", target_os = "windows"))]
use tray_icon::Icon;
use tray_icon::Rect;

use crate::action::TrayRect;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::icon::TrayIconImage;

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) fn to_tray_icon(image: &TrayIconImage) -> Result<Icon, String> {
    Icon::from_rgba(image.rgba.clone(), image.width, image.height)
        .map_err(|error| error.to_string())
}

pub(crate) fn to_tray_rect(rect: Rect) -> Option<TrayRect> {
    if rect.size.width == 0 && rect.size.height == 0 {
        return None;
    }
    Some(TrayRect {
        x: rect.position.x,
        y: rect.position.y,
        width: rect.size.width,
        height: rect.size.height,
    })
}
