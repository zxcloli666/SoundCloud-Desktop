use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("host manifest lives under the repository root")
        .to_path_buf()
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .replace("\r\n", "\n")
}

#[test]
fn android_keystore_java_bridge_matches_the_kotlin_vault_contract() {
    let kotlin =
        read("android/app/src/main/java/com/soundcloud/desktop/android/AndroidKeyStoreVault.kt");
    let bridge = read("utils/scd-android-secret/src/lib.rs");
    let host_bridge =
        read("android/app/src/main/java/com/soundcloud/desktop/android/HostBridge.kt");

    assert!(kotlin.contains("package com.soundcloud.desktop.android"));
    assert!(kotlin.contains("object AndroidKeyStoreVault"));
    assert!(kotlin.contains("@JvmStatic\n    fun load(name: String): String?"));
    assert!(kotlin.contains("@JvmStatic\n    fun save(name: String, value: String): Boolean"));
    assert!(kotlin.contains("@JvmStatic\n    fun delete(name: String): Boolean"));
    assert!(kotlin.contains("private const val KEYSTORE = \"AndroidKeyStore\""));
    assert!(kotlin.contains("private const val PREFS = \"scd_keystore_vault\""));
    assert!(kotlin.contains("Cipher.getInstance(\"AES/GCM/NoPadding\")"));
    assert!(kotlin.contains("encoded.split(':', limit = 2)"));
    assert!(kotlin.contains("Base64.NO_WRAP"));
    assert!(kotlin.contains("catch (error: AEADBadTagException)"));
    assert!(kotlin.contains("catch (error: IllegalArgumentException)"));
    assert!(kotlin.contains("throw error"));
    assert!(kotlin.contains("store.edit().remove(name).commit()"));

    assert!(bridge.contains(
        "const VAULT_CLASS: &str = \"com.soundcloud.desktop.android.AndroidKeyStoreVault\";"
    ));
    assert!(bridge.contains("pub fn load(name: &str) -> Result<Option<Vec<u8>>, String>"));
    assert!(bridge.contains("\"load\""));
    assert!(bridge.contains("\"(Ljava/lang/String;)Ljava/lang/String;\""));
    assert!(bridge.contains("\"save\""));
    assert!(bridge.contains("\"(Ljava/lang/String;Ljava/lang/String;)Z\""));
    assert!(bridge.contains("\"delete\""));
    assert!(bridge.contains("\"(Ljava/lang/String;)Z\""));

    assert!(host_bridge.contains("AndroidKeyStoreVault.attach(application)"));
}

#[test]
fn android_auth_token_storage_has_no_plaintext_fallback() {
    let stored = read("vendor/sc-auth/src/stored.rs");

    assert!(stored.contains("const SECRET_NAME: &str = \"auth-session-token\";"));
    assert!(stored.contains("vault.save(token)?"));
    assert!(stored.contains("vault.delete()?"));
    assert!(stored.contains("vault.load()?.is_some()"));
    assert!(stored.contains("failed to move auth token to Android Keystore"));
    assert!(stored.contains("stored.token = None;\n                    stored.premium = false;"));
    assert!(!stored.contains("failed to store auth token in Android Keystore"));
}

#[test]
fn android_keystore_bridge_has_an_instrumented_storage_test() {
    let test = read(
        "android/app/src/androidTest/java/com/soundcloud/desktop/android/AndroidKeyStoreVaultTest.kt",
    );
    let gradle = read("android/app/build.gradle.kts");

    assert!(test.contains("AndroidKeyStoreVault.save("));
    assert!(test.contains("AndroidKeyStoreVault.load("));
    assert!(test.contains("AndroidKeyStoreVault.delete("));
    assert!(test.contains("malformedAndTamperedEntriesAreRemovedOnLoad"));
    assert!(test.contains("android.util.Base64"));
    assert!(gradle.contains("testInstrumentationRunner"));
    assert!(gradle.contains("androidx.test.ext:junit"));
}
