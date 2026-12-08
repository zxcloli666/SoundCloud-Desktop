use sc_i18n::Lang;
use scd_native_ui::FocusGroup;
use scd_native_ui::dialog::theme::{
    BAD, DIVIDER, LNX_SHELL_BOT, LNX_SHELL_TOP, MODAL_SHEEN, PILL_BG_SOFT, TEXT_BRIGHT,
    TEXT_MID_SOFT, TEXT_MUTED_SOFT, TEXT_SUBTLE_SOFT, VISUAL_BG, VISUAL_BORDER,
    estimate_sans_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_close_button, push_quiet_button,
    push_shell_backdrop, push_window_rim, text_line,
};
use scd_paint::{
    Border, Color, CornerRadii, FontFamily, FontWeight, ImageFit, Layer, LayerId, LayerKind,
    LayerStyle, Paint, Rect, Scene, Shadow, TextAlign,
};

use crate::i18n::t;
use crate::icons::{APP_ICON_KEY, FirstRunIcon};
use crate::ui::{
    APPIMAGE_DLG_HEIGHT, APPIMAGE_DLG_WIDTH, APPIMAGE_RADIUS, AppImageDialogModel,
    AppImageDialogScreen,
};

pub fn build_appimage_scene(
    model: &AppImageDialogModel,
    scale: f32,
    focused: Option<&LayerId>,
    show_focus: bool,
) -> (Scene, Vec<FocusGroup>) {
    let mut scene = Scene::new(APPIMAGE_DLG_WIDTH, APPIMAGE_DLG_HEIGHT, scale);
    let lang = model.lang;

    push_shell_backdrop(
        &mut scene,
        APPIMAGE_DLG_WIDTH,
        APPIMAGE_DLG_HEIGHT,
        APPIMAGE_RADIUS,
        LNX_SHELL_TOP,
        LNX_SHELL_BOT,
        Rect::new(-32.0, -48.0, 224.0, 160.0),
    );
    push_header(&mut scene, lang, &model.screen, focused, show_focus);
    push_path_card(&mut scene, lang, &model.display_desktop_path, &model.screen);
    push_footer(&mut scene, lang, focused, show_focus);
    push_window_rim(
        &mut scene,
        APPIMAGE_DLG_WIDTH,
        APPIMAGE_DLG_HEIGHT,
        APPIMAGE_RADIUS,
        18.0,
        MODAL_SHEEN,
    );

    let groups = vec![
        FocusGroup::Row(vec![
            LayerId::from("btn-dont-ask"),
            LayerId::from("btn-not-now"),
            LayerId::from("btn-add"),
        ]),
        FocusGroup::Single(LayerId::from("btn-close-x")),
    ];
    (scene, groups)
}

fn push_header(
    scene: &mut Scene,
    lang: Lang,
    screen: &AppImageDialogScreen,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let icon_style = LayerStyle {
        shadows: vec![Shadow::new(
            0.0,
            8.0,
            20.0,
            -4.0,
            Color::rgba(255, 85, 0, 94),
        )],
        ..LayerStyle::default()
    };
    scene.layers.push(
        Layer::new(
            "lnx-icon",
            LayerKind::Image {
                rect: Rect::new(20.0, 18.0, 48.0, 48.0),
                key: APP_ICON_KEY.to_owned(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(12.0),
            },
        )
        .with_style(icon_style),
    );
    scene.layers.push(Layer::new(
        "lnx-badge",
        LayerKind::RoundedRect {
            rect: Rect::new(52.0, 50.0, 20.0, 20.0),
            radii: CornerRadii::uniform(6.0),
            fill: Paint::Solid(Color::rgb(35, 37, 45).into()),
            border: Some(Border::solid(1.5, Color::rgb(19, 20, 25))),
        },
    ));
    scene.layers.push(Layer::new(
        "lnx-badge-ic",
        LayerKind::Svg {
            rect: Rect::new(56.5, 54.5, 11.0, 11.0),
            key: FirstRunIcon::AppGrid.key().to_owned(),
            tint: Some(Color::rgba(255, 255, 255, 220).into()),
            fit: ImageFit::Contain,
        },
    ));

    let (title, title_color, sub) = match screen {
        AppImageDialogScreen::Prompt => (
            t(lang, "appimage_title"),
            TEXT_BRIGHT,
            t(lang, "appimage_sub"),
        ),
        AppImageDialogScreen::Error { detail } => {
            (t(lang, "appimage_error_title"), BAD, detail.clone())
        }
    };
    scene.layers.push(text_line(
        "lnx-title",
        title,
        Rect::new(82.0, 20.0, 342.0, 21.0),
        16.0,
        FontWeight::BOLD,
        title_color,
        FontFamily::SansSerif,
        TextAlign::Left,
    ));
    scene.layers.push(text_line(
        "lnx-sub",
        sub,
        Rect::new(82.0, 44.0, 342.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED_SOFT,
        FontFamily::SansSerif,
        TextAlign::Left,
    ));
    push_close_button(
        scene,
        "btn-close-x",
        Rect::new(432.0, 14.0, 24.0, 24.0),
        FirstRunIcon::Close.key(),
        &t(lang, "appimage_close_a11y"),
        focused,
        show_focus,
    );
}

fn push_path_card(
    scene: &mut Scene,
    lang: Lang,
    display_path: &str,
    screen: &AppImageDialogScreen,
) {
    let border_c = match screen {
        AppImageDialogScreen::Prompt => VISUAL_BORDER,
        AppImageDialogScreen::Error { .. } => Color::rgba(255, 92, 92, 82),
    };
    let card = Rect::new(20.0, 96.0, 432.0, 38.0);
    scene.layers.push(Layer::new(
        "lnx-meta-card",
        LayerKind::RoundedRect {
            rect: card,
            radii: CornerRadii::uniform(9.0),
            fill: Paint::Solid(VISUAL_BG.into()),
            border: Some(Border::solid(1.0, border_c)),
        },
    ));
    scene.layers.push(Layer::new(
        "lnx-path-ic",
        LayerKind::Svg {
            rect: Rect::new(31.0, 108.5, 13.0, 13.0),
            key: FirstRunIcon::Folder.key().to_owned(),
            tint: Some(Color::rgba(255, 255, 255, 114).into()),
            fit: ImageFit::Contain,
        },
    ));

    let pill_lbl = t(lang, "appimage_pill");
    let pill_w = (pill_lbl.chars().count() as f32 * 6.0 + 14.0).clamp(54.0, 86.0);
    let pill_rect = Rect::new(card.right() - 11.0 - pill_w, 106.0, pill_w, 18.0);
    scene.layers.push(Layer::new(
        "lnx-pill",
        LayerKind::RoundedRect {
            rect: pill_rect,
            radii: CornerRadii::uniform(5.0),
            fill: Paint::Solid(PILL_BG_SOFT.into()),
            border: None,
        },
    ));
    scene.layers.push(text_line(
        "lnx-pill-txt",
        &pill_lbl,
        pill_rect,
        9.5,
        FontWeight::SEMIBOLD,
        TEXT_SUBTLE_SOFT,
        FontFamily::Monospace,
        TextAlign::Center,
    ));

    scene.layers.push(text_line(
        "lnx-path-txt",
        display_path,
        Rect::new(51.0, 96.0, (pill_rect.x - 56.0).max(120.0), 38.0),
        9.7,
        FontWeight::NORMAL,
        TEXT_MID_SOFT,
        FontFamily::Monospace,
        TextAlign::Left,
    ));
}

fn push_footer(scene: &mut Scene, lang: Lang, focused: Option<&LayerId>, show_focus: bool) {
    scene.layers.push(Layer::new(
        "lnx-foot-sep",
        LayerKind::Rect {
            rect: Rect::new(20.0, 162.0, 432.0, 1.0),
            fill: Paint::Solid(DIVIDER.into()),
            border: None,
        },
    ));

    let quiet_lbl = t(lang, "appimage_dont_ask");
    let quiet_w = (estimate_sans_width(&quiet_lbl, 12.0) + 18.0).clamp(100.0, 184.0);
    push_quiet_button(
        scene,
        "btn-dont-ask",
        Rect::new(12.0, 175.0, quiet_w, 32.0),
        &quiet_lbl,
        focused,
        show_focus,
    );

    let add_lbl = t(lang, "appimage_add_btn");
    let not_now_lbl = t(lang, "appimage_not_now");
    let add_w = (estimate_sans_width(&add_lbl, 12.5) + 46.0).clamp(76.0, 134.0);
    let not_now_w = (estimate_sans_width(&not_now_lbl, 12.5) + 30.0).clamp(76.0, 126.0);
    let add_rect = Rect::new(452.0 - add_w, 175.0, add_w, 32.0);
    let not_now_rect = Rect::new(add_rect.x - 8.0 - not_now_w, 175.0, not_now_w, 32.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-not-now",
            rect: not_now_rect,
            radius: 8.0,
            label: &not_now_lbl,
            icon_key: None,
            tone: ButtonTone::GhostSoft,
        },
        focused,
        show_focus,
    );
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-add",
            rect: add_rect,
            radius: 8.0,
            label: &add_lbl,
            icon_key: Some(FirstRunIcon::Check.key()),
            tone: ButtonTone::PrimarySoft,
        },
        focused,
        show_focus,
    );
}
