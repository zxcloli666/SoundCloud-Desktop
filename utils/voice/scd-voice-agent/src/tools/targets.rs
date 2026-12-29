pub const TOOL_TARGETS: [&str; 37] = [
    "app_icon.set",
    "library.close",
    "library.dislike",
    "library.home_station",
    "library.like",
    "library.more",
    "library.open",
    "library.play",
    "library.play_cluster",
    "library.playlist_add",
    "library.queue",
    "library.set_disliked",
    "library.superlike",
    "link.mobile_refresh",
    "link.mobile_set_uq",
    "lyrics.align",
    "lyrics.close",
    "lyrics.open",
    "player.next",
    "player.pause",
    "player.play_index",
    "player.prev",
    "player.queue_clear",
    "player.reset_rate",
    "player.resume",
    "player.seek",
    "player.set_rate",
    "player.set_repeat",
    "player.set_shuffle",
    "player.set_volume",
    "player.toggle_mute",
    "rooms.create",
    "rooms.join",
    "rooms.join_open",
    "rooms.leave",
    "rooms.open_list",
    "rooms.set_public",
];

pub const EXTRA_TOOL_TARGETS: [&str; 25] = [
    "library.action_history_clear",
    "library.action_history_refresh",
    "lyrics_align.start",
    "miniplayer.close",
    "miniplayer.open",
    "miniplayer.set_click_through",
    "miniplayer.set_mode",
    "news.refresh",
    "recognize.start",
    "recognize.stop",
    "rooms.share_text",
    "settings.desktop_patch",
    "settings.desktop_set_layout",
    "settings.desktop_set_perf_mode",
    "settings.patch",
    "sleep.at_track_end",
    "sleep.cancel",
    "sleep.start",
    "sound.apply_eq_preset",
    "sound.select_effect",
    "sound.set_eq_enabled",
    "sound.set_fx",
    "ui.home_refresh_station",
    "ui.discover_charts_play",
    "ui.discover_charts_window",
];

pub const VOICE_TOOL_TARGETS: [&str; 2] = ["voice.patch", "voice.ui_answer"];

pub fn all_tool_targets() -> Vec<&'static str> {
    let mut out = Vec::with_capacity(
        TOOL_TARGETS.len() + EXTRA_TOOL_TARGETS.len() + VOICE_TOOL_TARGETS.len(),
    );
    out.extend_from_slice(&TOOL_TARGETS);
    out.extend_from_slice(&EXTRA_TOOL_TARGETS);
    out.extend_from_slice(&VOICE_TOOL_TARGETS);
    out
}
