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
}

fn workspace_version() -> String {
    let cargo = read("Cargo.toml");
    let mut in_package = false;
    for line in cargo.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_package = trimmed == "[workspace.package]";
            continue;
        }
        if in_package
            && let Some(value) = trimmed.strip_prefix("version = \"")
            && let Some(version) = value.strip_suffix('"')
        {
            return version.to_owned();
        }
    }
    panic!("workspace version is missing from Cargo.toml");
}

#[test]
fn android_version_is_derived_from_the_workspace() {
    let version = workspace_version();
    let gradle = read("android/app/build.gradle.kts");
    let controller =
        read("android/app/src/main/java/com/soundcloud/desktop/android/HostController.kt");
    let ui_package = read("ui/package.json");

    assert!(ui_package.contains(&format!("\"version\": \"{version}\"")));
    assert!(gradle.contains("fun workspaceVersion(): String"));
    assert!(gradle.contains("Cargo.toml"));
    assert!(gradle.contains("versionName = workspaceVersionName"));
    assert!(gradle.contains("buildConfig = true"));
    assert!(!gradle.contains(&format!("versionName = \"{version}\"")));
    assert!(controller.contains("BuildConfig.VERSION_NAME"));
    assert!(!controller.contains("\"10.2.1\""));
}

#[test]
fn android_packaging_excludes_local_model_runtimes() {
    let gradle = read("android/app/build.gradle.kts");
    let readme = read("android/README.md");
    let technical = read("docs/technical.md");
    let manifest = read("android/app/src/main/AndroidManifest.xml");

    assert!(gradle.contains("dest.resolve(\"libsherpa-onnx-c-api.so\").delete()"));
    assert!(gradle.contains("dest.resolve(\"libonnxruntime.so\").delete()"));
    assert!(!gradle.contains("libsherpa-onnx-c-api.so\").copyTo("));
    assert!(!gradle.contains("libonnxruntime.so\").copyTo("));
    assert!(!gradle.contains("target/sherpa-onnx-prebuilt"));
    assert!(!gradle.contains("check(onnx.isFile)"));
    assert!(!manifest.contains("RECORD_AUDIO"));
    let lyrics_align = read("utils/scd-lyrics-align/Cargo.toml");
    assert!(lyrics_align.contains("[target.'cfg(not(target_os = \"android\"))'.dependencies]"));
    assert!(lyrics_align.contains("sherpa-onnx-sys"));
    assert!(lyrics_align.contains("ort ="));
    let capabilities = read("host/src/capabilities.rs");
    assert!(capabilities.contains("pub lyrics_align: bool"));
    assert!(capabilities.contains("lyrics_align: false,"));
    assert!(readme.contains("libonnxruntime.so"));
    assert!(readme.contains("libsherpa-onnx-c-api.so"));
    assert!(readme.contains("lyrics"));
    assert!(technical.contains("libonnxruntime.so"));
    assert!(technical.contains("lyrics"));
}

#[test]
fn vendored_core_crates_record_the_locked_upstream_commit() {
    // The CI target-cache helper patches Cargo.lock to local Core paths and
    // keeps the original file in .ci/Cargo.lock.orig; inspect the original pin.
    let lock_path = if repo_root().join(".ci/Cargo.lock.orig").is_file() {
        ".ci/Cargo.lock.orig"
    } else {
        "Cargo.lock"
    };
    let lock = read(lock_path);
    let core_source = lock
        .lines()
        .find(|line| {
            line.starts_with("source = \"git+https://github.com/zxcloli666/SoundCloud-Core")
        })
        .expect("SoundCloud-Core source entry in Cargo.lock");
    let locked = core_source
        .rsplit('#')
        .next()
        .and_then(|tail| tail.strip_suffix('"'))
        .expect("SoundCloud-Core commit hash");
    let pinned = read("vendor/upstream.commit");
    let vendor_readme = read("vendor/README.md");
    let script = read("scripts/vendor-sync.sh");
    let manifest = read("vendor/local-files.txt");

    assert_eq!(pinned.trim(), locked);
    assert!(vendor_readme.contains(locked));
    assert!(vendor_readme.contains("scripts/vendor-sync.sh"));
    assert!(script.contains("vendor/upstream.commit"));
    assert!(script.contains("vendor/local-files.txt"));
    assert!(script.contains("--check"));
    assert!(manifest.contains("sc-audio"));
    assert!(manifest.contains("sc-auth"));
    assert!(manifest.contains("src/engine/deferred.rs"));
    assert!(manifest.contains("src/output/sink.rs"));
    assert!(manifest.contains("src/stored.rs"));
}
