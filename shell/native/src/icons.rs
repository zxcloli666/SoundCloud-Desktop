use sc_app_icon::IconRgba;
use tao::window::Icon;

pub const WINDOW_ICON_SIZE: u32 = 256;

pub fn from_rgba(icon: IconRgba) -> Option<Icon> {
    let expected = (icon.width as usize)
        .checked_mul(icon.height as usize)?
        .checked_mul(4)?;
    if expected == 0 || icon.rgba.len() != expected {
        return None;
    }
    Icon::from_rgba(icon.rgba, icon.width, icon.height).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_tao_icon_from_valid_rgba() {
        let icon = IconRgba {
            rgba: vec![255; 4 * 4 * 4],
            width: 4,
            height: 4,
        };
        assert!(from_rgba(icon).is_some());
    }

    #[test]
    fn rejects_mismatched_buffer_len() {
        let icon = IconRgba {
            rgba: vec![0; 3],
            width: 4,
            height: 4,
        };
        assert!(from_rgba(icon).is_none());
    }
}
