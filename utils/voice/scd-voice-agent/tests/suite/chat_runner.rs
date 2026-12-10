use crate::common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::chat::{RecordedSink, command as cmd};
use common::port::fake;
use common::sse::{FakeChat, SSE_HEAD, Step, http_reply};
use sc_api::testing::{endpoints, net};
use sc_api::{Api, Session};
use scd_voice_agent::chat::{ChatSession, Patience, SessionDeps};
use scd_voice_agent::{
    Deps, Island, Port, Runner, Shown, VoiceChat, VoiceIsland, VoiceReply, VoiceSource, VoiceUndo,
};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn runner_refusal_triggers_reread_and_full_turn_learns_readings_and_writes_history() {
    let dir = tempfile::tempdir().unwrap();
    let server = FakeChat::start(vec![
        http_reply(
            "429 Too Many Requests",
            "application/json",
            r#"{"statusCode":429,"code":"voice_chat_limited"}"#,
        ),
        vec![
            Step::send(SSE_HEAD),
            Step::sse("action", &json!({ "name": "pause", "args": {} })),
            Step::sse("say", &json!({ "text": "Поставила " })),
            Step::sse("say", &json!({ "text": "Muse", "spoken": "мьюз" })),
            Step::sse("say", &json!({ "text": " на паузу." })),
            Step::sse("done", &json!({})),
        ],
    ])
    .await;

    let slots = Arc::new(Mutex::new(None));
    let grab = slots.clone();
    let started = common::start_with(dir.path(), sc_settings::Language::Ru, move |builder| {
        let island = builder.slice("f.island", VoiceIsland::default());
        let undo = builder.slice("f.undo", None::<VoiceUndo>);
        let reply = builder.slice("f.reply", VoiceReply::default());
        let chat = builder.slice("f.chat", VoiceChat::default());
        *grab.lock().unwrap() = Some((island, undo, reply, chat));
        None
    });
    let (island_s, undo_s, reply_s, chat_s) = slots.lock().unwrap().take().unwrap();
    let island = Island::new(
        island_s,
        tokio::runtime::Handle::current(),
        Arc::new(|| common::NOW),
        Arc::new(|| {}),
    );
    let api = Api::new(
        net(dir.path()),
        endpoints(&server.base, &server.base, "http://127.0.0.1:9"),
    );
    api.set_session(Some(Session {
        token: "tok".into(),
        premium: true,
    }));
    let sink = Arc::new(RecordedSink::default());
    sink.reread_ok.store(true, Ordering::SeqCst);
    let port = fake();
    let session = Arc::new(ChatSession::new(SessionDeps {
        api,
        voice: started.voice.clone(),
        port: port.clone(),
        sink: sink.clone(),
        island: island.clone(),
        reply: Shown::new(reply_s),
        chat: Shown::new(chat_s),
        star: Arc::new(AtomicBool::new(true)),
        patience: Patience::default(),
        rt: tokio::runtime::Handle::current(),
    }));
    let runner = Arc::new(Mutex::new(Runner::new(Deps {
        port: port.clone(),
        voice: started.voice.clone(),
        island,
        undo: Shown::new(undo_s),
        sink: sink.clone(),
        source: |_| VoiceSource::Button,
        chat: Some(session.clone()),
    })));

    let r1 = runner.clone();
    tokio::task::spawn_blocking(move || {
        r1.lock().unwrap().handle(&cmd("none", "как дела", false));
    })
    .await
    .unwrap();
    assert_eq!(*sink.rereads.lock().unwrap(), ["c1"]);
    assert!(sink.done.lock().unwrap().is_empty());

    let r2 = runner.clone();
    tokio::task::spawn_blocking(move || {
        let mut reread_cmd = cmd("none", "как дела", true);
        reread_cmd.id = "c1-reread".into();
        r2.lock().unwrap().handle(&reread_cmd);
    })
    .await
    .unwrap();
    assert!(
        sink.done.lock().unwrap()[0]
            .1
            .speech
            .contains("много вопросов подряд")
    );

    let r3 = runner.clone();
    tokio::task::spawn_blocking(move || {
        let mut turn_cmd = cmd("none", "поставь на паузу", false);
        turn_cmd.id = "c2".into();
        r3.lock().unwrap().handle(&turn_cmd);
    })
    .await
    .unwrap();
    assert!(!port.view().playing);
    assert_eq!(started.slice("f.reply")["done"], true);
    assert_eq!(started.slice("f.reply")["text"], "Поставила Muse на паузу.");
    assert_eq!(started.slice("f.chat")["phase"], "done");
    assert_eq!(started.slice("f.island")["view"]["kind"], "chat");
    assert_eq!(started.slice("f.island")["view"]["phase"], "done");
    assert_eq!(started.slice("f.island")["view"]["undo"], "c2");
    let readings = started.voice.readings();
    assert!(
        readings
            .iter()
            .any(|r| r.name == "muse" && r.said == "мьюз")
    );
    let rows = started.voice.history();
    assert_eq!(rows[0].id, "c2");
    assert_eq!(rows[0].result, scd_voice_agent::VoiceRowResult::Replied);
    let row_reply = rows[0].reply.as_ref().unwrap();
    assert_eq!(row_reply.text, "Поставила Muse на паузу.");
    assert_eq!(row_reply.marks.len(), 1);
    assert_eq!(row_reply.marks[0].tool, "pause");
    session.shutdown();
}
