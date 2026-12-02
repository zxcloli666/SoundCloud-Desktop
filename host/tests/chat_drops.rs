mod common;
#[path = "chat_support/mod.rs"]
mod support;

use std::fs;
use std::time::Duration;

use common::media_files::minimal_png;
use common::{next, next_slice, subscribe};
use sc_auth::Auth;
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{COMPOSE_FAMILY, Chat, DROP_EVENT, DROP_KEY, STATUS_KEY};
use sc_import::STATE_KEY as IMPORT_STATE_KEY;
use sc_local::IMPORT_KEY as LOCAL_IMPORT_KEY;
use serde_json::{Value, json};

use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, user};

const WAIT: Duration = Duration::from_secs(30);
const LIST_TEXT: &str = "Artist One - First Song\nArtist Two - Second Song\n";

fn silent_mp3_bytes() -> Vec<u8> {
    let mut frame = vec![0u8; 417];
    frame[0..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x00]);
    let mut out = Vec::with_capacity(frame.len() * 4);
    for _ in 0..4 {
        out.extend_from_slice(&frame);
    }
    out
}

async fn wait_slice(host: &scd_host::Host, key: &str, done: impl Fn(&Value) -> bool) -> Value {
    let read = || {
        host.app()
            .store()
            .get(key)
            .map(|found| (*found.value).clone())
    };
    let mut changes = host.app().store().bus().subscribe();
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let now = read();
        if let Some(value) = now.as_ref()
            && done(value)
        {
            return value.clone();
        }
        if tokio::time::timeout_at(deadline, changes.recv())
            .await
            .is_err()
        {
            panic!("{key} never reached expected state: {now:?}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mixed_drop_attaches_png_to_open_chat_and_keeps_mp3_for_local_and_list_for_import() {
    let stack = Stack::start().await;
    let origin = stack.origin.base.clone();
    let pin = stack.origin.pin();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
        },
    )
    .await;

    let first = conv(1);
    let conv_id = first.id;
    let chat = fixture.host.app().state::<Chat>().clone();
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);

    fixture
        .host
        .app()
        .state::<Auth>()
        .set_session(TOKEN)
        .await
        .unwrap();
    let status = wait_slice(&fixture.host, STATUS_KEY, |s| s["phase"] == "ready").await;
    assert_eq!(status["user"], ME);

    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(
            conv_id,
            3,
            vec![post_from(conv_id, 3, PEER, "hello there")],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("initial message applied").await;

    let cookie = fixture.login().await;
    fixture
        .rpc(&cookie, "chat.open", json!({ "conv": conv_id }))
        .await;
    wait_slice(&fixture.host, STATUS_KEY, |s| {
        s["nav"]["view"] == "thread" && s["nav"]["conv"] == json!(conv_id)
    })
    .await;

    let compose_key = format!("{COMPOSE_FAMILY}{conv_id}");
    let mut socket = fixture.socket(&cookie).await;
    subscribe(
        &mut socket,
        &[
            DROP_KEY,
            DROP_EVENT,
            &compose_key,
            LOCAL_IMPORT_KEY,
            IMPORT_STATE_KEY,
        ],
    )
    .await;

    let drop_dir = fixture.dir.path().join("dropped");
    fs::create_dir_all(&drop_dir).unwrap();
    let png = drop_dir.join("shot.png");
    let mp3 = drop_dir.join("song.mp3");
    let list = drop_dir.join("mix.txt");
    let m3u = drop_dir.join("queue.m3u");
    fs::write(&png, minimal_png()).unwrap();
    fs::write(&mp3, silent_mp3_bytes()).unwrap();
    fs::write(&list, LIST_TEXT).unwrap();
    fs::write(&m3u, "#EXTM3U\n#EXTINF:10,Artist - Song\nsong.mp3\n").unwrap();

    fixture.host.drag_enter(std::slice::from_ref(&png));
    let drop = next_slice(&mut socket, DROP_KEY).await;
    assert_eq!(drop["conv"], json!(conv_id));
    assert_eq!(drop["images"], 1);
    assert_eq!(drop["other"], 0);
    assert_eq!(drop["look"], "open");
    assert_eq!(drop["left"], 10);

    fixture.host.drag_leave();
    let cleared = next_slice(&mut socket, DROP_KEY).await;
    assert_eq!(cleared["look"], "none");
    assert_eq!(cleared["images"], 0);

    fixture.host.drop_paths(vec![png, mp3, list, m3u]);

    let deadline = tokio::time::Instant::now() + WAIT;
    let mut notice: Option<Value> = None;
    let mut attached_id: Option<String> = None;
    let mut compose_attachments: Option<Vec<String>> = None;
    let mut local_added = false;
    let mut import_opened = false;

    while notice.is_none() || compose_attachments.is_none() || !local_added || !import_opened {
        let message = tokio::time::timeout_at(deadline, next(&mut socket))
            .await
            .expect("timed out waiting for mixed drop results");
        match message["type"].as_str() {
            Some("event") if message["name"] == DROP_EVENT => {
                let payload = message["payload"].clone();
                assert_eq!(payload["kind"], "attached", "{payload}");
                assert_eq!(payload["conv"], json!(conv_id));
                let added = payload["attached"]["added"].as_array().unwrap();
                assert_eq!(added.len(), 1, "{payload}");
                assert!(
                    payload["attached"]["skipped"]
                        .as_array()
                        .unwrap()
                        .is_empty(),
                    "{payload}"
                );
                attached_id = Some(added[0].as_str().unwrap().to_owned());
                notice = Some(payload);
            }
            Some("slice") if message["key"] == compose_key => {
                let ids: Vec<String> = message["value"]["attachments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect();
                if !ids.is_empty() {
                    compose_attachments = Some(ids);
                }
            }
            Some("slice") if message["key"] == LOCAL_IMPORT_KEY => {
                let last = &message["value"]["last"];
                if last["outcome"] == "added" && last["addedIds"].as_array().unwrap().len() == 1 {
                    local_added = true;
                }
            }
            Some("slice")
                if message["key"] == IMPORT_STATE_KEY
                    && message["value"]["dialogOpen"] == true
                    && message["value"]["prefill"]
                        == json!({ "tab": "text", "value": LIST_TEXT }) =>
            {
                import_opened = true;
            }
            _ => {}
        }
    }

    assert_eq!(compose_attachments.unwrap(), vec![attached_id.unwrap()]);
}
