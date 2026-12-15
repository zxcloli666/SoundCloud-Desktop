mod controller;
mod controller_keys;
pub mod i18n;
mod model;
mod placement;
mod scene;
mod slot_style;
pub mod slots;
mod store;
mod store_track;
mod theme;

pub use controller::MiniPlayerController;
pub use model::{
    AbLoop, BACKDROP_BLUR_MIN_ALPHA, MiniPlayerAction, MiniPlayerGameLook, MiniPlayerMode,
    MiniPlayerModel, MiniTrack, QualityBadge, RepeatMode, StatusLed, UpNextTrack,
    format_hotkey_caps,
};
pub use placement::{MonitorRect, PositionStore, fit_or_pull_back};
pub use scene::{
    MINIPLAYER_MAX_ANIM_FPS, MiniPlayerBuildOptions, MiniPlayerGeometry, build_miniplayer_scene,
    quantize_anim_elapsed,
};
pub use slots::{
    DecorLayerSpec, GAME_COMPACT_HEIGHT, GAME_COMPACT_RADIUS, GAME_COMPACT_WIDTH, LayoutVariant,
    MiniPlayerLayout, NORMAL_HEIGHT, NORMAL_RADIUS, NORMAL_WIDTH, SlotId, SlotSpec,
    SlotStyleOverride, ThemeWindowMetrics, VOLUME_SEGMENTS, WAVEFORM_BAR_COUNT, WindowChrome,
    default_game_compact_layout, default_game_full_layout, default_normal_layout,
};
pub use store::{
    RuntimeOverrides, fallback_waveform_bars, is_clock_only_key, is_miniplayer_slice_key,
    now_epoch_ms,
};
pub use theme::{register_theme_assets, resolve_theme_palette, resolve_window_metrics};
