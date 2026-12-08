use scd_native_ui::dialog::theme::{ACCENT_HI, SHELL_SHEEN, TEXT_BRIGHT, TEXT_MUTED, TEXT_SUBTLE};
use scd_native_ui::dialog::{
    push_progress_bar, push_window_base, push_window_rim, text_mono, text_sans,
};
use scd_paint::{
    ClipShape, Color, CornerRadii, FontWeight, GradientStop, ImageFit, Layer, LayerKind,
    LayerStyle, Paint, Point, RadialGradient, Rect, Scene, Shadow, TextAlign,
};

use crate::i18n::{format_mb_progress, t};
use crate::icons::APP_ICON_KEY;
use crate::ui::{PASSIVE_HEIGHT, PASSIVE_WIDTH, SHELL_RADIUS, SetupModel, SetupScreen};

pub fn build_passive_scene(model: &SetupModel, scale: f32) -> Scene {
    let mut scene = Scene::new(PASSIVE_WIDTH, PASSIVE_HEIGHT, scale);
    push_window_base(&mut scene, PASSIVE_WIDTH, PASSIVE_HEIGHT, SHELL_RADIUS);

    let mut glow_group = Layer::new(
        "passive-glow-clip",
        LayerKind::Group {
            bounds: Some(Rect::new(0.0, 0.0, PASSIVE_WIDTH, PASSIVE_HEIGHT)),
            children: vec![Layer::new(
                "passive-glow",
                LayerKind::Ellipse {
                    rect: Rect::new(-40.0, -50.0, 220.0, 170.0),
                    fill: Paint::RadialGradient(RadialGradient {
                        center: Point::new(0.5, 0.5),
                        radius: 0.5,
                        focal: None,
                        stops: vec![
                            GradientStop::new(0.0, Color::rgba(255, 85, 0, 74)),
                            GradientStop::new(1.0, Color::TRANSPARENT),
                        ],
                    }),
                    border: None,
                },
            )],
        },
    );
    glow_group.style.clip = Some(ClipShape::RoundedRect {
        rect: Rect::new(0.0, 0.0, PASSIVE_WIDTH, PASSIVE_HEIGHT),
        radii: CornerRadii::uniform(SHELL_RADIUS),
    });
    scene.layers.push(glow_group);

    let (stage, pct, file_text, bytes_text, is_update) = match &model.screen {
        SetupScreen::Progress {
            stage_label,
            percent,
            current_file,
            done_bytes,
            total_bytes,
            is_update,
            ..
        } => (
            stage_label.as_str(),
            *percent,
            current_file.as_str(),
            if *total_bytes > 0 {
                format_mb_progress(*done_bytes, *total_bytes)
            } else {
                String::new()
            },
            *is_update,
        ),
        _ => ("", 0, "", String::new(), true),
    };

    scene.layers.push(
        Layer::new(
            "passive-icon",
            LayerKind::Image {
                rect: Rect::new(20.0, 20.0, 38.0, 38.0),
                key: APP_ICON_KEY.to_owned(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(10.0),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(
                0.0,
                6.0,
                16.0,
                -3.0,
                Color::rgba(255, 85, 0, 96),
            )],
            ..LayerStyle::default()
        }),
    );

    let heading = if is_update {
        t(model.lang, "updating_title")
    } else {
        t(model.lang, "installing_title")
    };
    scene.layers.push(text_sans(
        "passive-title",
        &heading,
        Rect::new(70.0, 19.0, 290.0, 20.0),
        15.0,
        FontWeight::SEMIBOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans(
        "passive-stage",
        stage,
        Rect::new(70.0, 40.0, 290.0, 17.0),
        12.0,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));
    scene.layers.push(text_mono(
        "passive-pct",
        format!("{pct}%"),
        Rect::new(360.0, 24.0, 60.0, 22.0),
        15.0,
        FontWeight::BOLD,
        ACCENT_HI,
        TextAlign::Right,
    ));

    push_progress_bar(
        &mut scene,
        "passive-prog",
        Rect::new(20.0, 82.0, PASSIVE_WIDTH - 40.0, 6.0),
        "passive-prog",
        pct,
        false,
    );

    scene.layers.push(text_mono(
        "passive-file",
        file_text,
        Rect::new(20.0, 102.0, 250.0, 16.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_SUBTLE,
        TextAlign::Left,
    ));
    scene.layers.push(text_mono(
        "passive-bytes",
        &bytes_text,
        Rect::new(274.0, 102.0, 146.0, 16.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_SUBTLE,
        TextAlign::Right,
    ));

    push_window_rim(
        &mut scene,
        PASSIVE_WIDTH,
        PASSIVE_HEIGHT,
        SHELL_RADIUS,
        14.0,
        SHELL_SHEEN,
    );
    scene
}
