use scd_native_ui::{
    SegmentItem, UiIcon, WidgetCtx, icon_layer, segmented_control, segmented_total_width, t,
    text_layer,
};
use scd_paint::{Rect, TextAlign};

use crate::menu::MenuQuality;
use crate::native_menu::actions::NativeMenuModel;
use crate::native_menu::sections::QUALITY_HEIGHT;

pub(crate) fn draw_quality_row(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    width: f32,
    y: f32,
) {
    let tokens = ctx.tokens;
    let quality_lbl = t(model.lang, "tray.quality");
    let auto_lbl = t(model.lang, "tray.quality_auto");
    let active = if model.quality == MenuQuality::Uq && !model.uq_allowed {
        MenuQuality::Hq
    } else {
        model.quality
    };
    let auto_w = (auto_lbl.chars().count() as f32 * 6.4 + 14.0).clamp(38.0, 62.0);
    let mut items = vec![
        SegmentItem {
            id: "q-auto",
            label: &auto_lbl,
            width: auto_w,
            active: active == MenuQuality::Auto,
            disabled: false,
            a11y_name: &auto_lbl,
        },
        SegmentItem {
            id: "q-sq",
            label: "SQ",
            width: 30.0,
            active: active == MenuQuality::Sq,
            disabled: false,
            a11y_name: "SQ",
        },
        SegmentItem {
            id: "q-hq",
            label: "HQ",
            width: 30.0,
            active: active == MenuQuality::Hq,
            disabled: false,
            a11y_name: "HQ",
        },
    ];
    if model.uq_allowed {
        items.push(SegmentItem {
            id: "q-uq",
            label: "UQ",
            width: 30.0,
            active: active == MenuQuality::Uq,
            disabled: false,
            a11y_name: "UQ",
        });
    }
    let seg_w = segmented_total_width(&items);
    let seg_x = width - 14.0 - seg_w;
    let seg_y = y + (QUALITY_HEIGHT - 23.0) * 0.5;

    ctx.scene.layers.push(icon_layer(
        "q-ic",
        Rect::new(14.5, y + (QUALITY_HEIGHT - 14.0) * 0.5, 14.0, 14.0),
        UiIcon::Quality,
        tokens.muted,
    ));
    let lbl_x = 36.0;
    let lbl_w = (seg_x - lbl_x - 6.0).max(36.0);
    ctx.scene.layers.push(text_layer(
        "q-lbl",
        &quality_lbl,
        Rect::new(lbl_x, y, lbl_w, QUALITY_HEIGHT),
        12.5,
        tokens.weights.medium,
        tokens.text,
        TextAlign::Left,
        tokens,
    ));
    segmented_control(ctx, "q-seg", seg_x, seg_y, 23.0, &items);
}
