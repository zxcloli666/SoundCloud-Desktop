use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{
    App, Config, FilePicker, NoPicker, OpenSpec, PickError, Picking, PortError, Ports, SaveSpec,
    Window,
};
use sc_net::{Net, NetConfig};
use sc_store::Store;
use scd_instance::InstanceConfig;
use scd_keychain::KeychainConfig;
use scd_settings::DesktopSettingsHandle;
use tempfile::TempDir;
use tokio::runtime::Handle;

use crate::tests::fake_clock::SharedFakeClock;
pub use crate::tests::server::{
    CatalogServer, MirrorServer, closed_base, make_theme_entry, sha256_hex,
};
use crate::{ThemesConfig, ThemesHandle};

pub struct NoWindow;

impl Window for NoWindow {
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

pub struct FakePicker {
    reply: Mutex<Vec<PathBuf>>,
}

impl FakePicker {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self {
            reply: Mutex::new(paths),
        }
    }

    pub fn set(&self, paths: Vec<PathBuf>) {
        *self.reply.lock().unwrap_or_else(PoisonError::into_inner) = paths;
    }
}

impl FilePicker for FakePicker {
    fn open(&self, _spec: OpenSpec) -> Picking<Vec<PathBuf>> {
        let paths = self
            .reply
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        Box::pin(async move { Ok(paths) })
    }

    fn save(&self, _spec: SaveSpec) -> Picking<Option<PathBuf>> {
        Box::pin(async { Err(PickError::Unavailable("not used".to_owned())) })
    }
}

struct OwnedRuntime(Option<tokio::runtime::Runtime>);

impl Drop for OwnedRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            let _ = std::thread::spawn(move || drop(runtime)).join();
        }
    }
}

pub struct TestEnv {
    pub app: App,
    pub themes: ThemesHandle,
    pub desktop: DesktopSettingsHandle,
    pub clock: SharedFakeClock,
    _runtime: Option<OwnedRuntime>,
    pub dir: TempDir,
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        self.themes.shutdown();
    }
}

impl TestEnv {
    pub async fn wait_for(&self, mut check: impl FnMut() -> bool) {
        let mut bus = self.app.store().bus().subscribe();
        if check() {
            return;
        }
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let _ = bus.recv().await;
                if check() {
                    return;
                }
            }
        })
        .await
        .expect("expected slice update never arrived");
    }

    pub fn build_on(
        runtime: Handle,
        raw_base: &str,
        picker: Option<Arc<dyn FilePicker>>,
        launch_args: Vec<String>,
        pre_fill: impl FnOnce(&Path),
    ) -> Self {
        let dead_mirror = closed_base();
        Self::build_inner(
            Some(runtime),
            raw_base,
            &dead_mirror,
            picker,
            launch_args,
            None,
            pre_fill,
        )
    }

    pub fn build(
        raw_base: &str,
        picker: Option<Arc<dyn FilePicker>>,
        launch_args: Vec<String>,
        pre_fill: impl FnOnce(&Path),
    ) -> Self {
        let dead_mirror = closed_base();
        Self::build_with_mirror(raw_base, &dead_mirror, picker, launch_args, pre_fill)
    }

    pub fn build_with_mirror(
        raw_base: &str,
        images_upstream: &str,
        picker: Option<Arc<dyn FilePicker>>,
        launch_args: Vec<String>,
        pre_fill: impl FnOnce(&Path),
    ) -> Self {
        Self::build_inner(
            None,
            raw_base,
            images_upstream,
            picker,
            launch_args,
            None,
            pre_fill,
        )
    }

    pub fn build_with_dev_dir(raw_base: &str, dev_dir: PathBuf) -> Self {
        let dead_mirror = closed_base();
        Self::build_inner(
            None,
            raw_base,
            &dead_mirror,
            None,
            Vec::new(),
            Some(dev_dir),
            |_| {},
        )
    }

    fn build_inner(
        shared_runtime: Option<Handle>,
        raw_base: &str,
        images_upstream: &str,
        picker: Option<Arc<dyn FilePicker>>,
        launch_args: Vec<String>,
        dev_dir: Option<PathBuf>,
        pre_fill: impl FnOnce(&Path),
    ) -> Self {
        let dir = tempfile::tempdir().unwrap();
        pre_fill(dir.path());
        let data_dir = dir.path().to_path_buf();
        let cache_dir = data_dir.join("cache");
        let own_runtime = shared_runtime.is_none().then(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap()
        });
        let runtime =
            shared_runtime.unwrap_or_else(|| own_runtime.as_ref().unwrap().handle().clone());
        let _entered = runtime.enter();
        let ports = Ports {
            window: Arc::new(NoWindow),
            opener: Arc::new(NoOpener),
            picker: picker.unwrap_or_else(|| Arc::new(NoPicker)),
        };
        let mut builder = App::builder(
            Config {
                version: "9.1.0".to_owned(),
                data_dir: data_dir.clone(),
                cache_dir: cache_dir.clone(),
            },
            runtime.clone(),
            ports,
        );
        let store = Store::new(data_dir.join("state"), runtime.clone());
        let keychain = scd_keychain::register(
            &mut builder,
            KeychainConfig::in_memory(data_dir.join("chat"), data_dir.join("chat/chat.db")),
        );
        let settings = sc_settings::register(&mut builder, &store, None).unwrap();
        let desktop = scd_settings::register(&mut builder, &store, &keychain).unwrap();
        let mut inst_cfg = InstanceConfig::in_dir(data_dir.join("scheme"));
        inst_cfg.single_instance = false;
        inst_cfg.launch_args = launch_args;
        let instance = scd_instance::register(
            &mut builder,
            inst_cfg,
            None,
            std::sync::Arc::new(|_: &str| false),
        )
        .unwrap();
        let mut net_cfg = NetConfig::new(&data_dir, &cache_dir);
        net_cfg.images_upstream = images_upstream.to_owned();
        let net = Net::new(net_cfg).unwrap();

        let clock = SharedFakeClock::new(1_730_000_000_000);
        let mut cfg = ThemesConfig::system()
            .with_raw_base(raw_base)
            .with_clock(clock.as_clock())
            .with_background_sync(false);
        if let Some(dir) = dev_dir {
            cfg = cfg.with_dev_theme_dir(dir);
        }
        let themes = crate::register(
            &mut builder,
            cfg,
            &store,
            net,
            settings,
            desktop.clone(),
            instance.clone(),
        )
        .unwrap();
        let app = builder.build();
        drop(_entered);
        Self {
            app,
            themes,
            desktop,
            clock,
            _runtime: own_runtime.map(|rt| OwnedRuntime(Some(rt))),
            dir,
        }
    }
}

struct NoOpener;

impl sc_app::Opener for NoOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _path: &Path) -> Result<(), PortError> {
        Ok(())
    }
}
