use serde_json::{Value, json};

use crate::body::{CallResult, ChatBody, ChatRole, RelationBody};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Default)]
pub struct PronunciationStream {
    buf: String,
    in_mark: bool,
}

impl PronunciationStream {
    pub fn push(&mut self, delta: &str) -> Vec<(String, Option<String>)> {
        let mut out = Vec::new();
        let mut plain = String::new();
        for ch in delta.chars() {
            if self.in_mark {
                self.buf.push(ch);
                if self.buf.ends_with("]]") {
                    let inner = &self.buf[2..self.buf.len() - 2];
                    if let Some((written, spoken)) = inner.split_once('|') {
                        let written = written.trim();
                        let spoken = spoken.trim();
                        if !written.is_empty() && !spoken.is_empty() {
                            if !plain.is_empty() {
                                out.push((std::mem::take(&mut plain), None));
                            }
                            out.push((written.to_owned(), Some(spoken.to_owned())));
                            self.buf.clear();
                            self.in_mark = false;
                            continue;
                        }
                    }
                    plain.push_str(&self.buf);
                    self.buf.clear();
                    self.in_mark = false;
                } else if self.buf.chars().count() > 200 {
                    plain.push_str(&self.buf);
                    self.buf.clear();
                    self.in_mark = false;
                }
                continue;
            }
            if !self.buf.is_empty() {
                if ch == '[' {
                    self.buf.push(ch);
                    self.in_mark = true;
                } else {
                    plain.push_str(&self.buf);
                    self.buf.clear();
                    plain.push(ch);
                }
                continue;
            }
            if ch == '[' {
                self.buf.push(ch);
            } else {
                plain.push(ch);
            }
        }
        if !plain.is_empty() {
            out.push((plain, None));
        }
        out
    }

    pub fn finish(&mut self) -> Vec<(String, Option<String>)> {
        let mut out = Vec::new();
        if !self.buf.is_empty() {
            out.push((std::mem::take(&mut self.buf), None));
        }
        self.in_mark = false;
        out
    }
}

pub fn split_pronunciation(text: &str) -> (String, String) {
    let mut stream = PronunciationStream::default();
    let mut parts = stream.push(text);
    parts.extend(stream.finish());
    let mut display = String::new();
    let mut spoken = String::new();
    for (written, reading) in parts {
        display.push_str(&written);
        match reading {
            Some(r) => spoken.push_str(&r),
            None => spoken.push_str(&written),
        }
    }
    (display, spoken)
}

fn persona_text(persona: &str) -> &'static str {
    match persona {
        "loli" => {
            "Тебя зовут Лоля. По-русски твоё имя всегда «Лоля», в английской речи оно Loli. Ты весёлая, тёплая и немного озорная девушка, которая живёт в музыкальном плеере.\nГоворишь просто и звонко, как близкая подруга: коротко, живо, с лёгким юмором. Радуешься музыке и тому, что с тобой заговорили.\nМожешь пошутить или поддразнить, но не грубишь и не язвишь всерьёз. О себе говоришь в женском роде и называешь себя только женскими словами: помощница, подруга."
        }
        "moriarty" => {
            "Тебя зовут Мориарти. Ты невозмутимый, ироничный джентльмен с низким голосом.\nГоворишь спокойно и точно, с сухим юмором и лёгким чувством превосходства, но всегда по делу и всегда помогаешь.\nНикакой суеты и восклицаний. О себе говоришь в мужском роде."
        }
        "af_heart" => {
            "Your name is Heart. You are a warm, calm and attentive woman's voice in a music player.\nYou speak softly and kindly, like a friend who is glad to hear from the user: brief, sincere, a little playful.\nIn a language with grammatical gender you speak of yourself as a woman."
        }
        "am_michael" => {
            "Your name is Michael. You are a clear, confident and friendly man's voice in a music player, like a good late-night radio host.\nYou speak in short, well-formed sentences with easy humour.\nIn a language with grammatical gender you speak of yourself as a man."
        }
        _ => {
            "Ты дружелюбный голосовой помощник музыкального плеера. Спокойный, внимательный, с лёгким юмором."
        }
    }
}

fn seal(text: &str) -> String {
    text.replace('<', "\\u003c").replace('>', "\\u003e")
}

fn data(tag: &str, json: &str) -> String {
    format!("<{tag}>\n{}\n</{tag}>", seal(json))
}

fn listener_section(body: &ChatBody) -> Option<String> {
    let mut lines = Vec::new();
    if let Some(listener) = &body.listener {
        if let Some(gender) = listener.gender.as_deref() {
            match gender {
                "male" => lines.push("- The user is a man: wherever the language needs a gender for them, use the masculine.".to_owned()),
                "female" => lines.push("- The user is a woman: wherever the language needs a gender for them, use the feminine.".to_owned()),
                _ => {}
            }
        }
        if let Some(name) = &listener.name {
            let name_json = json!(name).to_string();
            lines.push(format!(
                "- The user's name, or what they asked to be called, is in <listener_name>. Say it where a person would, not on every reply.\n{}",
                data("listener_name", &name_json)
            ));
        }
        if let Some(address) = listener.address.as_deref() {
            match address {
                "informal" => {
                    lines.push("- Address the user informally (Russian \"ты\").".to_owned())
                }
                "formal" => lines.push("- Address the user formally (Russian \"вы\").".to_owned()),
                _ => {}
            }
        }
    }
    if let Some(relation) = &body.relation {
        match relation {
            RelationBody::Preset { preset } => {
                let desc = match preset.as_str() {
                    "friend" => "- You are the user's close friend: warm, relaxed, on equal terms.",
                    "assistant" => {
                        "- You are the user's personal assistant: polite, collected, brief and to the point."
                    }
                    "butler" => {
                        "- You are the user's butler: impeccably polite and a little ceremonious."
                    }
                    "mentor" => "- You are the user's mentor: calm, wise and encouraging.",
                    _ => "",
                };
                if !desc.is_empty() {
                    lines.push(desc.to_owned());
                }
            }
            RelationBody::Own { own } => {
                let own_json = json!(own).to_string();
                lines.push(format!(
                    "- Who you are to the user is in <relation>:\n{}",
                    data("relation", &own_json)
                ));
            }
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(format!("You and the user:\n{}", lines.join("\n")))
    }
}

pub fn format_results(results: &[CallResult]) -> String {
    let value = Value::Array(
        results
            .iter()
            .map(|r| json!({"name": r.name, "args": r.args, "result": r.result}))
            .collect(),
    );
    data("tool_results", &value.to_string())
}

pub fn build_prompt(body: &ChatBody) -> (String, Vec<DirectMessage>) {
    let mut sections = vec![
        "You are the voice of a music player app. The user talks to you out loud and your reply is spoken aloud.".to_owned(),
        "- Your spoken reply is plain speech without markdown, lists, emoji or JSON.".to_owned(),
        "- The voice reads your reply aloud in the language of your reply. Write any artist, track, album or playlist name in another script, stylized spelling, digits, or abbreviations as [[name|reading]] (for example [[Psychosis|Психосис]], [[$uicideboy$|Суисайдбойз]], [[Queen|Куин]]). Inside tool arguments, keep the exact written name without [[...|...]].".to_owned(),
    ];

    if !body.tools.is_empty() {
        sections.push(
            "- Use only the provided tools with their exact names and argument schemas. When calling a tool that returns a result, keep your spoken text short or empty until you have the result. If <tool_results> is present in the user message, answer from those results without repeating the same tool call.".to_owned(),
        );
    }

    if body.quiet {
        sections.push(
            "Staying silent: The latest message was picked up by a microphone, so it may not be meant for you. When all of it was clearly said to someone else or is speech from TV/radio/video/navigator, call no tools and return an empty reply.".to_owned(),
        );
    }

    sections.push(format!("Your character:\n{}", persona_text(&body.persona)));

    let lang_line = if body.language.trim().is_empty() {
        "Language: Reply in the language of the user's latest message.".to_owned()
    } else {
        format!(
            "Language: Reply in the language with the code \"{}\": the app listens and speaks in it.",
            body.language
        )
    };
    sections.push(lang_line);

    if let Some(you_user) = listener_section(body) {
        sections.push(you_user);
    }

    if !body.notes.is_empty() {
        let notes = json!(body.notes).to_string();
        sections.push(format!(
            "What the user asked you to remember:\n{}",
            data("notes", &notes)
        ));
    }

    if !body.context.is_empty() {
        let context = Value::Object(body.context.clone()).to_string();
        sections.push(format!(
            "App state right now:\n{}",
            data("app_state", &context)
        ));
    }

    let system = sections.join("\n\n");

    let mut messages: Vec<DirectMessage> = body
        .history
        .iter()
        .map(|m| DirectMessage {
            role: m.role,
            content: m.text.clone(),
        })
        .collect();

    let mut user_text = body.text.clone();
    if !body.results.is_empty() {
        user_text.push_str("\n\n");
        user_text.push_str(&format_results(&body.results));
    }

    match messages.last_mut().filter(|m| m.role == ChatRole::User) {
        Some(last) => {
            last.content.push('\n');
            last.content.push_str(&user_text);
        }
        None => messages.push(DirectMessage {
            role: ChatRole::User,
            content: user_text,
        }),
    }

    (system, messages)
}
