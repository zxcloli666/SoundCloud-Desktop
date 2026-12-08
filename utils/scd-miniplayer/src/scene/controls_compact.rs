use scd_native_ui::{UiIcon, WidgetCtx};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::controls::ControlsOutput;
use crate::scene::play_btn::{HeroPlaySpec, push_hero_play_button};
use crate::scene::style::{KeyBtnSpec, push_key_button};
use crate::scene::volume::draw_compact_volume;
use crate::slots::{MiniPlayerLayout, SlotId};

pub(crate) fn draw_reactions(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    opacity: f32,
) {
    let (blocked, liked, superliked, disliked) = match &model.track {
        Some(t) if model.logged_in => (
            t.is_local || model.click_through,
            t.liked,
            t.superliked,
            t.disliked,
        ),
        _ => (true, false, false, false),
    };

    if let Some(slot) = layout.slot(SlotId::Like) {
        let active = liked || superliked;
        let lbl = text(
            model.lang,
            if superliked {
                "superlike"
            } else if liked {
                "unlike"
            } else {
                "like"
            },
        );
        push_key_button(
            ctx,
            dc,
            KeyBtnSpec {
                id: SlotId::Like,
                rect: slot.rect,
                radius: 8.0,
                icon: if active {
                    UiIcon::HeartFilled
                } else {
                    UiIcon::Heart
                },
                icon_size: 14.0,
                a11y_name: &lbl,
                active,
                danger: false,
                led: true,
                disabled: blocked,
                opacity,
                style_override: &slot.style,
            },
        );
    }

    if let Some(slot) = layout.slot(SlotId::Dislike) {
        let lbl = text(model.lang, "dislike");
        push_key_button(
            ctx,
            dc,
            KeyBtnSpec {
                id: SlotId::Dislike,
                rect: slot.rect,
                radius: 8.0,
                icon: if disliked {
                    UiIcon::ThumbsDownFilled
                } else {
                    UiIcon::ThumbsDown
                },
                icon_size: 13.0,
                a11y_name: &lbl,
                active: false,
                danger: disliked,
                led: true,
                disabled: blocked,
                opacity,
                style_override: &slot.style,
            },
        );
    }

    if let Some(slot) = layout.slot(SlotId::AddPlaylist) {
        let lbl = text(model.lang, "add_to_playlist");
        push_key_button(
            ctx,
            dc,
            KeyBtnSpec {
                id: SlotId::AddPlaylist,
                rect: slot.rect,
                radius: 8.0,
                icon: UiIcon::PlaylistAdd,
                icon_size: 14.0,
                a11y_name: &lbl,
                active: false,
                danger: false,
                led: false,
                disabled: blocked,
                opacity,
                style_override: &slot.style,
            },
        );
    }
}

pub(crate) fn draw_compact_controls(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) -> ControlsOutput {
    if model.logged_in
        && let Some(track) = &model.track
    {
        let ctrl_opacity = if model.click_through { 0.42 } else { 1.0 };
        let disabled = model.click_through;

        if let Some(slot) = layout.slot(SlotId::Prev) {
            let lbl = text(model.lang, "prev");
            push_key_button(
                ctx,
                dc,
                KeyBtnSpec {
                    id: SlotId::Prev,
                    rect: slot.rect,
                    radius: 7.0,
                    icon: UiIcon::Prev,
                    icon_size: 12.0,
                    a11y_name: &lbl,
                    active: false,
                    danger: false,
                    led: false,
                    disabled,
                    opacity: ctrl_opacity,
                    style_override: &slot.style,
                },
            );
        }
        if let Some(slot) = layout.slot(SlotId::Play) {
            let lbl = text(model.lang, if track.playing { "pause" } else { "play" });
            push_hero_play_button(
                ctx,
                HeroPlaySpec {
                    rect: slot.rect,
                    radius: 8.0,
                    playing: track.playing,
                    loading: track.loading,
                    disabled,
                    dimmed_ct: model.click_through,
                    compact: true,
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
                KeyBtnSpec {
                    id: SlotId::Next,
                    rect: slot.rect,
                    radius: 7.0,
                    icon: UiIcon::Next,
                    icon_size: 12.0,
                    a11y_name: &lbl,
                    active: false,
                    danger: false,
                    led: false,
                    disabled,
                    opacity: ctrl_opacity,
                    style_override: &slot.style,
                },
            );
        }
        if let Some(slot) = layout.slot(SlotId::Like) {
            let active = track.liked || track.superliked;
            let lbl = text(model.lang, if active { "unlike" } else { "like" });
            push_key_button(
                ctx,
                dc,
                KeyBtnSpec {
                    id: SlotId::Like,
                    rect: slot.rect,
                    radius: 7.0,
                    icon: if active {
                        UiIcon::HeartFilled
                    } else {
                        UiIcon::Heart
                    },
                    icon_size: 12.0,
                    a11y_name: &lbl,
                    active,
                    danger: false,
                    led: false,
                    disabled: disabled || track.is_local,
                    opacity: ctrl_opacity,
                    style_override: &slot.style,
                },
            );
        }
    }

    ControlsOutput {
        volume_bay: draw_compact_volume(ctx, layout, model, dc),
        volume_meter: None,
    }
}
