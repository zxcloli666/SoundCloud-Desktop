use serde::Serialize;
use ts_rs::TS;
use voice_engine::EntityEvent;

use crate::history::{VoiceEntityKind, VoiceIntent, VoiceSource};
use crate::live::VoiceErrorCode;

pub const UNDO_WINDOW_MS: u64 = 6000;
pub const NOT_FOUND_MS: u64 = 9000;
pub const FAILED_MS: u64 = 4500;
pub const ASKING_MS: u64 = 15000;
pub const READ_BASE_MS: u64 = 4000;
pub const READ_PER_CHAR_MS: u64 = 55;
pub const READ_MAX_MS: u64 = 30_000;
pub const AFTER_SPEECH_MS: u64 = 4000;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct VoiceIslandEntity {
    pub kind: VoiceEntityKind,
    pub name: String,
    pub artist: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct VoiceIslandItem {
    pub intent: VoiceIntent,
    pub entity: Option<VoiceIslandEntity>,
    pub display: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceChatPhase {
    Live,
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VoiceIslandView {
    Hidden,
    Listening {
        source: Option<VoiceSource>,
    },
    Thinking,
    Speaking,
    Asking {
        id: String,
        heard: String,
        first: VoiceIslandEntity,
        second: Option<VoiceIslandEntity>,
    },
    Done {
        id: String,
        heard: String,
        items: Vec<VoiceIslandItem>,
        undo: bool,
        #[ts(type = "number")]
        at: i64,
    },
    NotFound {
        heard: String,
    },
    Failed {
        display: String,
    },
    Error {
        code: VoiceErrorCode,
    },
    Chat {
        id: String,
        heard: String,
        phase: VoiceChatPhase,
        undo: Option<String>,
        voice_lost: bool,
        chars: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceIsland {
    pub view: VoiceIslandView,
    #[ts(type = "number | null")]
    pub hide_at: Option<i64>,
    pub held: bool,
}

impl Default for VoiceIsland {
    fn default() -> Self {
        Self {
            view: VoiceIslandView::Hidden,
            hide_at: None,
            held: false,
        }
    }
}

pub fn entity(event: &EntityEvent) -> VoiceIslandEntity {
    VoiceIslandEntity {
        kind: match event.kind {
            "artist" => VoiceEntityKind::Artist,
            "album" => VoiceEntityKind::Album,
            "playlist" => VoiceEntityKind::Playlist,
            _ => VoiceEntityKind::Track,
        },
        name: event.name.clone(),
        artist: event.artist.clone(),
        id: event.id.clone(),
    }
}

pub fn hide_after(view: &VoiceIslandView, spoken: bool, following: bool) -> Option<u64> {
    match view {
        VoiceIslandView::Done { .. } => Some(UNDO_WINDOW_MS),
        VoiceIslandView::NotFound { .. } => Some(NOT_FOUND_MS),
        VoiceIslandView::Failed { .. } => Some(FAILED_MS),
        VoiceIslandView::Asking { .. } => Some(ASKING_MS),
        VoiceIslandView::Chat { phase, chars, .. } => {
            if following || *phase == VoiceChatPhase::Live {
                None
            } else if *phase == VoiceChatPhase::Failed && *chars == 0 {
                Some(FAILED_MS)
            } else if spoken {
                Some(AFTER_SPEECH_MS)
            } else {
                Some(READ_MAX_MS.min(READ_BASE_MS + u64::from(*chars) * READ_PER_CHAR_MS))
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chat(phase: VoiceChatPhase, chars: u32) -> VoiceIslandView {
        VoiceIslandView::Chat {
            id: "a".into(),
            heard: String::new(),
            phase,
            undo: None,
            voice_lost: false,
            chars,
        }
    }

    #[test]
    fn the_notices_hide_by_the_old_table() {
        let wait = |view| hide_after(&view, false, false);
        let done = VoiceIslandView::Done {
            id: "a".into(),
            heard: String::new(),
            items: Vec::new(),
            undo: true,
            at: 0,
        };
        assert_eq!(wait(done), Some(6000));
        assert_eq!(
            wait(VoiceIslandView::NotFound {
                heard: String::new()
            }),
            Some(9000)
        );
        assert_eq!(
            wait(VoiceIslandView::Failed {
                display: String::new()
            }),
            Some(4500)
        );
        assert_eq!(wait(VoiceIslandView::Listening { source: None }), None);
        assert_eq!(wait(VoiceIslandView::Thinking), None);
        assert_eq!(
            wait(VoiceIslandView::Error {
                code: VoiceErrorCode::AsrFailed
            }),
            None
        );
    }

    #[test]
    fn a_reply_is_read_for_four_seconds_and_a_bit_per_char() {
        let wait = |chars, spoken, following| {
            hide_after(&chat(VoiceChatPhase::Done, chars), spoken, following)
        };
        assert_eq!(wait(0, false, false), Some(4000));
        assert_eq!(wait(100, false, false), Some(4000 + 5500));
        assert_eq!(wait(100_000, false, false), Some(30_000));
        assert_eq!(wait(100, true, false), Some(4000));
        assert_eq!(wait(100, false, true), None);
        assert_eq!(
            hide_after(&chat(VoiceChatPhase::Live, 5), false, false),
            None
        );
        assert_eq!(
            hide_after(&chat(VoiceChatPhase::Failed, 0), false, false),
            Some(4500)
        );
        assert_eq!(
            hide_after(&chat(VoiceChatPhase::Failed, 9), false, false),
            Some(4000 + 9 * 55)
        );
    }
}
