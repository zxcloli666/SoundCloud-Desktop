#![cfg(unix)]

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::fakes::feeding;
use common::http::{Request, Response, serve};
use common::port::{NoLists, fake};
use common::rig::{HOTKEY, Plan, Rig, eventually_for, rig};
use serde_json::{Value, json};

const RATE: u32 = 16_000;
const LEAD: usize = RATE as usize / 2;
const SAMPLED: Duration = Duration::from_millis(15);

fn folder(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

fn samples(path: &Path) -> Vec<f32> {
    let mut reader = hound::WavReader::open(path).unwrap();
    assert_eq!(reader.spec().sample_rate, RATE);
    let mut all = vec![0.0; LEAD];
    all.extend(
        reader
            .samples::<i16>()
            .map(|sample| sample.unwrap() as f32 / 32_768.0),
    );
    all
}

fn rows(set: &Path) -> Vec<(PathBuf, String)> {
    std::fs::read_to_string(set.join("list.tsv"))
        .unwrap()
        .lines()
        .filter_map(|line| {
            let mut cells = line.split('\t');
            let file = cells.next()?;
            (cells.next()? == "ru").then(|| (set.join(file), cells.next().unwrap().to_owned()))
        })
        .collect()
}

fn heard(rig: &Rig) -> (String, String) {
    let heard = rig.slice("voice.heard");
    let text = |key: &str| heard[key].as_str().unwrap_or_default().to_owned();
    (text("partial"), text("final"))
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn artists() -> String {
    let artist = |id: &str, name: &str| {
        json!({"id": id, "kind": "artist", "name": name, "artist": "",
            "popularity": 0.8, "score": 1.4, "variant": 0})
    };
    json!({"results": {"artist": [
        artist("a1", "Кино"),
        artist("a2", "Баста"),
        artist("a3", "Скриптонит"),
    ]}})
    .to_string()
}

fn versioned(fetched: &Path, into: &Path) {
    for entry in std::fs::read_dir(fetched).unwrap() {
        let entry = entry.unwrap();
        let home = into.join(entry.file_name());
        std::fs::create_dir_all(&home).unwrap();
        std::os::unix::fs::symlink(entry.path(), home.join("1")).unwrap();
    }
}

async fn recognise(fetched: &Path, file: &Path) -> (String, Vec<Instant>, Vec<Value>) {
    let models = tempfile::tempdir().unwrap();
    versioned(fetched, models.path());
    let port = fake();
    let catalog = serve(|request: &Request| match request.route() {
        "/search/resolve" => Response::json(200, &artists()),
        _ => Response::json(404, "{}"),
    })
    .await;
    let rig = rig(Plan {
        api: catalog.base.clone(),
        open: feeding(samples(file), RATE),
        models: Some(models.path().to_path_buf()),
        bind: Some((port.clone(), Arc::new(NoLists))),
        ..Plan::default()
    });
    let patch =
        json!({"enabled": true, "speak": {"replies": false}, "activation": {"hotkey": HOTKEY}});
    rig.call("voice.patch", patch).await.unwrap();
    eventually_for("the models are ready", 30, || {
        rig.slice("voice.access")["modelsReady"] == Value::Bool(true)
            && !rig.slice("voice.devices")["inputs"]
                .as_array()
                .unwrap()
                .is_empty()
    })
    .await;
    rig.call("voice.start", json!({"source": "button"}))
        .await
        .unwrap();
    let mut writes = Vec::new();
    let mut last = rig.version("voice.heard");
    let until = Instant::now() + Duration::from_secs(40);
    while heard(&rig).1.is_empty() {
        assert!(Instant::now() < until, "nothing was recognised");
        tokio::time::sleep(SAMPLED).await;
        let now = rig.version("voice.heard");
        if now != last {
            last = now;
            writes.push(Instant::now());
        }
    }
    eventually_for("the command reached the player", 30, || {
        !port.calls().is_empty() && rig.slice("voice.island")["view"]["kind"] == "done"
    })
    .await;
    let keys = port
        .calls()
        .into_iter()
        .map(|(_, args)| args["key"].clone())
        .collect();
    (heard(&rig).1, writes, keys)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn spoken_phrases_are_recognised_through_the_agent() {
    let (Some(set), Some(models)) = (folder("SCD_AUDIO_SET"), folder("SCD_VOICE_STORE")) else {
        eprintln!("SCD_AUDIO_SET and SCD_VOICE_STORE are not set, skipped");
        return;
    };
    let rows = rows(&set);
    assert!(!rows.is_empty());
    for (file, said) in rows {
        let (text, writes, keys) = recognise(&models, &file).await;
        assert_eq!(keys.len(), 1, "{keys:?}");
        assert_eq!(keys[0]["list"], "artistTracks");
        eprintln!(
            "said \"{said}\" heard \"{text}\" with {} writes",
            writes.len()
        );
        let wanted = words(&said);
        let got = words(&text);
        let fit = wanted.iter().filter(|word| got.contains(word)).count();
        assert!(
            fit * 2 >= wanted.len(),
            "said \"{said}\" but heard \"{text}\""
        );
        for window in writes.windows(11) {
            assert!(
                window[10].duration_since(window[0]) >= Duration::from_secs(1),
                "more than 10 heard writes in one second"
            );
        }
    }
}
