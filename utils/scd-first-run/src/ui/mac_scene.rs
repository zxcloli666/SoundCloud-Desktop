use sc_i18n::Lang;
use scd_native_ui::FocusGroup;
use scd_native_ui::dialog::theme::{
    ACCENT_HI, MODAL_SHEEN, MODAL_SHELL_BOT, MODAL_SHELL_TOP, PILL_BG_SOFT, PILL_BORDER_SOFT,
    TEXT_BRIGHT, TEXT_MUTED_SOFT, TEXT_SUBTLE_SOFT, VISUAL_BG, VISUAL_BORDER,
};
use scd_native_ui::dialog::{
    push_inline_checkbox, push_shell_backdrop, push_window_rim, text_line,
};
use scd_paint::{
    Border, Color, CornerRadii, FontFamily, FontWeight, ImageFit, Layer, LayerId, LayerKind,
    LayerStyle, Paint, Rect, Scene, Shadow, TextAlign,
};

use crate::i18n::t;
use crate::icons::{APP_ICON_KEY, FirstRunIcon, MAC_FOLDER_KEY};
use crate::ui::mac_states::{draw_mac_error, draw_mac_moving, push_mac_action_pair};
use crate::ui::{DLG_RADIUS, MAC_DLG_HEIGHT, MAC_DLG_WIDTH, MoveDialogModel, MoveDialogScreen};

pub fn build_mac_move_scene(
    model: &MoveDialogModel,
    scale: f32,
    focused: Option<&LayerId>,
    show_focus: bool,
) -> (Scene, Vec<FocusGroup>) {
    let mut scene = Scene::new(MAC_DLG_WIDTH, MAC_DLG_HEIGHT, scale);
    let lang = model.lang;

    push_shell_backdrop(
        &mut scene,
        MAC_DLG_WIDTH,
        MAC_DLG_HEIGHT,
        DLG_RADIUS,
        MODAL_SHELL_TOP,
        MODAL_SHELL_BOT,
        Rect::new(42.0, -56.0, 300.0, 172.0),
    );
    push_move_visual(&mut scene);

    let mut groups = Vec::new();
    match &model.screen {
        MoveDialogScreen::Prompt {
            origin_label,
            needs_admin,
            dont_ask_again,
        } => {
            draw_prompt(
                &mut scene,
                lang,
                origin_label,
                *needs_admin,
                *dont_ask_again,
                focused,
                show_focus,
            );
            groups.push(FocusGroup::Single(LayerId::from("opt-dont-ask")));
            groups.push(FocusGroup::Row(vec![
                LayerId::from("btn-not-now"),
                LayerId::from("btn-move"),
            ]));
        }
        MoveDialogScreen::Moving {
            stage_label,
            percent,
        } => {
            draw_mac_moving(&mut scene, lang, stage_label, *percent);
        }
        MoveDialogScreen::Error {
            detail,
            dont_ask_again,
        } => {
            draw_mac_error(
                &mut scene,
                lang,
                detail,
                *dont_ask_again,
                focused,
                show_focus,
            );
            groups.push(FocusGroup::Single(LayerId::from("opt-dont-ask")));
            groups.push(FocusGroup::Row(vec![
                LayerId::from("btn-not-now"),
                LayerId::from("btn-retry"),
            ]));
        }
    }

    push_window_rim(
        &mut scene,
        MAC_DLG_WIDTH,
        MAC_DLG_HEIGHT,
        DLG_RADIUS,
        18.0,
        MODAL_SHEEN,
    );
    (scene, groups)
}

fn push_move_visual(scene: &mut Scene) {
    scene.layers.push(Layer::new(
        "mv-card",
        LayerKind::RoundedRect {
            rect: Rect::new(22.0, 20.0, 340.0, 82.0),
            radii: CornerRadii::uniform(12.0),
            fill: Paint::Solid(VISUAL_BG.into()),
            border: Some(Border::solid(1.0, VISUAL_BORDER)),
        },
    ));
    let app_style = LayerStyle {
        shadows: vec![Shadow::new(
            0.0,
            8.0,
            18.0,
            -4.0,
            Color::rgba(255, 85, 0, 108),
        )],
        ..LayerStyle::default()
    };
    scene.layers.push(
        Layer::new(
            "mv-app-icon",
            LayerKind::Image {
                rect: Rect::new(98.0, 35.0, 52.0, 52.0),
                key: APP_ICON_KEY.to_owned(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(12.0),
            },
        )
        .with_style(app_style),
    );
    scene.layers.push(Layer::new(
        "mv-arrow-pill",
        LayerKind::RoundedRect {
            rect: Rect::new(170.0, 48.0, 44.0, 26.0),
            radii: CornerRadii::uniform(13.0),
            fill: Paint::Solid(Color::rgba(255, 85, 0, 41).into()),
            border: Some(Border::solid(1.0, Color::rgba(255, 85, 0, 87))),
        },
    ));
    scene.layers.push(Layer::new(
        "mv-arrow-ic",
        LayerKind::Svg {
            rect: Rect::new(184.0, 53.0, 16.0, 16.0),
            key: FirstRunIcon::ArrowRight.key().to_owned(),
            tint: Some(ACCENT_HI.into()),
            fit: ImageFit::Contain,
        },
    ));
    let folder_style = LayerStyle {
        shadows: vec![Shadow::new(0.0, 8.0, 14.0, 0.0, Color::rgba(0, 0, 0, 115))],
        ..LayerStyle::default()
    };
    scene.layers.push(
        Layer::new(
            "mv-folder",
            LayerKind::Svg {
                rect: Rect::new(234.0, 33.0, 56.0, 56.0),
                key: MAC_FOLDER_KEY.to_owned(),
                tint: None,
                fit: ImageFit::Contain,
            },
        )
        .with_style(folder_style),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_prompt(
    scene: &mut Scene,
    lang: Lang,
    origin_label: &str,
    needs_admin: bool,
    dont_ask_again: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    scene.layers.push(text_line(
        "dlg-title",
        t(lang, "mac_move_title"),
        Rect::new(22.0, 114.0, 340.0, 22.0),
        16.5,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        FontFamily::SansSerif,
        TextAlign::Center,
    ));
    scene.layers.push(text_line(
        "dlg-sub",
        if needs_admin {
            t(lang, "mac_admin_note")
        } else {
            t(lang, "mac_move_sub")
        },
        Rect::new(22.0, 140.0, 340.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED_SOFT,
        FontFamily::SansSerif,
        TextAlign::Center,
    ));

    let pill_w = (origin_label.chars().count() as f32 * 6.5 + 22.0).clamp(96.0, 310.0);
    let pill_rect = Rect::new((MAC_DLG_WIDTH - pill_w) * 0.5, 166.0, pill_w, 22.0);
    scene.layers.push(Layer::new(
        "dlg-origin-pill",
        LayerKind::RoundedRect {
            rect: pill_rect,
            radii: CornerRadii::uniform(6.0),
            fill: Paint::Solid(PILL_BG_SOFT.into()),
            border: Some(Border::solid(1.0, PILL_BORDER_SOFT)),
        },
    ));
    scene.layers.push(text_line(
        "dlg-origin-txt",
        origin_label,
        pill_rect,
        10.5,
        FontWeight::NORMAL,
        TEXT_SUBTLE_SOFT,
        FontFamily::Monospace,
        TextAlign::Center,
    ));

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
        "btn-move",
        &t(lang, "mac_move_btn"),
        focused,
        show_focus,
    );
}
