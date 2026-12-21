use crate::common;
use crate::storage_support as support;

use std::fs;
use std::time::Instant;

use common::{slice, subscribe};
use scd_opener::OpenAction;
use scd_storage::config::{self, LocationConfig};
use serde_json::{Value, json};
use support::{DEADLINE, StorageRig, next_ws, with_runtime, write_file};

#[test]
fn custom_root_and_cache_rpcs_work_over_http_and_ws() {
    with_runtime(|root, rt| {
        let app_root = root.join("app");
        let custom_root = root.join("external").join(scd_storage::ROOT_FOLDER);
        fs::create_dir_all(&app_root).unwrap();
        write_file(
            &custom_root.join("audio_liked/soundcloud_tracks_101.audio"),
            b"custom-liked-audio-bytes",
        );
        config::save(
            &config::config_path(&app_root),
            &LocationConfig {
                audio_root: Some(custom_root.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        write_file(&app_root.join("images/ab/sample-img"), b"0123456789");
        write_file(&app_root.join("cache/assets/sample-asset"), b"abcdef");
        write_file(
            &app_root.join(scd_chat::DIR).join("media/chat-item.image"),
            b"chat-media-bytes",
        );

        rt.block_on(async {
            let rig = StorageRig::start(&app_root, |_| {}).await;
            let cookie = rig.login().await;
            let mut socket = rig.socket(&cookie).await;
            let snapshot =
                subscribe(&mut socket, &[scd_storage::SLICE_KEY, sc_cache::SAVED_KEY]).await;
            let info = slice(&snapshot, scd_storage::SLICE_KEY);
            assert_eq!(info["is_default"], false);
            assert_eq!(info["path"], custom_root.display().to_string());
            assert_eq!(info["unavailable_path"], Value::Null);
            assert_eq!(info["relocating"], false);
            assert_eq!(
                slice(&snapshot, sc_cache::SAVED_KEY)["urns"],
                json!(["soundcloud:tracks:101"])
            );

            assert_eq!(
                rig.rpc_ok(&cookie, "storage.info", Value::Null).await,
                *info
            );
            assert_eq!(
                rig.rpc_ok(&cookie, "cache.liked_size", Value::Null).await,
                json!(b"custom-liked-audio-bytes".len())
            );
            assert_eq!(
                rig.rpc_ok(&cookie, "storage.open_folder", Value::Null)
                    .await,
                Value::Null
            );
            assert_eq!(
                *rig.opened.lock().unwrap(),
                vec![OpenAction::OpenDir(fs::canonicalize(&custom_root).unwrap())]
            );

            assert_eq!(
                rig.rpc_ok(&cookie, "image_cache.size", Value::Null).await,
                json!(16)
            );
            assert_eq!(
                rig.rpc_ok(
                    &cookie,
                    "image_cache.enforce_limit",
                    json!({ "limit_mb": 0 })
                )
                .await,
                json!(0)
            );
            assert_eq!(
                rig.rpc_ok(&cookie, "image_cache.clear", Value::Null).await,
                Value::Null
            );
            assert_eq!(
                rig.rpc_ok(&cookie, "image_cache.size", Value::Null).await,
                json!(0)
            );
            assert_eq!(
                rig.rpc_ok(&cookie, "chat.cache_size", Value::Null).await,
                json!(b"chat-media-bytes".len())
            );
        });
    });
}

#[test]
fn missing_root_fallback_and_stale_rescue_refreshes_cache_saved() {
    with_runtime(|root, rt| {
        let app_root = root.join("app");
        let drive_root = root.join("drive").join(scd_storage::ROOT_FOLDER);
        fs::create_dir_all(&app_root).unwrap();
        config::save(
            &config::config_path(&app_root),
            &LocationConfig {
                audio_root: Some(drive_root.clone()),
                ..Default::default()
            },
        )
        .unwrap();

        rt.block_on(async {
            let offline = StorageRig::start(&app_root, |_| {}).await;
            let cookie = offline.login().await;
            let mut socket = offline.socket(&cookie).await;
            let snapshot = subscribe(&mut socket, &[scd_storage::SLICE_KEY]).await;
            let info = slice(&snapshot, scd_storage::SLICE_KEY);
            assert_eq!(info["is_default"], true);
            assert_eq!(info["unavailable_path"], drive_root.display().to_string());
            write_file(
                &app_root.join("cache/audio_liked/soundcloud_tracks_202.audio"),
                b"saved-while-offline",
            );
        });

        fs::create_dir_all(&drive_root).unwrap();

        rt.block_on(async {
            let online = StorageRig::start(&app_root, |_| {}).await;
            let cookie = online.login().await;
            let mut socket = online.socket(&cookie).await;
            let snapshot =
                subscribe(&mut socket, &[scd_storage::SLICE_KEY, sc_cache::SAVED_KEY]).await;
            let info = slice(&snapshot, scd_storage::SLICE_KEY);
            assert_eq!(info["is_default"], false);
            assert_eq!(info["unavailable_path"], Value::Null);
            assert_eq!(info["path"], drive_root.display().to_string());

            let has_rescued = |val: &Value| {
                val["urns"]
                    .as_array()
                    .is_some_and(|urns| urns.iter().any(|u| u == "soundcloud:tracks:202"))
            };
            if !has_rescued(slice(&snapshot, sc_cache::SAVED_KEY)) {
                let start = Instant::now();
                loop {
                    assert!(start.elapsed() < DEADLINE, "rescued track never showed");
                    let msg = next_ws(&mut socket).await;
                    if msg["type"] == "slice"
                        && msg["key"] == sc_cache::SAVED_KEY
                        && has_rescued(&msg["value"])
                    {
                        break;
                    }
                }
            }
            assert!(
                drive_root
                    .join("audio_liked/soundcloud_tracks_202.audio")
                    .is_file()
            );
        });
    });
}

#[test]
fn relocate_and_restart_opens_moved_folder() {
    with_runtime(|root, rt| {
        let app_root = root.join("app");
        let pick_dir = root.join("moved");
        fs::create_dir_all(&app_root).unwrap();
        fs::create_dir_all(&pick_dir).unwrap();
        write_file(
            &app_root.join("cache/audio_liked/soundcloud_tracks_303.audio"),
            b"moved-audio",
        );

        let moved_root = pick_dir.join(scd_storage::ROOT_FOLDER);
        rt.block_on(async {
            let pick_answer = vec![pick_dir.clone()];
            let first = StorageRig::start(&app_root, move |setup| {
                setup.dialogs.runner = Some(common::picking(pick_answer));
            })
            .await;
            let cookie = first.login().await;
            let picked = first
                .rpc_ok(&cookie, "storage.pick_folder", Value::Null)
                .await;
            assert_eq!(picked["target_path"], moved_root.display().to_string());
            let relocated = first
                .rpc_ok(
                    &cookie,
                    "storage.relocate",
                    json!({ "target": picked["picked"], "move_files": true }),
                )
                .await;
            assert_eq!(relocated, moved_root.display().to_string());
        });

        rt.block_on(async {
            let second = StorageRig::start(&app_root, |_| {}).await;
            let cookie = second.login().await;
            let info = second.rpc_ok(&cookie, "storage.info", Value::Null).await;
            assert_eq!(info["path"], moved_root.display().to_string());
            assert_eq!(info["is_default"], false);
            second
                .rpc_ok(&cookie, "storage.open_folder", Value::Null)
                .await;
            assert_eq!(
                *second.opened.lock().unwrap(),
                vec![OpenAction::OpenDir(fs::canonicalize(&moved_root).unwrap())]
            );
        });
    });
}
