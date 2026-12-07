pub const APP_TITLE: &str = "SoundCloud Desktop";
pub const MAIN_LABEL: &str = "main";
pub const MAIN_DEFAULT_WIDTH: f64 = 1200.0;
pub const MAIN_DEFAULT_HEIGHT: f64 = 800.0;
pub const MAIN_MIN_WIDTH: f64 = 800.0;
pub const MAIN_MIN_HEIGHT: f64 = 470.0;
pub const DEFAULT_BG: (u8, u8, u8, u8) = (8, 8, 10, 255);
pub const WINDOW_STATE_FILE: &str = "window-state.json";

pub fn parse_rgba(hex: &str) -> (u8, u8, u8, u8) {
    let trimmed = hex.trim();
    let Some(digits) = trimmed.strip_prefix('#') else {
        return DEFAULT_BG;
    };
    if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&digits[0..2], 16).unwrap_or(DEFAULT_BG.0);
        let g = u8::from_str_radix(&digits[2..4], 16).unwrap_or(DEFAULT_BG.1);
        let b = u8::from_str_radix(&digits[4..6], 16).unwrap_or(DEFAULT_BG.2);
        return (r, g, b, 255);
    }
    if digits.len() == 8 && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&digits[0..2], 16).unwrap_or(DEFAULT_BG.0);
        let g = u8::from_str_radix(&digits[2..4], 16).unwrap_or(DEFAULT_BG.1);
        let b = u8::from_str_radix(&digits[4..6], 16).unwrap_or(DEFAULT_BG.2);
        let a = u8::from_str_radix(&digits[6..8], 16).unwrap_or(255);
        return (r, g, b, a);
    }
    DEFAULT_BG
}

pub fn format_hex(rgba: (u8, u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", rgba.0, rgba.1, rgba.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_theme_hex_and_falls_back_on_invalid_input() {
        assert_eq!(parse_rgba("#f5f5f7"), (245, 245, 247, 255));
        assert_eq!(parse_rgba("#08080a"), (8, 8, 10, 255));
        assert_eq!(parse_rgba("#112233cc"), (0x11, 0x22, 0x33, 0xcc));
        assert_eq!(parse_rgba("not-a-color"), DEFAULT_BG);
        assert_eq!(format_hex((245, 245, 247, 255)), "#f5f5f7");
    }
}
