use std::path::Path;

use sc_i18n::Lang;
use scd_native_ui::dialog::theme::{
    BAD, CARD_BG, CARD_BORDER, OK, TEXT_BRIGHT, TEXT_MID, TEXT_MUTED, TEXT_STRONG, button_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_footer_with_width, push_progress_bar, svg_icon,
    text_mono, text_sans, text_sans_multi,
};
use scd_paint::{
    Border, Color, CornerRadii, FontWeight, Layer, LayerId, LayerKind, Paint, Rect, Scene, Shadow,
    TextAlign,
};

use crate::i18n::t;
use crate::icons::SetupIcon;

pub fn draw_uninstall_removing(
    scene: &mut Scene,
    lang: Lang,
    stage_label: &str,
    percent: u8,
    install_dir: &str,
) {
    scene.layers.push(text_sans(
        "rem-h1",
        t(lang, "removing_title"),
        Rect::new(250.0, 92.0, 364.0, 26.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans(
        "rem-sub",
        t(lang, "removing_sub"),
        Rect::new(250.0, 121.0, 364.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));
    scene.layers.push(Layer::new(
        "rem-card",
        LayerKind::RoundedRect {
            rect: Rect::new(250.0, 160.0, 364.0, 74.0),
            radii: CornerRadii::uniform(10.0),
            fill: Paint::Solid(CARD_BG.into()),
            border: Some(Border::solid(1.0, CARD_BORDER)),
        },
    ));
    scene.layers.push(text_sans(
        "rem-stage",
        stage_label,
        Rect::new(264.0, 174.0, 280.0, 18.0),
        13.0,
        FontWeight::SEMIBOLD,
        TEXT_STRONG,
        TextAlign::Left,
    ));
    scene.layers.push(text_mono(
        "rem-pct",
        format!("{}%", percent.min(100)),
        Rect::new(544.0, 173.0, 56.0, 20.0),
        15.0,
        FontWeight::BOLD,
        BAD,
        TextAlign::Right,
    ));
    push_progress_bar(
        scene,
        "rem-bar",
        Rect::new(264.0, 204.0, 336.0, 6.0),
        "rem-bar",
        percent,
        true,
    );

    push_footer_with_width(
        scene,
        250.0,
        332.0,
        364.0,
        &crate::compact_display_path(Path::new(install_dir)),
        168.0,
    );
    let cancel_lbl = t(lang, "cancel");
    let cw = button_width(&cancel_lbl, false, 76.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-cancel-dim",
            rect: Rect::new(614.0 - cw, 344.0, cw, 34.0),
            radius: 8.0,
            label: &cancel_lbl,
            icon_key: None,
            tone: ButtonTone::GhostDim,
        },
        None,
        false,
    );
}

pub fn draw_uninstall_done(
    scene: &mut Scene,
    lang: Lang,
    kept_data: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let badge_rect = Rect::new(250.0, 114.0, 38.0, 38.0);
    let mut badge = Layer::new(
        "rem-done-badge",
        LayerKind::RoundedRect {
            rect: badge_rect,
            radii: CornerRadii::uniform(11.0),
            fill: Paint::Solid(Color::rgba(48, 209, 88, 41).into()),
            border: Some(Border::solid(1.0, Color::rgba(48, 209, 88, 108))),
        },
    );
    badge.style.shadows.push(Shadow::new(
        0.0,
        0.0,
        18.0,
        0.0,
        Color::rgba(48, 209, 88, 62),
    ));
    scene.layers.push(badge);
    scene.layers.push(svg_icon(
        "rem-done-ic",
        Rect::new(badge_rect.x + 9.0, badge_rect.y + 9.0, 20.0, 20.0),
        SetupIcon::Check.key(),
        OK,
    ));
    scene.layers.push(text_sans(
        "rem-done-h1",
        t(lang, "removed_title"),
        Rect::new(300.0, 111.0, 314.0, 25.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans(
        "rem-done-sub",
        t(lang, "removed_sub"),
        Rect::new(300.0, 137.0, 314.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));
    let note = if kept_data {
        t(lang, "removed_kept")
    } else {
        t(lang, "removed_purged")
    };
    scene.layers.push(text_sans_multi(
        "rem-done-note",
        note,
        Rect::new(250.0, 174.0, 364.0, 42.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MID,
        2,
    ));
    push_footer_with_width(scene, 250.0, 332.0, 364.0, "", 168.0);
    let close_lbl = t(lang, "close");
    let cw = button_width(&close_lbl, false, 84.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-close",
            rect: Rect::new(614.0 - cw, 344.0, cw, 34.0),
            radius: 8.0,
            label: &close_lbl,
            icon_key: None,
            tone: ButtonTone::Primary,
        },
        focused,
        show_focus,
    );
}

pub fn draw_uninstall_error(
    scene: &mut Scene,
    lang: Lang,
    detail: &str,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    scene.layers.push(text_sans(
        "rem-err-h1",
        t(lang, "error_title"),
        Rect::new(250.0, 108.0, 364.0, 25.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans_multi(
        "rem-err-detail",
        detail,
        Rect::new(250.0, 144.0, 364.0, 72.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MID,
        3,
    ));
    push_footer_with_width(scene, 250.0, 332.0, 364.0, "", 168.0);
    let close_lbl = t(lang, "close");
    let cw = button_width(&close_lbl, false, 84.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-close",
            rect: Rect::new(614.0 - cw, 344.0, cw, 34.0),
            radius: 8.0,
            label: &close_lbl,
            icon_key: None,
            tone: ButtonTone::Ghost,
        },
        focused,
        show_focus,
    );
}
