use serde::Serialize;

use super::{en, ru};
use crate::types::{VoiceAddress, VoiceLanguage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyKey {
    PlayArtist,
    PlayTrack,
    PlayAlbum,
    PlayPlaylist,
    QueueAdd,
    Pause,
    Resume,
    Stop,
    Next,
    Previous,
    SeekForward,
    SeekBackward,
    SeekTo,
    VolumeSet,
    VolumeUp,
    VolumeDown,
    Mute,
    Unmute,
    Like,
    Unlike,
    ShuffleOn,
    ShuffleOff,
    RepeatOne,
    RepeatAll,
    RepeatOff,
    PlayLikes,
    PlayWave,
    PlaySimilar,
    NowPlaying,
    NothingPlaying,
    RecognizeMatched,
    RecognizeNoMatch,
    RecognizeUnavailable,
    Undo,
    NothingToUndo,
    Help,
    Ask,
    AskOne,
    NotFound,
    Failed,
    ChatAway,
    ChatBusy,
    ChatLost,
}

#[cfg(test)]
pub const ALL: [ReplyKey; 43] = [
    ReplyKey::PlayArtist,
    ReplyKey::PlayTrack,
    ReplyKey::PlayAlbum,
    ReplyKey::PlayPlaylist,
    ReplyKey::QueueAdd,
    ReplyKey::Pause,
    ReplyKey::Resume,
    ReplyKey::Stop,
    ReplyKey::Next,
    ReplyKey::Previous,
    ReplyKey::SeekForward,
    ReplyKey::SeekBackward,
    ReplyKey::SeekTo,
    ReplyKey::VolumeSet,
    ReplyKey::VolumeUp,
    ReplyKey::VolumeDown,
    ReplyKey::Mute,
    ReplyKey::Unmute,
    ReplyKey::Like,
    ReplyKey::Unlike,
    ReplyKey::ShuffleOn,
    ReplyKey::ShuffleOff,
    ReplyKey::RepeatOne,
    ReplyKey::RepeatAll,
    ReplyKey::RepeatOff,
    ReplyKey::PlayLikes,
    ReplyKey::PlayWave,
    ReplyKey::PlaySimilar,
    ReplyKey::NowPlaying,
    ReplyKey::NothingPlaying,
    ReplyKey::RecognizeMatched,
    ReplyKey::RecognizeNoMatch,
    ReplyKey::RecognizeUnavailable,
    ReplyKey::Undo,
    ReplyKey::NothingToUndo,
    ReplyKey::Help,
    ReplyKey::Ask,
    ReplyKey::AskOne,
    ReplyKey::NotFound,
    ReplyKey::Failed,
    ReplyKey::ChatAway,
    ReplyKey::ChatBusy,
    ReplyKey::ChatLost,
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Reply {
    pub speech: String,
    pub display: String,
}

#[derive(Debug, Clone, Default)]
pub struct Vars {
    pub name: String,
    pub artist: String,
    pub n: u32,
    pub first: String,
    pub second: String,
    pub heard: String,
    pub address: Option<VoiceAddress>,
}

impl Vars {
    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            ..Self::default()
        }
    }

    pub fn number(n: u32) -> Self {
        Self {
            n,
            ..Self::default()
        }
    }

    pub fn you(address: Option<VoiceAddress>) -> Self {
        Self {
            address,
            ..Self::default()
        }
    }

    pub fn formal(&self) -> bool {
        self.address == Some(VoiceAddress::Formal)
    }
}

impl Reply {
    pub fn same(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            speech: text.clone(),
            display: text,
        }
    }

    pub fn of(speech: impl Into<String>, display: impl Into<String>) -> Self {
        Self {
            speech: speech.into(),
            display: display.into(),
        }
    }
}

pub fn reply(language: VoiceLanguage, key: ReplyKey, vars: &Vars) -> Reply {
    match language {
        VoiceLanguage::En => en::line(key, vars),
        VoiceLanguage::Ru => ru::line(key, vars),
    }
}

pub fn entity_reply(language: VoiceLanguage, kind: &str, name: &str, artist: &str) -> Reply {
    let vars = Vars {
        name: name.to_owned(),
        artist: artist.to_owned(),
        ..Vars::default()
    };
    let key = match kind {
        "artist" => ReplyKey::PlayArtist,
        "album" => ReplyKey::PlayAlbum,
        "playlist" => ReplyKey::PlayPlaylist,
        _ => ReplyKey::PlayTrack,
    };
    reply(language, key, &vars)
}

pub fn entity_title(kind: &str, name: &str, artist: &str) -> String {
    if kind == "artist" || kind == "playlist" || artist.is_empty() {
        name.to_owned()
    } else {
        format!("{artist} — {name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        Vars {
            name: "Имя".into(),
            artist: "Артист".into(),
            n: 7,
            first: "Первый".into(),
            second: "Второй".into(),
            heard: "что-то".into(),
            address: Some(VoiceAddress::Informal),
        }
    }

    #[test]
    fn every_key_has_a_phrase_in_both_languages() {
        for key in ALL {
            for language in [VoiceLanguage::Ru, VoiceLanguage::En] {
                let said = reply(language, key, &vars());
                assert!(!said.speech.is_empty(), "{key:?} {language:?}");
                assert!(!said.display.is_empty(), "{key:?} {language:?}");
            }
        }
    }

    #[test]
    fn the_chat_lines_follow_the_address() {
        let say = |address| reply(VoiceLanguage::Ru, ReplyKey::ChatAway, &Vars::you(address));
        assert!(say(Some(VoiceAddress::Formal)).speech.contains("назовите"));
        assert!(say(Some(VoiceAddress::Informal)).speech.contains("назови"));
        let help = |address| reply(VoiceLanguage::Ru, ReplyKey::Help, &Vars::you(address)).speech;
        assert!(help(Some(VoiceAddress::Informal)).starts_with("Скажи:"));
        assert!(help(None).starts_with("Скажите:"));
    }

    #[test]
    fn an_entity_is_titled_by_its_kind() {
        assert_eq!(entity_title("artist", "Кино", ""), "Кино");
        assert_eq!(
            entity_title("track", "Группа крови", "Кино"),
            "Кино — Группа крови"
        );
        let said = entity_reply(VoiceLanguage::En, "album", "Nevermind", "Nirvana");
        assert_eq!(said.speech, "Playing the album Nevermind");
        assert_eq!(said.display, "Nirvana — Nevermind");
    }
}
