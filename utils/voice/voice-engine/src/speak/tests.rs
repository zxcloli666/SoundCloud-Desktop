use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use voice_qwen::{Paths, Sink};

use crate::config::Config;
use crate::server::{Ask, Said, Server};
use crate::tts::{Say, Source, Voice};

use super::reply::Reply;

const WRITTEN: &str = "Громкость 50%, включаю что-нибудь…";
const PLAIN: &str = "Громкость пятьдесят процентов, включаю что нибудь.";

struct Mute;

impl Voice for Mute {
    fn rate(&self) -> u32 {
        24000
    }

    fn say(&mut self, _: &str, _: &mut dyn Sink) -> Result<(), String> {
        Ok(())
    }
}

struct Down;

impl Server for Down {
    fn say(&self, _: &Ask, _: &dyn Fn() -> bool) -> Result<Said, String> {
        Err("down".into())
    }
}

fn kokoro() -> Source {
    Source::Kokoro {
        dir: "voices".into(),
        file: "model.onnx",
        speaker: 0,
    }
}

fn qwen() -> Source {
    Source::Qwen {
        paths: Paths {
            program: PathBuf::from("scd-qwen"),
            talker: PathBuf::from("talker.gguf"),
            codec: PathBuf::from("codec.gguf"),
        },
        speaker: "loli",
        manner: crate::qwen::CALM,
        cached_as: "loli".into(),
    }
}

fn server() -> Source {
    Source::Server {
        voice: "loli",
        server: Arc::new(Down),
        local: None,
    }
}

fn line(source: Source) -> Say {
    let mut reply = Reply::new(source, &Config::default());
    reply.line(1, WRITTEN.into(), Instant::now(), None)
}

#[test]
fn a_qwen_voice_gets_the_text_in_plain_words() {
    assert_eq!(line(qwen()).text, PLAIN);
}

#[test]
fn the_server_voice_gets_the_text_in_plain_words_like_the_local_one() {
    assert_eq!(line(server()).text, PLAIN);
}

#[test]
fn a_kokoro_voice_and_a_given_one_get_the_text_as_written() {
    let given = Source::Given(Arc::new(Mutex::new(Mute)));
    assert_eq!(line(kokoro()).text, WRITTEN);
    assert_eq!(line(given).text, WRITTEN);
}

#[test]
fn only_lines_outside_a_chat_turn_are_kept_for_next_time() {
    let mut reply = Reply::new(kokoro(), &Config::default());
    let until = Instant::now();
    assert!(reply.line(1, "Включаю.".into(), until, None).kept);
    assert!(!reply.line(2, "Привет!".into(), until, Some("turn")).kept);
    assert_eq!(reply.turn.as_deref(), Some("turn"));
}
