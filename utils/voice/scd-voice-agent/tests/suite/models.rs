use crate::common;

use std::time::Duration;

use common::http::{Request, Response, Served, serve};
use common::rig::{HOTKEY, Plan, Rig, eventually, eventually_for, rig};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use voice_models::{Manifest, Options};

const ID: &str = "silero-vad";
const FAMILY: &str = "voice_model:silero-vad";

fn body() -> Vec<u8> {
    (0..300_000u32).map(|i| (i % 251) as u8).collect()
}

fn manifest(base: &str, whole: &[u8]) -> (Manifest, Options) {
    let sha: String = Sha256::digest(whole)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let text = json!({"models": [{
        "id": ID, "version": "1", "kind": "vad", "language": "any", "license": "MIT",
        "unpacked_size": whole.len(), "requires": [],
        "files": [{"path": "vad.bin", "size": whole.len(), "sha256": sha}]
    }]})
    .to_string();
    let options = Options {
        retries: 3,
        backoff: Duration::from_millis(50),
    };
    (Manifest::parse_at(&text, base).unwrap(), options)
}

fn from(request: &Request) -> usize {
    request
        .header("range")
        .and_then(|range| {
            range
                .strip_prefix("bytes=")?
                .strip_suffix('-')?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

fn rest(request: &Request, whole: &[u8]) -> Response {
    let start = from(request);
    let total = whole.len();
    let reply = Response::new(if start > 0 { 206 } else { 200 }, &whole[start..]);
    match start {
        0 => reply,
        _ => reply.header(
            "content-range",
            &format!("bytes {start}-{}/{total}", total - 1),
        ),
    }
}

async fn rigged(files: &Served, whole: &[u8]) -> Rig {
    rig(Plan {
        manifest: Some(manifest(&files.base, whole)),
        ..Plan::default()
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_model_downloads_whole_then_deletes() {
    let whole = body();
    let copy = whole.clone();
    let files = serve(move |request| rest(request, &copy)).await;
    let rig = rigged(&files, &whole).await;
    rig.call(
        "voice.patch",
        json!({"enabled": true, "activation": {"hotkey": HOTKEY}}),
    )
    .await
    .unwrap();
    eventually("listed", || state_now(&rig) == "missing").await;
    rig.call("voice.model_download", json!({"id": ID}))
        .await
        .unwrap();
    eventually("ready", || state_now(&rig) == "ready").await;
    assert_eq!(rig.slice("voice.models")["models"][0]["size"], whole.len());
    assert_eq!(rig.slice("voice.models")["models"][0]["needed"], true);
    let stored = std::fs::read(stored_at(&rig.dir.path().join("models"))).unwrap();
    assert_eq!(stored, whole);
    assert_eq!(
        rig.started.app.snapshot(&[FAMILY.to_owned()]).slices.len(),
        0
    );

    rig.call("voice.model_delete", json!({"id": ID}))
        .await
        .unwrap();
    eventually("deleted", || state_now(&rig) == "missing").await;
    assert!(!found(&rig.dir.path().join("models")));
    let unknown = rig
        .call("voice.model_download", json!({"id": "nobody"}))
        .await;
    assert!(unknown.is_err());
}

fn walk(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, found);
        } else if path.file_name().is_some_and(|name| name == "vad.bin") {
            found.push(path);
        }
    }
}

fn found(root: &std::path::Path) -> bool {
    let mut files = Vec::new();
    walk(root, &mut files);
    !files.is_empty()
}

fn stored_at(root: &std::path::Path) -> std::path::PathBuf {
    let mut files = Vec::new();
    walk(root, &mut files);
    files.remove(0)
}

fn state_now(rig: &Rig) -> Value {
    rig.slice("voice.models")["models"][0]["state"].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cut_download_resumes_from_where_it_stopped() {
    let whole = body();
    let copy = whole.clone();
    let files = serve(move |request| {
        let reply = rest(request, &copy);
        if from(request) == 0 {
            return reply.cut_after(120_000);
        }
        reply
    })
    .await;
    let rig = rigged(&files, &whole).await;
    rig.call("voice.model_download", json!({"id": ID}))
        .await
        .unwrap();
    eventually("ready", || state_now(&rig) == "ready").await;
    let hits = files.hits();
    assert!(hits.len() >= 2);
    assert!(
        hits[1]
            .header("range")
            .is_some_and(|range| range != "bytes=0-")
    );
    let stored = std::fs::read(stored_at(&rig.dir.path().join("models"))).unwrap();
    assert_eq!(stored, whole);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stalled_download_shows_progress_then_ends_the_stall_and_resumes() {
    let whole = body();
    let copy = whole.clone();
    let files = serve(move |request| {
        let reply = rest(request, &copy);
        if from(request) == 0 {
            return reply.cut_after(90_000).then_silence();
        }
        reply
    })
    .await;
    let rig = rigged(&files, &whole).await;
    rig.call("voice.model_download", json!({"id": ID}))
        .await
        .unwrap();
    eventually("progress family", || {
        let shot = rig.started.app.snapshot(&[FAMILY.to_owned()]);
        shot.slices
            .first()
            .is_some_and(|slice| slice.value["done"].as_u64().unwrap_or(0) > 0)
    })
    .await;
    assert_eq!(state_now(&rig), "downloading");
    let shot = rig.started.app.snapshot(&[FAMILY.to_owned()]);
    assert_eq!(shot.slices[0].value["total"], whole.len());
    assert_eq!(shot.slices[0].value["state"], "downloading");
    eventually_for("ready after the stall", 45, || state_now(&rig) == "ready").await;
    assert!(files.hits().len() >= 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_with_the_wrong_hash_is_model_corrupt() {
    let whole = body();
    let mut wrong = whole.clone();
    wrong[10] ^= 0xff;
    let files = serve(move |request| rest(request, &wrong)).await;
    let rig = rigged(&files, &whole).await;
    rig.call("voice.model_download", json!({"id": ID}))
        .await
        .unwrap();
    eventually("the corrupt code", || {
        rig.slice("voice.state")["error"]["code"] == "model_corrupt"
    })
    .await;
    assert_ne!(state_now(&rig), "ready");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_server_that_is_down_is_a_network_error() {
    let whole = body();
    let files = serve(|_| Response::new(500, "no")).await;
    let rig = rigged(&files, &whole).await;
    rig.call("voice.model_download", json!({"id": ID}))
        .await
        .unwrap();
    eventually("the network code", || {
        rig.slice("voice.state")["error"]["code"] == "network"
    })
    .await;
    assert_eq!(state_now(&rig), "missing");
}
