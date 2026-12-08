use sc_i18n::Lang;
use scd_native_ui::dialog::theme::{
    FIELD_BG, FIELD_BORDER, GHOST_BORDER, GHOST_HOVER, TEXT_BODY, TEXT_BRIGHT, TEXT_MUTED,
    TEXT_SUBTLE, button_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, maybe_focus, push_button, push_checkbox_row, push_field_label,
    push_footer_with_width, svg_icon, text_mono, text_sans,
};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontWeight, Layer, LayerId,
    LayerKind, Paint, Rect, Scene, StateOverride, TextAlign,
};

use crate::i18n::{format_bytes, t, t_args};
use crate::icons::SetupIcon;

#[allow(clippy::too_many_arguments)]
pub fn draw_setup_welcome(
    scene: &mut Scene,
    lang: Lang,
    install_dir: &str,
    desktop_shortcut: bool,
    start_with_windows: bool,
    required_bytes: u64,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    scene.layers.push(text_sans(
        "welcome-h1",
        t(lang, "welcome_title"),
        Rect::new(250.0, 62.0, 364.0, 26.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans(
        "welcome-sub",
        t(lang, "welcome_sub"),
        Rect::new(250.0, 91.0, 364.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));
    push_field_label(
        scene,
        "loc-lbl",
        &t(lang, "install_location"),
        250.0,
        125.0,
        364.0,
    );

    let browse_label = t(lang, "browse");
    let browse_w = button_width(&browse_label, false, 72.0);
    let path_w = 364.0 - browse_w - 8.0;
    let path_rect = Rect::new(250.0, 146.0, path_w, 36.0);
    let mut path_box = Layer::new(
        "path-box",
        LayerKind::RoundedRect {
            rect: path_rect,
            radii: CornerRadii::uniform(8.0),
            fill: Paint::Solid(FIELD_BG.into()),
            border: Some(Border::solid(1.0, FIELD_BORDER)),
        },
    )
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        format!("{}: {install_dir}", t(lang, "a11y_path")),
    ));
    path_box.hover_style = Some(StateOverride {
        border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 52))),
        ..StateOverride::default()
    });
    scene.layers.push(path_box);
    scene.layers.push(svg_icon(
        "path-ic",
        Rect::new(261.0, 157.0, 14.0, 14.0),
        SetupIcon::Folder.key(),
        TEXT_SUBTLE,
    ));
    scene.layers.push(text_mono(
        "path-val",
        install_dir,
        Rect::new(283.0, 146.0, path_w - 42.0, 36.0),
        11.0,
        FontWeight::NORMAL,
        TEXT_BODY,
        TextAlign::Left,
    ));
    maybe_focus(scene, "path-box", path_rect, 8.0, focused, show_focus);

    let browse_rect = Rect::new(250.0 + path_w + 8.0, 146.0, browse_w, 36.0);
    let mut browse_btn = Layer::new(
        "btn-browse",
        LayerKind::RoundedRect {
            rect: browse_rect,
            radii: CornerRadii::uniform(8.0),
            fill: Paint::Solid(Color::rgba(255, 255, 255, 18).into()),
            border: Some(Border::solid(1.0, GHOST_BORDER)),
        },
    )
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        &browse_label,
    ));
    browse_btn.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(GHOST_HOVER.into())),
        ..StateOverride::default()
    });
    scene.layers.push(browse_btn);
    scene.layers.push(text_sans(
        "btn-browse-lbl",
        &browse_label,
        browse_rect,
        12.0,
        FontWeight::SEMIBOLD,
        TEXT_BODY,
        TextAlign::Center,
    ));
    maybe_focus(scene, "btn-browse", browse_rect, 8.0, focused, show_focus);

    push_checkbox_row(
        scene,
        "opt-desktop",
        Rect::new(250.0, 198.0, 364.0, 38.0),
        &t(lang, "desktop_shortcut"),
        None,
        None,
        SetupIcon::Check.key(),
        desktop_shortcut,
        focused,
        show_focus,
    );
    push_checkbox_row(
        scene,
        "opt-autostart",
        Rect::new(250.0, 244.0, 364.0, 38.0),
        &t(lang, "start_with_windows"),
        None,
        None,
        SetupIcon::Check.key(),
        start_with_windows,
        focused,
        show_focus,
    );

    let size_text = format_bytes(required_bytes.max(1024 * 1024));
    push_footer_with_width(
        scene,
        250.0,
        332.0,
        364.0,
        &t_args(lang, "space_required", &[("size", &size_text)]),
        168.0,
    );

    let install_lbl = t(lang, "install");
    let cancel_lbl = t(lang, "cancel");
    let install_w = button_width(&install_lbl, true, 96.0);
    let cancel_w = button_width(&cancel_lbl, false, 76.0);
    let install_rect = Rect::new(614.0 - install_w, 344.0, install_w, 34.0);
    let cancel_rect = Rect::new(install_rect.x - 8.0 - cancel_w, 344.0, cancel_w, 34.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-cancel",
            rect: cancel_rect,
            radius: 8.0,
            label: &cancel_lbl,
            icon_key: None,
            tone: ButtonTone::Ghost,
        },
        focused,
        show_focus,
    );
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-install",
            rect: install_rect,
            radius: 8.0,
            label: &install_lbl,
            icon_key: Some(SetupIcon::Download.key()),
            tone: ButtonTone::Primary,
        },
        focused,
        show_focus,
    );
}
