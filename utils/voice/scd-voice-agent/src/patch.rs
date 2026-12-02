use sc_rpc::RpcError;
use scd_settings::DesktopSettings;
use serde::{Deserialize, Deserializer};
use ts_rs::TS;

use crate::hotkey;
use crate::normalize::normalize;
use crate::types::{
    VoiceAddress, VoiceConfig, VoiceEchoMode, VoiceHeadsetGesture, VoiceLanguage, VoiceListenMode,
    VoiceRelationRole, VoiceSpeakMode,
};
use crate::voices::VoiceGender;

fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceWakePatch {
    #[ts(optional)]
    pub on: Option<bool>,
    #[ts(optional)]
    pub sensitivity: Option<f64>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceActivationPatch {
    #[serde(default, deserialize_with = "present")]
    #[ts(optional, type = "string | null")]
    pub hotkey: Option<Option<String>>,
    #[ts(optional)]
    pub hold: Option<bool>,
    #[ts(optional)]
    pub headset: Option<VoiceHeadsetGesture>,
    #[ts(optional)]
    pub wake: Option<VoiceWakePatch>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceListenPatch {
    #[ts(optional)]
    pub mode: Option<VoiceListenMode>,
    #[ts(optional)]
    pub devices: Option<Vec<String>>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceSpeakPatch {
    #[ts(optional)]
    pub mode: Option<VoiceSpeakMode>,
    #[serde(default, deserialize_with = "present")]
    #[ts(optional, type = "string | null")]
    pub device: Option<Option<String>>,
    #[ts(optional)]
    pub voice: Option<String>,
    #[ts(optional)]
    pub speed: Option<f64>,
    #[ts(optional)]
    pub pitch: Option<f64>,
    #[ts(optional)]
    pub replies: Option<bool>,
    #[ts(optional)]
    pub server: Option<bool>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceBoostsPatch {
    #[ts(optional)]
    pub artists: Option<Vec<String>>,
    #[ts(optional)]
    pub spoken: Option<Vec<String>>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceListenerPatch {
    #[serde(default, deserialize_with = "present")]
    #[ts(optional, type = "VoiceGender | null")]
    pub gender: Option<Option<VoiceGender>>,
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[ts(optional, type = "VoiceAddress | null")]
    pub address: Option<Option<VoiceAddress>>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceRelationPatch {
    #[serde(default, deserialize_with = "present")]
    #[ts(optional, type = "VoiceRelationRole | null")]
    pub role: Option<Option<VoiceRelationRole>>,
    #[ts(optional)]
    pub own: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceFollowPatch {
    #[ts(optional)]
    pub after: Option<f64>,
    #[ts(optional)]
    pub talk: Option<f64>,
}

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoicePatch {
    #[ts(optional)]
    pub enabled: Option<bool>,
    #[ts(optional)]
    pub language: Option<VoiceLanguage>,
    #[ts(optional)]
    pub activation: Option<VoiceActivationPatch>,
    #[ts(optional)]
    pub listen: Option<VoiceListenPatch>,
    #[ts(optional)]
    pub speak: Option<VoiceSpeakPatch>,
    #[ts(optional)]
    pub duck: Option<f64>,
    #[ts(optional)]
    pub echo: Option<VoiceEchoMode>,
    #[ts(optional)]
    pub llm: Option<bool>,
    #[ts(optional)]
    pub boosts: Option<VoiceBoostsPatch>,
    #[ts(optional)]
    pub listener: Option<VoiceListenerPatch>,
    #[ts(optional)]
    pub relation: Option<VoiceRelationPatch>,
    #[ts(optional)]
    pub follow: Option<VoiceFollowPatch>,
}

fn set<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

pub fn apply(
    config: &mut VoiceConfig,
    patch: VoicePatch,
    desktop: &DesktopSettings,
) -> Result<(), RpcError> {
    let mut next = config.clone();
    set(&mut next.enabled, patch.enabled);
    set(&mut next.language, patch.language);
    set(&mut next.duck, patch.duck);
    set(&mut next.echo, patch.echo);
    set(&mut next.llm, patch.llm);
    if let Some(part) = patch.activation {
        let slot = &mut next.activation;
        if let Some(raw) = part.hotkey {
            slot.hotkey = match raw {
                Some(raw) => hotkey::check(&raw, desktop)?,
                None => None,
            };
        }
        set(&mut slot.hold, part.hold);
        set(&mut slot.headset, part.headset);
        if let Some(wake) = part.wake {
            set(&mut slot.wake.on, wake.on);
            set(&mut slot.wake.sensitivity, wake.sensitivity);
        }
    }
    if let Some(part) = patch.listen {
        set(&mut next.listen.mode, part.mode);
        set(&mut next.listen.devices, part.devices);
    }
    if let Some(part) = patch.speak {
        let slot = &mut next.speak;
        set(&mut slot.mode, part.mode);
        set(&mut slot.device, part.device);
        set(&mut slot.voice, part.voice);
        set(&mut slot.speed, part.speed);
        set(&mut slot.pitch, part.pitch);
        set(&mut slot.replies, part.replies);
        set(&mut slot.server, part.server);
    }
    if let Some(part) = patch.boosts {
        set(&mut next.boosts.artists, part.artists);
        set(&mut next.boosts.spoken, part.spoken);
    }
    if let Some(part) = patch.listener {
        set(&mut next.listener.gender, part.gender);
        set(&mut next.listener.name, part.name);
        set(&mut next.listener.address, part.address);
    }
    if let Some(part) = patch.relation {
        set(&mut next.relation.role, part.role);
        set(&mut next.relation.own, part.own);
    }
    if let Some(part) = patch.follow {
        set(&mut next.follow.after, part.after);
        set(&mut next.follow.talk, part.talk);
    }
    normalize(&mut next);
    *config = next;
    Ok(())
}
