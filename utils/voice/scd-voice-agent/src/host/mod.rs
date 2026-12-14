mod access;
mod bind;
mod catalog;
mod devices;
mod fetch;
mod follow;
mod headset;
mod hotkeys;
mod link;
mod models;
mod output;
mod previews;
mod pump;
mod resolve;
mod rpc;
mod rpc_args;
mod server;
mod setup;
mod slices;
mod wake_confirm;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use sc_app::Builder;
use scd_opener::OpenerHandle;
use voice_audio::{Capture, DeviceList, RefTap};
use voice_engine::{Command, Deps, Engine};
use voice_models::Store;

pub use bind::{OWNED_SETTLE, bind, bind_with};
pub use catalog::ApiCatalog;
pub use link::Link;
pub use rpc::{
    clear_llm_api_key, close_island, download_missing_models, download_model, list_llm_models,
    open_mic_access, play_preview, refresh_devices, set_headset_learn, set_llm_api_key,
    start_listening, stop_listening, stop_preview, test_llm_endpoint,
};
pub use rpc_args::{
    VoiceAnswerArgs, VoiceApiKeyArgs, VoiceEndpointModelsArgs, VoiceEndpointTestArgs,
    VoiceHoldArgs, VoiceMeterArgs, VoiceModelArgs, VoicePreviewArgs, VoiceSourceArgs,
    VoiceTextArgs, VoiceUndoArgs,
};
pub use server::{ApiListenServer, ApiServer};
pub use setup::{
    CaptureFactory, Commands, HeadsetPort, MainThread, OutputFactory, Permission, SystemPermission,
    VoiceHost, VoiceSetup,
};
pub use slices::Slices;
pub use wake_confirm::{CONFIRM_MS as WAKE_CONFIRM_MS, WakeConfirm};

use self::fetch::ModelFetch;
use self::headset::{Gestures, Hook};
use self::output::MasterOutput;
use crate::handle::VoiceHandle;
use crate::island::Island;

const MODELS_DIR: &str = "voice-models";
const PHRASES_DIR: &str = "voice-phrases";
const QUIT_WITHIN: Duration = Duration::from_millis(500);

pub struct Running {
    pub link: Arc<Link>,
    pub gestures: Arc<Gestures>,
    pub opener: Option<OpenerHandle>,
}

pub struct Voice(pub Option<Arc<Running>>);

pub fn attach(app: &mut Builder, handle: &VoiceHandle, slices: Slices, host: Option<VoiceHost>) {
    rpc::register_methods(app);
    let running = host
        .filter(|host| host.setup.run)
        .map(|host| Arc::new(start(app, handle, slices, host)));
    app.provide(Voice(running));
}

fn start(app: &Builder, handle: &VoiceHandle, slices: Slices, host: VoiceHost) -> Running {
    let VoiceHost {
        api,
        net,
        audio,
        hotkeys,
        headset,
        storage,
        setup,
    } = host;
    let rt = app.runtime().clone();
    let tap = RefTap::new();
    let capture = match setup.capture {
        Some(make) => make(tap.clone()),
        None => Capture::new(tap.clone()),
    };
    let root = setup
        .models_root
        .unwrap_or_else(|| app.config().data_dir.join(MODELS_DIR));
    let fetch = Arc::new(ModelFetch {
        net,
        rt: rt.clone(),
    });
    let store = Arc::new(match setup.manifest {
        Some((manifest, options)) => Store::with_manifest(root, manifest, fetch, options),
        None => Store::at(root, &format!("{storage}/voice-models"), fetch),
    });
    let retired = store.clone();
    rt.spawn_blocking(move || retired.drop_retired());
    let library = Arc::default();
    let catalog = ApiCatalog {
        api: api.clone(),
        rt: rt.clone(),
        library: Arc::clone(&library),
    };
    let output = match setup.output {
        Some(make) => make(tap),
        None => Box::new(MasterOutput::new(audio, rt.clone(), tap)),
    };
    let server = setup.server.unwrap_or_else(|| {
        Arc::new(ApiServer {
            api: api.clone(),
            rt: rt.clone(),
        })
    });
    let stt = setup.stt.unwrap_or_else(|| {
        Arc::new(ApiListenServer {
            api,
            rt: rt.clone(),
        })
    });
    let deps = Deps {
        capture,
        store: store.clone(),
        catalog: Arc::new(catalog.clone()),
        output,
        devices: DeviceList::default(),
        timing: setup.timing,
        phrases: app.config().cache_dir.join(PHRASES_DIR),
        voice: setup.voice,
        server: Some(server),
        stt: Some(stt),
    };
    let (engine, events) = Engine::start(deps);
    let keys: Arc<dyn crate::chat::ApiKeyVault> = match setup.keychain {
        Some(keychain) => Arc::new(crate::chat::KeychainApiKeyVault(keychain)),
        None => Arc::new(crate::chat::MemoryApiKeyVault::default()),
    };
    let llm_http = crate::chat::DirectLlm::client();
    let llm_slice = slices.llm_status.clone();
    let llm_keys = keys.clone();
    let llama = crate::chat::LlamaRunner::new(
        store.clone(),
        llm_http.clone(),
        &rt,
        Arc::new(move |state| {
            let has_api_key = llm_keys.load().ok().flatten().is_some();
            llm_slice.change(|st| {
                st.has_api_key = has_api_key;
                st.llama_running = state.running;
                st.llama_model = state.model.clone();
                st.llama_engine_available = state.engine_available;
            });
        }),
    );
    let direct = Arc::new(crate::chat::DirectLlm::new(llm_http, llama, keys));
    let permission = setup
        .permission
        .unwrap_or_else(|| Arc::new(SystemPermission { main: setup.main }));
    let star = follow::premium(app.store());
    let chat_slot: Arc<Mutex<Option<Arc<crate::chat::ChatSession>>>> = Arc::default();
    let cancelling = engine.clone();
    let cancelling_chat = chat_slot.clone();
    let island = Island::new(
        slices.island.clone(),
        rt.clone(),
        handle.clock.clone(),
        Arc::new(move || {
            if let Some(chat) = cancelling_chat
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
            {
                chat.cancel_all();
            }
            cancelling.send(Command::Cancel);
        }),
    );
    let link = Arc::new(Link {
        engine: engine.clone(),
        store,
        slices,
        voice: handle.clone(),
        library,
        catalog,
        permission,
        hotkeys: hotkeys.clone(),
        listing: setup.listing,
        commands: setup.commands,
        island,
        exec: Default::default(),
        chat: chat_slot,
        direct,
        app_store: app.store().clone(),
        applied: Default::default(),
        star: Arc::new(star.into()),
        meter: false.into(),
        drawing: Arc::new(true.into()),
        drawing_task: Default::default(),
        devices: Default::default(),
        watching: Default::default(),
        installs: Default::default(),
        previewing: Default::default(),
        wake_confirm: WakeConfirm::new(handle.clone(), rt.clone()),
    });
    link.send(Command::Star(star));
    link.publish_llm_status();
    let pump = pump::spawn(link.clone(), events);
    let hotkeys_task = hotkeys::listen(&link, &rt);
    let gestures = Gestures::new(link.clone(), rt);
    headset(Some(Arc::new(Hook(gestures.clone()))));
    let follow_task = follow::follow(app, &link);
    let quitting = link.clone();
    handle.set_stopper(Box::new(move || {
        follow_task.abort();
        hotkeys_task.abort();
        if let Some(task) = quitting
            .drawing_task
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            task.abort();
        }
        quitting.wake_confirm.shutdown();
        quitting.island.shutdown();
        if let Some(chat) = quitting
            .chat
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            chat.shutdown();
        }
        quitting.direct.llama().shutdown();
        quitting
            .exec
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        devices::shutdown(&quitting);
        headset(None);
        let _ = hotkeys.set_voice_key(None);
        engine.quit(QUIT_WITHIN);
        if let Some(thread) = pump {
            let _ = thread.join();
        }
    }));
    Running {
        link,
        gestures,
        opener: app.state::<OpenerHandle>().cloned(),
    }
}
