use scd_native_ui::{
    MenuRowSpec, MetricRowSpec, ProgressTone, UiIcon, WidgetCtx, icon_layer, menu_row, metric_row,
    separator, t, t_args, text_layer,
};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Color, CornerRadii, GradientStop, Layer, LayerKind,
    LinearGradient, Paint, Point, Rect, StateOverride, TextAlign,
};

use crate::native_menu::actions::{MenuStar, NativeMenuModel};
use crate::native_menu::quality::draw_quality_row;

pub const SEP_HEIGHT: f32 = 13.0;
pub const METRIC_HEIGHT: f32 = 38.0;
pub const CHIP_HEIGHT: f32 = 28.0;
pub const STAR_FREE_HEIGHT: f32 = 32.0;
pub const QUALITY_HEIGHT: f32 = 33.0;
pub const ROW_HEIGHT: f32 = 29.0;

pub(crate) fn draw_star_and_quality(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    width: f32,
    mut y: f32,
) -> f32 {
    if !model.logged_in {
        return y;
    }
    separator(ctx, "sep-star", 14.0, y + 6.0, width - 28.0);
    y += SEP_HEIGHT;

    match &model.star {
        MenuStar::Active {
            subtitle,
            days_short,
            ratio,
            urgent,
        } => {
            let icon_tint = if *urgent {
                ctx.tokens.bad
            } else {
                ctx.tokens.star_icon
            };
            let val_tint = urgent.then_some(ctx.tokens.bad);
            metric_row(
                ctx,
                MetricRowSpec {
                    id: "star-open",
                    rect: Rect::new(6.0, y, width - 12.0, METRIC_HEIGHT),
                    icon: UiIcon::Star,
                    icon_tint: Some(icon_tint),
                    title: subtitle,
                    value: days_short.as_deref(),
                    value_tint: val_tint,
                    progress: Some(Some(*ratio)),
                    tone: if *urgent {
                        ProgressTone::Bad
                    } else {
                        ProgressTone::Star
                    },
                    clickable: true,
                    a11y_name: subtitle,
                    action: None,
                },
            );
            y += METRIC_HEIGHT + 2.0;
        }
        MenuStar::Expired => {
            let label = t(model.lang, "tray.star_expired");
            let pill = t(model.lang, "tray.star");
            draw_star_cta_row(ctx, width, y, &label, &pill, ctx.tokens.warn);
            y += STAR_FREE_HEIGHT + 2.0;
        }
        MenuStar::Free { trial_days } => {
            let label = t(model.lang, "tray.free_plan");
            let pill = match trial_days {
                Some(days) => {
                    let d = days.to_string();
                    t_args(model.lang, "tray.trial_days", &[("days", &d)])
                }
                None => t(model.lang, "tray.star"),
            };
            draw_star_cta_row(ctx, width, y, &label, &pill, ctx.tokens.muted);
            y += STAR_FREE_HEIGHT + 2.0;
        }
    }

    draw_quality_row(ctx, model, width, y);
    y + QUALITY_HEIGHT
}

pub(crate) fn draw_actions_section(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    width: f32,
    mut y: f32,
    hover_mini_demo: bool,
) -> f32 {
    separator(ctx, "sep-actions", 14.0, y + 6.0, width - 28.0);
    y += SEP_HEIGHT;

    if !model.disable_mini_player {
        let mini_lbl = t(model.lang, "tray.mini");
        menu_row(
            ctx,
            MenuRowSpec {
                id: "act-mini",
                rect: Rect::new(6.0, y, width - 12.0, ROW_HEIGHT),
                icon: Some(UiIcon::MiniPlayer),
                icon_tint: None,
                label: &mini_lbl,
                value: None,
                dot: model.mini_player_open.then_some(ctx.tokens.accent),
                checked: Some(model.mini_player_open),
                force_hover: hover_mini_demo,
                a11y_name: &mini_lbl,
            },
        );
        y += ROW_HEIGHT + 2.0;
    }
    let settings_lbl = t(model.lang, "tray.settings");
    menu_row(
        ctx,
        MenuRowSpec {
            id: "act-settings",
            rect: Rect::new(6.0, y, width - 12.0, ROW_HEIGHT),
            icon: Some(UiIcon::Settings),
            icon_tint: None,
            label: &settings_lbl,
            value: None,
            dot: None,
            checked: None,
            force_hover: false,
            a11y_name: &settings_lbl,
        },
    );
    y += ROW_HEIGHT + 2.0;

    separator(ctx, "sep-quit", 14.0, y + 6.0, width - 28.0);
    y += SEP_HEIGHT;

    let quit_lbl = t(model.lang, "tray.quit");
    menu_row(
        ctx,
        MenuRowSpec {
            id: "act-quit",
            rect: Rect::new(6.0, y, width - 12.0, ROW_HEIGHT),
            icon: Some(UiIcon::Quit),
            icon_tint: None,
            label: &quit_lbl,
            value: None,
            dot: None,
            checked: None,
            force_hover: false,
            a11y_name: &quit_lbl,
        },
    );
    y + ROW_HEIGHT + 8.0
}

fn draw_star_cta_row(
    ctx: &mut WidgetCtx<'_>,
    width: f32,
    y: f32,
    label: &str,
    pill_label: &str,
    icon_tint: Color,
) {
    let tokens = ctx.tokens;
    let row = Rect::new(6.0, y, width - 12.0, STAR_FREE_HEIGHT);
    let pill_w = (pill_label.chars().count() as f32 * 6.8 + 20.0).clamp(54.0, 108.0);
    let pill_rect = Rect::new(
        row.x + row.width - 8.0 - pill_w,
        row.y + (row.height - 22.0) * 0.5,
        pill_w,
        22.0,
    );

    ctx.scene.layers.push(icon_layer(
        "star-ic",
        Rect::new(row.x + 8.0, row.y + (row.height - 13.0) * 0.5, 13.0, 13.0),
        UiIcon::Star,
        icon_tint,
    ));
    let lbl_x = row.x + 28.0;
    let lbl_w = (pill_rect.x - lbl_x - 8.0).max(40.0);
    ctx.scene.layers.push(text_layer(
        "star-lbl",
        label,
        Rect::new(lbl_x, row.y, lbl_w, row.height),
        12.5,
        tokens.weights.medium,
        tokens.text,
        TextAlign::Left,
        tokens,
    ));

    let mut btn = Layer::new(
        "star-open",
        LayerKind::RoundedRect {
            rect: pill_rect,
            radii: CornerRadii::uniform(11.0),
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.5),
                end: Point::new(1.0, 0.5),
                stops: vec![
                    GradientStop::new(0.0, tokens.star_from),
                    GradientStop::new(1.0, tokens.star_to),
                ],
            }),
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        pill_label,
    ));
    btn.hover_style = Some(StateOverride {
        scale: Some(1.03),
        ..StateOverride::default()
    });
    btn.pressed_style = Some(StateOverride {
        scale: Some(0.96),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(btn);
    ctx.scene.layers.push(text_layer(
        "star-open-txt",
        pill_label,
        pill_rect,
        11.0,
        tokens.weights.bold,
        Color::WHITE,
        TextAlign::Center,
        tokens,
    ));
    ctx.maybe_focus_ring("star-open", pill_rect, 11.0);
}
