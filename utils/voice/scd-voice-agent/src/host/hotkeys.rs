use std::sync::Arc;

use scd_hotkeys::{HotkeyStatus, VoiceKeyEvent};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use voice_engine::{Command, Source};

use super::link::Link;
use crate::live::VoiceHotkey;

pub fn apply(link: &Link) {
    let key = link.config().activation.hotkey.filter(|_| link.active());
    let shown = match link.hotkeys.set_voice_key(key.as_deref()) {
        Ok(Some(HotkeyStatus::Registered)) => Some(VoiceHotkey::Ok),
        Ok(Some(HotkeyStatus::Taken)) => Some(VoiceHotkey::Taken),
        Ok(Some(HotkeyStatus::Unsupported)) => Some(VoiceHotkey::Unsupported),
        Ok(None) => None,
        Err(problem) => Some(VoiceHotkey::Invalid {
            problem: serde_json::to_value(problem)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default(),
        }),
    };
    link.slices
        .activation
        .change(|activation| activation.hotkey = shown);
}

pub fn listen(link: &Arc<Link>, rt: &Handle) -> tokio::task::AbortHandle {
    let mut events = link.hotkeys.voice_events();
    let weak = Arc::downgrade(link);
    rt.spawn(async move {
        loop {
            match events.recv().await {
                Ok(VoiceKeyEvent::Pressed) => {
                    let Some(link) = weak.upgrade() else {
                        return;
                    };
                    link.send(Command::Press(Source::Hotkey));
                }
                Ok(VoiceKeyEvent::Released) => {
                    let Some(link) = weak.upgrade() else {
                        return;
                    };
                    link.send(Command::Release(Source::Hotkey));
                }
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    })
    .abort_handle()
}
