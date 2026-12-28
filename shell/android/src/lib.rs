#![cfg(target_os = "android")]

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::jstring;
use sc_app::{Config, NoPicker, Opener, PortError, Ports, Window};
use serde_json::json;

const START_TIMEOUT: Duration = Duration::from_secs(60);

struct AndroidWindow;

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

struct AndroidOpener;

impl Opener for AndroidOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _path: &std::path::Path) -> Result<(), PortError> {
        Ok(())
    }
}

static RUNNING: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);

fn stop_host() {
    let sender = RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(sender) = sender {
        let _ = sender.send(());
    }
}

fn start_host(data_dir: String, cache_dir: String, log_dir: String) -> Result<String, String> {
    stop_host();
    let (result_tx, result_rx) = mpsc::channel::<Result<String, String>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    thread::Builder::new()
        .name("scd-android-host".to_owned())
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_host(data_dir, cache_dir, log_dir, &result_tx, &stop_rx)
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
            stop_host();
            Err("host did not start in time".to_owned())
        }
        Err(RecvTimeoutError::Disconnected) => Err("host thread exited before starting".to_owned()),
    }?;
    *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) = Some(stop_tx);
    Ok(result)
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

fn run_host(
    data_dir: String,
    cache_dir: String,
    log_dir: String,
    result_tx: &mpsc::Sender<Result<String, String>>,
    stop_rx: &mpsc::Receiver<()>,
) -> Result<(), String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("tokio runtime failed: {error}"))?;
    #[cfg(feature = "full-host")]
    {
        let mut setup = scd_host::Setup::in_dir(PathBuf::from(&data_dir));
        setup.data_dir = PathBuf::from(&data_dir);
        setup.local_data_dir = PathBuf::from(&data_dir);
        setup.cache_dir = PathBuf::from(&cache_dir);
        setup.log_dir = PathBuf::from(&log_dir);
        setup.silent = true;
        setup.ffmpeg = false;
        let host = runtime
            .block_on(scd_host::Host::start(setup, Arc::new(AndroidWindow), None))
            .map_err(|error| format!("host start failed: {error}"))?;
        let url = host.issue_url();
        let _ = result_tx.send(Ok(url));
        let _ = stop_rx.recv();
        drop(host);
    }
    #[cfg(not(feature = "full-host"))]
    {
        let _ = &log_dir;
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
    }
    Ok(())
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
    _class: JClass,
    data_dir: JString,
    cache_dir: JString,
    log_dir: JString,
) -> jstring {
    let result = (|| -> Result<String, String> {
        let data_dir = read_string(&mut env, &data_dir, "data_dir")?;
        let cache_dir = read_string(&mut env, &cache_dir, "cache_dir")?;
        let log_dir = read_string(&mut env, &log_dir, "log_dir")?;
        start_host(data_dir, cache_dir, log_dir)
    })();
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
    stop_host();
}
