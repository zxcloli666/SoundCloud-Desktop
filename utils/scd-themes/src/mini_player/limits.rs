pub const MINI_PLAYER_SCHEMA_VERSION: u32 = 1;
pub const MINI_PLAYER_FILE_NAME: &str = "mini-player.json";
pub const MINI_PREVIEW_NORMAL_NAME: &str = "mini-preview.png";
pub const MINI_PREVIEW_GAME_NAME: &str = "mini-preview-game.png";

pub const MINI_PLAYER_MAX_BYTES: usize = 131_072;
pub const MINI_PLAYER_MAX_LAYERS: usize = 64;
pub const MINI_PLAYER_MAX_DEFINED_LAYERS: usize = 128;
pub const MINI_PLAYER_MAX_GROUP_DEPTH: usize = 4;
pub const MINI_PLAYER_MAX_PATH_COMMANDS: usize = 128;
pub const MINI_PLAYER_MAX_SHADOWS: usize = 3;
pub const MINI_PLAYER_MAX_GLOWS: usize = 2;
pub const MINI_PLAYER_MAX_BLUR: f32 = 32.0;
pub const MINI_PLAYER_MAX_SHADOW_BLUR: f32 = 40.0;
pub const MINI_PLAYER_MAX_ASSETS: usize = 16;
pub const MINI_PLAYER_MAX_ASSET_BYTES: usize = 524_288;
pub const MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES: usize = 2_097_152;
pub const MINI_PLAYER_MAX_IMAGE_SIDE: u32 = 1024;
pub const MINI_PLAYER_MAX_ANIMATIONS: usize = 12;
pub const MINI_PLAYER_MAX_KEYFRAMES: usize = 8;
pub const MINI_PLAYER_MIN_ANIM_DURATION_MS: u32 = 200;
pub const MINI_PLAYER_MAX_ANIM_DURATION_MS: u32 = 30_000;
pub const MINI_PLAYER_MAX_PALETTE_ENTRIES: usize = 32;
pub const MINI_PLAYER_MAX_TEXT_CHARS: usize = 120;
pub const MINI_PLAYER_MAX_BLEED: f32 = 28.0;
pub const MINI_PLAYER_MIN_WIDTH: f32 = 260.0;
pub const MINI_PLAYER_MAX_WIDTH: f32 = 480.0;
pub const MINI_PLAYER_MIN_HEIGHT: f32 = 88.0;
pub const MINI_PLAYER_MAX_HEIGHT: f32 = 360.0;
pub const MINI_PREVIEW_MAX_BYTES: usize = 262_144;
pub const MINI_PREVIEW_MIN_SIDE: u32 = 160;
pub const MINI_PREVIEW_MAX_SIDE: u32 = 1600;

pub const DEFAULT_FULL_WIDTH: f32 = 368.0;
pub const DEFAULT_FULL_HEIGHT: f32 = 250.0;
pub const DEFAULT_FULL_RADIUS: f32 = 18.0;
pub const DEFAULT_COMPACT_WIDTH: f32 = 332.0;
pub const DEFAULT_COMPACT_HEIGHT: f32 = 116.0;
pub const DEFAULT_COMPACT_RADIUS: f32 = 14.0;

pub const MINI_PLAYER_SLOT_NAMES: &[&str] = &[
    "status-led",
    "quality-badge",
    "rate-badge",
    "ab-badge",
    "game-badge",
    "pin-badge",
    "click-through-badge",
    "unlock-hint",
    "grip",
    "click-through-toggle",
    "game-toggle",
    "open-main",
    "close",
    "cover",
    "vu-meter",
    "title",
    "artist",
    "empty-wave",
    "empty-open",
    "seek",
    "time-elapsed",
    "time-total",
    "shuffle",
    "prev",
    "play",
    "next",
    "repeat",
    "volume",
    "volume-mute",
    "volume-meter",
    "volume-value",
    "up-next",
    "like",
    "dislike",
    "add-playlist",
];

pub const REQUIRED_SLOTS: &[&str] = &[
    "cover",
    "title",
    "artist",
    "play",
    "prev",
    "next",
    "seek",
    "close",
    "game-toggle",
    "click-through-badge",
];

pub const INTERACTIVE_SLOTS: &[&str] = &[
    "click-through-toggle",
    "game-toggle",
    "open-main",
    "close",
    "cover",
    "empty-wave",
    "empty-open",
    "seek",
    "time-total",
    "shuffle",
    "prev",
    "play",
    "next",
    "repeat",
    "volume-mute",
    "volume-meter",
    "up-next",
    "like",
    "dislike",
    "add-playlist",
];

pub const COLOR_ROLES: &[&str] = &[
    "accent",
    "accent-hi",
    "accent-contrast",
    "cover",
    "cover-muted",
    "background",
    "surface",
    "text",
    "text-muted",
    "border",
    "ink",
    "paper",
    "shade",
    "ok",
    "warn",
    "bad",
];

pub const WINDOW_MATERIALS: &[&str] = &["none", "acrylic", "vibrancy", "auto"];

pub const FULL_DEFAULT_RECTS: &[(&str, [f32; 4])] = &[
    ("status-led", [12.0, 17.0, 6.0, 6.0]),
    ("quality-badge", [24.0, 12.0, 26.0, 16.0]),
    ("rate-badge", [56.0, 12.0, 34.0, 16.0]),
    ("ab-badge", [96.0, 12.0, 28.0, 16.0]),
    ("game-badge", [12.0, 11.0, 56.0, 18.0]),
    ("pin-badge", [74.0, 11.0, 66.0, 18.0]),
    ("click-through-badge", [12.0, 10.5, 118.0, 19.0]),
    ("unlock-hint", [146.0, 11.0, 210.0, 18.0]),
    ("grip", [166.0, 10.0, 36.0, 20.0]),
    ("click-through-toggle", [256.0, 10.0, 22.0, 20.0]),
    ("game-toggle", [282.0, 10.0, 22.0, 20.0]),
    ("open-main", [308.0, 10.0, 22.0, 20.0]),
    ("close", [334.0, 10.0, 22.0, 20.0]),
    ("cover", [12.0, 38.0, 50.0, 50.0]),
    ("vu-meter", [41.0, 72.0, 17.0, 12.0]),
    ("title", [73.0, 46.0, 283.0, 18.0]),
    ("artist", [73.0, 66.0, 283.0, 15.0]),
    ("empty-wave", [192.0, 49.0, 92.0, 28.0]),
    ("empty-open", [290.0, 49.0, 66.0, 28.0]),
    ("seek", [12.0, 97.0, 344.0, 52.0]),
    ("time-elapsed", [21.0, 132.0, 64.0, 12.0]),
    ("time-total", [283.0, 132.0, 64.0, 12.0]),
    ("shuffle", [12.0, 163.0, 28.0, 28.0]),
    ("prev", [44.0, 161.0, 32.0, 32.0]),
    ("play", [80.0, 159.0, 44.0, 36.0]),
    ("next", [128.0, 161.0, 32.0, 32.0]),
    ("repeat", [164.0, 163.0, 28.0, 28.0]),
    ("volume", [209.0, 161.0, 147.0, 32.0]),
    ("volume-mute", [213.0, 166.0, 22.0, 22.0]),
    ("volume-meter", [240.0, 169.0, 84.0, 16.0]),
    ("volume-value", [327.0, 171.0, 22.0, 12.0]),
    ("up-next", [12.0, 204.0, 238.0, 32.0]),
    ("like", [258.0, 205.0, 30.0, 30.0]),
    ("dislike", [292.0, 205.0, 30.0, 30.0]),
    ("add-playlist", [326.0, 205.0, 30.0, 30.0]),
];

pub const COMPACT_DEFAULT_RECTS: &[(&str, [f32; 4])] = &[
    ("game-badge", [10.0, 9.0, 54.0, 18.0]),
    ("pin-badge", [70.0, 9.0, 68.0, 18.0]),
    ("click-through-badge", [10.0, 8.5, 118.0, 19.0]),
    ("unlock-hint", [136.0, 9.5, 186.0, 17.0]),
    ("click-through-toggle", [256.0, 9.0, 20.0, 18.0]),
    ("game-toggle", [279.0, 9.0, 20.0, 18.0]),
    ("close", [302.0, 9.0, 20.0, 18.0]),
    ("cover", [10.0, 38.0, 44.0, 44.0]),
    ("title", [64.0, 44.0, 130.0, 17.0]),
    ("artist", [64.0, 62.0, 130.0, 14.0]),
    ("empty-wave", [182.0, 47.0, 78.0, 26.0]),
    ("empty-open", [264.0, 47.0, 58.0, 26.0]),
    ("prev", [202.0, 47.0, 26.0, 26.0]),
    ("play", [232.0, 46.0, 30.0, 28.0]),
    ("next", [266.0, 47.0, 26.0, 26.0]),
    ("like", [296.0, 47.0, 26.0, 26.0]),
    ("time-elapsed", [10.0, 93.0, 28.0, 14.0]),
    ("seek", [42.0, 98.5, 196.0, 3.0]),
    ("time-total", [242.0, 93.0, 30.0, 14.0]),
    ("volume", [285.0, 93.0, 37.0, 14.0]),
];

pub fn is_valid_slot(name: &str) -> bool {
    MINI_PLAYER_SLOT_NAMES.contains(&name)
}

pub fn is_required_slot(name: &str) -> bool {
    REQUIRED_SLOTS.contains(&name)
}

pub fn is_interactive_slot(name: &str) -> bool {
    INTERACTIVE_SLOTS.contains(&name)
}

pub fn min_slot_size(name: &str, compact: bool) -> (f32, f32) {
    match name {
        "seek" if compact => (40.0, 2.0),
        "seek" => (60.0, 16.0),
        "title" | "artist" => (32.0, 10.0),
        "click-through-badge" => (40.0, 12.0),
        "cover" => (24.0, 24.0),
        _ => (12.0, 12.0),
    }
}

pub fn default_rect_for(name: &str, compact: bool) -> Option<[f32; 4]> {
    let table = if compact {
        COMPACT_DEFAULT_RECTS
    } else {
        FULL_DEFAULT_RECTS
    };
    table
        .iter()
        .find_map(|&(slot, rect)| (slot == name).then_some(rect))
}

pub fn mini_player_limits_json() -> serde_json::Value {
    serde_json::json!({
        "fileName": MINI_PLAYER_FILE_NAME,
        "previewNormalName": MINI_PREVIEW_NORMAL_NAME,
        "previewGameName": MINI_PREVIEW_GAME_NAME,
        "schemaVersion": MINI_PLAYER_SCHEMA_VERSION,
        "maxBytes": MINI_PLAYER_MAX_BYTES,
        "maxLayers": MINI_PLAYER_MAX_LAYERS,
        "maxDefinedLayers": MINI_PLAYER_MAX_DEFINED_LAYERS,
        "maxGroupDepth": MINI_PLAYER_MAX_GROUP_DEPTH,
        "maxAssets": MINI_PLAYER_MAX_ASSETS,
        "maxAssetBytes": MINI_PLAYER_MAX_ASSET_BYTES,
        "maxAssetsTotalBytes": MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES,
        "maxImageSide": MINI_PLAYER_MAX_IMAGE_SIDE,
        "maxAnimations": MINI_PLAYER_MAX_ANIMATIONS,
        "maxKeyframes": MINI_PLAYER_MAX_KEYFRAMES,
        "minAnimDurationMs": MINI_PLAYER_MIN_ANIM_DURATION_MS,
        "maxAnimDurationMs": MINI_PLAYER_MAX_ANIM_DURATION_MS,
        "maxShadows": MINI_PLAYER_MAX_SHADOWS,
        "maxGlows": MINI_PLAYER_MAX_GLOWS,
        "maxBlur": MINI_PLAYER_MAX_BLUR,
        "maxShadowBlur": MINI_PLAYER_MAX_SHADOW_BLUR,
        "maxPathCommands": MINI_PLAYER_MAX_PATH_COMMANDS,
        "maxPaletteEntries": MINI_PLAYER_MAX_PALETTE_ENTRIES,
        "maxTextChars": MINI_PLAYER_MAX_TEXT_CHARS,
        "minWidth": MINI_PLAYER_MIN_WIDTH,
        "maxWidth": MINI_PLAYER_MAX_WIDTH,
        "minHeight": MINI_PLAYER_MIN_HEIGHT,
        "maxHeight": MINI_PLAYER_MAX_HEIGHT,
        "maxBleed": MINI_PLAYER_MAX_BLEED,
        "previewMaxBytes": MINI_PREVIEW_MAX_BYTES,
        "previewMinSide": MINI_PREVIEW_MIN_SIDE,
        "previewMaxSide": MINI_PREVIEW_MAX_SIDE,
        "slots": MINI_PLAYER_SLOT_NAMES,
        "requiredSlots": REQUIRED_SLOTS,
    })
}
