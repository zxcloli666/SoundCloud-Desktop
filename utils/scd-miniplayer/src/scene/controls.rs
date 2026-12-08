use scd_native_ui::{UiIcon, WidgetCtx};
use scd_paint::{Layer, LayerKind, Paint, Palette, Rect};

use crate::i18n::text;
use crate::model::{MiniPlayerModel, RepeatMode};
use crate::scene::colors::DeckColors;
use crate::scene::controls_compact::{draw_compact_controls, draw_reactions};
use crate::scene::play_btn::{HeroPlaySpec, push_hero_play_button};
use crate::scene::style::{KeyBtnSpec, push_key_button};
use crate::scene::up_next::draw_up_next;
use crate::scene::volume::draw_full_volume;
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId};

pub(crate) struct ControlsOutput {
    pub volume_bay: Option<Rect>,
    pub volume_meter: Option<Rect>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_controls(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    upnext_cover_key: Option<&str>,
    upnext_cover_is_svg: bool,
    volume_hovered: bool,
) -> ControlsOutput {
    match layout.variant {
        LayoutVariant::Normal | LayoutVariant::GameFull => draw_full_controls(
            ctx,
            layout,
            model,
            dc,
            pal,
            upnext_cover_key,
            upnext_cover_is_svg,
            volume_hovered,
        ),
        LayoutVariant::GameCompact => draw_compact_controls(ctx, layout, model, dc, pal),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_full_controls(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    upnext_cover_key: Option<&str>,
    upnext_cover_is_svg: bool,
    volume_hovered: bool,
) -> ControlsOutput {
    let has_track = model.logged_in && model.track.is_some();
    let playing = model.track.as_ref().is_some_and(|t| t.playing);
    let loading = model.track.as_ref().is_some_and(|t| t.loading);
    let disabled = !has_track || model.click_through;
    let light_perf = model.perf_mode == scd_settings::PerfMode::Light;
    let opacity = if model.click_through { 0.60 } else { 1.0 };

    if let Some(slot) = layout.slot(SlotId::Shuffle) {
        let lbl = text(model.lang, "shuffle");
        push_key_button(
            ctx,
            dc,
            pal,
            light_perf,
            KeyBtnSpec {
                id: SlotId::Shuffle,
                rect: slot.rect,
                radius: 7.0,
                icon: UiIcon::Shuffle,
                icon_size: 13.0,
                a11y_name: &lbl,
                active: model.shuffle,
                danger: false,
                led: true,
                disabled,
                opacity,
                style_override: &slot.style,
            },
        );
    }

    if let Some(slot) = layout.slot(SlotId::Prev) {
        let lbl = text(model.lang, "prev");
        push_key_button(
            ctx,
            dc,
            pal,
            light_perf,
            KeyBtnSpec {
                id: SlotId::Prev,
                rect: slot.rect,
                radius: 8.0,
                icon: UiIcon::Prev,
                icon_size: 14.0,
                a11y_name: &lbl,
                active: false,
                danger: false,
                led: false,
                disabled,
                opacity,
                style_override: &slot.style,
            },
        );
    }

    if let Some(slot) = layout.slot(SlotId::Play) {
        let lbl = text(model.lang, if playing { "pause" } else { "play" });
        push_hero_play_button(
            ctx,
            pal,
            HeroPlaySpec {
                rect: slot.rect,
                radius: 10.0,
                playing,
                loading,
                disabled,
                dimmed_ct: model.click_through,
                compact: false,
                light_perf,
                a11y_name: &lbl,
                style_override: &slot.style,
            },
        );
    }

    if let Some(slot) = layout.slot(SlotId::Next) {
        let lbl = text(model.lang, "next");
        push_key_button(
            ctx,
            dc,
            pal,
            light_perf,
            KeyBtnSpec {
                id: SlotId::Next,
                rect: slot.rect,
                radius: 8.0,
                icon: UiIcon::Next,
                icon_size: 14.0,
                a11y_name: &lbl,
                active: false,
                danger: false,
                led: false,
                disabled,
                opacity,
                style_override: &slot.style,
            },
        );
    }

    if let Some(slot) = layout.slot(SlotId::Repeat) {
        let active = model.repeat != RepeatMode::Off;
        let icon = if model.repeat == RepeatMode::One {
            UiIcon::RepeatOne
        } else {
            UiIcon::Repeat
        };
        let lbl = text(
            model.lang,
            if model.repeat == RepeatMode::One {
                "repeat_one"
            } else {
                "repeat"
            },
        );
        push_key_button(
            ctx,
            dc,
            pal,
            light_perf,
            KeyBtnSpec {
                id: SlotId::Repeat,
                rect: slot.rect,
                radius: 7.0,
                icon,
                icon_size: 13.0,
                a11y_name: &lbl,
                active,
                danger: false,
                led: true,
                disabled,
                opacity,
                style_override: &slot.style,
            },
        );
    }

    if layout.chrome.show_divider {
        let cx = layout.chrome.chassis_rect.x;
        let cy = layout.chrome.chassis_rect.y;
        ctx.scene.layers.push(Layer::new(
            "decor-rail-div",
            LayerKind::Rect {
                rect: Rect::new(cx + 200.0, cy + 166.0, 1.0, 22.0),
                fill: Paint::Solid(dc.divider.with_alpha(opacity).into()),
                border: None,
            },
        ));
    }

    let (volume_bay, volume_meter) =
        draw_full_volume(ctx, layout, model, dc, pal, volume_hovered, opacity);
    draw_up_next(
        ctx,
        layout,
        model,
        dc,
        pal,
        upnext_cover_key,
        upnext_cover_is_svg,
        opacity,
    );
    draw_reactions(ctx, layout, model, dc, pal, opacity);

    ControlsOutput {
        volume_bay,
        volume_meter,
    }
}
