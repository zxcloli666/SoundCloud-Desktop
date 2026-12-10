use crate::common;

use std::fs;
use std::time::Duration;

use sc_app::Change;
use scd_boot::ShellCommand;
use scd_host::UI_SETTINGS_RELOCATE_KEY;
use serde_json::{Value, json};
use tempfile::TempDir;

const WAIT: Duration = Duration::from_secs(15);

fn relocate_of(fixture: &common::Fixture) -> Value {
    (*fixture
        .host
        .app()
        .store()
        .get(UI_SETTINGS_RELOCATE_KEY)
        .unwrap()
        .value)
        .clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_relocate_flow_moves_files_reports_progress_and_restarts() {
    let target_dir = TempDir::new().unwrap();
    let picked = target_dir.path().to_path_buf();
    let pick_answer = vec![picked.clone()];
    let fixture = common::start_custom(
        |dir| {
            let audio = dir.join("cache/audio");
            fs::create_dir_all(&audio).unwrap();
            for i in 0..240 {
                fs::write(
                    audio.join(format!("soundcloud_tracks_{i}.audio")),
                    vec![b'x'; 2048],
                )
                .unwrap();
            }
        },
        move |setup| {
            setup.dialogs.runner = Some(common::picking(pick_answer));
        },
    )
    .await;
    let cookie = fixture.login().await;
    let mut shell_rx = fixture.host.shell_commands();
    let mut bus = fixture.host.app().store().bus().subscribe();

    assert_eq!(relocate_of(&fixture)["phase"], "idle");
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.settings_storage_pick", Value::Null)
            .await,
        true
    );
    let confirm = relocate_of(&fixture);
    assert_eq!(confirm["open"], true);
    assert_eq!(confirm["phase"], "confirm");
    assert_eq!(confirm["busy"], false);
    assert_eq!(
        confirm["displayTarget"],
        picked.join(scd_storage::ROOT_FOLDER).display().to_string()
    );

    fixture
        .rpc(&cookie, "ui.settings_storage_cancel", Value::Null)
        .await;
    assert_eq!(relocate_of(&fixture)["open"], false);
    assert_eq!(relocate_of(&fixture)["phase"], "idle");

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.settings_storage_pick", Value::Null)
            .await,
        true
    );
    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.settings_storage_confirm",
                json!({ "moveFiles": true }),
            )
            .await,
        true
    );

    let done = relocate_of(&fixture);
    assert_eq!(done["open"], true);
    assert_eq!(done["phase"], "restarting");
    assert_eq!(done["busy"], true);
    assert_eq!(done["error"], Value::Null);

    let cmd = tokio::time::timeout(WAIT, shell_rx.recv())
        .await
        .expect("restart command")
        .expect("shell channel open");
    assert!(matches!(cmd, ShellCommand::Restart));

    let mut saw_moving = false;
    let mut saw_progress_bytes = false;
    while let Ok(msg) = bus.try_recv() {
        if let Change::Slice(slice) = msg
            && slice.key.as_ref() == UI_SETTINGS_RELOCATE_KEY
        {
            if slice.value["phase"] == "moving" {
                saw_moving = true;
            }
            if slice.value["progress"]["totalBytes"]
                .as_u64()
                .is_some_and(|b| b > 0)
            {
                saw_progress_bytes = true;
            }
        }
    }
    assert!(saw_moving);
    assert!(saw_progress_bytes);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_relocate_hidden_publishes_zero_and_restores_same_state_on_show() {
    let target_dir = TempDir::new().unwrap();
    let picked = target_dir.path().to_path_buf();
    let pick_answer = vec![picked.clone()];
    let fixture = common::start_custom(
        |dir| {
            let audio = dir.join("cache/audio");
            fs::create_dir_all(&audio).unwrap();
            for i in 0..120 {
                fs::write(
                    audio.join(format!("soundcloud_tracks_{i}.audio")),
                    vec![b'y'; 2048],
                )
                .unwrap();
            }
        },
        move |setup| {
            setup.dialogs.runner = Some(common::picking(pick_answer));
        },
    )
    .await;
    let cookie = fixture.login().await;

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.settings_storage_pick", Value::Null)
            .await,
        true
    );

    fixture.host.set_surface("main", false);
    tokio::time::timeout(WAIT, async {
        while fixture.host.app().drawing() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("hidden");
    tokio::time::sleep(Duration::from_millis(40)).await;

    let mut bus = fixture.host.app().store().bus().subscribe();
    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.settings_storage_confirm",
                json!({ "moveFiles": true }),
            )
            .await,
        true
    );

    let mut hidden_publishes = 0usize;
    while let Ok(msg) = bus.try_recv() {
        match msg {
            Change::Slice(s)
                if s.key.as_ref() == UI_SETTINGS_RELOCATE_KEY
                    || s.key.as_ref() == scd_storage::SLICE_KEY =>
            {
                hidden_publishes += 1;
            }
            Change::Event(ev) if ev.name.as_ref() == scd_storage::PROGRESS_EVENT => {
                hidden_publishes += 1;
            }
            _ => {}
        }
    }
    assert_eq!(hidden_publishes, 0);

    fixture.host.set_surface("main", true);
    tokio::time::timeout(WAIT, async {
        loop {
            if relocate_of(&fixture)["phase"] == "restarting" {
                break;
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
    })
    .await
    .expect("restarting synced on show");
    let loc = (*fixture
        .host
        .app()
        .store()
        .get(scd_storage::SLICE_KEY)
        .unwrap()
        .value)
        .clone();
    assert_eq!(
        loc["pendingPath"],
        picked.join(scd_storage::ROOT_FOLDER).display().to_string()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_relocate_error_stays_in_confirm_with_typed_error() {
    let fixture = common::start_custom(
        |_| {},
        |setup| {
            let same = setup.cache_dir.clone();
            setup.dialogs.runner = Some(common::picking(vec![same]));
        },
    )
    .await;
    let cookie = fixture.login().await;

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.settings_storage_pick", Value::Null)
            .await,
        true
    );
    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.settings_storage_confirm",
                json!({ "moveFiles": true }),
            )
            .await,
        false
    );
    let view = relocate_of(&fixture);
    assert_eq!(view["open"], true);
    assert_eq!(view["phase"], "confirm");
    assert_eq!(view["busy"], false);
    assert_eq!(view["error"], "nested");
}
