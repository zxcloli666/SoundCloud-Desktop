use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::Event;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use ts_rs::TS;

use crate::screen::{VoiceItemKind, VoiceScreen, VoiceScroll};

pub const UI_EVENT: &str = "voice.ui";
pub const UI_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceUiPanel {
    Sound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceSoundView {
    All,
    Equalizer,
    Effects,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VoiceUiAsk {
    Screen,
    Press {
        #[serde(rename = "ref")]
        #[ts(rename = "ref")]
        target: String,
    },
    Type {
        #[serde(rename = "ref")]
        #[ts(rename = "ref")]
        target: String,
        text: String,
        submit: bool,
    },
    Scroll {
        to: VoiceScroll,
    },
    OpenItem {
        item: VoiceItemKind,
        id: String,
    },
    PlayScreen {
        n: u32,
    },
    Navigate {
        to: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        query: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        section: Option<String>,
    },
    OpenPanel {
        panel: VoiceUiPanel,
        open: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        view: Option<VoiceSoundView>,
    },
    Buttons,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceUiRequest {
    pub id: String,
    pub ask: VoiceUiAsk,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VoiceUiAnswer {
    Ok,
    Screen {
        screen: VoiceScreen,
    },
    PlayScreen {
        started: bool,
        title: String,
        urn: String,
    },
    Buttons {
        place: String,
        #[ts(type = "unknown")]
        bar: Value,
        #[ts(type = "unknown")]
        home: Value,
    },
    Fail {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceUiAnswerArgs {
    pub id: String,
    pub answer: VoiceUiAnswer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiPortError {
    Timeout,
    Closed,
    Unavailable,
}

impl UiPortError {
    pub fn reason(self) -> &'static str {
        match self {
            Self::Timeout => "ui_timeout",
            Self::Closed | Self::Unavailable => "no_page",
        }
    }
}

#[derive(Clone)]
pub struct UiPort {
    event: Event<VoiceUiRequest>,
    pending: Arc<Mutex<HashMap<String, oneshot::Sender<VoiceUiAnswer>>>>,
    seq: Arc<AtomicU64>,
    timeout: Duration,
}

impl UiPort {
    pub fn new(event: Event<VoiceUiRequest>) -> Self {
        Self::with_timeout(event, UI_TIMEOUT)
    }

    pub fn with_timeout(event: Event<VoiceUiRequest>, timeout: Duration) -> Self {
        Self {
            event,
            pending: Arc::default(),
            seq: Arc::new(AtomicU64::new(0)),
            timeout,
        }
    }

    pub async fn ask(&self, ask: VoiceUiAsk) -> Result<VoiceUiAnswer, UiPortError> {
        let id = format!("ui-{}", self.seq.fetch_add(1, Ordering::Relaxed) + 1);
        let (tx, rx) = oneshot::channel();
        self.pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id.clone(), tx);
        self.event.emit(&VoiceUiRequest {
            id: id.clone(),
            ask,
        });
        match tokio::time::timeout(self.timeout, rx).await {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(_)) => Err(UiPortError::Closed),
            Err(_) => {
                self.pending
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(&id);
                Err(UiPortError::Timeout)
            }
        }
    }

    pub fn ask_blocking(&self, rt: &Handle, ask: VoiceUiAsk) -> Result<VoiceUiAnswer, UiPortError> {
        rt.block_on(self.ask(ask))
    }

    pub fn answer(&self, id: &str, answer: VoiceUiAnswer) -> bool {
        let sender = self
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
        match sender {
            Some(tx) => tx.send(answer).is_ok(),
            None => false,
        }
    }

    pub fn pending_count(&self) -> usize {
        self.pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}
