use sc_i18n::Lang;
use scd_native_ui::dialog::theme::{
    CARD_BORDER, CARD_SUBTLE_BG, GHOST_BG, OK, TEXT_BRIGHT, TEXT_MID, TEXT_MUTED, TEXT_SUBTLE,
    button_width, estimate_sans_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_footer_with_width, svg_icon, text_mono,
    text_sans,
};
use scd_paint::{
    Border, Color, CornerRadii, FontWeight, Layer, LayerId, LayerKind, Paint, Rect, Scene, Shadow,
    TextAlign,
};

use crate::i18n::{t, t_args};
use crate::icons::SetupIcon;

#[allow(clippy::too_many_arguments)]
pub fn draw_setup_done(
    scene: &mut Scene,
    lang: Lang,
    version: &str,
    install_dir: &str,
    desktop_shortcut: bool,
    start_with_windows: bool,
    elapsed_secs: f32,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let badge_rect = Rect::new(250.0, 102.0, 38.0, 38.0);
    let mut badge = Layer::new(
        "done-badge",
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
        "done-badge-ic",
        Rect::new(badge_rect.x + 9.0, badge_rect.y + 9.0, 20.0, 20.0),
        SetupIcon::Check.key(),
        OK,
    ));
    scene.layers.push(text_sans(
        "done-h1",
        t(lang, "done_title"),
        Rect::new(300.0, 99.0, 314.0, 25.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    let clean_ver = version.trim_start_matches('v');
    scene.layers.push(text_sans(
        "done-sub",
        t_args(lang, "done_sub", &[("version", clean_ver)]),
        Rect::new(300.0, 125.0, 314.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));

    let mut chips = Vec::new();
    if desktop_shortcut {
        chips.push(t(lang, "chip_desktop"));
    }
    if start_with_windows {
        chips.push(t(lang, "chip_autostart"));
    }
    chips.push(t(lang, "chip_protocol"));

    let mut placed = Vec::new();
    let mut cx = 264.0f32;
    let mut cy = 194.0f32;
    for chip in &chips {
        let w = (estimate_sans_width(chip, 11.0) + 36.0).clamp(74.0, 196.0);
        if cx + w > 600.0 && cx > 264.0 {
            cx = 264.0;
            cy += 30.0;
        }
        placed.push((Rect::new(cx, cy, w, 24.0), chip.as_str()));
        cx += w + 6.0;
    }
    let card_h = (cy + 37.0) - 158.0;

    scene.layers.push(Layer::new(
        "done-card",
        LayerKind::RoundedRect {
            rect: Rect::new(250.0, 158.0, 364.0, card_h),
            radii: CornerRadii::uniform(10.0),
            fill: Paint::Solid(CARD_SUBTLE_BG.into()),
            border: Some(Border::solid(1.0, CARD_BORDER)),
        },
    ));
    scene.layers.push(svg_icon(
        "done-path-ic",
        Rect::new(264.0, 171.0, 14.0, 14.0),
        SetupIcon::Folder.key(),
        TEXT_SUBTLE,
    ));
    scene.layers.push(text_mono(
        "done-path-txt",
        install_dir,
        Rect::new(285.0, 169.0, 315.0, 18.0),
        11.0,
        FontWeight::NORMAL,
        TEXT_MID,
        TextAlign::Left,
    ));

    for (idx, (rect, label)) in placed.into_iter().enumerate() {
        scene.layers.push(Layer::new(
            format!("done-chip-{idx}"),
            LayerKind::RoundedRect {
                rect,
                radii: CornerRadii::uniform(6.0),
                fill: Paint::Solid(GHOST_BG.into()),
                border: Some(Border::solid(1.0, CARD_BORDER)),
            },
        ));
        scene.layers.push(svg_icon(
            format!("done-chip-ic-{idx}"),
            Rect::new(rect.x + 8.0, rect.y + 6.0, 12.0, 12.0),
            SetupIcon::Check.key(),
            OK,
        ));
        scene.layers.push(text_sans(
            format!("done-chip-lbl-{idx}"),
            label,
            Rect::new(rect.x + 25.0, rect.y, rect.width - 31.0, rect.height),
            11.0,
            FontWeight::MEDIUM,
            TEXT_MID,
            TextAlign::Left,
        ));
    }

    let secs = format!("{:.1}", elapsed_secs.max(0.1));
    push_footer_with_width(
        scene,
        250.0,
        332.0,
        364.0,
        &t_args(lang, "installed_in", &[("secs", &secs)]),
        168.0,
    );

    let launch_lbl = t(lang, "launch");
    let close_lbl = t(lang, "close");
    let launch_w = button_width(&launch_lbl, true, 96.0);
    let close_w = button_width(&close_lbl, false, 72.0);
    let launch_rect = Rect::new(614.0 - launch_w, 344.0, launch_w, 34.0);
    let close_rect = Rect::new(launch_rect.x - 8.0 - close_w, 344.0, close_w, 34.0);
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
            id: "btn-launch",
            rect: launch_rect,
            radius: 8.0,
            label: &launch_lbl,
            icon_key: Some(SetupIcon::Play.key()),
            tone: ButtonTone::Primary,
        },
        focused,
        show_focus,
    );
}
