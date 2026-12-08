use sc_i18n::Lang;
use scd_native_ui::dialog::theme::{BAD, TEXT_BODY_SOFT, TEXT_BRIGHT, TEXT_MUTED_SOFT};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_inline_checkbox, push_progress_bar, text_line,
};
use scd_paint::{
    FontFamily, FontWeight, Layer, LayerId, LayerKind, Rect, Scene, TextAlign, TextLayer,
};

use crate::i18n::t;
use crate::icons::FirstRunIcon;
use crate::ui::MAC_DLG_WIDTH;

pub fn draw_mac_moving(scene: &mut Scene, lang: Lang, stage_label: &str, percent: u8) {
    scene.layers.push(text_line(
        "dlg-title",
        t(lang, "mac_moving_title"),
        Rect::new(22.0, 122.0, 340.0, 22.0),
        16.5,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        FontFamily::SansSerif,
        TextAlign::Center,
    ));
    scene.layers.push(text_line(
        "dlg-stage",
        stage_label,
        Rect::new(22.0, 150.0, 340.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED_SOFT,
        FontFamily::SansSerif,
        TextAlign::Center,
    ));
    push_progress_bar(
        scene,
        "dlg-prog",
        Rect::new(38.0, 198.0, 308.0, 6.0),
        stage_label,
        percent,
        false,
    );
}

pub fn draw_mac_error(
    scene: &mut Scene,
    lang: Lang,
    detail: &str,
    dont_ask_again: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    scene.layers.push(text_line(
        "dlg-err-title",
        t(lang, "mac_error_title"),
        Rect::new(22.0, 114.0, 340.0, 22.0),
        16.0,
        FontWeight::BOLD,
        BAD,
        FontFamily::SansSerif,
        TextAlign::Center,
    ));
    let mut multi = TextLayer::multiline(
        detail,
        Rect::new(26.0, 142.0, 332.0, 50.0),
        11.5,
        TEXT_BODY_SOFT,
        3,
    );
    multi.font = FontFamily::SansSerif;
    multi.align = TextAlign::Center;
    multi.line_height = Some(16.0);
    scene
        .layers
        .push(Layer::new("dlg-err-detail", LayerKind::Text(multi)));

    push_inline_checkbox(
        scene,
        "opt-dont-ask",
        &t(lang, "mac_dont_ask"),
        MAC_DLG_WIDTH,
        202.0,
        FirstRunIcon::Check.key(),
        dont_ask_again,
        focused,
        show_focus,
    );
    push_mac_action_pair(
        scene,
        &t(lang, "mac_not_now"),
        "btn-retry",
        &t(lang, "mac_retry_btn"),
        focused,
        show_focus,
    );
}

pub fn push_mac_action_pair(
    scene: &mut Scene,
    sec_label: &str,
    pri_id: &str,
    pri_label: &str,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-not-now",
            rect: Rect::new(22.0, 240.0, 129.0, 34.0),
            radius: 9.0,
            label: sec_label,
            icon_key: None,
            tone: ButtonTone::GhostSoft,
        },
        focused,
        show_focus,
    );
    push_button(
        scene,
        DialogButtonSpec {
            id: pri_id,
            rect: Rect::new(161.0, 240.0, 201.0, 34.0),
            radius: 9.0,
            label: pri_label,
            icon_key: None,
            tone: ButtonTone::PrimarySoft,
        },
        focused,
        show_focus,
    );
}
