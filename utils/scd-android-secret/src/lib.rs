use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;

#[cfg(target_os = "android")]
const VAULT_CLASS: &str = "com.soundcloud.desktop.android.AndroidKeyStoreVault";

pub fn load(name: &str) -> Result<Option<Vec<u8>>, String> {
    #[cfg(target_os = "android")]
    {
        let Some(encoded) = android::load(name)? else {
            return Ok(None);
        };
        BASE64
            .decode(encoded.trim())
            .map(Some)
            .map_err(|error| format!("Android Keystore secret is not base64: {error}"))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = name;
        Ok(None)
    }
}

pub fn save(name: &str, secret: &[u8]) -> Result<(), String> {
    let encoded = BASE64.encode(secret);
    #[cfg(target_os = "android")]
    {
        if android::save(name, &encoded)? {
            Ok(())
        } else {
            Err("Android Keystore rejected secret".to_owned())
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (name, encoded);
        Err("Android Keystore is unavailable on this platform".to_owned())
    }
}

pub fn delete(name: &str) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        if android::delete(name)? {
            Ok(())
        } else {
            Err("Android Keystore delete failed".to_owned())
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = name;
        Ok(())
    }
}

#[cfg(target_os = "android")]
mod android {
    use jni::errors::Result as JniResult;
    use jni::objects::{JClass, JObject, JString, JValue};
    use jni::sys::jobject;
    use jni::{JNIEnv, JavaVM};

    use super::VAULT_CLASS;

    fn with_env<R>(job: impl FnOnce(&mut JNIEnv, JClass) -> JniResult<R>) -> Result<R, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }
            .map_err(|error| format!("jni vm: {error}"))?;
        let mut guard = vm
            .attach_current_thread()
            .map_err(|error| format!("jni attach: {error}"))?;
        let env: &mut JNIEnv = &mut guard;
        let result = (|| -> JniResult<R> {
            let context = unsafe { JObject::from_raw(ctx.context() as jobject) };
            let loader = env
                .call_method(&context, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
                .l()?;
            let class_name = env.new_string(VAULT_CLASS)?;
            let class_obj = env
                .call_method(
                    &loader,
                    "loadClass",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                    &[JValue::Object(&class_name)],
                )?
                .l()?;
            job(env, JClass::from(class_obj))
        })();
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
            return Err("java exception".to_owned());
        }
        result.map_err(|error| format!("jni call: {error}"))
    }

    pub(super) fn load(name: &str) -> Result<Option<String>, String> {
        with_env(|env, class| {
            let jname = env.new_string(name)?;
            let result = env.call_static_method(
                class,
                "load",
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&jname)],
            )?;
            let obj = result.l()?;
            if obj.is_null() {
                return Ok(None);
            }
            let text = JString::from(obj);
            let text = env.get_string(&text)?;
            Ok(Some(String::from(text)))
        })
    }

    pub(super) fn save(name: &str, value: &str) -> Result<bool, String> {
        with_env(|env, class| {
            let jname = env.new_string(name)?;
            let jvalue = env.new_string(value)?;
            let result = env.call_static_method(
                class,
                "save",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                &[JValue::Object(&jname), JValue::Object(&jvalue)],
            )?;
            result.z()
        })
    }

    pub(super) fn delete(name: &str) -> Result<bool, String> {
        with_env(|env, class| {
            let jname = env.new_string(name)?;
            let result = env.call_static_method(
                class,
                "delete",
                "(Ljava/lang/String;)Z",
                &[JValue::Object(&jname)],
            )?;
            result.z()
        })
    }
}
