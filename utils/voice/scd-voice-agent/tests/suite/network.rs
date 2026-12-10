use crate::common;

use std::io::Cursor;
use std::sync::{Arc, Mutex, RwLock};

use audiopus::coder::Encoder;
use audiopus::{Application, Channels, SampleRate};
use common::http::{Request, Response, serve};
use ogg::{PacketWriteEndInfo, PacketWriter};
use sc_api::Api;
use scd_voice_agent::{ApiCatalog, ApiServer};
use serde_json::json;
use voice_engine::{Ask, Catalog, Said, Server};
use voice_nlu::{Kind, Variant};
use voice_resolve::Library;

const FRAME: usize = 960;
const SPOKEN: usize = 9_000;
const SERIAL: u32 = 7;

fn ogg() -> Vec<u8> {
    let encoder = Encoder::new(SampleRate::Hz48000, Channels::Mono, Application::Audio).unwrap();
    let pre_skip = encoder.lookahead().unwrap() as u16;
    let end = pre_skip as usize + SPOKEN;
    let mut writer = PacketWriter::new(Cursor::new(Vec::new()));
    let mut head = b"OpusHead".to_vec();
    head.extend([1, 1]);
    head.extend(pre_skip.to_le_bytes());
    head.extend(48_000u32.to_le_bytes());
    head.extend([0, 0, 0]);
    let page = PacketWriteEndInfo::EndPage;
    writer.write_packet(head, SERIAL, page, 0).unwrap();
    let mut tags = b"OpusTags".to_vec();
    tags.extend([0; 8]);
    writer.write_packet(tags, SERIAL, page, 0).unwrap();
    let frames = end.div_ceil(FRAME);
    for index in 0..frames {
        let pcm: Vec<f32> = (index * FRAME..(index + 1) * FRAME)
            .map(|at| (std::f32::consts::TAU * 440.0 * at as f32 / 48_000.0).sin() * 0.5)
            .collect();
        let mut data = vec![0u8; 4000];
        let made = encoder.encode_float(&pcm, &mut data).unwrap();
        data.truncate(made);
        let (info, granule) = if index + 1 == frames {
            (PacketWriteEndInfo::EndStream, end)
        } else {
            (PacketWriteEndInfo::NormalPacket, (index + 1) * FRAME)
        };
        writer
            .write_packet(data, SERIAL, info, granule as u64)
            .unwrap();
    }
    writer.into_inner().into_inner()
}

fn api(base: &str) -> (Api, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let net = sc_api::testing::net(dir.path());
    let api = Api::new(net, sc_api::testing::endpoints(base, base, base));
    api.set_session(Some(sc_api::Session {
        token: "token".into(),
        premium: true,
    }));
    (api, dir)
}

async fn say(api: Api, wanted: impl Fn() -> bool + Send + 'static) -> Result<Said, String> {
    let server = ApiServer {
        api,
        rt: tokio::runtime::Handle::current(),
    };
    tokio::task::spawn_blocking(move || {
        let ask = Ask {
            voice: "loli",
            text: "Ставлю на паузу.",
            kept: true,
        };
        server.say(&ask, &wanted)
    })
    .await
    .unwrap()
}

fn error(status: u16, code: &str) -> Response {
    Response::json(
        status,
        &json!({"code": code, "error": "Reason"}).to_string(),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clip_answer_carries_the_revision_and_the_decoded_audio() {
    let clip = ogg();
    let served = serve(move |_: &Request| {
        Response::new(200, clip.clone())
            .header("content-type", "audio/ogg")
            .header("x-voice-revision", "7")
    })
    .await;
    let (api, _dir) = api(&served.base);
    let said = say(api, || true).await.unwrap();
    assert_eq!(said.revision.as_deref(), Some("7"));
    assert_eq!(said.clip.rate, 24_000);
    assert_eq!(said.clip.samples.len(), SPOKEN / 2);
    let hit = &served.hits()[0];
    assert_eq!(hit.route(), "/voice/speak");
    assert_eq!(hit.header("accept"), Some("audio/ogg"));
    let sent: serde_json::Value = serde_json::from_slice(&hit.body).unwrap();
    assert_eq!(
        sent,
        json!({"voice": "loli", "text": "Ставлю на паузу.", "keep": true})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_ticket_is_polled_until_the_clip_is_ready() {
    let clip = ogg();
    let polls = Arc::new(Mutex::new(0usize));
    let seen = polls.clone();
    let served = serve(move |request: &Request| {
        if request.method == "POST" {
            return Response::json(202, r#"{"id":"abc-1"}"#);
        }
        let mut polls = seen.lock().unwrap();
        *polls += 1;
        if *polls < 3 {
            Response::new(204, "")
        } else {
            Response::new(200, clip.clone()).header("x-voice-revision", "9")
        }
    })
    .await;
    let (api, _dir) = api(&served.base);
    let said = say(api, || true).await.unwrap();
    assert_eq!(said.revision.as_deref(), Some("9"));
    assert_eq!(served.count("/voice/speak/abc-1"), 3);
    assert_eq!(served.count("/voice/speak"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn refusals_carry_their_codes_and_strangers_the_status() {
    let served = serve(|_: &Request| error(429, "rate_limited")).await;
    let (api, _dir) = api(&served.base);
    assert_eq!(say(api, || true).await.unwrap_err(), "rate_limited");
    let page = serve(|_: &Request| Response::new(502, "<html>bad</html>")).await;
    let (api, _dir) = self::api(&page.base);
    assert_eq!(say(api, || true).await.unwrap_err(), "http_502");
    let garbage = serve(|_: &Request| Response::new(200, "not an ogg file at all")).await;
    let (api, _dir) = self::api(&garbage.base);
    assert!(say(api, || true).await.unwrap_err().starts_with("bad_clip"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_that_is_down_is_a_network_error() {
    let (api, _dir) = api("http://127.0.0.1:9");
    assert_eq!(say(api, || true).await.unwrap_err(), "network");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dropped_wish_cancels_a_pending_ticket() {
    let served = serve(|request: &Request| {
        if request.method == "POST" {
            Response::json(202, r#"{"id":"slow"}"#)
        } else {
            Response::new(204, "")
        }
    })
    .await;
    let (api, _dir) = api(&served.base);
    let started = std::time::Instant::now();
    let said = say(api, move || started.elapsed().as_millis() < 600).await;
    assert_eq!(said.unwrap_err(), "cancelled");
    assert!(started.elapsed().as_secs() < 5);
}

fn variant(text: &str) -> Variant {
    Variant {
        text: text.into(),
        artist: None,
        title: None,
        kept_fillers: false,
        lemmatized: false,
        fallback: false,
        alias_kind: None,
    }
}

fn catalog(api: Api) -> ApiCatalog {
    ApiCatalog {
        api,
        rt: tokio::runtime::Handle::current(),
        library: Arc::new(RwLock::new(Library::new(Vec::new()))),
    }
}

async fn candidates(catalog: ApiCatalog) -> Result<voice_engine::Candidates, String> {
    tokio::task::spawn_blocking(move || {
        catalog.candidates(&[variant("кино группа крови")], &[Kind::Track])
    })
    .await
    .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_catalog_resolves_through_the_api() {
    let served = serve(|_: &Request| {
        Response::json(
            200,
            &json!({"results": {"tracks": [{
                "id": "soundcloud:tracks:1", "kind": "track", "name": "Группа крови",
                "artist": "Кино", "popularity": 100.0
            }]}, "partial": true})
            .to_string(),
        )
    })
    .await;
    let (api, _dir) = api(&served.base);
    let found = candidates(catalog(api)).await.unwrap();
    assert!(found.partial);
    assert_eq!(found.entities.len(), 1);
    assert_eq!(found.entities[0].id, "soundcloud:tracks:1");
    assert_eq!(served.count("/search/resolve"), 1);
    let sent: serde_json::Value = serde_json::from_slice(&served.hits()[0].body).unwrap();
    assert_eq!(sent["kinds"], json!(["track"]));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_timeout_is_told_by_its_code() {
    let served = serve(|_: &Request| error(504, "search_timeout")).await;
    let (api, _dir) = api(&served.base);
    assert_eq!(
        candidates(catalog(api)).await.unwrap_err(),
        "search_timeout"
    );
}
