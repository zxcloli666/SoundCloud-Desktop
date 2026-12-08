mod bezel;
mod bezel_clickthrough;
mod bezel_game;
mod bezel_parts;
mod chrome;
mod colors;
mod controls;
mod controls_compact;
mod empty;
mod header;
mod play_btn;
mod seek;
mod seek_compact;
mod style;
mod up_next;
mod volume;

use scd_native_ui::{FocusGroup, ThemeTokens, WidgetCtx};
use scd_paint::{LayerId, Rect, Scene};

use crate::model::MiniPlayerModel;
use crate::scene::bezel::draw_bezel;
use crate::scene::chrome::{push_chrome_over, push_chrome_under};
use crate::scene::colors::DeckColors;
use crate::scene::controls::draw_controls;
use crate::scene::header::{HeaderAssets, draw_header};
use crate::scene::seek::draw_seek;
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId};

#[derive(Debug, Clone)]
pub struct MiniPlayerBuildOptions<'a> {
    pub scale: f32,
    pub cover_key: Option<&'a str>,
    pub cover_is_svg: bool,
    pub upnext_cover_key: Option<&'a str>,
    pub upnext_cover_is_svg: bool,
    pub focused: Option<&'a LayerId>,
    pub focus_visible: bool,
    pub volume_hovered: bool,
    pub is_macos: bool,
    pub layout_override: Option<&'a MiniPlayerLayout>,
}

impl Default for MiniPlayerBuildOptions<'_> {
    fn default() -> Self {
        Self {
            scale: 2.0,
            cover_key: None,
            cover_is_svg: false,
            upnext_cover_key: None,
            upnext_cover_is_svg: false,
            focused: None,
            focus_visible: false,
            volume_hovered: false,
            is_macos: cfg!(target_os = "macos"),
            layout_override: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MiniPlayerGeometry {
    pub width: f32,
    pub height: f32,
    pub corner_radius: f32,
    pub seek_rect: Option<Rect>,
    pub volume_bay: Option<Rect>,
    pub volume_meter: Option<Rect>,
    pub focus_groups: Vec<FocusGroup>,
}

pub fn build_miniplayer_scene(
    model: &MiniPlayerModel,
    tokens: &ThemeTokens,
    opts: &MiniPlayerBuildOptions<'_>,
) -> (Scene, MiniPlayerGeometry) {
    let default_layout;
    let layout = match opts.layout_override {
        Some(custom) => custom,
        None => {
            default_layout = MiniPlayerLayout::for_variant(model.layout_variant());
            &default_layout
        }
    };

    let dc = DeckColors::from_tokens(tokens, model.effective_alpha(), model.solid);
    let mut scene = Scene::new(layout.size.width, layout.size.height, opts.scale);

    push_chrome_under(&mut scene, layout, model, &dc, tokens.accent);

    let mut ctx = WidgetCtx::new(&mut scene, tokens, opts.focused, opts.focus_visible);
    draw_bezel(&mut ctx, layout, model, &dc, opts.is_macos);
    draw_header(
        &mut ctx,
        layout,
        model,
        &dc,
        HeaderAssets {
            cover_key: opts.cover_key,
            cover_is_svg: opts.cover_is_svg,
        },
    );
    let seek_rect = draw_seek(&mut ctx, layout, model, &dc, opts.scale);
    let ctrl_out = draw_controls(
        &mut ctx,
        layout,
        model,
        &dc,
        opts.upnext_cover_key,
        opts.upnext_cover_is_svg,
        opts.volume_hovered,
    );

    push_chrome_over(&mut scene, layout, model, &dc);

    let geom = MiniPlayerGeometry {
        width: layout.size.width,
        height: layout.size.height,
        corner_radius: layout.corner_radius,
        seek_rect,
        volume_bay: ctrl_out.volume_bay,
        volume_meter: ctrl_out.volume_meter,
        focus_groups: build_focus_groups(layout, model),
    };
    (scene, geom)
}

fn build_focus_groups(layout: &MiniPlayerLayout, model: &MiniPlayerModel) -> Vec<FocusGroup> {
    if model.click_through {
        return Vec::new();
    }
    let mut groups = Vec::new();
    let mut top = Vec::new();
    for id in [
        SlotId::ClickThroughToggle,
        SlotId::GameToggle,
        SlotId::OpenMain,
        SlotId::Close,
    ] {
        if id == SlotId::ClickThroughToggle && layout.variant == LayoutVariant::Normal {
            continue;
        }
        if layout.slot(id).is_some() {
            top.push(LayerId::from(id.as_str()));
        }
    }
    if !top.is_empty() {
        groups.push(FocusGroup::Row(top));
    }

    let has_track = model.logged_in && model.track.is_some();
    if !has_track {
        let mut ctas = Vec::new();
        if model.logged_in && layout.slot(SlotId::EmptyWave).is_some() {
            ctas.push(LayerId::from(SlotId::EmptyWave.as_str()));
        }
        if layout.slot(SlotId::EmptyOpen).is_some() {
            ctas.push(LayerId::from(SlotId::EmptyOpen.as_str()));
        }
        if !ctas.is_empty() {
            groups.push(FocusGroup::Row(ctas));
        }
        return groups;
    }

    if layout.variant != LayoutVariant::GameCompact && layout.slot(SlotId::Cover).is_some() {
        groups.push(FocusGroup::Single(LayerId::from(SlotId::Cover.as_str())));
    }
    if model.track.as_ref().is_some_and(|t| t.duration_sec > 0.0) {
        groups.push(FocusGroup::Single(LayerId::from(SlotId::Seek.as_str())));
    }

    let mut transport = Vec::new();
    for id in [
        SlotId::Shuffle,
        SlotId::Prev,
        SlotId::Play,
        SlotId::Next,
        SlotId::Repeat,
    ] {
        if layout.slot(id).is_some() {
            transport.push(LayerId::from(id.as_str()));
        }
    }
    if !transport.is_empty() {
        groups.push(FocusGroup::Row(transport));
    }

    if layout.variant != LayoutVariant::GameCompact {
        let mut vol = Vec::new();
        if layout.slot(SlotId::VolumeMute).is_some() {
            vol.push(LayerId::from(SlotId::VolumeMute.as_str()));
        }
        if layout.slot(SlotId::VolumeMeter).is_some() {
            vol.push(LayerId::from(SlotId::VolumeMeter.as_str()));
        }
        if !vol.is_empty() {
            groups.push(FocusGroup::Row(vol));
        }

        let mut foot = Vec::new();
        if model.up_next.is_some() && layout.slot(SlotId::UpNext).is_some() {
            foot.push(LayerId::from(SlotId::UpNext.as_str()));
        }
        if model.track.as_ref().is_some_and(|t| !t.is_local) {
            for id in [SlotId::Like, SlotId::Dislike, SlotId::AddPlaylist] {
                if layout.slot(id).is_some() {
                    foot.push(LayerId::from(id.as_str()));
                }
            }
        }
        if !foot.is_empty() {
            groups.push(FocusGroup::Row(foot));
        }
    } else if model.track.as_ref().is_some_and(|t| !t.is_local)
        && layout.slot(SlotId::Like).is_some()
    {
        groups.push(FocusGroup::Single(LayerId::from(SlotId::Like.as_str())));
    }

    groups
}
