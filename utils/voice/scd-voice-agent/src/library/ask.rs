use std::future::Future;

use sc_api::{Api, Call};
use serde::{Deserialize, Serialize};

use super::names::Heard;
use crate::readings::key_of;
use crate::types::VoiceLanguage;

pub const MOST_ASKS: usize = 40;
pub const NAMES_PER_ASK: usize = 500;
pub const READINGS_PATH: &str = "/voice/readings";
pub const SILENT: [u16; 4] = [403, 404, 429, 503];

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Said {
    pub name: String,
    pub said: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Answer {
    #[serde(default)]
    pub readings: Vec<Said>,
    #[serde(default)]
    pub left: u32,
}

#[derive(Serialize)]
struct Body<'a> {
    language: VoiceLanguage,
    names: &'a [String],
}

pub async fn ask_server(api: &Api, language: VoiceLanguage, names: &[String]) -> Option<Answer> {
    let call = Call::post(READINGS_PATH).json(&Body { language, names });
    match api.bytes(call).await {
        Ok(reply) => serde_json::from_slice(&reply.body).ok(),
        Err(error) => {
            match error.status() {
                Some(status) if SILENT.contains(&status) => {
                    tracing::debug!(status, "voice readings not served")
                }
                _ => tracing::warn!(%error, "voice readings failed"),
            }
            None
        }
    }
}

pub async fn read_names<F: Future<Output = Option<Answer>>>(
    names: &[String],
    ask: impl Fn(Vec<String>) -> F,
) -> Heard {
    let mut heard = Heard::new();
    let mut rounds = 0;
    for part in names.chunks(NAMES_PER_ASK) {
        let mut left = u32::MAX;
        while rounds < MOST_ASKS {
            rounds += 1;
            let Some(answer) = ask(part.to_vec()).await else {
                return heard;
            };
            for said in answer.readings {
                heard.insert(key_of(&said.name), said.said);
            }
            if answer.left == 0 || answer.left >= left {
                break;
            }
            left = answer.left;
        }
        if rounds >= MOST_ASKS {
            break;
        }
    }
    heard
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn said(name: &str, said: &str) -> Said {
        Said {
            name: name.into(),
            said: vec![said.into()],
        }
    }

    #[tokio::test]
    async fn it_asks_again_while_names_are_left_and_stops_when_they_stop_shrinking() {
        let answers = RefCell::new(vec![
            Answer {
                readings: vec![said("Muse", "мьюз")],
                left: 5,
            },
            Answer {
                readings: vec![said("Pink", "пинк")],
                left: 2,
            },
            Answer {
                readings: Vec::new(),
                left: 2,
            },
            Answer {
                readings: vec![said("Never", "никогда")],
                left: 0,
            },
        ]);
        let asked = RefCell::new(0);
        let ask = |_: Vec<String>| async {
            *asked.borrow_mut() += 1;
            Some(answers.borrow_mut().remove(0))
        };
        let heard = read_names(&["Muse".into()], ask).await;
        assert_eq!(*asked.borrow(), 3);
        assert_eq!(heard.len(), 2);
        assert_eq!(heard["muse"], ["мьюз"]);
        assert_eq!(heard["pink"], ["пинк"]);
    }

    #[tokio::test]
    async fn a_refusal_stops_with_what_is_known() {
        let asked = RefCell::new(0);
        let ask = |_: Vec<String>| async {
            *asked.borrow_mut() += 1;
            if *asked.borrow() == 1 {
                Some(Answer {
                    readings: vec![said("A", "эй")],
                    left: 9,
                })
            } else {
                None
            }
        };
        let heard = read_names(&["A".into(), "B".into()], ask).await;
        assert_eq!(heard.len(), 1);
        assert_eq!(*asked.borrow(), 2);
    }

    #[tokio::test]
    async fn the_names_go_in_parts_and_the_rounds_are_capped() {
        let names: Vec<String> = (0..NAMES_PER_ASK * 3).map(|n| format!("N{n}")).collect();
        let sizes = RefCell::new(Vec::new());
        let ask = |part: Vec<String>| {
            sizes.borrow_mut().push(part.len());
            async { Some(Answer::default()) }
        };
        read_names(&names, ask).await;
        assert_eq!(*sizes.borrow(), [500, 500, 500]);

        let calls = std::cell::Cell::new(0u32);
        let shrinking = |_: Vec<String>| async {
            calls.set(calls.get() + 1);
            Some(Answer {
                readings: Vec::new(),
                left: 1_000_000 - calls.get(),
            })
        };
        read_names(&names, shrinking).await;
        assert_eq!(calls.get() as usize, MOST_ASKS);
    }
}
