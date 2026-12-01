use std::fs;
use std::path::Path;

use sc_api::testing::app_builder;
use sc_app::App;
use sc_chat::ConvId;
use sc_store::Store;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::dock::{DockLayout, TABS_MAX, View};
use crate::{DIR, DOCK_KEY, DockHandle, home, register};

fn conv(n: u128) -> ConvId {
    Uuid::from_u128(n)
}

fn old_prefs(data: &Path, state: Value) {
    fs::create_dir_all(data).unwrap();
    let doc = json!({ "state": state, "version": 1 });
    fs::write(data.join("sc-chat-prefs.json"), doc.to_string()).unwrap();
}

fn app_in(root: &Path) -> (App, DockHandle) {
    let mut builder = app_builder(root);
    let store = Store::new(
        builder.config().data_dir.join("state"),
        builder.runtime().clone(),
    );
    let dock = register(&mut builder, &store).unwrap();
    (builder.build(), dock)
}

#[test]
fn the_chat_folder_sits_under_app_data_and_moves_to_local_only_when_asked() {
    let scratch = tempfile::tempdir().unwrap();
    let roaming = scratch.path().join("Roaming").join("app");
    let local = scratch.path().join("Local").join("app");
    assert_eq!(home(&roaming, None), roaming.join(DIR));
    assert!(!roaming.join(DIR).exists());

    let old = roaming.join(DIR);
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("chat.db"), b"keys").unwrap();
    assert_eq!(home(&roaming, Some(&local)), local.join(DIR));
    assert_eq!(fs::read(local.join(DIR).join("chat.db")).unwrap(), b"keys");
    assert!(!old.exists());
}

#[test]
fn the_dir_name_follows_the_build() {
    assert_eq!(
        DIR,
        if cfg!(debug_assertions) {
            "chat-dev"
        } else {
            "chat"
        }
    );
}

#[tokio::test]
async fn a_new_install_gets_the_default_dock_and_writes_it() {
    let root = tempfile::tempdir().unwrap();
    let (app, dock) = app_in(root.path());
    assert_eq!(dock.get(), DockLayout::default());
    let slice: DockLayout =
        serde_json::from_value(app.store().get(DOCK_KEY).unwrap().value.as_ref().clone()).unwrap();
    assert_eq!(slice, DockLayout::default());
    dock.flush().await.unwrap();
    assert!(root.path().join("data/state/chat-dock.json").exists());
}

#[tokio::test]
async fn the_old_prefs_are_imported_once_and_the_second_start_imports_nothing() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let state = |width: u32, tab: u128| {
        json!({
            "hotkey": "Alt+KeyX",
            "dockOpen": true,
            "dockWidth": width,
            "tabs": [conv(tab)],
            "active": conv(tab),
            "owner": "100"
        })
    };
    old_prefs(&data, state(400, 1));
    let (app, dock) = app_in(root.path());
    let first = dock.get();
    assert_eq!(first.hotkey, "Alt+KeyX");
    assert!(first.dock_open);
    assert_eq!(first.dock_width, 400);
    assert_eq!(first.tabs, vec![conv(1)]);
    assert_eq!(first.owner.as_deref(), Some("100"));
    dock.flush().await.unwrap();
    drop((app, dock));

    old_prefs(&data, state(480, 2));
    let (_app, again) = app_in(root.path());
    assert_eq!(again.get(), first);
}

#[tokio::test]
async fn a_start_without_old_prefs_stays_default_even_if_they_appear_later() {
    let root = tempfile::tempdir().unwrap();
    let (app, dock) = app_in(root.path());
    dock.flush().await.unwrap();
    drop((app, dock));
    old_prefs(
        &root.path().join("data"),
        json!({ "dockWidth": 450, "dockOpen": true }),
    );
    let (_app, again) = app_in(root.path());
    assert_eq!(again.get(), DockLayout::default());
}

#[tokio::test]
async fn rpc_changes_the_slice_and_survives_a_restart() {
    let root = tempfile::tempdir().unwrap();
    let (app, dock) = app_in(root.path());
    app.dispatch("chat.dock_hotkey", json!({ "hotkey": " Ctrl+KeyK " }))
        .await
        .unwrap();
    app.dispatch("chat.dock_width", json!({ "width": 900.0 }))
        .await
        .unwrap();
    app.dispatch("chat.dock_show", json!({ "view": conv(7).to_string() }))
        .await
        .unwrap();
    let live: DockLayout =
        serde_json::from_value(app.store().get(DOCK_KEY).unwrap().value.as_ref().clone()).unwrap();
    assert_eq!(live.hotkey, "Ctrl+KeyK");
    assert_eq!(live.dock_width, 480);
    assert!(live.dock_open);
    assert_eq!(live.tabs, vec![conv(7)]);
    assert_eq!(live.active, conv(7).to_string());
    let bad = app
        .dispatch("chat.dock_show", json!({ "view": "elsewhere" }))
        .await;
    assert!(bad.is_err());
    dock.flush().await.unwrap();
    drop((app, dock));
    let (_app, again) = app_in(root.path());
    assert_eq!(again.get(), live);
}

#[test]
fn tabs_keep_the_newest_four_and_a_closed_active_tab_returns_to_the_list() {
    let mut dock = DockLayout::default();
    for n in 1..=6 {
        dock.show(View::Conv(conv(n)));
    }
    assert_eq!(dock.tabs.len(), TABS_MAX);
    assert_eq!(dock.tabs[0], conv(6));
    assert_eq!(dock.active, conv(6).to_string());
    dock.close_tab(conv(6));
    assert_eq!(dock.active, "list");
    dock.show(View::Room);
    assert_eq!(dock.active, "room");
    dock.show(View::Conv(conv(5)));
    dock.set_tabs(vec![conv(3), conv(3), conv(4)]);
    assert_eq!(dock.tabs, vec![conv(3), conv(4)]);
    assert_eq!(dock.active, "list");
}

#[test]
fn a_new_owner_clears_the_tabs_and_the_same_owner_keeps_them() {
    let mut dock = DockLayout::default();
    dock.claim("100");
    dock.show(View::Conv(conv(1)));
    dock.claim("100");
    assert_eq!(dock.tabs, vec![conv(1)]);
    dock.claim("200");
    assert!(dock.tabs.is_empty());
    assert_eq!(dock.active, "list");
    assert_eq!(dock.owner.as_deref(), Some("200"));
}

#[test]
fn width_ignores_garbage_and_hotkey_ignores_blank() {
    let mut dock = DockLayout::default();
    dock.set_width(f64::NAN);
    dock.set_width(100.0);
    assert_eq!(dock.dock_width, 320);
    dock.set_hotkey("   ");
    assert_eq!(dock.hotkey, "Alt+KeyC");
}
