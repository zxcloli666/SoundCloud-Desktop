use scd_native_ui::{
    IconButtonSpec, RoundPlaySpec, SeekBarSpec, UiIcon, WidgetCtx, badge, format_duration,
    icon_button, round_play_button, seek_bar, t, text_layer,
};
use scd_paint::{Border, CornerRadii, Layer, LayerKind, Paint, Rect, TextAlign};

use crate::native_menu::actions::{MenuBadge, MenuNowPlaying, NativeMenuModel};
use crate::native_menu::cover::draw_cover;
use crate::native_menu::empty_card::{EMPTY_CARD_HEIGHT, draw_empty_card};

pub const NP_CARD_HEIGHT: f32 = 132.0;

#[derive(Clone, Copy)]
pub(crate) struct NowPlayingRender<'a> {
    pub width: f32,
    pub y: f32,
    pub scale: f32,
    pub cover_image_key: Option<&'a str>,
    pub cover_is_svg: bool,
}

pub(crate) fn draw_now_playing(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    params: NowPlayingRender<'_>,
) -> (f32, Option<Rect>) {
    if !model.logged_in {
        draw_empty_card(ctx, model, params.width, params.y, true);
        return (params.y + EMPTY_CARD_HEIGHT + 6.0, None);
    }
    let Some(np) = &model.now_playing else {
        draw_empty_card(ctx, model, params.width, params.y, false);
        return (params.y + EMPTY_CARD_HEIGHT + 6.0, None);
    };
    let rail = draw_track_card(ctx, model, np, params);
    (params.y + NP_CARD_HEIGHT + 6.0, Some(rail))
}

fn draw_track_card(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    np: &MenuNowPlaying,
    params: NowPlayingRender<'_>,
) -> Rect {
    let tokens = ctx.tokens;
    let card = Rect::new(10.0, params.y, params.width - 20.0, NP_CARD_HEIGHT);
    ctx.scene.layers.push(Layer::new(
        "np-card",
        LayerKind::RoundedRect {
            rect: card,
            radii: CornerRadii::uniform(tokens.radii.card),
            fill: Paint::Solid(tokens.card_bg.into()),
            border: Some(Border::solid(1.0, tokens.card_border)),
        },
    ));

    let top_y = card.y + 10.0;
    let cover_rect = Rect::new(card.x + 10.0, top_y, 42.0, 42.0);
    draw_cover(
        ctx,
        cover_rect,
        np.playing,
        params.cover_image_key,
        params.cover_is_svg,
    );

    let like_x = card.x + card.width - 10.0 - 28.0;
    let meta_x = cover_rect.x + cover_rect.width + 10.0;
    let meta_right = if np.is_local {
        card.x + card.width - 10.0
    } else {
        like_x - 6.0
    };
    let meta_w = (meta_right - meta_x).max(40.0);
    let title_size = if tokens.is_dark { 13.0 } else { 13.5 };
    if np.artist.is_empty() {
        ctx.scene.layers.push(text_layer(
            "np-title",
            &np.title,
            Rect::new(meta_x, top_y + 11.0, meta_w, 20.0),
            title_size,
            tokens.weights.semibold,
            tokens.text,
            TextAlign::Left,
            tokens,
        ));
    } else {
        ctx.scene.layers.push(text_layer(
            "np-title",
            &np.title,
            Rect::new(meta_x, top_y + 4.0, meta_w, 18.0),
            title_size,
            tokens.weights.semibold,
            tokens.text,
            TextAlign::Left,
            tokens,
        ));
        let artist_weight = if tokens.is_dark {
            tokens.weights.body
        } else {
            scd_paint::FontWeight::SEMIBOLD
        };
        ctx.scene.layers.push(text_layer(
            "np-artist",
            &np.artist,
            Rect::new(meta_x, top_y + 22.0, meta_w, 16.0),
            11.5,
            artist_weight,
            tokens.muted,
            TextAlign::Left,
            tokens,
        ));
    }

    if !np.is_local {
        let like_lbl = t(model.lang, "tray.like");
        icon_button(
            ctx,
            IconButtonSpec {
                id: "np-like",
                rect: Rect::new(like_x, top_y + 7.0, 28.0, 28.0),
                icon: if np.liked {
                    UiIcon::HeartFilled
                } else {
                    UiIcon::Heart
                },
                icon_size: 14.0,
                a11y_name: &like_lbl,
                active: np.liked,
                toggle: Some(np.liked),
                tint_override: None,
            },
        );
    }

    let rail_rect = Rect::new(card.x + 10.0, top_y + 51.0, card.width - 20.0, 4.0);
    let times_y = rail_rect.y + 7.0;
    let ratio = if np.duration_sec > 0.0 {
        (np.position_sec / np.duration_sec).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let cur_txt = format_duration(np.position_sec);
    let dur_txt = format_duration(np.duration_sec);
    let seek_lbl = t(model.lang, "tray.seek");
    seek_bar(
        ctx,
        SeekBarSpec {
            id_prefix: "np-seek",
            rail_rect,
            times_y,
            ratio,
            elapsed_text: &cur_txt,
            duration_text: &dur_txt,
            scale_factor: params.scale,
            disabled: np.duration_sec <= 0.0,
            a11y_label: &seek_lbl,
        },
    );

    let ty = times_y + 19.0;
    if let Some(b) = &np.badge {
        let (txt, fg, bg) = match b {
            MenuBadge::Accent(s) => (s.as_str(), Some(tokens.badge_fg), Some(tokens.badge_bg)),
            MenuBadge::Neutral(s) => (s.as_str(), Some(tokens.muted), Some(tokens.pill_bg)),
            MenuBadge::Offline(s) => (
                s.as_str(),
                Some(tokens.ok),
                Some(tokens.ok.with_alpha(0.16)),
            ),
        };
        let bw = (txt.chars().count() as f32 * 6.5 + 11.0).clamp(24.0, 60.0);
        badge(
            ctx,
            "np-badge",
            Rect::new(card.x + 10.0, ty + 8.0, bw, 16.0),
            txt,
            fg,
            bg,
        );
    }

    let cx = card.x + card.width * 0.5;
    let prev_lbl = t(model.lang, "tray.prev");
    let play_lbl = if np.playing {
        t(model.lang, "tray.pause")
    } else {
        t(model.lang, "tray.play")
    };
    let next_lbl = t(model.lang, "tray.next");

    icon_button(
        ctx,
        IconButtonSpec {
            id: "np-prev",
            rect: Rect::new(cx - 52.0, ty + 2.0, 28.0, 28.0),
            icon: UiIcon::Prev,
            icon_size: 14.0,
            a11y_name: &prev_lbl,
            active: false,
            toggle: None,
            tint_override: None,
        },
    );
    round_play_button(
        ctx,
        RoundPlaySpec {
            id: "np-toggle",
            rect: Rect::new(cx - 16.0, ty, 32.0, 32.0),
            playing: np.playing,
            a11y_name: &play_lbl,
        },
    );
    icon_button(
        ctx,
        IconButtonSpec {
            id: "np-next",
            rect: Rect::new(cx + 24.0, ty + 2.0, 28.0, 28.0),
            icon: UiIcon::Next,
            icon_size: 14.0,
            a11y_name: &next_lbl,
            active: false,
            toggle: None,
            tint_override: None,
        },
    );

    rail_rect
}
