mod bezel;
mod bezel_clickthrough;
mod bezel_game;
mod bezel_parts;
mod chrome;
pub(crate) mod colors;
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
mod vu;

use std::time::Duration;

use scd_native_ui::{FocusGroup, ThemeTokens, WidgetCtx};
use scd_paint::{LayerId, Rect, Scene};
use scd_themes::LoadedMiniPlayerTheme;

use crate::model::MiniPlayerModel;
use crate::scene::bezel::draw_bezel;
use crate::scene::chrome::{push_chrome_over, push_chrome_under};
use crate::scene::colors::DeckColors;
use crate::scene::controls::draw_controls;
use crate::scene::header::{HeaderAssets, draw_header};
use crate::scene::seek::draw_seek;
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId};
use crate::theme::{resolve_theme_layout, resolve_theme_palette};

pub const MINIPLAYER_MAX_ANIM_FPS: f32 = 30.0;
const ANIM_STEP_NS: u128 = 33_333_334;
const ANIM_SNAP_NS: u128 = 2_000_000;

pub fn quantize_anim_elapsed(elapsed: Duration) -> Duration {
    let idx = (elapsed.as_nanos().saturating_add(ANIM_SNAP_NS)) / ANIM_STEP_NS;
    let ns = idx.saturating_mul(ANIM_STEP_NS);
    Duration::new((ns / 1_000_000_000) as u64, (ns % 1_000_000_000) as u32)
}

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
    pub theme: Option<&'a LoadedMiniPlayerTheme>,
    pub asset_prefix: Option<&'a str>,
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
            theme: None,
            asset_prefix: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MiniPlayerGeometry {
    pub width: f32,
    pub height: f32,
    pub corner_radius: f32,
    pub bleed: [f32; 4],
    pub seek_rect: Option<Rect>,
    pub volume_bay: Option<Rect>,
    pub volume_meter: Option<Rect>,
    pub up_next_rect: Option<Rect>,
    pub focus_groups: Vec<FocusGroup>,
}

pub fn build_miniplayer_scene(
    model: &MiniPlayerModel,
    tokens: &ThemeTokens,
    opts: &MiniPlayerBuildOptions<'_>,
) -> (Scene, MiniPlayerGeometry) {
    let themed_layout;
    let default_layout;
    let (layout, dc, pal) = if let Some(custom) = opts.layout_override {
        (
            custom,
            DeckColors::from_tokens(tokens, model.effective_alpha(), model.solid),
            resolve_theme_palette(tokens, model, None),
        )
    } else if let Some(loaded) = opts.theme {
        let prefix = opts.asset_prefix.unwrap_or("");
        let (lay, colors, palette) = resolve_theme_layout(model, tokens, &loaded.theme, prefix);
        themed_layout = lay;
        (&themed_layout, colors, palette)
    } else {
        default_layout = MiniPlayerLayout::for_variant(model.layout_variant());
        (
            &default_layout,
            DeckColors::from_tokens(tokens, model.effective_alpha(), model.solid),
            resolve_theme_palette(tokens, model, None),
        )
    };

    let mut scene = Scene::new(layout.size.width, layout.size.height, opts.scale)
        .with_max_fps(MINIPLAYER_MAX_ANIM_FPS);

    push_chrome_under(&mut scene, layout, model, &dc, tokens.accent);

    let mut ctx = WidgetCtx::new(&mut scene, tokens, opts.focused, opts.focus_visible);
    draw_bezel(&mut ctx, layout, model, &dc, &pal, opts.is_macos);
    draw_header(
        &mut ctx,
        layout,
        model,
        &dc,
        &pal,
        HeaderAssets {
            cover_key: opts.cover_key,
            cover_is_svg: opts.cover_is_svg,
        },
    );
    let seek_rect = draw_seek(&mut ctx, layout, model, &dc, &pal, opts.scale);
    let ctrl_out = draw_controls(
        &mut ctx,
        layout,
        model,
        &dc,
        &pal,
        opts.upnext_cover_key,
        opts.upnext_cover_is_svg,
        opts.volume_hovered,
    );

    push_chrome_over(&mut scene, layout, model, &dc);

    let geom = MiniPlayerGeometry {
        width: layout.size.width,
        height: layout.size.height,
        corner_radius: layout.corner_radius,
        bleed: layout.chrome.bleed,
        seek_rect,
        volume_bay: ctrl_out.volume_bay,
        volume_meter: ctrl_out.volume_meter,
        up_next_rect: layout.slot(SlotId::UpNext).map(|s| s.rect),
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

    if layout.slot(SlotId::Cover).is_some() {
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
