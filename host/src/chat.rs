use std::path::PathBuf;
use std::sync::Arc;

use sc_api::{Api, Endpoints};
use sc_app::Builder;
use sc_auth::Auth;
use sc_chat::api::wire::RegisterDevice;
use sc_chat::channel::OckPin;
#[cfg(target_os = "android")]
use sc_chat::{
    ChatError, ChatResult, LinkClaimed, LinkCreated, LinkMode, LinkPoll, LoginBegin, LoginPoll,
    LoginTarget, async_trait,
};
use sc_chat_app::{Chat, Deps, Origins};
use sc_chat_runtime::SystemClock;
use sc_library::Library;
use sc_link::{Link, Sealed};
use sc_net::Net;
use sc_notify::Notifier;
use sc_store::Store;
use scd_badge::BadgeHandle;
use scd_chat::DockHandle;
use scd_keychain::KeychainHandle;

use crate::error::StartError;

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
    pub notifier: Arc<dyn Notifier>,
    pub badge: BadgeHandle,
}

pub struct Chats {
    pub chat: Chat,
    pub link: Link,
    pub dock: DockHandle,
}

/// Sealed chat login needs a working encrypted channel. On Android it can be
/// unavailable (for example when the chat keys are not ready yet), and the login
/// screen would otherwise only show "failed" instead of opening a browser.
/// Turning those failures into `Disabled` makes `sc-link` use its plain login flow.
#[cfg(target_os = "android")]
struct AndroidSealedFallback(Arc<dyn Sealed>);

#[cfg(target_os = "android")]
#[async_trait]
impl Sealed for AndroidSealedFallback {
    async fn login_begin(&self, target: LoginTarget) -> ChatResult<LoginBegin> {
        match self.0.login_begin(target).await {
            Ok(done) => Ok(done),
            Err(error) => {
                tracing::warn!(?error, "sealed login failed, using plain login");
                Err(ChatError::Disabled)
            }
        }
    }

    async fn login_poll(&self, id: &str) -> ChatResult<LoginPoll> {
        self.0.login_poll(id).await
    }

    async fn provider_begin(&self, provider: &str, target: LoginTarget) -> ChatResult<LoginBegin> {
        match self.0.provider_begin(provider, target).await {
            Ok(done) => Ok(done),
            Err(error) => {
                tracing::warn!(?error, %provider, "sealed provider login failed, using plain login");
                Err(ChatError::Disabled)
            }
        }
    }

    async fn provider_poll(&self, id: &str) -> ChatResult<LoginPoll> {
        self.0.provider_poll(id).await
    }

    async fn link_create(&self, mode: LinkMode) -> ChatResult<LinkCreated> {
        match self.0.link_create(mode).await {
            Ok(done) => Ok(done),
            Err(error) => {
                tracing::warn!(?error, "sealed link create failed, using plain flow");
                Err(ChatError::Disabled)
            }
        }
    }

    async fn link_claim(&self, mode: LinkMode, token: &str) -> ChatResult<LinkClaimed> {
        match self.0.link_claim(mode, token).await {
            Ok(done) => Ok(done),
            Err(error) => {
                tracing::warn!(?error, "sealed link claim failed, using plain flow");
                Err(ChatError::Disabled)
            }
        }
    }

    async fn link_poll(&self, id: &str) -> ChatResult<LinkPoll> {
        self.0.link_poll(id).await
    }

    fn cancel(&self) {
        self.0.cancel();
    }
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
        notifier: wiring.notifier,
        library: Some(wiring.library),
    };
    sc_chat_app::register(deps)(app);
    let chat = app
        .state::<Chat>()
        .expect("the chat module provides itself")
        .clone();
    let sealed: Arc<dyn Sealed> = chat.runtime().clone();
    #[cfg(target_os = "android")]
    let sealed: Arc<dyn Sealed> = Arc::new(AndroidSealedFallback(sealed));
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
