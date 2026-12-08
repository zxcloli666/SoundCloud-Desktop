mod controller;
mod controller_keys;
pub mod i18n;
mod model;
mod placement;
mod scene;
pub mod slots;
mod store;
mod store_track;

pub use controller::MiniPlayerController;
pub use model::{
    AbLoop, MiniPlayerAction, MiniPlayerGameLook, MiniPlayerMode, MiniPlayerModel, MiniTrack,
    QualityBadge, RepeatMode, StatusLed, UpNextTrack, format_hotkey_caps,
};
pub use placement::{MonitorRect, PositionStore, fit_or_pull_back};
pub use scene::{MiniPlayerBuildOptions, MiniPlayerGeometry, build_miniplayer_scene};
pub use slots::{
    DecorLayerSpec, GAME_COMPACT_HEIGHT, GAME_COMPACT_RADIUS, GAME_COMPACT_WIDTH, LayoutVariant,
    MiniPlayerLayout, NORMAL_HEIGHT, NORMAL_RADIUS, NORMAL_WIDTH, SlotId, SlotSpec,
    SlotStyleOverride, VOLUME_SEGMENTS, WAVEFORM_BAR_COUNT, default_game_compact_layout,
    default_game_full_layout, default_normal_layout,
};
pub use store::{
    RuntimeOverrides, fallback_waveform_bars, is_clock_only_key, is_miniplayer_slice_key,
    now_epoch_ms,
};
