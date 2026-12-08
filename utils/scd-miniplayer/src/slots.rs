use std::collections::BTreeMap;

use scd_paint::{Border, ColorRef, CornerRadii, Glow, Layer, Paint, Rect, Shadow, Size};
use serde::{Deserialize, Serialize};

pub const NORMAL_WIDTH: f32 = 368.0;
pub const NORMAL_HEIGHT: f32 = 250.0;
pub const NORMAL_RADIUS: f32 = 18.0;

pub const GAME_COMPACT_WIDTH: f32 = 332.0;
pub const GAME_COMPACT_HEIGHT: f32 = 116.0;
pub const GAME_COMPACT_RADIUS: f32 = 14.0;

pub const WAVEFORM_BAR_COUNT: usize = 48;
pub const VOLUME_SEGMENTS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutVariant {
    Normal,
    GameCompact,
    GameFull,
}

macro_rules! define_slots {
    ($( $variant:ident => $name:literal ),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum SlotId {
            $( $variant, )+
        }

        impl SlotId {
            pub const ALL: &'static [Self] = &[ $( Self::$variant, )+ ];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $name, )+
                }
            }
        }
    };
}

define_slots! {
    StatusLed => "status-led",
    QualityBadge => "quality-badge",
    RateBadge => "rate-badge",
    AbBadge => "ab-badge",
    GameBadge => "game-badge",
    PinBadge => "pin-badge",
    ClickThroughBadge => "click-through-badge",
    UnlockHint => "unlock-hint",
    Grip => "grip",
    ClickThroughToggle => "click-through-toggle",
    GameToggle => "game-toggle",
    OpenMain => "open-main",
    Close => "close",
    Cover => "cover",
    VuMeter => "vu-meter",
    Title => "title",
    Artist => "artist",
    EmptyWave => "empty-wave",
    EmptyOpen => "empty-open",
    Seek => "seek",
    TimeElapsed => "time-elapsed",
    TimeTotal => "time-total",
    Shuffle => "shuffle",
    Prev => "prev",
    Play => "play",
    Next => "next",
    Repeat => "repeat",
    Volume => "volume",
    VolumeMute => "volume-mute",
    VolumeMeter => "volume-meter",
    VolumeValue => "volume-value",
    UpNext => "up-next",
    Like => "like",
    Dislike => "dislike",
    AddPlaylist => "add-playlist",
}

impl SlotId {
    pub const fn is_required(self, variant: LayoutVariant) -> bool {
        match self {
            Self::Cover
            | Self::Title
            | Self::Artist
            | Self::Play
            | Self::Prev
            | Self::Next
            | Self::Seek
            | Self::Close
            | Self::GameToggle
            | Self::Like => true,
            Self::GameBadge | Self::ClickThroughBadge | Self::UnlockHint => {
                matches!(
                    variant,
                    LayoutVariant::GameCompact | LayoutVariant::GameFull
                )
            }
            Self::Volume | Self::UpNext => {
                matches!(variant, LayoutVariant::Normal | LayoutVariant::GameFull)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SlotStyleOverride {
    pub radii: Option<CornerRadii>,
    pub fill: Option<Paint>,
    pub border: Option<Border>,
    pub fg: Option<ColorRef>,
    pub opacity: Option<f32>,
    pub font_size: Option<f32>,
    pub shadows: Vec<Shadow>,
    pub glows: Vec<Glow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotSpec {
    pub id: SlotId,
    pub rect: Rect,
    pub visible: bool,
    pub required: bool,
    pub style: SlotStyleOverride,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecorLayerSpec {
    pub id: String,
    pub layer: Layer,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiniPlayerLayout {
    pub variant: LayoutVariant,
    pub size: Size,
    pub corner_radius: f32,
    pub slots: BTreeMap<SlotId, SlotSpec>,
    pub decor_under: Vec<DecorLayerSpec>,
    pub decor_over: Vec<DecorLayerSpec>,
}

impl MiniPlayerLayout {
    pub fn for_variant(variant: LayoutVariant) -> Self {
        let (size, radius, entries) = match variant {
            LayoutVariant::Normal | LayoutVariant::GameFull => (
                Size::new(NORMAL_WIDTH, NORMAL_HEIGHT),
                NORMAL_RADIUS,
                FULL_SLOTS,
            ),
            LayoutVariant::GameCompact => (
                Size::new(GAME_COMPACT_WIDTH, GAME_COMPACT_HEIGHT),
                GAME_COMPACT_RADIUS,
                COMPACT_SLOTS,
            ),
        };
        let slots = entries
            .iter()
            .map(|&(id, rect)| {
                let spec = SlotSpec {
                    id,
                    rect,
                    visible: true,
                    required: id.is_required(variant),
                    style: SlotStyleOverride::default(),
                };
                (id, spec)
            })
            .collect();
        Self {
            variant,
            size,
            corner_radius: radius,
            slots,
            decor_under: Vec::new(),
            decor_over: Vec::new(),
        }
    }

    pub fn slot(&self, id: SlotId) -> Option<&SlotSpec> {
        self.slots.get(&id).filter(|s| s.visible)
    }

    pub fn rect(&self, id: SlotId) -> Option<Rect> {
        self.slot(id).map(|s| s.rect)
    }

    pub fn apply_override(
        &mut self,
        id: SlotId,
        rect: Option<Rect>,
        visible: Option<bool>,
        style: Option<SlotStyleOverride>,
    ) {
        if let Some(slot) = self.slots.get_mut(&id) {
            if let Some(r) = rect {
                slot.rect = r;
            }
            if let Some(v) = visible {
                slot.visible = if slot.required { true } else { v };
            }
            if let Some(s) = style {
                slot.style = s;
            }
        }
    }
}

pub fn default_normal_layout() -> MiniPlayerLayout {
    MiniPlayerLayout::for_variant(LayoutVariant::Normal)
}

pub fn default_game_full_layout() -> MiniPlayerLayout {
    MiniPlayerLayout::for_variant(LayoutVariant::GameFull)
}

pub fn default_game_compact_layout() -> MiniPlayerLayout {
    MiniPlayerLayout::for_variant(LayoutVariant::GameCompact)
}

const FULL_SLOTS: &[(SlotId, Rect)] = &[
    (SlotId::StatusLed, Rect::new(12.0, 17.0, 6.0, 6.0)),
    (SlotId::QualityBadge, Rect::new(24.0, 12.0, 26.0, 16.0)),
    (SlotId::RateBadge, Rect::new(56.0, 12.0, 34.0, 16.0)),
    (SlotId::AbBadge, Rect::new(96.0, 12.0, 28.0, 16.0)),
    (SlotId::GameBadge, Rect::new(12.0, 11.0, 56.0, 18.0)),
    (SlotId::PinBadge, Rect::new(74.0, 11.0, 66.0, 18.0)),
    (
        SlotId::ClickThroughBadge,
        Rect::new(12.0, 10.5, 118.0, 19.0),
    ),
    (SlotId::UnlockHint, Rect::new(146.0, 11.0, 210.0, 18.0)),
    (SlotId::Grip, Rect::new(166.0, 10.0, 36.0, 20.0)),
    (
        SlotId::ClickThroughToggle,
        Rect::new(256.0, 10.0, 22.0, 20.0),
    ),
    (SlotId::GameToggle, Rect::new(282.0, 10.0, 22.0, 20.0)),
    (SlotId::OpenMain, Rect::new(308.0, 10.0, 22.0, 20.0)),
    (SlotId::Close, Rect::new(334.0, 10.0, 22.0, 20.0)),
    (SlotId::Cover, Rect::new(12.0, 38.0, 50.0, 50.0)),
    (SlotId::VuMeter, Rect::new(41.0, 72.0, 17.0, 12.0)),
    (SlotId::Title, Rect::new(73.0, 46.0, 283.0, 18.0)),
    (SlotId::Artist, Rect::new(73.0, 66.0, 283.0, 15.0)),
    (SlotId::EmptyWave, Rect::new(192.0, 49.0, 92.0, 28.0)),
    (SlotId::EmptyOpen, Rect::new(290.0, 49.0, 66.0, 28.0)),
    (SlotId::Seek, Rect::new(12.0, 97.0, 344.0, 52.0)),
    (SlotId::TimeElapsed, Rect::new(21.0, 132.0, 64.0, 12.0)),
    (SlotId::TimeTotal, Rect::new(283.0, 132.0, 64.0, 12.0)),
    (SlotId::Shuffle, Rect::new(12.0, 163.0, 28.0, 28.0)),
    (SlotId::Prev, Rect::new(44.0, 161.0, 32.0, 32.0)),
    (SlotId::Play, Rect::new(80.0, 159.0, 44.0, 36.0)),
    (SlotId::Next, Rect::new(128.0, 161.0, 32.0, 32.0)),
    (SlotId::Repeat, Rect::new(164.0, 163.0, 28.0, 28.0)),
    (SlotId::Volume, Rect::new(209.0, 161.0, 147.0, 32.0)),
    (SlotId::VolumeMute, Rect::new(213.0, 166.0, 22.0, 22.0)),
    (SlotId::VolumeMeter, Rect::new(240.0, 169.0, 84.0, 16.0)),
    (SlotId::VolumeValue, Rect::new(327.0, 171.0, 22.0, 12.0)),
    (SlotId::UpNext, Rect::new(12.0, 204.0, 238.0, 32.0)),
    (SlotId::Like, Rect::new(258.0, 205.0, 30.0, 30.0)),
    (SlotId::Dislike, Rect::new(292.0, 205.0, 30.0, 30.0)),
    (SlotId::AddPlaylist, Rect::new(326.0, 205.0, 30.0, 30.0)),
];

const COMPACT_SLOTS: &[(SlotId, Rect)] = &[
    (SlotId::GameBadge, Rect::new(10.0, 9.0, 54.0, 18.0)),
    (SlotId::PinBadge, Rect::new(70.0, 9.0, 68.0, 18.0)),
    (SlotId::ClickThroughBadge, Rect::new(10.0, 8.5, 118.0, 19.0)),
    (SlotId::UnlockHint, Rect::new(136.0, 9.5, 186.0, 17.0)),
    (
        SlotId::ClickThroughToggle,
        Rect::new(256.0, 9.0, 20.0, 18.0),
    ),
    (SlotId::GameToggle, Rect::new(279.0, 9.0, 20.0, 18.0)),
    (SlotId::Close, Rect::new(302.0, 9.0, 20.0, 18.0)),
    (SlotId::Cover, Rect::new(10.0, 38.0, 44.0, 44.0)),
    (SlotId::Title, Rect::new(64.0, 44.0, 130.0, 17.0)),
    (SlotId::Artist, Rect::new(64.0, 62.0, 130.0, 14.0)),
    (SlotId::EmptyWave, Rect::new(182.0, 47.0, 78.0, 26.0)),
    (SlotId::EmptyOpen, Rect::new(264.0, 47.0, 58.0, 26.0)),
    (SlotId::Prev, Rect::new(202.0, 47.0, 26.0, 26.0)),
    (SlotId::Play, Rect::new(232.0, 46.0, 30.0, 28.0)),
    (SlotId::Next, Rect::new(266.0, 47.0, 26.0, 26.0)),
    (SlotId::Like, Rect::new(296.0, 47.0, 26.0, 26.0)),
    (SlotId::TimeElapsed, Rect::new(10.0, 93.0, 28.0, 14.0)),
    (SlotId::Seek, Rect::new(42.0, 98.5, 196.0, 3.0)),
    (SlotId::TimeTotal, Rect::new(242.0, 93.0, 30.0, 14.0)),
    (SlotId::Volume, Rect::new(285.0, 93.0, 37.0, 14.0)),
];
