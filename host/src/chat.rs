use std::path::PathBuf;
use std::sync::Arc;

use sc_api::{Api, Endpoints};
use sc_app::Builder;
use sc_auth::Auth;
use sc_chat::api::wire::RegisterDevice;
use sc_chat::channel::OckPin;
use sc_chat_app::{Chat, Deps, Origins};
use sc_chat_runtime::SystemClock;
use sc_library::Library;
use sc_link::{Link, Sealed};
use sc_net::Net;
use sc_store::Store;
use scd_badge::BadgeHandle;
use scd_chat::DockHandle;
use scd_keychain::KeychainHandle;
use scd_notify::NotifyHandle;
use scd_tray::TrayHandle;

use crate::error::StartError;
use crate::raise::RaiseOnClick;

#[derive(Clone)]
pub struct ChatSetup {
    pub dir: PathBuf,
    pub origin: Option<String>,
    pub pin: Option<OckPin>,
    pub wake: bool,
    pub public_watch: bool,
}

impl ChatSetup {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            origin: None,
            pin: None,
            wake: false,
            public_watch: false,
        }
    }

    pub fn origins(&self, api: &Endpoints) -> Origins {
        match &self.origin {
            Some(origin) => Origins::fixed(origin),
            None => Origins::edge(&api.main, &api.star),
        }
    }
}

pub struct Wiring {
    pub setup: ChatSetup,
    pub origins: Origins,
    pub version: String,
    pub store: Store,
    pub api: Api,
    pub auth: Auth,
    pub net: Net,
    pub library: Library,
    pub keychain: KeychainHandle,
    pub notify: NotifyHandle,
    pub badge: BadgeHandle,
    pub tray: TrayHandle,
}

pub struct Chats {
    pub chat: Chat,
    pub link: Link,
    pub dock: DockHandle,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> Result<Chats, StartError> {
    let dock = scd_chat::register(app, &wiring.store)?;
    let deps = Deps {
        dir: wiring.setup.dir,
        device: device(wiring.version),
        vault: Arc::new(wiring.keychain),
        clock: Arc::new(SystemClock),
        origins: wiring.origins,
        ock: wiring.setup.pin,
        wake: wiring.setup.wake,
        public_watch: wiring.setup.public_watch,
        net: wiring.net,
        auth: wiring.auth.clone(),
        badge: Arc::new(wiring.badge),
        notifier: Arc::new(RaiseOnClick::new(wiring.notify, wiring.tray)),
        library: Some(wiring.library),
    };
    sc_chat_app::register(deps)(app);
    let chat = app
        .state::<Chat>()
        .expect("the chat module provides itself")
        .clone();
    let sealed: Arc<dyn Sealed> = chat.runtime().clone();
    let link = sc_link::register(app, &wiring.store, &wiring.api, &wiring.auth, Some(sealed))?;
    Ok(Chats { chat, link, dock })
}

fn device(version: String) -> RegisterDevice {
    let (platform, name) = match std::env::consts::OS {
        "macos" => ("macos", "macOS"),
        "windows" => ("windows", "Windows"),
        _ => ("linux", "Linux"),
    };
    RegisterDevice {
        platform: platform.to_owned(),
        name: name.to_owned(),
        app_version: version,
        caps: Vec::new(),
    }
}
