use crate::common;

use scd_settings::DesktopSettings;
use serde_json::{Value, json};

use common::test_app;

async fn call(app: &sc_app::App, method: &str, args: Value) -> Result<DesktopSettings, String> {
    match app.dispatch(method, args).await {
        Ok(value) => Ok(serde_json::from_value(value).unwrap()),
        Err(err) => Err(err.message),
    }
}

fn playlist(urn: &str, title: &str) -> Value {
    json!({"urn": urn, "title": title, "artwork_url": null})
}

fn artist(id: &str, name: &str) -> Value {
    json!({"id": id, "name": name, "avatar_url": null, "path": format!("/a/{id}")})
}

#[tokio::test]
async fn theme_setters_follow_the_old_store() {
    let (_dir, app, _handle) = test_app();
    let next = call(
        &app,
        "settings.desktop_set_theme_preset",
        json!({"preset": "neon"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#bf5af2");
    assert_eq!(next.bg_primary, "#08060f");
    let next = call(
        &app,
        "settings.desktop_set_accent_color",
        json!({"color": "#00FF00"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#00ff00");
    assert_eq!(serde_json::to_value(next.theme_preset).unwrap(), "custom");
    let next = call(
        &app,
        "settings.desktop_set_theme_preset",
        json!({"preset": "dark"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#ffffff");
    let next = call(
        &app,
        "settings.desktop_set_bg_primary",
        json!({"color": "#101010"}),
    )
    .await
    .unwrap();
    assert_eq!(next.bg_primary, "#101010");
    assert_eq!(serde_json::to_value(next.theme_preset).unwrap(), "custom");
    let err = call(
        &app,
        "settings.desktop_set_accent_color",
        json!({"color": "green"}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("#rrggbb"), "{err}");

    let next = call(
        &app,
        "settings.desktop_set_perf_mode",
        json!({"mode": "light"}),
    )
    .await
    .unwrap();
    assert!(next.perf_mode_user_set);

    call(
        &app,
        "settings.desktop_patch",
        json!({"scheme": "white", "cover_tint": true, "background_image": "x.png", "sidebar_collapsed": true}),
    )
    .await
    .unwrap();
    let next = call(&app, "settings.desktop_reset_theme", Value::Null)
        .await
        .unwrap();
    assert_eq!(next.accent_color, "#ff5500");
    assert!(!next.cover_tint);
    assert_eq!(next.background_image, "");
    assert!(next.sidebar_collapsed);
    assert!(next.perf_mode_user_set);

    call(
        &app,
        "settings.desktop_patch",
        json!({"cover_accent": true, "cover_tint": true}),
    )
    .await
    .unwrap();
    let next = call(
        &app,
        "settings.desktop_set_accent_color",
        json!({"color": "#112233"}),
    )
    .await
    .unwrap();
    assert!(!next.cover_accent);
    assert!(next.cover_tint);

    let next = call(
        &app,
        "settings.desktop_set_bg_primary",
        json!({"color": "#050607"}),
    )
    .await
    .unwrap();
    assert!(!next.cover_tint);

    call(
        &app,
        "settings.desktop_patch",
        json!({"cover_accent": true, "cover_tint": true}),
    )
    .await
    .unwrap();
    let next = call(
        &app,
        "settings.desktop_set_theme_preset",
        json!({"preset": "neon"}),
    )
    .await
    .unwrap();
    assert!(!next.cover_accent);
    assert!(!next.cover_tint);
}

#[tokio::test]
async fn sidebar_and_columns() {
    let (_dir, app, _handle) = test_app();
    let next = call(&app, "settings.desktop_toggle_sidebar", Value::Null)
        .await
        .unwrap();
    assert!(next.sidebar_collapsed);
    let next = call(&app, "settings.desktop_toggle_sidebar", Value::Null)
        .await
        .unwrap();
    assert!(!next.sidebar_collapsed);

    let next = call(
        &app,
        "settings.desktop_set_track_column",
        json!({"id": "size", "width": 99.6}),
    )
    .await
    .unwrap();
    assert_eq!(next.track_columns.size, Some(100));
    let next = call(
        &app,
        "settings.desktop_set_track_column",
        json!({"id": "size", "width": null}),
    )
    .await
    .unwrap();
    assert_eq!(next.track_columns.size, None);
}

#[tokio::test]
async fn pins_keep_the_old_order_rules() {
    let (_dir, app, _handle) = test_app();
    for (urn, title) in [("p1", "one"), ("p2", "two"), ("p3", "three")] {
        call(
            &app,
            "settings.desktop_pin_playlist",
            json!({"playlist": playlist(urn, title)}),
        )
        .await
        .unwrap();
    }
    let next = call(
        &app,
        "settings.desktop_pin_playlist",
        json!({"playlist": playlist("p1", "uno")}),
    )
    .await
    .unwrap();
    let urns: Vec<_> = next
        .pinned_playlists
        .iter()
        .map(|p| p.urn.as_str())
        .collect();
    assert_eq!(urns, ["p1", "p3", "p2"]);
    assert_eq!(next.pinned_playlists[0].title, "uno");

    let next = call(
        &app,
        "settings.desktop_rename_pinned_playlist",
        json!({"urn": "p2", "title": "dos"}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_playlists[2].title, "dos");

    let next = call(
        &app,
        "settings.desktop_reorder_pinned_playlists",
        json!({"urns": ["p2", "p2", "zzz", "p1"]}),
    )
    .await
    .unwrap();
    let urns: Vec<_> = next
        .pinned_playlists
        .iter()
        .map(|p| p.urn.as_str())
        .collect();
    assert_eq!(urns, ["p2", "p1", "p3"]);

    let next = call(
        &app,
        "settings.desktop_unpin_playlist",
        json!({"urn": "p1"}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_playlists.len(), 2);

    call(
        &app,
        "settings.desktop_pin_artist",
        json!({"artist": artist("a1", "A")}),
    )
    .await
    .unwrap();
    call(
        &app,
        "settings.desktop_pin_artist",
        json!({"artist": artist("a2", "B")}),
    )
    .await
    .unwrap();
    let next = call(
        &app,
        "settings.desktop_refresh_pinned_artist",
        json!({"artist": artist("a1", "A2")}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_artists[0].name, "B");
    assert_eq!(next.pinned_artists[1].name, "A2");
    let next = call(
        &app,
        "settings.desktop_refresh_pinned_artist",
        json!({"artist": artist("a9", "X")}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_artists.len(), 2);
    let next = call(&app, "settings.desktop_unpin_artist", json!({"id": "a2"}))
        .await
        .unwrap();
    assert_eq!(next.pinned_artists.len(), 1);
}
