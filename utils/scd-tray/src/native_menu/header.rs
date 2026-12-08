use scd_native_ui::{
    PillButtonSpec, UiIcon, WidgetCtx, icon_layer, pill_button, t, t_args, text_layer,
};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Color, CornerRadii, FontWeight, ImageFit, Layer,
    LayerKind, LayerStyle, Paint, Rect, Shadow, StateOverride, TextAlign,
};

use crate::native_menu::actions::NativeMenuModel;
use crate::native_menu::layout::{MenuBuildOptions, TOP_PAD};

pub(crate) fn draw_header(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    width: f32,
    opts: &MenuBuildOptions<'_>,
) {
    let tokens = ctx.tokens;
    let app_name = t(model.lang, "tray.app_name");
    let (pill_label, pill_bg, pill_fg) = if model.logged_in
        && let Some(upd) = &model.update
    {
        (
            t_args(
                model.lang,
                "tray.update_version",
                &[("version", &upd.version)],
            ),
            Some(tokens.info),
            Some(Color::WHITE),
        )
    } else {
        (t(model.lang, "tray.open"), None, None)
    };

    let pill_w = (pill_label.chars().count() as f32 * 6.8 + 22.0).clamp(52.0, 118.0);
    let pill_rect = Rect::new(width - 14.0 - pill_w, TOP_PAD + 7.0, pill_w, 24.0);

    let brand_rect = Rect::new(10.0, TOP_PAD + 2.0, (pill_rect.x - 16.0).max(80.0), 34.0);
    let mut brand_hit = Layer::new(
        "hdr-brand",
        LayerKind::RoundedRect {
            rect: brand_rect,
            radii: CornerRadii::uniform(8.0),
            fill: Paint::None,
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, &app_name));
    brand_hit.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(tokens.row_hover.into())),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(brand_hit);

    let icon_rect = Rect::new(14.0, TOP_PAD + 4.0, 30.0, 30.0);
    let icon_radii = CornerRadii::uniform(tokens.radii.app_icon);
    let icon_style = LayerStyle {
        shadows: vec![Shadow::new(0.0, 3.0, 10.0, 0.0, tokens.icon_shadow)],
        ..LayerStyle::default()
    };
    if let Some(key) = opts.app_icon_key {
        if opts.app_icon_is_svg {
            ctx.scene.layers.push(
                Layer::new(
                    "hdr-icon",
                    LayerKind::Svg {
                        rect: icon_rect,
                        key: key.to_owned(),
                        tint: None,
                        fit: ImageFit::Contain,
                    },
                )
                .with_style(icon_style),
            );
        } else {
            ctx.scene.layers.push(
                Layer::new(
                    "hdr-icon",
                    LayerKind::Image {
                        rect: icon_rect,
                        key: key.to_owned(),
                        fit: ImageFit::Cover,
                        radii: icon_radii,
                    },
                )
                .with_style(icon_style),
            );
        }
    } else {
        ctx.scene.layers.push(
            Layer::new(
                "hdr-icon-bg",
                LayerKind::RoundedRect {
                    rect: icon_rect,
                    radii: icon_radii,
                    fill: Paint::Solid(tokens.accent.into()),
                    border: None,
                },
            )
            .with_style(icon_style),
        );
        ctx.scene.layers.push(icon_layer(
            "hdr-icon-fg",
            Rect::new(icon_rect.x + 7.0, icon_rect.y + 7.0, 16.0, 16.0),
            UiIcon::Music,
            tokens.accent_contrast,
        ));
    }

    let text_x = 54.0;
    let text_w = (pill_rect.x - text_x - 8.0).max(40.0);
    let name_size = if tokens.is_dark { 14.0 } else { 14.5 };
    ctx.scene.layers.push(text_layer(
        "hdr-name",
        &app_name,
        Rect::new(text_x, TOP_PAD + 3.0, text_w, 18.0),
        name_size,
        tokens.weights.semibold,
        tokens.text,
        TextAlign::Left,
        tokens,
    ));

    let sub_weight = if tokens.is_dark {
        FontWeight::NORMAL
    } else {
        FontWeight::SEMIBOLD
    };
    if model.offline {
        ctx.scene.layers.push(Layer::new(
            "hdr-offline-dot",
            LayerKind::Ellipse {
                rect: Rect::new(text_x, TOP_PAD + 25.0, 6.0, 6.0),
                fill: Paint::Solid(tokens.bad.into()),
                border: None,
            },
        ));
        let off = t(model.lang, "tray.offline");
        ctx.scene.layers.push(text_layer(
            "hdr-sub",
            off,
            Rect::new(text_x + 10.0, TOP_PAD + 20.0, text_w - 10.0, 15.0),
            11.5,
            sub_weight,
            tokens.muted,
            TextAlign::Left,
            tokens,
        ));
    } else if !model.app_version.is_empty() {
        let ver = format!("v{}", model.app_version);
        ctx.scene.layers.push(text_layer(
            "hdr-sub",
            ver,
            Rect::new(text_x, TOP_PAD + 20.0, text_w, 15.0),
            11.5,
            sub_weight,
            tokens.muted,
            TextAlign::Left,
            tokens,
        ));
    }

    ctx.maybe_focus_ring("hdr-brand", brand_rect, 8.0);
    pill_button(
        ctx,
        PillButtonSpec {
            id: "hdr-action",
            rect: pill_rect,
            label: &pill_label,
            a11y_name: &pill_label,
            bg: pill_bg,
            fg: pill_fg,
            border: if pill_bg.is_some() {
                None
            } else {
                tokens.pill_border
            },
            font_size: 11.5,
        },
    );
}
