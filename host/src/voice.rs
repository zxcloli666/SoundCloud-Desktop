use std::sync::Arc;

use sc_api::Api;
use sc_app::Builder;
use sc_audio::Engine;
use sc_net::Net;
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_hotkeys::HotkeysHandle;
use scd_keychain::KeychainHandle;
use scd_media_keys::MediaKeysHandle;
use scd_settings::DesktopSettingsHandle;
use scd_voice_agent::{VoiceDeps, VoiceHandle, VoiceHost, VoiceSetup};

use crate::error::StartError;

pub struct Wiring {
    pub setup: VoiceSetup,
    pub api: Api,
    pub net: Net,
    pub audio: Engine,
    pub hotkeys: HotkeysHandle,
    pub media_keys: MediaKeysHandle,
    pub keychain: KeychainHandle,
    pub storage: String,
    pub store: Store,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> Result<VoiceHandle, StartError> {
    let keys = wiring.media_keys;
    let mut setup = wiring.setup;
    if setup.keychain.is_none() {
        setup.keychain = Some(wiring.keychain);
    }
    let voice = scd_voice_agent::register(
        app,
        VoiceDeps {
            store: wiring.store,
            settings: wiring.settings,
            desktop: wiring.desktop,
            clock: scd_voice_agent::system_clock(),
            host: Some(VoiceHost {
                api: wiring.api,
                net: wiring.net,
                audio: wiring.audio,
                hotkeys: wiring.hotkeys,
                headset: Arc::new(move |hook| keys.set_headset(hook)),
                storage: wiring.storage,
                setup,
            }),
        },
    )?;
    Ok(voice)
}
