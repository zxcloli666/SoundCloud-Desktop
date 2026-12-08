use scd_paint::{Color, Palette};

pub const ACCENT: Color = Color::rgb(255, 85, 0);
pub const ACCENT_HI: Color = Color::rgb(255, 115, 36);
pub const ACCENT_BAR_END: Color = Color::rgb(255, 147, 64);

pub const OK: Color = Color::rgb(48, 209, 88);
pub const DANGER: Color = Color::rgb(220, 38, 38);
pub const DANGER_HI: Color = Color::rgb(239, 68, 68);
pub const DANGER_TEXT: Color = Color::rgb(255, 122, 122);
pub const BAD: Color = Color::rgb(255, 92, 92);

pub const SHELL_TOP: Color = Color::rgba(22, 22, 28, 248);
pub const SHELL_BOT: Color = Color::rgba(15, 15, 19, 252);
pub const MODAL_SHELL_TOP: Color = Color::rgba(34, 35, 41, 240);
pub const MODAL_SHELL_BOT: Color = Color::rgba(22, 23, 28, 248);
pub const LNX_SHELL_TOP: Color = Color::rgba(28, 29, 35, 244);
pub const LNX_SHELL_BOT: Color = Color::rgba(19, 20, 25, 250);
pub const SHELL_RIM: Color = Color::rgba(255, 255, 255, 36);
pub const SHELL_SHEEN: Color = Color::rgba(255, 255, 255, 61);
pub const MODAL_SHEEN: Color = Color::rgba(255, 255, 255, 64);
pub const DIVIDER: Color = Color::rgba(255, 255, 255, 20);

pub const TEXT_BRIGHT: Color = Color::rgba(255, 255, 255, 245);
pub const TEXT_PRIMARY: Color = Color::rgba(255, 255, 255, 240);
pub const TEXT_STRONG: Color = Color::rgba(255, 255, 255, 235);
pub const TEXT_BODY: Color = Color::rgba(255, 255, 255, 224);
pub const TEXT_BODY_SOFT: Color = Color::rgba(255, 255, 255, 218);
pub const TEXT_MID: Color = Color::rgba(255, 255, 255, 196);
pub const TEXT_MID_SOFT: Color = Color::rgba(255, 255, 255, 184);
pub const TEXT_LABEL: Color = Color::rgba(255, 255, 255, 179);
pub const TEXT_SUBTLE_SOFT: Color = Color::rgba(255, 255, 255, 156);
pub const TEXT_MUTED_SOFT: Color = Color::rgba(255, 255, 255, 148);
pub const TEXT_MUTED: Color = Color::rgba(255, 255, 255, 138);
pub const TEXT_QUIET: Color = Color::rgba(255, 255, 255, 124);
pub const TEXT_SUBTLE: Color = Color::rgba(255, 255, 255, 122);
pub const TEXT_FAINT: Color = Color::rgba(255, 255, 255, 108);

pub const FIELD_BG: Color = Color::rgba(0, 0, 0, 87);
pub const FIELD_BORDER: Color = Color::rgba(255, 255, 255, 28);
pub const CARD_BG: Color = Color::rgba(0, 0, 0, 77);
pub const CARD_SUBTLE_BG: Color = Color::rgba(255, 255, 255, 10);
pub const CARD_BORDER: Color = Color::rgba(255, 255, 255, 20);
pub const VISUAL_BG: Color = Color::rgba(0, 0, 0, 68);
pub const VISUAL_BORDER: Color = Color::rgba(255, 255, 255, 22);

pub const PILL_BG: Color = Color::rgba(255, 255, 255, 20);
pub const PILL_BG_SOFT: Color = Color::rgba(255, 255, 255, 18);
pub const PILL_BORDER: Color = Color::rgba(255, 255, 255, 26);
pub const PILL_BORDER_SOFT: Color = Color::rgba(255, 255, 255, 24);

pub const GHOST_BG: Color = Color::rgba(255, 255, 255, 15);
pub const GHOST_BG_SOFT: Color = Color::rgba(255, 255, 255, 20);
pub const GHOST_HOVER: Color = Color::rgba(255, 255, 255, 28);
pub const GHOST_HOVER_SOFT: Color = Color::rgba(255, 255, 255, 34);
pub const GHOST_PRESSED: Color = Color::rgba(255, 255, 255, 38);
pub const GHOST_PRESSED_SOFT: Color = Color::rgba(255, 255, 255, 44);
pub const GHOST_BORDER: Color = Color::rgba(255, 255, 255, 31);

pub const CHECK_OFF_BG: Color = Color::rgba(255, 255, 255, 10);
pub const CHECK_OFF_BORDER: Color = Color::rgba(255, 255, 255, 20);
pub const CHECK_ON_BG: Color = Color::rgba(255, 85, 0, 18);
pub const CHECK_ON_BORDER: Color = Color::rgba(255, 85, 0, 71);
pub const CHECK_HOVER_BG: Color = Color::rgba(255, 255, 255, 18);

pub const FOCUS_RING: Color = Color::rgba(255, 145, 77, 230);

pub fn dialog_palette(
    background: Color,
    surface: Color,
    text: Color,
    text_muted: Color,
    border: Color,
) -> Palette {
    Palette {
        accent: ACCENT,
        cover: ACCENT,
        cover_muted: Color::rgb(42, 24, 18),
        background,
        surface,
        text,
        text_muted,
        border,
        ..Default::default()
    }
}

pub fn setup_dialog_palette() -> Palette {
    dialog_palette(SHELL_BOT, CARD_BG, TEXT_PRIMARY, TEXT_MUTED, CARD_BORDER)
}

pub fn modal_dialog_palette() -> Palette {
    dialog_palette(
        MODAL_SHELL_BOT,
        VISUAL_BG,
        TEXT_BRIGHT,
        TEXT_MUTED_SOFT,
        VISUAL_BORDER,
    )
}

pub fn estimate_sans_width(text: &str, size: f32) -> f32 {
    let units: f32 = text
        .chars()
        .map(|c| match c {
            ' ' => 0.27,
            'i' | 'l' | 'I' | 't' | 'f' | 'j' | 'r' | '1' | '.' | ',' | ':' | ';' | '/' | '!'
            | '|' | '\'' => 0.34,
            'W' | 'M' | 'm' | 'w' | 'Ж' | 'Ш' | 'Щ' | 'Ю' | 'Ф' | 'ж' | 'ш' | 'щ' | 'ю' | 'ф'
            | 'м' => 0.78,
            c if c.is_uppercase() => 0.62,
            _ => 0.52,
        })
        .sum();
    units * size
}

pub fn button_width(label: &str, has_icon: bool, min_w: f32) -> f32 {
    let text_w = estimate_sans_width(label, 12.5);
    let extra = if has_icon { 46.0 } else { 32.0 };
    (text_w + extra).clamp(min_w, 184.0)
}
