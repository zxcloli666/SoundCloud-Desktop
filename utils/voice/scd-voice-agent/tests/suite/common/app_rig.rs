use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, Family, NoPicker, Ports, Slice};
use sc_rpc::RpcError;
use scd_voice_agent::{
    AppBridge, CatalogLink, NotesPort, Ran, Registry, Stack, ToolEnv, TurnCache, VoiceLanguage,
    all_tool_targets,
};
use serde_json::{Value, json};
use voice_engine::{CommandEvent, EntityEvent, Source};

use super::tools::FakeNotes;
use super::{NoopOpener, NoopWindow};

pub type AnswerFn = Arc<dyn Fn(&str, &Value, &RigSlices) -> Result<Value, RpcError> + Send + Sync>;

#[derive(Clone)]
pub struct RigSlices {
    pub now: Slice<Value>,
    pub queue: Slice<Value>,
    pub clock: Slice<Value>,
    pub sleep: Slice<Value>,
    pub core: Slice<Value>,
    pub desktop: Slice<Value>,
    pub voice: Slice<Value>,
    pub effects: Slice<Value>,
    pub eq: Slice<Value>,
    pub rooms_state: Slice<Value>,
    pub mobile: Slice<Value>,
    pub counts: Slice<Value>,
    pub lyrics_active: Slice<Value>,
    pub lyrics_align_model: Slice<Value>,
    pub lyrics_align_jobs: Slice<Value>,
    pub recognize_state: Slice<Value>,
    pub tracks: Family<Value>,
    pub history: Family<Value>,
    pub playlists: Family<Value>,
    pub reactions: Family<Value>,
    pub lists: Family<Value>,
    pub lyrics: Family<Value>,
}

pub struct AppRig {
    pub app: App,
    pub bridge: AppBridge,
    pub slices: RigSlices,
    pub calls: Arc<Mutex<Vec<(String, Value)>>>,
    answers: Arc<Mutex<HashMap<String, AnswerFn>>>,
    _dir: tempfile::TempDir,
}

impl AppRig {
    pub fn start(catalog: Option<CatalogLink>) -> Self {
        Self::start_without(catalog, &[])
    }

    pub fn start_without(catalog: Option<CatalogLink>, omit: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let rt = tokio::runtime::Handle::current();
        let config = Config {
            version: "0.1.0".into(),
            data_dir: dir.path().to_path_buf(),
            cache_dir: dir.path().join("cache"),
        };
        let ports = Ports {
            window: Arc::new(NoopWindow),
            opener: Arc::new(NoopOpener),
            picker: Arc::new(NoPicker),
        };
        let mut builder = App::builder(config, rt, ports);
        let slices = RigSlices {
            now: builder.slice(
                "player.now",
                json!({
                    "track": "soundcloud:tracks:1",
                    "playing": true,
                    "volume": 50,
                    "muted_volume": 0,
                    "rate": 1.0
                }),
            ),
            queue: builder.slice(
                "player.queue",
                json!({
                    "tracks": ["soundcloud:tracks:1", "soundcloud:tracks:2", "soundcloud:tracks:3"],
                    "index": 0,
                    "shuffle": false,
                    "repeat": "off"
                }),
            ),
            clock: builder.slice("player.clock", json!({ "pos": 30.0 })),
            sleep: builder.slice("player.sleep", json!({ "kind": null, "ends_at": null })),
            core: builder.slice(
                "settings.core",
                json!({
                    "language": "ru",
                    "eq_enabled": false,
                    "eq_preset": "flat",
                    "normalize_volume": true,
                    "skip_silence": false,
                    "crossfade_sec": 0,
                    "crossfade_curve": "equal_power",
                    "stream_quality": "auto",
                    "autoplay": true,
                    "soundwave_hide_liked": false,
                    "soundwave_hide_listened": true,
                    "soundwave_discovery": 0.5,
                    "soundwave_popularity": 0.5,
                    "soundwave_energy": 0.5,
                    "soundwave_mood": 0.5,
                    "soundwave_focus": 0.5,
                    "soundwave_versions": "all",
                    "soundwave_anchor": "library",
                    "soundwave_era": "all",
                    "soundwave_duration": "all",
                    "soundwave_vocals": "all",
                    "soundwave_active_preset": null,
                    "lyrics_highlight": "word",
                    "lyrics_visualizer": false,
                    "video_app_background": true,
                    "floating_comments": true
                }),
            ),
            desktop: builder.slice(
                "settings.desktop",
                json!({
                    "scheme": "dark",
                    "perf_mode": "beauty",
                    "deck_cover_opacity": 1.0,
                    "lyrics_local_autosync": true
                }),
            ),
            voice: builder.slice(
                "voice.config",
                json!({ "speak": { "replies": true, "speed": 1.0 } }),
            ),
            effects: builder.slice(
                "sound.effects",
                json!({ "enabled": false, "preset": "off" }),
            ),
            eq: builder.slice("sound.eq", json!({ "enabled": false, "preset": "flat" })),
            rooms_state: builder.slice(
                "rooms.state",
                json!({ "phase": "idle", "role": null, "code": null, "public": false, "members": [] }),
            ),
            mobile: builder.slice(
                "link.mobile",
                json!({ "loaded": true, "uq_opt_in": true, "uq": "allowed" }),
            ),
            counts: builder.slice(
                "library.counts",
                json!({ "disliked": 0, "superlikes": { "used": 1, "limit": 5 } }),
            ),
            lyrics_active: builder.slice("lyrics.active", json!({ "track": null, "rev": 0 })),
            lyrics_align_model: builder.slice(
                "lyrics_align.model",
                json!({ "id": "test", "state": "missing", "size_bytes": 0, "done_bytes": 0, "percent": 0, "error": null, "pending_urn": null }),
            ),
            lyrics_align_jobs: builder.slice(
                "lyrics_align.jobs",
                json!({ "active": null, "queued": [], "auto_paused_reason": null, "auto_paused_urn": null, "load": null, "last_error": null }),
            ),
            recognize_state: builder.slice("recognize.state", json!({ "phase": "idle" })),
            tracks: builder.family("track:"),
            history: builder.family("history:"),
            playlists: builder.family("playlist:"),
            reactions: builder.family("reaction:"),
            lists: builder.family("list:"),
            lyrics: builder.family("lyrics:"),
        };
        for n in 1..=3 {
            slices.tracks.set(
                &format!("soundcloud:tracks:{n}"),
                json!({
                    "urn": format!("soundcloud:tracks:{n}"),
                    "title": format!("Title {n}"),
                    "duration": 200_000,
                    "user": { "username": format!("Artist {n}") }
                }),
            );
        }
        let calls = Arc::new(Mutex::new(Vec::new()));
        let answers: Arc<Mutex<HashMap<String, AnswerFn>>> = Arc::default();
        let skipped: HashSet<&str> = omit.iter().copied().collect();
        for method in all_tool_targets() {
            if skipped.contains(method) {
                continue;
            }
            let rec = calls.clone();
            let ans = answers.clone();
            let sl = slices.clone();
            let name = method.to_owned();
            builder.method(method, move |_app: App, args: Value| {
                let rec = rec.clone();
                let ans = ans.clone();
                let sl = sl.clone();
                let name = name.clone();
                async move {
                    rec.lock().unwrap().push((name.clone(), args.clone()));
                    let handler = ans.lock().unwrap().get(&name).cloned();
                    match handler {
                        Some(f) => f(&name, &args, &sl),
                        None => default_reply(&name, &args),
                    }
                }
            });
        }
        let app = builder.build();
        let bridge = AppBridge::slices_only(app.clone(), catalog, None);
        Self {
            app,
            bridge,
            slices,
            calls,
            answers,
            _dir: dir,
        }
    }

    pub fn on(
        &self,
        method: &str,
        f: impl Fn(&str, &Value, &RigSlices) -> Result<Value, RpcError> + Send + Sync + 'static,
    ) {
        self.answers
            .lock()
            .unwrap()
            .insert(method.to_owned(), Arc::new(f));
    }

    pub fn calls(&self) -> Vec<(String, Value)> {
        self.calls.lock().unwrap().clone()
    }

    pub fn clear_calls(&self) {
        self.calls.lock().unwrap().clear();
    }

    pub fn registry(&self) -> Registry {
        Registry::for_port(&self.bridge)
    }

    pub fn run_in(
        &self,
        registry: &Registry,
        stack: &mut Stack,
        cache: &mut TurnCache,
        name: &str,
        args: Value,
    ) -> (Option<Ran>, bool) {
        let notes = FakeNotes::default();
        let cmd = CommandEvent {
            id: "turn-1".into(),
            source: Source::Button,
            heard: "сделай".into(),
            normalized: "сделай".into(),
            intent: "none",
            kind_hint: None,
            number: None,
            decision: None,
            chatless: false,
            candidates: Vec::new(),
            group: None,
            step: None,
            steps: None,
        };
        let mut env = ToolEnv {
            cmd: &cmd,
            language: VoiceLanguage::Ru,
            now: 10_000,
            stack,
            cache,
            port: &self.bridge,
            notes: &notes as &dyn NotesPort,
            undo: false,
            ask: false,
            talk: None,
        };
        let ran = tokio::task::block_in_place(|| registry.run(name, &args, &mut env));
        (ran, env.undo)
    }

    pub fn run(&self, name: &str, args: Value) -> Ran {
        let registry = self.registry();
        let mut stack = Stack::default();
        let mut cache = TurnCache::default();
        self.run_in(&registry, &mut stack, &mut cache, name, args)
            .0
            .unwrap()
    }

    pub fn run_seeded(&self, candidates: &[EntityEvent], name: &str, args: Value) -> Ran {
        let registry = self.registry();
        let mut stack = Stack::default();
        let mut cache = TurnCache::seeded(candidates);
        self.run_in(&registry, &mut stack, &mut cache, name, args)
            .0
            .unwrap()
    }
}

fn default_reply(method: &str, args: &Value) -> Result<Value, RpcError> {
    match method {
        "library.open" => {
            let list = args["key"]["list"].as_str().unwrap_or("unknown");
            Ok(json!(format!("list:{list}")))
        }
        "library.play" | "library.queue" | "library.play_cluster" | "library.superlike" => {
            Ok(json!(true))
        }
        "library.dislike" => Ok(json!({
            "urn": args["urn"],
            "liked": false,
            "superliked": false,
            "index": 0,
            "done": true
        })),
        "rooms.share_text" => Ok(json!("Listen together: K7M2QP")),
        _ => Ok(Value::Null),
    }
}
