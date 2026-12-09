mod common;
#[path = "legacy_profile_910/expected.rs"]
mod expected;
#[allow(dead_code)]
#[path = "storage_support/mod.rs"]
mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use sc_app::App;
use scd_boot::render_mode::SUPPORTED;
use serde_json::{Value, json};
use support::{StorageRig, with_runtime};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/profile-9.1.0");

const KEYS: [&str; 6] = [
    sc_settings::SLICE_KEY,
    scd_settings::SLICE_KEY,
    sc_api::HOSTS_KEY,
    sc_library::SEARCH_KEY,
    scd_boot::RENDER_MODE_KEY,
    scd_autostart::SLICE_KEY,
];

type Slices = BTreeMap<&'static str, Value>;

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn files_of(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let name = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                out.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

async fn flush(app: &App) {
    app.state::<sc_settings::SettingsHandle>()
        .flush()
        .await
        .unwrap();
    app.state::<scd_settings::DesktopSettingsHandle>()
        .flush()
        .await
        .unwrap();
    app.state::<scd_autostart::AutostartHandle>()
        .flush()
        .await
        .unwrap();
}

async fn boot(root: &Path, change: impl AsyncFnOnce(&App)) -> Slices {
    let rig = StorageRig::start(root, |_| {}).await;
    let app = rig.host.app();
    change(app).await;
    flush(app).await;
    KEYS.iter()
        .map(|key| {
            (
                *key,
                app.store()
                    .get(key)
                    .unwrap_or_else(|| panic!("{key}"))
                    .value
                    .as_ref()
                    .clone(),
            )
        })
        .collect()
}

fn field<'a>(slices: &'a Slices, key: &str, name: &str) -> &'a Value {
    slices[key]
        .get(name)
        .unwrap_or_else(|| panic!("{key} has no {name}"))
}

fn check_set_values(slices: &Slices, skip: &[&str]) {
    for (name, want) in expected::core() {
        if !skip.contains(&name) {
            assert_eq!(
                field(slices, sc_settings::SLICE_KEY, name),
                &want,
                "core {name}"
            );
        }
    }
    for (name, want) in expected::desktop() {
        if !skip.contains(&name) {
            assert_eq!(
                field(slices, scd_settings::SLICE_KEY, name),
                &want,
                "desktop {name}"
            );
        }
    }
    assert_eq!(
        field(slices, sc_api::HOSTS_KEY, "offlineBypass"),
        &json!(true)
    );
    assert_eq!(
        field(slices, sc_library::SEARCH_KEY, "history"),
        &json!(["lofi beats", "daft punk"])
    );
    if SUPPORTED {
        let mode = &slices[scd_boot::RENDER_MODE_KEY];
        assert_eq!(mode["softwareRendering"], true);
    }
}

#[test]
fn a_9_1_0_profile_comes_through_two_boots_and_a_change_sticks() {
    with_runtime(|root, rt| {
        copy_tree(Path::new(FIXTURE), root);
        let legacy = files_of(root);

        let first = rt.block_on(boot(root, async |_| {}));
        check_set_values(&first, &[]);
        assert!(root.join("state/settings.json").exists());

        let second = rt.block_on(boot(root, async |_| {}));
        assert_eq!(first, second, "a second boot changes nothing");

        for (name, bytes) in &legacy {
            let now = fs::read(root.join(name))
                .unwrap_or_else(|_| panic!("the 9.1.0 file {name} was dropped"));
            if name.ends_with(".json") {
                let old: Value = serde_json::from_slice(bytes).unwrap();
                let new: Value = serde_json::from_slice(&now).unwrap();
                assert_eq!(old, new, "the 9.1.0 file {name} changed");
            } else {
                assert_eq!(bytes, &now, "the 9.1.0 file {name} changed");
            }
        }

        let third = rt.block_on(boot(root, async |app| {
            app.dispatch("settings.patch", json!({ "crossfadeSec": 9 }))
                .await
                .unwrap();
            app.dispatch("settings.desktop_patch", json!({ "uiScale": 90 }))
                .await
                .unwrap();
        }));
        assert_eq!(
            field(&third, sc_settings::SLICE_KEY, "crossfadeSec"),
            &json!(9)
        );
        check_set_values(&third, &["crossfadeSec", "uiScale"]);

        let fourth = rt.block_on(boot(root, async |_| {}));
        assert_eq!(
            third, fourth,
            "the migration does not run over later changes"
        );
        assert_eq!(
            field(&fourth, scd_settings::SLICE_KEY, "uiScale"),
            &json!(90)
        );
    });
}
