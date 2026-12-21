use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Change, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_net::{Net, NetConfig};
use sc_store::Store;
use scd_instance::{Acquire, InstanceConfig, InstanceLock};
use scd_keychain::KeychainConfig;
use scd_settings::DesktopSettingsHandle;
use serde_json::json;
use tokio::runtime::Handle;

use crate::catalog::{cache_path, read_cached_catalog};
use crate::slices::NOTICE_EVENT;
use crate::tests::fake_clock::SharedFakeClock;
use crate::tests::harness::{CatalogServer, closed_base, make_theme_entry, sha256_hex};
use crate::{ThemesConfig, ThemesHandle};

const REV1: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SVG_V1: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"1\"/></svg>";
const CSS_V1: &[u8] = b"[data-ui=\"app\"]{background:url(assets/stars.svg)}";

struct StubPorts;

impl Window for StubPorts {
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
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

impl Opener for StubPorts {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub(super) struct Mounted {
    pub app: App,
    pub themes: ThemesHandle,
    pub desktop: DesktopSettingsHandle,
    pub clock: SharedFakeClock,
}

pub(super) fn mount_at(data_dir: &Path, raw_base: &str, lock: Option<InstanceLock>) -> Mounted {
    let runtime = Handle::current();
    let cache_dir = data_dir.join("cache");
    let ports = Ports {
        window: Arc::new(StubPorts),
        opener: Arc::new(StubPorts),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(
        Config {
            version: "9.1.0".to_owned(),
            data_dir: data_dir.to_path_buf(),
            cache_dir: cache_dir.clone(),
        },
        runtime.clone(),
        ports,
    );
    let store =
        Store::new(data_dir.join("state"), runtime).with_throttle(Duration::from_millis(10));
    let keychain = scd_keychain::register(
        &mut builder,
        KeychainConfig::in_memory(data_dir.join("chat"), data_dir.join("chat/chat.db")),
    );
    let settings = sc_settings::register(&mut builder, &store, None).unwrap();
    let desktop = scd_settings::register(&mut builder, &store, &keychain).unwrap();
    let mut inst_cfg = InstanceConfig::in_dir(data_dir.join("scheme"));
    inst_cfg.single_instance = lock.is_some();
    let instance =
        scd_instance::register(&mut builder, inst_cfg, lock, Arc::new(|_: &str| false)).unwrap();
    let mut net_cfg = NetConfig::new(data_dir, &cache_dir);
    net_cfg.images_upstream = closed_base();
    let net = Net::new(net_cfg).unwrap();
    let clock = SharedFakeClock::new(1_730_000_000_000);
    let cfg = ThemesConfig::system()
        .with_raw_base(raw_base)
        .with_clock(clock.as_clock())
        .with_background_sync(false);
    let themes = crate::register(
        &mut builder,
        cfg,
        &store,
        net,
        settings,
        desktop.clone(),
        instance,
    )
    .unwrap();
    Mounted {
        app: builder.build(),
        themes,
        desktop,
        clock,
    }
}

pub(super) async fn seeded_server() -> CatalogServer {
    let server = CatalogServer::start().await;
    let hash = sha256_hex(b"midnight-v1");
    server.put(&format!("{REV1}/themes/midnight/theme.css"), CSS_V1);
    server.put(&format!("{REV1}/themes/midnight/assets/stars.svg"), SVG_V1);
    let entry = make_theme_entry("midnight", REV1, "1.0.0", CSS_V1, SVG_V1, &hash);
    server.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV1,
        "themes": [entry],
        "revoked": []
    }));
    server
}

pub(super) async fn install_and_activate(mounted: &Mounted) {
    mounted
        .app
        .dispatch("themes.refresh", json!({ "manual": true }))
        .await
        .unwrap();
    mounted
        .app
        .dispatch("themes.install", json!({ "id": "midnight" }))
        .await
        .unwrap();
    mounted
        .app
        .dispatch("themes.activate", json!({ "id": "midnight" }))
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn themes_state_and_catalog_index_persist_on_disk_and_reload_offline() {
    let server = seeded_server().await;
    let dir = tempfile::tempdir().unwrap();
    let state_file: PathBuf = dir.path().join("state").join("themes.json");
    let index_file = cache_path(dir.path());

    let first = mount_at(dir.path(), &server.base, None);
    install_and_activate(&first).await;
    first
        .app
        .dispatch("themes.alive", json!({ "alive": true }))
        .await
        .unwrap();

    let wait_until = std::time::Instant::now() + Duration::from_secs(5);
    while !std::fs::read_to_string(&state_file)
        .map(|s| s.contains("\"midnight\""))
        .unwrap_or(false)
    {
        assert!(
            std::time::Instant::now() < wait_until,
            "themes.json was not persisted"
        );
        tokio::time::sleep(Duration::from_millis(15)).await;
    }

    assert!(state_file.is_file());
    assert!(index_file.is_file());
    let cached = read_cached_catalog(dir.path(), "9.1.0").expect("cached index");
    assert_eq!(cached.themes.len(), 1);
    assert_eq!(cached.themes[0].id, "midnight");

    first.themes.shutdown();
    drop(first);
    drop(server);

    let offline = mount_at(dir.path(), &closed_base(), None);
    assert_eq!(offline.themes.installed().items.len(), 1);
    assert!(offline.themes.installed().items.contains_key("midnight"));
    assert_eq!(offline.themes.active().id.as_deref(), Some("midnight"));
    assert_eq!(offline.themes.catalog().themes.len(), 1);
    assert_eq!(offline.themes.catalog().themes[0].id, "midnight");
    offline.themes.shutdown();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_instance_no_custom_css_triggers_safe_mode_and_relaunch_notice() {
    let server = seeded_server().await;
    let dir = tempfile::tempdir().unwrap();
    let lock_dir = dir.path().join("lock");
    let Acquire::Primary(lock) = scd_instance::acquire(&lock_dir, &["app".to_owned()]).unwrap()
    else {
        panic!("expected primary lock");
    };

    let primary = mount_at(dir.path(), &server.base, Some(lock));
    install_and_activate(&primary).await;
    primary.desktop.update(|s| {
        s.custom_css = "[data-ui=\"app\"]{opacity:0.9}".into();
        s.custom_css_enabled = true;
    });
    assert!(!primary.themes.custom_css().suppressed);
    assert_eq!(primary.themes.active().id.as_deref(), Some("midnight"));

    let mut bus = primary.app.store().bus().subscribe();
    let secondary =
        scd_instance::acquire(&lock_dir, &["app".to_owned(), "--no-custom-css".to_owned()])
            .unwrap();
    assert!(matches!(secondary, Acquire::Secondary));

    let notice = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(Change::Event(ev)) = bus.recv().await
                && ev.name.as_ref() == NOTICE_EVENT
                && ev.payload["kind"] == "safe_mode_relaunch"
            {
                return (*ev.payload).clone();
            }
        }
    })
    .await
    .expect("safe_mode_relaunch notice never arrived");
    assert_eq!(notice["kind"], "safe_mode_relaunch");
    assert!(primary.themes.custom_css().suppressed);
    assert_eq!(primary.themes.active().id, None);
    primary.themes.shutdown();
}
