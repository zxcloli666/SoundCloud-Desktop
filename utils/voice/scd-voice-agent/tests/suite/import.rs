use crate::common;

use common::{put_legacy, start};
use sc_settings::Language;
use scd_voice_agent::{
    VoiceAddress, VoiceEchoMode, VoiceGender, VoiceHeadsetGesture, VoiceIntent, VoiceLanguage,
    VoiceRelationRole,
};

fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[tokio::test]
async fn v0_gets_the_chat_and_missing_sections() {
    let dir = dir();
    put_legacy(dir.path(), "v0.json");
    let started = start(dir.path(), Language::En);
    let config = started.voice.config();
    assert!(config.llm);
    assert!(config.enabled);
    assert_eq!(config.language, VoiceLanguage::Ru);
    assert_eq!(config.boosts.artists, ["Metallica"]);
    assert!(config.boosts.spoken.is_empty());
    assert_eq!(config.listener.gender, None);
    assert_eq!(config.follow.after, 5.0);
    assert_eq!(started.voice.history().len(), 1);
}

#[tokio::test]
async fn v1_keeps_voice_history_marks_and_readings() {
    let dir = dir();
    put_legacy(dir.path(), "v1.json");
    let started = start(dir.path(), Language::En);
    let config = started.voice.config();
    assert!(config.llm);
    assert_eq!(config.speak.voice, "moriarty");
    assert_eq!(config.boosts.spoken, ["Мэталлика"]);
    let rows = started.voice.history();
    assert_eq!(rows.len(), 2);
    let mark = &rows[1].reply.as_ref().unwrap().marks[0];
    assert_eq!(mark.tool, "play_track");
    assert_eq!(mark.intent, Some(VoiceIntent::Play));
    assert_eq!(started.voice.notes(), ["любит рок"]);
    let readings = started.voice.readings();
    assert_eq!(readings[0].name, "metallica");
    assert_eq!(readings[0].said, "Металлика");
}

#[tokio::test]
async fn v2_keeps_every_choice_and_prunes_the_wake_log() {
    let dir = dir();
    put_legacy(dir.path(), "v2.json");
    let started = start(dir.path(), Language::En);
    let config = started.voice.config();
    assert!(!config.llm);
    assert_eq!(config.activation.hotkey, None);
    assert_eq!(config.activation.headset, VoiceHeadsetGesture::Double);
    assert!(config.activation.wake.on);
    assert_eq!(config.activation.wake.sensitivity, 0.8);
    assert_eq!(config.listener.gender, Some(VoiceGender::Female));
    assert_eq!(config.listener.address, Some(VoiceAddress::Formal));
    assert_eq!(config.relation.role, Some(VoiceRelationRole::Own));
    assert_eq!(config.follow.talk, 30.0);
    assert_eq!(config.echo, VoiceEchoMode::Auto);
    assert_eq!(started.voice.wake_marks().len(), 2);
    let wake = started.slice("voice.wake");
    assert_eq!(wake["false_today"], 1);
    assert_eq!(wake["hours"].as_array().unwrap().len(), 24);
    assert_eq!(wake["hours"][22]["bad"], 1);
    assert_eq!(wake["hours"][23]["ok"], 1);
}

#[tokio::test]
async fn the_wrong_flag_is_dropped() {
    let dir = dir();
    put_legacy(dir.path(), "v1.json");
    let started = start(dir.path(), Language::En);
    started.voice.flush().await.unwrap();
    let text = std::fs::read_to_string(dir.path().join("state/voice-history.json")).unwrap();
    assert!(!text.contains("wrong"));
    assert!(started.slice("voice.history")[0].get("wrong").is_none());
}

#[tokio::test]
async fn broken_json_starts_clean_with_the_app_language() {
    let dir = dir();
    put_legacy(dir.path(), "broken.json");
    let started = start(dir.path(), Language::Ru);
    let config = started.voice.config();
    assert!(!config.enabled);
    assert_eq!(config.language, VoiceLanguage::Ru);
    assert!(started.voice.history().is_empty());
}

#[tokio::test]
async fn unknown_voice_falls_back_and_numbers_are_clamped() {
    let dir = dir();
    put_legacy(dir.path(), "unknown_voice.json");
    let started = start(dir.path(), Language::En);
    let config = started.voice.config();
    assert_eq!(config.speak.voice, "loli");
    assert_eq!(config.speak.speed, 2.0);
    assert_eq!(started.slice("voice.config")["gender"], "female");
}

#[tokio::test]
async fn oversized_data_is_capped() {
    let dir = dir();
    put_legacy(dir.path(), "oversized.json");
    let started = start(dir.path(), Language::En);
    let rows = started.voice.history();
    assert_eq!(rows.len(), 60);
    assert_eq!(rows.iter().filter(|row| row.id == "r3").count(), 1);
    let notes = started.voice.notes();
    assert_eq!(notes.len(), 30);
    assert_eq!(notes[0], "заметка 0");
    let long = "я".repeat(200);
    let kept = scd_voice_agent::NOTE_MAX;
    assert!(notes.iter().all(|note| note.chars().count() <= kept));
    assert!(!notes.contains(&long));
    let readings = started.voice.readings();
    assert_eq!(readings.len(), 400);
    assert_eq!(readings[0].name, "name50");
    assert_eq!(readings[399].name, "name449");
    assert!(started.voice.wake_marks().is_empty());
}

#[tokio::test]
async fn missing_sections_use_the_defaults() {
    let dir = dir();
    put_legacy(dir.path(), "missing.json");
    let started = start(dir.path(), Language::Ru);
    let config = started.voice.config();
    assert_eq!(config.language, VoiceLanguage::Ru);
    assert!(config.llm);
    assert_eq!(started.voice.history().len(), 1);
    assert!(started.voice.notes().is_empty());
    assert!(started.voice.readings().is_empty());
}

#[tokio::test]
async fn a_second_start_does_not_import_again_and_the_old_file_is_untouched() {
    let dir = dir();
    put_legacy(dir.path(), "v2.json");
    let first = start(dir.path(), Language::En);
    first.voice.clear_notes();
    first.voice.flush().await.unwrap();
    drop(first);
    put_legacy(dir.path(), "v1.json");
    let legacy = std::fs::read(dir.path().join("sc-voice.json")).unwrap();
    let second = start(dir.path(), Language::En);
    second.voice.flush().await.unwrap();
    assert!(second.voice.notes().is_empty());
    assert!(!second.voice.config().llm);
    assert_eq!(second.voice.history().len(), 1);
    assert_eq!(
        std::fs::read(dir.path().join("sc-voice.json")).unwrap(),
        legacy
    );
}
