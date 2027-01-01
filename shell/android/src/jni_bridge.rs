use std::sync::{Arc, Mutex, PoisonError};

use jni::errors::Result as JniResult;
use jni::objects::{GlobalRef, JClass, JValue};
use jni::sys::{jint, jlong};
use jni::{JNIEnv, JavaVM};

static BRIDGE: Mutex<Option<Arc<JniBridge>>> = Mutex::new(None);

pub(crate) struct JniBridge {
    vm: JavaVM,
    class: GlobalRef,
}

impl JniBridge {
    pub(crate) fn install(env: &mut JNIEnv, class: &JClass) -> Result<Arc<Self>, String> {
        let mut guard = BRIDGE.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(existing) = guard.as_ref() {
            return Ok(Arc::clone(existing));
        }
        let vm = env
            .get_java_vm()
            .map_err(|error| format!("jni vm: {error}"))?;
        let class = env
            .new_global_ref(class)
            .map_err(|error| format!("jni class: {error}"))?;
        let bridge = Arc::new(Self { vm, class });
        *guard = Some(Arc::clone(&bridge));
        Ok(bridge)
    }

    fn with_env<R>(&self, job: impl FnOnce(&mut JNIEnv) -> JniResult<R>) -> Result<R, String> {
        let mut guard = self
            .vm
            .attach_current_thread()
            .map_err(|error| format!("jni attach: {error}"))?;
        let env: &mut JNIEnv = &mut guard;
        let result = job(env);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
            return Err("java exception".to_owned());
        }
        result.map_err(|error| format!("jni call: {error}"))
    }

    pub(crate) fn native_log(&self, level: &str, message: &str) {
        let result = self.with_env(|env| {
            let level = env.new_string(level)?;
            let message = env.new_string(message)?;
            env.call_static_method(
                &self.class,
                "nativeLog",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[JValue::Object(&level), JValue::Object(&message)],
            )?;
            Ok(())
        });
        if let Err(error) = result {
            eprintln!("scd-android android log failed: {error}");
        }
    }

    pub(crate) fn window_action(&self, action: &str, fullscreen: bool) -> Result<(), String> {
        self.with_env(|env| {
            let action = env.new_string(action)?;
            env.call_static_method(
                &self.class,
                "onWindowAction",
                "(Ljava/lang/String;Z)V",
                &[
                    JValue::Object(&action),
                    JValue::Bool(if fullscreen { 1 } else { 0 }),
                ],
            )?;
            Ok(())
        })
    }

    pub(crate) fn apply_app_icon(&self, preset: &str) -> Result<bool, String> {
        self.with_env(|env| {
            let preset = env.new_string(preset)?;
            let result = env.call_static_method(
                &self.class,
                "applyAppIcon",
                "(Ljava/lang/String;)Z",
                &[JValue::Object(&preset)],
            )?;
            result.z()
        })
    }

    pub(crate) fn open_external_url(&self, url: &str) -> Result<(), String> {
        self.with_env(|env| {
            let url = env.new_string(url)?;
            env.call_static_method(
                &self.class,
                "openExternalUrl",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&url)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn media_metadata(&self, payload: &str) -> Result<(), String> {
        self.string_static("onMediaMetadata", payload)
    }

    pub(crate) fn media_playback(&self, payload: &str) -> Result<(), String> {
        self.string_static("onMediaPlayback", payload)
    }

    pub(crate) fn download_status(&self, payload: &str) -> Result<(), String> {
        self.string_static("onDownloadStatus", payload)
    }

    pub(crate) fn media_store_sync(&self, payload: &str) -> Result<(), String> {
        self.string_static("onOfflineMediaSync", payload)
    }

    pub(crate) fn media_clear(&self) -> Result<(), String> {
        self.with_env(|env| {
            env.call_static_method(&self.class, "onMediaClear", "()V", &[])?;
            Ok(())
        })
    }

    pub(crate) fn chat_notification(&self, payload: &str) -> Result<(), String> {
        self.string_static("onChatNotification", payload)
    }

    fn string_static(&self, method: &str, payload: &str) -> Result<(), String> {
        self.with_env(|env| {
            let payload = env.new_string(payload)?;
            env.call_static_method(
                &self.class,
                method,
                "(Ljava/lang/String;)V",
                &[JValue::Object(&payload)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn pay_open(&self, id: u64, url: &str) -> Result<(), String> {
        self.with_env(|env| {
            let url = env.new_string(url)?;
            env.call_static_method(
                &self.class,
                "onPayOpen",
                "(JLjava/lang/String;)V",
                &[JValue::Long(id as jlong), JValue::Object(&url)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn pay_close(&self, id: u64) -> Result<(), String> {
        self.with_env(|env| {
            env.call_static_method(
                &self.class,
                "onPayClose",
                "(J)V",
                &[JValue::Long(id as jlong)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn request_pick(
        &self,
        id: u32,
        mode: &str,
        title: &str,
        extensions: &str,
    ) -> Result<bool, String> {
        self.with_env(|env| {
            let mode = env.new_string(mode)?;
            let title = env.new_string(title)?;
            let extensions = env.new_string(extensions)?;
            let result = env.call_static_method(
                &self.class,
                "requestPick",
                "(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z",
                &[
                    JValue::Int(id as jint),
                    JValue::Object(&mode),
                    JValue::Object(&title),
                    JValue::Object(&extensions),
                ],
            )?;
            result.z()
        })
    }
}
