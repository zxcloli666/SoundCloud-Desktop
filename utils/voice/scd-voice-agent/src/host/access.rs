use std::sync::Arc;

use scd_opener::{OpenerHandle, SettingsPage};
use voice_models::Status;

use super::link::Link;
use super::models;
use crate::ids::VoiceModelId;
use crate::live::{VoiceAccess, VoiceMic};

pub fn publish(link: &Link) {
    let missing: Vec<String> = models::required(link)
        .into_iter()
        .filter(|id| !matches!(link.store.status(id), Ok(Status::Ready)))
        .collect();
    link.slices.access.put(VoiceAccess {
        star: link.starred(),
        mic: link.permission.status(),
        models_ready: missing.is_empty(),
        needed: missing
            .iter()
            .filter_map(|id| VoiceModelId::of(id))
            .collect(),
    });
}

pub fn mic(link: &Arc<Link>, opener: Option<&OpenerHandle>) {
    match link.permission.status() {
        VoiceMic::Undetermined => {
            let link = link.clone();
            link.clone()
                .permission
                .request(Box::new(move |_| publish(&link)));
        }
        VoiceMic::Denied => {
            if let Some(opener) = opener
                && let Err(error) = opener.open_settings(SettingsPage::Microphone)
            {
                tracing::warn!(%error, "could not open the privacy settings");
            }
        }
        VoiceMic::Granted | VoiceMic::Unknown => {}
    }
}
