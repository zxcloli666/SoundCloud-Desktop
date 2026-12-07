use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::App;
use scd_voice_agent::{
    ReplyKey, Slices, Vars, VoiceChatPhase, VoiceEntityKind, VoiceErrorCode, VoiceHeard,
    VoiceIntent, VoiceIsland, VoiceIslandEntity, VoiceIslandItem, VoiceIslandView, VoiceLanguage,
    VoiceModelId, VoiceModelInfo, VoiceModelProgress, VoiceModelState, VoiceModels, VoicePhase,
    VoiceReply, VoiceSource, VoiceState, VoiceToolMark, VoiceUndo, reply,
};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn island(view: VoiceIslandView) -> VoiceIsland {
    VoiceIsland {
        view,
        hide_at: None,
        held: false,
    }
}

fn fixture_language(app: &App) -> VoiceLanguage {
    match app
        .store()
        .get("settings.core")
        .and_then(|s| s.value.get("language")?.as_str().map(str::to_owned))
        .as_deref()
    {
        Some("ru") => VoiceLanguage::Ru,
        _ => VoiceLanguage::En,
    }
}

pub fn apply_mode(app: &App, mode: &str) -> Option<&'static str> {
    let slices = app.state::<Slices>();
    let lang = fixture_language(app);
    let liked_text = reply(lang, ReplyKey::Like, &Vars::default()).display;
    if mode == "idle" {
        slices.island.set(VoiceIsland::default());
        slices.state.put(VoiceState::default());
        slices.undo.put(None);
        slices.models.put(VoiceModels::default());
        slices.reply.put(VoiceReply::default());
        return None;
    }
    slices.undo.put(None);
    slices.models.put(VoiceModels::default());
    slices.reply.put(VoiceReply::default());
    match mode {
        "listening" => {
            slices.state.put(VoiceState {
                phase: VoicePhase::Listening,
                source: Some(VoiceSource::Hotkey),
                input: Some("mic-default".into()),
                follow: false,
                talking: false,
                error: None,
            });
            slices.heard.put(VoiceHeard {
                partial: "Play something synthwave like Nightcall".into(),
                final_text: String::new(),
            });
            slices.island.set(island(VoiceIslandView::Listening {
                source: Some(VoiceSource::Hotkey),
            }));
            Some("mic-default")
        }
        "thinking" => {
            slices.state.put(VoiceState {
                phase: VoicePhase::Thinking,
                source: Some(VoiceSource::Button),
                input: None,
                follow: false,
                talking: false,
                error: None,
            });
            slices.heard.put(VoiceHeard {
                partial: "Turn on slowed reverb".into(),
                final_text: "Turn on slowed reverb".into(),
            });
            slices.island.set(island(VoiceIslandView::Thinking));
            None
        }
        "speaking" => {
            slices.state.put(VoiceState {
                phase: VoicePhase::Speaking,
                source: Some(VoiceSource::Wake),
                input: None,
                follow: false,
                talking: false,
                error: None,
            });
            slices.island.set(island(VoiceIslandView::Speaking));
            Some("speech")
        }
        "ask" => {
            slices.state.put(VoiceState {
                phase: VoicePhase::Asking,
                source: Some(VoiceSource::Hotkey),
                input: None,
                follow: false,
                talking: false,
                error: None,
            });
            slices.island.set(island(VoiceIslandView::Asking {
                id: "ask-1".into(),
                heard: "play nightcall".into(),
                first: VoiceIslandEntity {
                    kind: VoiceEntityKind::Track,
                    name: "Nightcall".into(),
                    artist: "Kavinsky".into(),
                    id: "soundcloud:tracks:101".into(),
                },
                second: Some(VoiceIslandEntity {
                    kind: VoiceEntityKind::Album,
                    name: "OutRun".into(),
                    artist: "Kavinsky".into(),
                    id: "401".into(),
                }),
            }));
            None
        }
        "chat" => {
            slices.state.put(VoiceState {
                phase: VoicePhase::Speaking,
                source: Some(VoiceSource::Hotkey),
                input: None,
                follow: false,
                talking: true,
                error: None,
            });
            slices.reply.put(VoiceReply {
                id: "chat-1".into(),
                text: "Switched on slowed reverb and liked Nightcall. Want me to queue Resonance next?".into(),
                marks: vec![
                    VoiceToolMark {
                        tool: "effect".into(),
                        ok: true,
                        intent: None,
                        kind: None,
                        text: None,
                    },
                    VoiceToolMark {
                        tool: "like".into(),
                        ok: true,
                        intent: Some(VoiceIntent::Like),
                        kind: None,
                        text: Some(liked_text),
                    },
                ],
                done: true,
                failed: None,
            });
            slices.undo.put(Some(VoiceUndo {
                id: "chat-1".into(),
                until: now_ms() + 60_000,
            }));
            slices.island.set(island(VoiceIslandView::Chat {
                id: "chat-1".into(),
                heard: "put slowed reverb and like this".into(),
                phase: VoiceChatPhase::Done,
                undo: Some("chat-1".into()),
                voice_lost: false,
                chars: 82,
            }));
            None
        }
        "chat_failed" => {
            slices.state.put(VoiceState::default());
            slices.reply.put(VoiceReply {
                id: "chat-f".into(),
                text: String::new(),
                marks: Vec::new(),
                done: true,
                failed: Some("rate_limited".into()),
            });
            slices.island.set(island(VoiceIslandView::Chat {
                id: "chat-f".into(),
                heard: "recommend chill tracks".into(),
                phase: VoiceChatPhase::Failed,
                undo: None,
                voice_lost: false,
                chars: 0,
            }));
            None
        }
        "done" => {
            slices.state.put(VoiceState::default());
            slices.undo.put(Some(VoiceUndo {
                id: "done-1".into(),
                until: now_ms() + 60_000,
            }));
            slices.island.set(island(VoiceIslandView::Done {
                id: "done-1".into(),
                heard: "play Kavinsky and like it".into(),
                items: vec![
                    VoiceIslandItem {
                        intent: VoiceIntent::Play,
                        entity: Some(VoiceIslandEntity {
                            kind: VoiceEntityKind::Track,
                            name: "Nightcall".into(),
                            artist: "Kavinsky".into(),
                            id: "soundcloud:tracks:101".into(),
                        }),
                        display: "Kavinsky - Nightcall".into(),
                    },
                    VoiceIslandItem {
                        intent: VoiceIntent::Like,
                        entity: None,
                        display: liked_text,
                    },
                ],
                undo: true,
                at: now_ms(),
            }));
            None
        }
        "download" => {
            slices.state.put(VoiceState::default());
            slices.island.set(VoiceIsland::default());
            slices.models.put(VoiceModels {
                models: vec![VoiceModelInfo {
                    id: VoiceModelId::QwenLoli,
                    kind: "tts".into(),
                    language: "ru".into(),
                    size: 980_000_000,
                    done: 412_000_000,
                    state: VoiceModelState::Downloading,
                    license: "Apache-2.0".into(),
                    needed: true,
                    listen: false,
                }],
            });
            slices.progress.set(
                "qwen-loli",
                VoiceModelProgress {
                    state: VoiceModelState::Downloading,
                    done: 412_000_000,
                    total: 980_000_000,
                },
            );
            None
        }
        "not_found" => {
            slices.state.put(VoiceState::default());
            slices.island.set(island(VoiceIslandView::NotFound {
                heard: "midnight neon echo".into(),
            }));
            None
        }
        "failed" => {
            slices.state.put(VoiceState::default());
            slices.island.set(island(VoiceIslandView::Failed {
                display: "Nothing is playing right now".into(),
            }));
            None
        }
        "error" => {
            slices.state.put(VoiceState::default());
            slices.island.set(island(VoiceIslandView::Error {
                code: VoiceErrorCode::MicDenied,
            }));
            None
        }
        _ => {
            slices.island.set(VoiceIsland::default());
            slices.state.put(VoiceState::default());
            None
        }
    }
}
