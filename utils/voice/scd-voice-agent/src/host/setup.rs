use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use sc_api::Api;
use sc_audio::Engine as Audio;
use sc_net::Net;
use scd_hotkeys::HotkeysHandle;
use scd_keychain::KeychainHandle;
use scd_media_keys::HeadsetHook;
use voice_audio::{Capture, DeviceList, RefTap};
use voice_engine::{CommandEvent, ListenServer, Output, Server, Timing, Voice};
use voice_models::{Manifest, Options};

use super::link::Link;

use crate::live::VoiceMic;

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;
pub type HeadsetPort = Arc<dyn Fn(Option<Arc<dyn HeadsetHook>>) + Send + Sync>;
pub type Commands = Arc<dyn Fn(&Link, CommandEvent) + Send + Sync>;
pub type CaptureFactory = Box<dyn FnOnce(RefTap) -> Capture + Send>;
pub type OutputFactory = Box<dyn FnOnce(RefTap) -> Box<dyn Output> + Send>;

pub trait Permission: Send + Sync {
    fn status(&self) -> VoiceMic;
    fn request(&self, done: Box<dyn FnOnce(bool) + Send>);
}

pub struct SystemPermission {
    pub main: Option<MainThread>,
}

impl Permission for SystemPermission {
    fn status(&self) -> VoiceMic {
        match voice_audio::permission::status() {
            voice_audio::permission::Permission::Granted => VoiceMic::Granted,
            voice_audio::permission::Permission::Denied => VoiceMic::Denied,
            voice_audio::permission::Permission::Undetermined => VoiceMic::Undetermined,
            voice_audio::permission::Permission::Unknown => VoiceMic::Unknown,
        }
    }

    fn request(&self, done: Box<dyn FnOnce(bool) + Send>) {
        let ask = move || voice_audio::permission::request(done);
        match &self.main {
            Some(main) => main(Box::new(ask)),
            None => ask(),
        }
    }
}

pub struct VoiceSetup {
    pub run: bool,
    pub main: Option<MainThread>,
    pub capture: Option<CaptureFactory>,
    pub output: Option<OutputFactory>,
    pub listing: fn() -> DeviceList,
    pub permission: Option<Arc<dyn Permission>>,
    pub voice: Option<Arc<Mutex<dyn Voice>>>,
    pub server: Option<Arc<dyn Server>>,
    pub stt: Option<Arc<dyn ListenServer>>,
    pub keychain: Option<KeychainHandle>,
    pub models_root: Option<PathBuf>,
    pub manifest: Option<(Manifest, Options)>,
    pub timing: Timing,
    pub commands: Option<Commands>,
}

impl VoiceSetup {
    pub fn system() -> Self {
        Self {
            run: true,
            ..Self::disabled()
        }
    }

    pub fn disabled() -> Self {
        Self {
            run: false,
            main: None,
            capture: None,
            output: None,
            listing: voice_audio::devices::list,
            permission: None,
            voice: None,
            server: None,
            stt: None,
            keychain: None,
            models_root: None,
            manifest: None,
            timing: Timing::default(),
            commands: None,
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main = Some(Arc::new(dispatch));
    }
}

pub struct VoiceHost {
    pub api: Api,
    pub net: Net,
    pub audio: Audio,
    pub hotkeys: HotkeysHandle,
    pub headset: HeadsetPort,
    pub storage: String,
    pub setup: VoiceSetup,
}
