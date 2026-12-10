#![allow(dead_code)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_settings::Language;
use sc_store::Store;
use scd_keychain::KeychainHandle;
use scd_settings::DesktopSettingsHandle;
use scd_voice_agent::{VoiceDeps, VoiceHandle, register};

pub const NOW: i64 = 1_764_100_000_000;

pub(super) struct NoopWindow;

impl Window for NoopWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _fullscreen: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

pub(super) struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _path: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub struct Started {
    pub app: App,
    pub voice: VoiceHandle,
    pub desktop: DesktopSettingsHandle,
    pub time: Arc<AtomicI64>,
}

impl Started {
    pub fn version(&self) -> u64 {
        self.app.snapshot(&[]).version
    }

    pub fn slice(&self, key: &str) -> serde_json::Value {
        let shot = self.app.snapshot(&[key.to_owned()]);
        (*shot.slices[0].value).clone()
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        self.voice.shutdown();
    }
}

pub mod app_rig;
pub mod chat;
pub mod fakes;
pub mod http;
pub mod news;
pub mod port;
pub mod rig;
pub mod session;
pub mod sse;
pub mod tools;

pub fn start(dir: &Path, language: Language) -> Started {
    start_with(dir, language, |_| None)
}

pub fn start_with(
    dir: &Path,
    language: Language,
    wire: impl FnOnce(&mut sc_app::Builder) -> Option<scd_voice_agent::VoiceHost>,
) -> Started {
    let runtime = tokio::runtime::Handle::current();
    let store =
        Store::new(dir.join("state"), runtime.clone()).with_throttle(Duration::from_millis(20));
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, runtime, ports);
    let settings = sc_settings::register(&mut builder, &store, None).unwrap();
    settings
        .update(|settings| {
            settings.language = language;
            Ok(())
        })
        .unwrap();
    let chat_dir = dir.join("chat");
    let keychain = KeychainHandle::in_memory(&chat_dir, chat_dir.join("chat.db"));
    let desktop = scd_settings::register(&mut builder, &store, &keychain).unwrap();
    let time = Arc::new(AtomicI64::new(NOW));
    let clock = time.clone();
    let host = wire(&mut builder);
    let voice = register(
        &mut builder,
        VoiceDeps {
            store,
            settings,
            desktop: desktop.clone(),
            clock: Arc::new(move || clock.load(Ordering::SeqCst)),
            host,
        },
    )
    .unwrap();
    Started {
        app: builder.build(),
        voice,
        desktop,
        time,
    }
}

pub fn put_legacy(dir: &Path, fixture: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
    std::fs::copy(path, dir.join("sc-voice.json")).unwrap();
}
