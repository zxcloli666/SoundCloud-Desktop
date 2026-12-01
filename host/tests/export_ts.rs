mod common;

#[tokio::test]
async fn export_typescript() {
    let fixture = common::start().await;
    let ts = fixture.host.app().typescript();
    assert!(
        ts.contains("\"app.info\": { args: null, out: AppInfo };"),
        "{ts}"
    );
    let methods = [
        "app_icon.pick",
        "app_icon.reset",
        "autostart.get",
        "autostart.set_enabled",
        "autostart.set_minimized",
        "hotkeys.status",
        "hotkeys.set_suspended",
        "hotkeys.validate",
        "instance.parse_link",
        "instance.take_pending",
        "keychain.status",
        "keychain.retry",
        "opener.open_url",
        "opener.open_settings",
        "opener.reveal",
        "opener.open_dir",
        "opener.answer",
        "settings.patch",
        "settings.desktop_patch",
        "netcheck.last",
        "api.probe",
        "auth.status",
        "scrobble.status",
        "player.play",
        "player.seek",
        "cache.ensure",
        "cache.preload",
        "library.export_pick",
        "library.save_track_pick",
        "library.save_cover_pick",
        "library.upload_audio_pick",
        "library.upload_artwork_pick",
        "sound.import_eq_pick",
        "sound.save_eq_pick",
        "tray.status",
        "tray.show_window",
        "tray.hide_popover",
        "wallpaper.pick",
        "wallpaper.download",
        "wallpaper.delete",
        "wallpaper.select",
        "wallpaper.clear",
        "wallpaper.toggle_rotation_item",
        "wallpaper.set_rotation",
        "wallpaper.next",
        "wallpaper.follow_desktop",
        "wallpaper.search",
        "wallpaper.set_api_key",
    ];
    let slices = [
        sc_app::WINDOW_KEY,
        scd_app_icon::SLICE_KEY,
        scd_discord::SLICE_KEY,
        scd_obs::SLICE_KEY,
        scd_autostart::SLICE_KEY,
        scd_hotkeys::SLICE_KEY,
        scd_instance::SLICE_KEY,
        scd_keychain::SLICE_KEY,
        scd_opener::SLICE_KEY,
        scd_tray::SLICE_KEY,
        scd_wallpaper::STATE_KEY,
        scd_wallpaper::LIST_KEY,
        scd_wallpaper::SEARCH_FAMILY,
        sc_settings::SLICE_KEY,
        scd_settings::SLICE_KEY,
        sc_netcheck::SLICE_KEY,
        sc_api::HOSTS_KEY,
        sc_auth::SLICE_KEY,
        sc_scrobble::STATE_KEY,
        sc_scrobble::LIVE_KEY,
        sc_player::NOW_KEY,
        sc_player::CLOCK_KEY,
        sc_player::QUEUE_KEY,
        sc_player::DECK_KEY,
        sc_cache::SAVED_KEY,
        sc_cache::OFFLINE_KEY,
        sc_cache::BULK_KEY,
    ];
    let events = [
        scd_instance::LINK_EVENT,
        scd_instance::FOCUS_EVENT,
        scd_tray::POPOVER_EVENT,
        scd_tray::CLOSE_PROMPT_EVENT,
    ];
    for key in methods.into_iter().chain(slices).chain(events) {
        assert!(ts.contains(&format!("\"{key}\": ")), "{key} missing");
    }
    for gone in [
        "dialogs.pick",
        "dialogs.save",
        "app_icon.set",
        "library.save_track",
        "library.save_cover",
        "library.save_names",
        "library.upload_title",
        "cache.export",
        "cache.export_to_dir",
        "cache.export_renumber",
        "cache.cover_save",
    ] {
        assert!(!ts.contains(&format!("\"{gone}\": ")), "{gone} is back");
    }
    if let Ok(dir) = std::env::var("SC_TS_OUT") {
        let path = fixture.host.app().write_typescript(dir.as_ref()).unwrap();
        println!("wrote {}", path.display());
    }
}
