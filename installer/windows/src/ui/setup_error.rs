use sc_i18n::Lang;
use scd_native_ui::dialog::theme::{
    BAD, CARD_BG, TEXT_BRIGHT, TEXT_MID, TEXT_MUTED, TEXT_SUBTLE, button_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_footer_with_width, svg_icon, text_mono,
    text_sans, text_sans_multi,
};
use scd_paint::{
    Border, Color, CornerRadii, FontWeight, Layer, LayerId, LayerKind, Paint, Rect, Scene,
    TextAlign,
};

use crate::i18n::t;
use crate::icons::SetupIcon;

#[allow(clippy::too_many_arguments)]
pub fn draw_setup_error(
    scene: &mut Scene,
    lang: Lang,
    title: &str,
    subtitle: &str,
    detail: &str,
    show_guide: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let badge_rect = Rect::new(250.0, 82.0, 38.0, 38.0);
    scene.layers.push(Layer::new(
        "err-badge",
        LayerKind::RoundedRect {
            rect: badge_rect,
            radii: CornerRadii::uniform(11.0),
            fill: Paint::Solid(Color::rgba(255, 92, 92, 41).into()),
            border: Some(Border::solid(1.0, Color::rgba(255, 92, 92, 110))),
        },
    ));
    scene.layers.push(svg_icon(
        "err-badge-ic",
        Rect::new(badge_rect.x + 9.0, badge_rect.y + 9.0, 20.0, 20.0),
        SetupIcon::Alert.key(),
        BAD,
    ));
    scene.layers.push(text_sans(
        "err-h1",
        title,
        Rect::new(300.0, 79.0, 314.0, 24.0),
        19.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans_multi(
        "err-sub",
        subtitle,
        Rect::new(300.0, 106.0, 314.0, 36.0),
        12.0,
        FontWeight::NORMAL,
        TEXT_MUTED,
        2,
    ));

    let card_h = if show_guide { 126.0 } else { 78.0 };
    scene.layers.push(Layer::new(
        "err-card",
        LayerKind::RoundedRect {
            rect: Rect::new(250.0, 156.0, 364.0, card_h),
            radii: CornerRadii::uniform(10.0),
            fill: Paint::Solid(CARD_BG.into()),
            border: Some(Border::solid(1.0, Color::rgba(255, 92, 92, 64))),
        },
    ));
    scene.layers.push(text_sans_multi(
        "err-detail",
        detail,
        Rect::new(264.0, 168.0, 336.0, 38.0),
        11.5,
        FontWeight::NORMAL,
        TEXT_MID,
        2,
    ));
    if show_guide {
        let short_url = crate::webview2::guide_url(lang).trim_start_matches("https://");
        scene.layers.push(text_mono(
            "err-guide-url",
            short_url,
            Rect::new(264.0, 210.0, 336.0, 16.0),
            10.5,
            FontWeight::NORMAL,
            TEXT_SUBTLE,
            TextAlign::Left,
        ));
        let guide_lbl = t(lang, "open_guide");
        let gw = button_width(&guide_lbl, true, 120.0);
        push_button(
            scene,
            DialogButtonSpec {
                id: "btn-guide",
                rect: Rect::new(264.0, 236.0, gw, 32.0),
                radius: 8.0,
                label: &guide_lbl,
                icon_key: Some(SetupIcon::ExternalLink.key()),
                tone: ButtonTone::Ghost,
            },
            focused,
            show_focus,
        );
    }

    push_footer_with_width(scene, 250.0, 332.0, 364.0, "", 168.0);

    let retry_lbl = t(lang, "retry");
    let close_lbl = t(lang, "close");
    let retry_w = button_width(&retry_lbl, true, 92.0);
    let close_w = button_width(&close_lbl, false, 72.0);
    let retry_rect = Rect::new(614.0 - retry_w, 344.0, retry_w, 34.0);
    let close_rect = Rect::new(retry_rect.x - 8.0 - close_w, 344.0, close_w, 34.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-close",
            rect: close_rect,
            radius: 8.0,
            label: &close_lbl,
            icon_key: None,
            tone: ButtonTone::Ghost,
        },
        focused,
        show_focus,
    );
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-retry",
            rect: retry_rect,
            radius: 8.0,
            label: &retry_lbl,
            icon_key: Some(SetupIcon::Retry.key()),
            tone: ButtonTone::Primary,
        },
        focused,
        show_focus,
    );
}
