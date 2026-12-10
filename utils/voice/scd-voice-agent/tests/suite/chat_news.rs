use crate::common;

use std::time::Duration;

use common::news::{NewsRig, sample_index};
use common::tools::{FakeNotes, run_one};
use sc_app::Change;
use sc_settings::Language;
use scd_voice_agent::{OPEN_NEWS_EVENT, Registry, Stack};
use serde_json::json;

#[tokio::test]
async fn latest_news_and_open_news_work_against_real_sc_news() {
    let rig = NewsRig::start(true, Some(sample_index()));
    let bridge = rig.bridge();
    let registry = Registry::for_port(&bridge);
    assert!(registry.names().contains(&"open_news"));
    assert!(registry.names().contains(&"latest_news"));

    let notes = FakeNotes::default();
    let mut stack = Stack::default();
    let (en_run, ..) = run_one(
        &registry,
        &bridge,
        &notes,
        &mut stack,
        "latest_news",
        json!({}),
    );
    assert!(en_run.returns);
    assert_eq!(en_run.result["ok"], true);
    assert_eq!(en_run.result["id"], "newest-post");
    assert_eq!(en_run.result["title"], "New Wave release");
    assert_eq!(
        en_run.result["text"],
        "Highlights\nTry New Wave and read the guide."
    );
    assert_eq!(en_run.result["unread"], 2);

    rig.settings
        .update(|s| {
            s.language = Language::Ru;
            Ok(())
        })
        .unwrap();
    for _ in 0..200 {
        if rig
            .news
            .as_ref()
            .unwrap()
            .feed()
            .items
            .last()
            .is_some_and(|item| item.title == "Новая волна")
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let (ru_run, ..) = run_one(
        &registry,
        &bridge,
        &notes,
        &mut stack,
        "latest_news",
        json!({}),
    );
    assert_eq!(ru_run.result["ok"], true);
    assert_eq!(ru_run.result["title"], "Новая волна");
    assert_eq!(
        ru_run.result["text"],
        "Главное\nПопробуй Новую волну и открой справку."
    );

    let mut bus = rig.app.store().bus().subscribe();
    let (open_run, ..) = run_one(
        &registry,
        &bridge,
        &notes,
        &mut stack,
        "open_news",
        json!({}),
    );
    assert_eq!(open_run.result, json!({ "ok": true }));
    assert!(!open_run.returns);

    let event = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if let Ok(Change::Event(msg)) = bus.recv().await
                && msg.name.as_ref() == OPEN_NEWS_EVENT
            {
                return msg;
            }
        }
    })
    .await
    .expect("voice.open_news event emitted");
    assert_eq!(*event.payload, serde_json::Value::Null);

    let (bad, ..) = run_one(
        &registry,
        &bridge,
        &notes,
        &mut stack,
        "latest_news",
        json!({ "extra": 1 }),
    );
    assert_eq!(
        bad.result,
        json!({ "ok": false, "reason": "bad_args:extra" })
    );
}

#[tokio::test]
async fn news_tools_handle_empty_feed_and_missing_news_module() {
    let empty_rig = NewsRig::start(true, None);
    let empty_bridge = empty_rig.bridge();
    let registry = Registry::for_port(&empty_bridge);
    let notes = FakeNotes::default();
    let mut stack = Stack::default();
    let (empty_run, ..) = run_one(
        &registry,
        &empty_bridge,
        &notes,
        &mut stack,
        "latest_news",
        json!({}),
    );
    assert_eq!(
        empty_run.result,
        json!({ "ok": false, "reason": "no_news" })
    );
    assert!(empty_run.returns);

    let no_news_rig = NewsRig::start(false, None);
    let no_news_bridge = no_news_rig.bridge();
    let filtered = Registry::for_port(&no_news_bridge);
    assert!(!filtered.names().contains(&"open_news"));
    assert!(!filtered.names().contains(&"latest_news"));

    let standard = Registry::standard();
    let (unavail, ..) = run_one(
        &standard,
        &no_news_bridge,
        &notes,
        &mut stack,
        "open_news",
        json!({}),
    );
    assert_eq!(
        unavail.result,
        json!({ "ok": false, "reason": "unavailable" })
    );
}
