use serde::{Deserialize, Serialize};

use crate::mini_player::types::{
    BorderSpec, GlowSpec, PaintSpec, RadiiSpec, RectSpec, ShadowSpec, SizeSpec,
};
use crate::mini_player::types_layer::{AnimSpec, ClipSpec};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeckColorsOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rim: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bay_bg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bay_border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_top: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_bot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_hover: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_pressed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_fg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_shadow: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_bg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_fg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar_idle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vol_seg_idle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vol_seg_on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upnext_bg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upnext_hover: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upnext_border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grip_dot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vu_bg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vu_border: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SlotStateStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translate_x: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translate_y: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<PaintSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glow: Option<GlowSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SlotOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<RectSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<SizeSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<RadiiSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<PaintSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary_fg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar_fill: Option<PaintSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_fill: Option<PaintSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadows: Option<Vec<ShadowSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glows: Option<Vec<GlowSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blur: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop_blur: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<ClipSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gloss: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playing: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<AnimSpec>,
}
