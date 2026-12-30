use crate::common;

use sc_settings::Language;
use scd_host::{
    SettingsSearchKind, SettingsSearchView, SettingsStorageView, ShellState, SoundSection,
    UI_SETTINGS_SEARCH_KEY, UI_SETTINGS_STORAGE_KEY, UI_SHELL_KEY, settings_catalog,
    settings_phrases_for,
};
use serde_json::{Value, json};

#[tokio::test]
async fn storage_refresh_waits_for_main_window_while_mini_is_visible() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    fixture.host.set_surface("mini", true);
    let mut window = app.window().get();
    window.visible = false;
    fixture.host.set_window(window);
    fixture.host.set_surface("main", false);
    assert!(app.drawing());

    let before = app.store().get(UI_SETTINGS_STORAGE_KEY).unwrap();
    app.dispatch(
        "ui.settings_mount",
        json!({ "active": true, "page": "storage" }),
    )
    .await
    .unwrap();
    let cached = app
        .dispatch("ui.settings_storage_refresh", Value::Null)
        .await
        .unwrap();
    assert_eq!(cached, *before.value);
    assert_eq!(
        app.store().get(UI_SETTINGS_STORAGE_KEY).unwrap().version,
        before.version
    );

    window.visible = true;
    fixture.host.set_window(window);
    fixture.host.set_surface("main", true);
    common::wait_slice(
        &fixture,
        "storage refreshed",
        UI_SETTINGS_STORAGE_KEY,
        |v| v != before.value.as_ref(),
    )
    .await;
}

#[tokio::test]
async fn settings_search_finds_entries_typos_layout_and_pointers() {
    let fixture = common::start().await;
    let app = fixture.host.app();

    let res: SettingsSearchView = serde_json::from_value(
        app.dispatch(
            "ui.settings_search",
            json!({ "query": "crossfade", "voice_visible": true }),
        )
        .await
        .expect("search crossfade"),
    )
    .expect("parse view");
    assert!(res.settings_count > 0);
    assert!(
        res.results
            .iter()
            .any(|hit| hit.id == "settings.crossfade" || hit.category == "audio")
    );

    let eq: SettingsSearchView = serde_json::from_value(
        app.dispatch(
            "ui.settings_search",
            json!({ "query": "equalizer", "voice_visible": true }),
        )
        .await
        .expect("search equalizer"),
    )
    .expect("parse eq");
    assert!(eq.results.iter().any(|hit| {
        hit.id == "elsewhere.equalizer"
            && hit.kind == SettingsSearchKind::Pointer
            && hit.sound == Some(SoundSection::Eq)
    }));

    let _ = app
        .dispatch("settings.patch", json!({ "language": "ru" }))
        .await
        .expect("switch to ru");
    let layout_swap: SettingsSearchView = serde_json::from_value(
        app.dispatch(
            "ui.settings_search",
            json!({ "query": "treqfkqpth", "voice_visible": true }),
        )
        .await
        .expect("search swapped"),
    )
    .expect("parse layout");
    assert!(
        layout_swap.settings_count == 0 || layout_swap.results.iter().all(|h| !h.title.is_empty())
    );

    let swapped_theme: SettingsSearchView = serde_json::from_value(
        app.dispatch(
            "ui.settings_search",
            json!({ "query": "ntvf", "voice_visible": true }),
        )
        .await
        .expect("search ntvf -> тема"),
    )
    .expect("parse theme");
    assert!(swapped_theme.settings_count > 0);

    let typo: SettingsSearchView = serde_json::from_value(
        app.dispatch(
            "ui.settings_search",
            json!({ "query": "ekvalizer", "voice_visible": true }),
        )
        .await
        .expect("search typo"),
    )
    .expect("parse typo");
    assert!(
        typo.results
            .iter()
            .any(|hit| hit.id == "elsewhere.equalizer")
    );

    let no_voice: SettingsSearchView = serde_json::from_value(
        app.dispatch(
            "ui.settings_search",
            json!({ "query": "voice", "voice_visible": false }),
        )
        .await
        .expect("search voice hidden"),
    )
    .expect("parse voice hidden");
    assert!(no_voice.results.iter().all(|h| h.id != "elsewhere.voice"));

    let cleared: SettingsSearchView = serde_json::from_value(
        app.dispatch("ui.settings_search", json!({ "query": "   " }))
            .await
            .expect("clear"),
    )
    .expect("parse clear");
    assert!(cleared.results.is_empty());
    assert_eq!(cleared.settings_count, 0);
    assert!(app.store().get(UI_SETTINGS_SEARCH_KEY).is_some());
}

#[test]
fn settings_catalog_and_phrases_are_complete() {
    let cat = settings_catalog();
    assert!(cat.entries.len() >= 160);
    assert!(cat.categories.len() >= 12);
    let en = settings_phrases_for(Language::En);
    let ru = settings_phrases_for(Language::Ru);
    let zh = settings_phrases_for(Language::Zh);
    for entry in &cat.entries {
        assert!(
            en.get(&entry.id).map(|v| v.len()).unwrap_or(0) >= 5,
            "missing en phrases for {}",
            entry.id
        );
        assert!(
            ru.get(&entry.id).map(|v| v.len()).unwrap_or(0) >= 5,
            "missing ru phrases for {}",
            entry.id
        );
        assert!(
            zh.get(&entry.id).map(|v| v.len()).unwrap_or(0) >= 5,
            "missing zh phrases for {}",
            entry.id
        );
    }
    for lang in [
        Language::En,
        Language::Ru,
        Language::Tr,
        Language::Ko,
        Language::Pt,
        Language::Es,
        Language::Fr,
        Language::Uk,
        Language::De,
        Language::Ar,
        Language::Zh,
    ] {
        let map = settings_phrases_for(lang);
        for id in [
            "settings.keepWebview",
            "hotkeys.actions.dislike",
            "hotkeys.actions.addToPlaylist",
            "settings.trayLeftClick",
            "hotkeys.actions.equalizer",
            "settings.disableLocalHotkeys",
            "settings.volumeBoost200",
            "settings.soundwaveNoRemixes",
            "settings.miniPlayerKaraoke",
            "settings.hideClickThroughBorder",
            "settings.showStarsBackground",
            "settings.hideFlowdeckSides",
            "settings.queuePanelPinned",
            "settings.lyricsVisualizerStyle",
            "settings.searchTilesAlwaysShowLabels",
        ] {
            assert!(cat.entries.iter().any(|entry| entry.id == id));
            assert!(
                map.get(id).is_some_and(|phrases| phrases.len() >= 5),
                "{lang:?}: {id}"
            );
        }
        assert!(map.len() >= 190, "too few phrases for {:?}", lang);
    }
}

#[tokio::test]
async fn settings_search_finds_account_blocks() {
    let fixture = common::start().await;
    let app = fixture.host.app();

    for (query, expected) in [
        ("connect soundcloud", "account.soundcloud"),
        ("discord", "account.providers"),
        ("change banner", "account.editProfile"),
    ] {
        let res: SettingsSearchView = serde_json::from_value(
            app.dispatch(
                "ui.settings_search",
                json!({ "query": query, "voice_visible": true }),
            )
            .await
            .expect("search en account"),
        )
        .expect("parse en account");
        assert!(
            res.results.iter().any(|h| h.id == expected),
            "en query '{query}' did not find {expected}: {:?}",
            res.results.iter().map(|h| &h.id).collect::<Vec<_>>()
        );
    }

    let _ = app
        .dispatch("settings.patch", json!({ "language": "ru" }))
        .await
        .expect("switch to ru");

    for (query, expected) in [
        ("подключить soundcloud", "account.soundcloud"),
        ("телеграм", "account.providers"),
        ("сменить аватар", "account.editProfile"),
        ("хэндл", "account.editProfile"),
    ] {
        let res: SettingsSearchView = serde_json::from_value(
            app.dispatch(
                "ui.settings_search",
                json!({ "query": query, "voice_visible": true }),
            )
            .await
            .expect("search ru account"),
        )
        .expect("parse ru account");
        assert!(
            res.results.iter().any(|h| h.id == expected),
            "ru query '{query}' did not find {expected}: {:?}",
            res.results.iter().map(|h| &h.id).collect::<Vec<_>>()
        );
    }
}

#[tokio::test]
async fn settings_mount_storage_and_sound_shell() {
    let fixture = common::start().await;
    let app = fixture.host.app();

    app.dispatch(
        "ui.settings_mount",
        json!({ "active": true, "page": "storage" }),
    )
    .await
    .expect("mount storage");
    let storage: SettingsStorageView = serde_json::from_value(
        app.dispatch("ui.settings_storage_refresh", Value::Null)
            .await
            .expect("refresh storage"),
    )
    .expect("parse storage");
    assert!(!storage.loading);
    assert_eq!(
        storage.total_bytes,
        storage.audio_bytes + storage.liked_bytes + storage.image_bytes + storage.video_bytes
    );
    assert!(app.store().get(UI_SETTINGS_STORAGE_KEY).is_some());

    let shell: ShellState = serde_json::from_value(
        app.dispatch("ui.open_sound_section", json!({ "section": "eq" }))
            .await
            .expect("open sound eq"),
    )
    .expect("parse shell");
    assert!(shell.sound_open);
    assert_eq!(shell.sound_section, SoundSection::Eq);

    let closed: ShellState = serde_json::from_value(
        app.dispatch("ui.close_overlay", Value::Null)
            .await
            .expect("close overlay"),
    )
    .expect("parse closed");
    assert!(!closed.sound_open);
    assert!(app.store().get(UI_SHELL_KEY).is_some());

    app.dispatch("ui.settings_mount", json!({ "active": false }))
        .await
        .expect("unmount");
}
