use scd_native_ui::{
    ChipAction, ChipRowSpec, MetricAction, MetricRowSpec, UiIcon, WidgetCtx, chip_row,
    format_countdown, metric_row, separator, t,
};
use scd_paint::Rect;

use crate::native_menu::actions::{MenuActivityItem, MenuActivityKind, NativeMenuModel};
use crate::native_menu::sections::{CHIP_HEIGHT, METRIC_HEIGHT, SEP_HEIGHT};

pub(crate) fn draw_activity_section(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    width: f32,
    mut y: f32,
) -> f32 {
    if !model.has_activity_section() {
        return y;
    }
    separator(ctx, "sep-act", 14.0, y + 6.0, width - 28.0);
    y += SEP_HEIGHT;

    let cancel_lbl = t(model.lang, "tray.cancel");
    let retry_lbl = t(model.lang, "tray.retry");
    for (idx, item) in model.activities.iter().enumerate() {
        let id = format!("act-{idx}");
        let cancel_id = format!("act-cancel-{idx}");
        let retry_id = format!("act-retry-{idx}");
        let action = if item.can_retry {
            Some(MetricAction::Retry {
                id: &retry_id,
                label: &retry_lbl,
                a11y_name: &retry_lbl,
            })
        } else if item.can_cancel {
            Some(MetricAction::Close {
                id: &cancel_id,
                a11y_name: &cancel_lbl,
            })
        } else {
            None
        };
        let progress = Some(if item.indeterminate { None } else { item.ratio });
        let icon_tint = item.error.then_some(ctx.tokens.bad);
        metric_row(
            ctx,
            MetricRowSpec {
                id: &id,
                rect: Rect::new(6.0, y, width - 12.0, METRIC_HEIGHT),
                icon: activity_icon(item),
                icon_tint,
                title: &item.title,
                value: if item.can_retry {
                    None
                } else {
                    item.value_text.as_deref()
                },
                value_tint: None,
                progress,
                tone: item.tone,
                clickable: item.clickable,
                a11y_name: &item.title,
                action,
            },
        );
        y += METRIC_HEIGHT + 2.0;
    }

    if let Some(room) = &model.room {
        let leave_lbl = t(model.lang, "tray.leave");
        let online = room.online_count.to_string();
        chip_row(
            ctx,
            ChipRowSpec {
                id: "act-room",
                rect: Rect::new(6.0, y, width - 12.0, CHIP_HEIGHT),
                icon: UiIcon::Room,
                icon_tint: Some(ctx.tokens.muted),
                live_dot: Some(ctx.tokens.ok),
                label: &room.title,
                value: Some(&online),
                clickable: true,
                a11y_name: &room.title,
                action: Some(ChipAction::Close {
                    id: "act-room-leave",
                    a11y_name: &leave_lbl,
                }),
            },
        );
        y += CHIP_HEIGHT + 2.0;
    }

    if let Some(sleep) = &model.sleep {
        let title = t(model.lang, "tray.activity_sleep");
        let val = if sleep.end_of_track {
            t(model.lang, "tray.sleep_end_of_track")
        } else {
            format_countdown(sleep.remaining_secs)
        };
        chip_row(
            ctx,
            ChipRowSpec {
                id: "act-sleep",
                rect: Rect::new(6.0, y, width - 12.0, CHIP_HEIGHT),
                icon: UiIcon::Moon,
                icon_tint: None,
                live_dot: None,
                label: &title,
                value: Some(&val),
                clickable: false,
                a11y_name: &title,
                action: Some(ChipAction::Close {
                    id: "act-sleep-cancel",
                    a11y_name: &cancel_lbl,
                }),
            },
        );
        y += CHIP_HEIGHT + 2.0;
    }

    y
}

fn activity_icon(item: &MenuActivityItem) -> UiIcon {
    if item.error {
        return UiIcon::Alert;
    }
    match item.kind {
        MenuActivityKind::Upload => UiIcon::Upload,
        MenuActivityKind::Bulk | MenuActivityKind::Import | MenuActivityKind::Update => {
            UiIcon::Download
        }
        MenuActivityKind::Export => UiIcon::Export,
        MenuActivityKind::Scan => UiIcon::Search,
        MenuActivityKind::Sync | MenuActivityKind::AutoSync => UiIcon::Sync,
    }
}
