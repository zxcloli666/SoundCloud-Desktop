#![cfg(target_os = "android")]

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use jni::JNIEnv;
use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jint, jlong, jstring};
#[cfg(not(feature = "full-host"))]
use sc_app::{Config, NoPicker, Opener, PortError, Ports, Window};
use serde_json::json;

#[cfg(feature = "full-host")]
mod app_icon;
#[cfg(feature = "full-host")]
mod downloads;
#[cfg(feature = "full-host")]
mod jni_bridge;
#[cfg(feature = "full-host")]
mod media;
#[cfg(feature = "full-host")]
mod notify;
#[cfg(feature = "full-host")]
mod pay;
#[cfg(feature = "full-host")]
mod picker;
#[cfg(feature = "full-host")]
mod ports;

#[cfg(feature = "full-host")]
use crate::jni_bridge::JniBridge;
#[cfg(feature = "full-host")]
use crate::picker::{PickOutcome, PickerInbox};
#[cfg(feature = "full-host")]
use crate::ports::{AndroidWindow, HostControl, HostPaths, WindowFlags};

const START_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(feature = "full-host")]
const ISSUE_URL_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(feature = "full-host")]
enum HostCommand {
    SetActive { visible: bool, focused: bool },
    Refresh,
    IssueUrl(mpsc::Sender<Result<String, String>>),
    OpenUrl(String),
    NotificationClick(String),
    Stop,
}

#[cfg(feature = "full-host")]
struct HostRuntime {
    commands: mpsc::Sender<HostCommand>,
    join: Option<thread::JoinHandle<()>>,
}

#[cfg(feature = "full-host")]
static HOST: Mutex<Option<HostRuntime>> = Mutex::new(None);
static STOPPING_HOSTS: Mutex<Vec<thread::JoinHandle<()>>> = Mutex::new(Vec::new());

#[cfg(not(feature = "full-host"))]
struct MinimalRuntime {
    stop: mpsc::Sender<()>,
    join: Option<thread::JoinHandle<()>>,
}

#[cfg(not(feature = "full-host"))]
static RUNNING: Mutex<Option<MinimalRuntime>> = Mutex::new(None);

#[cfg(not(feature = "full-host"))]
struct AndroidWindow;

#[cfg(not(feature = "full-host"))]
impl Window for AndroidWindow {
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

#[cfg(not(feature = "full-host"))]
struct AndroidOpener;

#[cfg(not(feature = "full-host"))]
impl Opener for AndroidOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _path: &std::path::Path) -> Result<(), PortError> {
        Ok(())
    }
}

fn store_stopping_host(handle: thread::JoinHandle<()>) {
    let mut guard = STOPPING_HOSTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    guard.push(handle);
    let mut at = 0;
    while at < guard.len() {
        if guard[at].is_finished() {
            let finished = guard.remove(at);
            let _ = finished.join();
        } else {
            at += 1;
        }
    }
}

fn reap_stopping_hosts() {
    let mut guard = STOPPING_HOSTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let mut at = 0;
    while at < guard.len() {
        if guard[at].is_finished() {
            let finished = guard.remove(at);
            let _ = finished.join();
        } else {
            at += 1;
        }
    }
}

#[cfg(feature = "full-host")]
fn stop_host() {
    let runtime = HOST.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(runtime) = runtime {
        let _ = runtime.commands.send(HostCommand::Stop);
        if let Some(join) = runtime.join {
            store_stopping_host(join);
        }
    }
    PickerInbox::global().fail_all("host stopped");
}

#[cfg(not(feature = "full-host"))]
fn stop_host() {
    let runtime = RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(runtime) = runtime {
        let _ = runtime.stop.send(());
        if let Some(join) = runtime.join {
            store_stopping_host(join);
        }
    }
}

#[cfg(feature = "full-host")]
fn start_host_full(
    bridge: Arc<JniBridge>,
    data_dir: String,
    cache_dir: String,
    log_dir: String,
    export_dir: String,
    version: String,
) -> Result<String, String> {
    stop_host();
    reap_stopping_hosts();
    let (result_tx, result_rx) = mpsc::channel::<Result<String, String>>();
    let (commands, command_rx) = mpsc::channel();
    let control = HostControl {
        bridge: bridge.clone(),
        flags: Arc::new(WindowFlags::default()),
        commands: commands.clone(),
    };
    let paths = HostPaths {
        data_dir: PathBuf::from(data_dir),
        cache_dir: PathBuf::from(cache_dir),
        log_dir: PathBuf::from(log_dir),
        export_dir: PathBuf::from(export_dir),
        version,
    };
    let thread_bridge = Arc::clone(&bridge);
    let join = thread::Builder::new()
        .name("scd-android-host".to_owned())
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_host(paths, control, command_rx, &result_tx)
            }));
            match outcome {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    let _ = result_tx.send(Err(error));
                }
                Err(payload) => {
                    let message = format!("host panicked: {}", panic_text(payload.as_ref()));
                    thread_bridge.native_log("error", &message);
                    let _ = result_tx.send(Err(message));
                }
            }
        })
        .map_err(|error| format!("android host thread failed: {error}"))?;

    let result = match result_rx.recv_timeout(START_TIMEOUT) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => {
            let _ = commands.send(HostCommand::Stop);
            store_stopping_host(join);
            return Err("host did not start in time".to_owned());
        }
        Err(RecvTimeoutError::Disconnected) => {
            let _ = join.join();
            return Err("host thread exited before starting".to_owned());
        }
    };
    match result {
        Ok(url) => {
            *HOST.lock().unwrap_or_else(PoisonError::into_inner) = Some(HostRuntime {
                commands,
                join: Some(join),
            });
            Ok(url)
        }
        Err(error) => {
            let _ = commands.send(HostCommand::Stop);
            let _ = join.join();
            Err(error)
        }
    }
}

#[cfg(feature = "full-host")]
fn run_host(
    paths: HostPaths,
    control: HostControl,
    command_rx: mpsc::Receiver<HostCommand>,
    result_tx: &mpsc::Sender<Result<String, String>>,
) -> Result<(), String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    for dir in [&paths.data_dir, &paths.cache_dir, &paths.log_dir] {
        std::fs::create_dir_all(dir).map_err(|error| format!("data directory: {error}"))?;
    }
    let _ = std::fs::create_dir_all(&paths.export_dir);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("tokio runtime failed: {error}"))?;
    let mut setup = scd_host::Setup::android(paths.data_dir, paths.cache_dir, paths.log_dir)
        .with_version(paths.version);
    let (media_tx, media_rx) = tokio::sync::mpsc::unbounded_channel();
    media::install_events(media_tx);
    setup.media_keys = scd_media_keys::MediaKeysConfig::custom(
        Box::new(media::AndroidMediaDriver::new(Arc::clone(&control.bridge))),
        Some(media_rx),
    );
    setup.notify = scd_notify::NotifyConfig::custom(Box::new(notify::AndroidNotifyDriver::new(
        Arc::clone(&control.bridge),
    )));
    setup.pay.window = Some(Arc::new(pay::AndroidPayWindow::new(
        Arc::clone(&control.bridge),
        runtime.handle().clone(),
    )));
    setup.app_icon = scd_app_icon::AppIconConfig::custom(Arc::new(
        app_icon::AndroidAppIconDriver::new(Arc::clone(&control.bridge)),
    ));
    setup.opener = setup
        .opener
        .with_runner(ports::opener_runner(Arc::clone(&control.bridge)));
    setup.dialogs = scd_dialogs::DialogsConfig::with_runner(ports::dialog_runner(
        control.clone(),
        paths.export_dir,
    ));
    let window = Arc::new(AndroidWindow::new(control.clone()));
    let host = runtime
        .block_on(scd_host::Host::start(setup, window, None))
        .map_err(|error| format!("host start failed: {error}"))?;
    media::install_engine(host.app().state::<sc_audio::Engine>().clone());
    downloads::start(host.app().clone(), Arc::clone(&control.bridge));
    let url = host.issue_main_url();
    if result_tx.send(Ok(url)).is_err() {
        drop(host);
        return Ok(());
    }
    while let Ok(command) = command_rx.recv() {
        match command {
            HostCommand::SetActive { visible, focused } => {
                control.flags.set_active(visible, focused);
                apply_window(&host, &control.flags);
            }
            HostCommand::Refresh => apply_window(&host, &control.flags),
            HostCommand::IssueUrl(reply) => {
                let _ = reply.send(Ok(host.issue_main_url()));
            }
            HostCommand::OpenUrl(url) => {
                control.bridge.native_log("info", "opening app link");
                host.open_urls(&[url]);
            }
            HostCommand::NotificationClick(id) => {
                host.notification_clicked(&id);
            }
            HostCommand::Stop => break,
        }
    }
    drop(host);
    Ok(())
}

#[cfg(feature = "full-host")]
fn apply_window(host: &scd_host::Host, flags: &WindowFlags) {
    let state = flags.state();
    host.set_window(state);
    host.set_surface("main", state.visible);
}

#[cfg(feature = "full-host")]
fn issue_host_url() -> Result<String, String> {
    let commands = HOST
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|runtime| runtime.commands.clone())
        .ok_or_else(|| "host is not running".to_owned())?;
    let (reply_tx, reply_rx) = mpsc::channel();
    commands
        .send(HostCommand::IssueUrl(reply_tx))
        .map_err(|_| "host thread stopped".to_owned())?;
    match reply_rx.recv_timeout(ISSUE_URL_TIMEOUT) {
        Ok(result) => result,
        Err(_) => Err("host did not answer the URL request".to_owned()),
    }
}

#[cfg(not(feature = "full-host"))]
fn issue_host_url() -> Result<String, String> {
    Err("host URL is unavailable in the minimal Android build".to_owned())
}

#[cfg(feature = "full-host")]
fn set_host_active(visible: bool, focused: bool) {
    if let Some(runtime) = HOST.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
        let _ = runtime
            .commands
            .send(HostCommand::SetActive { visible, focused });
    }
}

#[cfg(not(feature = "full-host"))]
fn set_host_active(_visible: bool, _focused: bool) {}

#[cfg(feature = "full-host")]
fn open_host_url(url: String) -> bool {
    let Some(runtime) = HOST
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|runtime| runtime.commands.clone())
    else {
        return false;
    };
    runtime.send(HostCommand::OpenUrl(url)).is_ok()
}

#[cfg(not(feature = "full-host"))]
fn open_host_url(_url: String) -> bool {
    false
}

#[cfg(not(feature = "full-host"))]
fn start_host_minimal(
    data_dir: String,
    cache_dir: String,
    log_dir: String,
) -> Result<String, String> {
    stop_host();
    reap_stopping_hosts();
    let (result_tx, result_rx) = mpsc::channel::<Result<String, String>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let join = thread::Builder::new()
        .name("scd-android-host".to_owned())
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_minimal_host(data_dir, cache_dir, log_dir, &result_tx, &stop_rx)
            }));
            match outcome {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    let _ = result_tx.send(Err(error));
                }
                Err(payload) => {
                    let _ = result_tx.send(Err(format!(
                        "host panicked: {}",
                        panic_text(payload.as_ref())
                    )));
                }
            }
        })
        .map_err(|error| format!("android host thread failed: {error}"))?;

    let result = match result_rx.recv_timeout(START_TIMEOUT) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => {
            let _ = stop_tx.send(());
            store_stopping_host(join);
            return Err("host did not start in time".to_owned());
        }
        Err(RecvTimeoutError::Disconnected) => {
            let _ = join.join();
            return Err("host thread exited before starting".to_owned());
        }
    };
    match result {
        Ok(url) => {
            *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) = Some(MinimalRuntime {
                stop: stop_tx,
                join: Some(join),
            });
            Ok(url)
        }
        Err(error) => {
            let _ = stop_tx.send(());
            let _ = join.join();
            Err(error)
        }
    }
}

#[cfg(not(feature = "full-host"))]
fn run_minimal_host(
    data_dir: String,
    cache_dir: String,
    log_dir: String,
    result_tx: &mpsc::Sender<Result<String, String>>,
    stop_rx: &mpsc::Receiver<()>,
) -> Result<(), String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let _ = &log_dir;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("tokio runtime failed: {error}"))?;
    let mut builder = sc_app::App::builder(
        Config {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            data_dir: PathBuf::from(&data_dir),
            cache_dir: PathBuf::from(&cache_dir),
        },
        runtime.handle().clone(),
        Ports {
            window: Arc::new(AndroidWindow),
            opener: Arc::new(AndroidOpener),
            picker: Arc::new(NoPicker),
        },
    );
    builder.slice(
        "auth.session",
        json!({
            "logged_in": false,
            "validated": true,
            "user": null,
            "premium": false,
            "recovery": {
                "phase": "idle",
                "reason": "session",
                "busy": false,
                "failure": null,
                "signed_in_at": 0
            }
        }),
    );
    let app = builder.build();
    let server = runtime
        .block_on(scd_http::Server::start(app, scd_http::Ui::Embedded))
        .map_err(|error| format!("local server start failed: {error}"))?;
    let url = server.issue_url();
    let _ = result_tx.send(Ok(url));
    let _ = stop_rx.recv();
    drop(server);
    Ok(())
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic".to_owned()
    }
}

fn catch_panic<T>(name: &str, fallback: T, job: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
        Ok(value) => value,
        Err(payload) => {
            eprintln!(
                "scd-android: panic in {name}: {}",
                panic_text(payload.as_ref())
            );
            fallback
        }
    }
}

fn catch_panic_result<T>(name: &str, job: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
        Ok(result) => result,
        Err(payload) => Err(format!("{name} panicked: {}", panic_text(payload.as_ref()))),
    }
}

fn read_string(env: &mut JNIEnv, value: &JString, name: &str) -> Result<String, String> {
    env.get_string(value)
        .map(Into::into)
        .map_err(|error| format!("invalid {name}: {error}"))
}

fn reply(env: &mut JNIEnv, payload: String) -> jstring {
    match env.new_string(payload) {
        Ok(value) => value.into_raw(),
        Err(error) => {
            eprintln!("scd-android: could not return bridge reply: {error}");
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_start(
    mut env: JNIEnv,
    class: JClass,
    data_dir: JString,
    cache_dir: JString,
    log_dir: JString,
    export_dir: JString,
    version: JString,
) -> jstring {
    let result = catch_panic_result("start", || -> Result<String, String> {
        let data_dir = read_string(&mut env, &data_dir, "data_dir")?;
        let cache_dir = read_string(&mut env, &cache_dir, "cache_dir")?;
        let log_dir = read_string(&mut env, &log_dir, "log_dir")?;
        let export_dir = read_string(&mut env, &export_dir, "export_dir")?;
        let version = read_string(&mut env, &version, "version")?;
        #[cfg(feature = "full-host")]
        {
            let bridge = JniBridge::install(&mut env, &class)?;
            start_host_full(bridge, data_dir, cache_dir, log_dir, export_dir, version)
        }
        #[cfg(not(feature = "full-host"))]
        {
            let _ = (&class, &export_dir, &version);
            start_host_minimal(data_dir, cache_dir, log_dir)
        }
    });
    let payload = match result {
        Ok(url) => json!({ "ok": true, "url": url }).to_string(),
        Err(error) => json!({ "ok": false, "error": error }).to_string(),
    };
    reply(&mut env, payload)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_stop(
    _env: JNIEnv,
    _class: JClass,
) {
    catch_panic("stop", (), stop_host);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_issueUrl(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let payload = match catch_panic_result("issueUrl", issue_host_url) {
        Ok(url) => json!({ "ok": true, "url": url }).to_string(),
        Err(error) => json!({ "ok": false, "error": error }).to_string(),
    };
    reply(&mut env, payload)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_openUrl(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jboolean {
    let opened = catch_panic("openUrl", false, || {
        read_string(&mut env, &url, "url")
            .map(open_host_url)
            .unwrap_or(false)
    });
    if opened { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_setActive(
    _env: JNIEnv,
    _class: JClass,
    visible: jboolean,
    focused: jboolean,
) {
    catch_panic("setActive", (), || {
        set_host_active(visible != 0, focused != 0);
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_notificationClick(
    mut env: JNIEnv,
    _class: JClass,
    id: JString,
) {
    catch_panic("notificationClick", (), || {
        #[cfg(feature = "full-host")]
        {
            if let Ok(id) = read_string(&mut env, &id, "notification id") {
                let commands = HOST
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .as_ref()
                    .map(|runtime| runtime.commands.clone());
                if let Some(commands) = commands {
                    let _ = commands.send(HostCommand::NotificationClick(id));
                }
            }
        }
        #[cfg(not(feature = "full-host"))]
        {
            let _ = (&mut env, &id);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_payAllows(
    mut env: JNIEnv,
    _class: JClass,
    id: jlong,
    url: JString,
) -> jboolean {
    let allowed = catch_panic("payAllows", false, || {
        #[cfg(feature = "full-host")]
        {
            read_string(&mut env, &url, "pay url")
                .map(|url| pay::allows(id as u64, &url))
                .unwrap_or(false)
        }
        #[cfg(not(feature = "full-host"))]
        {
            let _ = (&mut env, id, &url);
            false
        }
    });
    if allowed { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_payPageLoaded(
    mut env: JNIEnv,
    _class: JClass,
    id: jlong,
    url: JString,
) {
    catch_panic("payPageLoaded", (), || {
        #[cfg(feature = "full-host")]
        {
            if let Ok(url) = read_string(&mut env, &url, "pay url") {
                pay::loaded(id as u64, url);
            }
        }
        #[cfg(not(feature = "full-host"))]
        {
            let _ = (&mut env, id, &url);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_payClosed(
    _env: JNIEnv,
    _class: JClass,
    id: jlong,
) {
    catch_panic("payClosed", (), || {
        #[cfg(feature = "full-host")]
        pay::closed(id as u64);
        #[cfg(not(feature = "full-host"))]
        let _ = id;
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_payFailed(
    _env: JNIEnv,
    _class: JClass,
    id: jlong,
) {
    catch_panic("payFailed", (), || {
        #[cfg(feature = "full-host")]
        pay::failed(id as u64);
        #[cfg(not(feature = "full-host"))]
        let _ = id;
    });
}

static ANDROID_CONTEXT: Mutex<bool> = Mutex::new(false);

fn initialize_android_context(env: &mut JNIEnv, context: &JObject) -> Result<(), String> {
    let mut initialized = ANDROID_CONTEXT
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if *initialized {
        return Ok(());
    }
    let vm = env
        .get_java_vm()
        .map_err(|error| format!("android context vm failed: {error}"))?;
    let global = env
        .new_global_ref(context)
        .map_err(|error| format!("android context ref failed: {error}"))?;
    let vm_ptr = vm.get_java_vm_pointer().cast();
    let context_ptr = global.as_obj().as_raw() as *mut std::ffi::c_void;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        ndk_context::initialize_android_context(vm_ptr, context_ptr);
    }));
    match outcome {
        Ok(()) => {
            // The Application context lives for the whole process, so the global ref is kept.
            std::mem::forget(global);
            *initialized = true;
            Ok(())
        }
        Err(payload) => Err(format!(
            "android context init panicked: {}",
            panic_text(payload.as_ref())
        )),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_setAndroidContext(
    mut env: JNIEnv,
    _class: JClass,
    context: JObject,
) {
    let result = catch_panic_result("setAndroidContext", || {
        initialize_android_context(&mut env, &context)
    });
    if let Err(error) = result {
        eprintln!("scd-android: {error}");
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_mediaEvent(
    mut env: JNIEnv,
    _class: JClass,
    event: JString,
) {
    catch_panic("mediaEvent", (), || {
        #[cfg(feature = "full-host")]
        {
            if let Ok(name) = read_string(&mut env, &event, "media event") {
                media::dispatch_event(&name);
            }
        }
        #[cfg(not(feature = "full-host"))]
        {
            let _ = (&mut env, &event);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_soundcloud_desktop_android_HostBridge_onPickResult(
    mut env: JNIEnv,
    _class: JClass,
    request_id: jint,
    paths: JString,
    error: JString,
) {
    catch_panic("onPickResult", (), || {
        #[cfg(feature = "full-host")]
        {
            let paths = read_string(&mut env, &paths, "paths").unwrap_or_default();
            let error = read_string(&mut env, &error, "error").unwrap_or_default();
            let outcome = if error.is_empty() {
                match serde_json::from_str::<Vec<String>>(&paths) {
                    Ok(paths) => PickOutcome::Paths(paths.into_iter().map(PathBuf::from).collect()),
                    Err(error) => PickOutcome::Error(format!("invalid picker result: {error}")),
                }
            } else {
                PickOutcome::Error(error)
            };
            PickerInbox::global().complete(request_id as u32, outcome);
        }
        #[cfg(not(feature = "full-host"))]
        {
            let _ = (&mut env, request_id, paths, error);
        }
    });
}
