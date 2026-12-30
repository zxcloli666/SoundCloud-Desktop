use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Builder, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_net::{Net, NetConfig};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use sc_store::Store;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::broadcast::error::RecvError;

use crate::manifest::{targets, updater_arch, updater_os};
use crate::mirror::mirrored;
use crate::testing::{RecordingRunner, TestKey};
use crate::tests::server::{Reply, Server};
use crate::{InstallKind, UpdatePhase, UpdaterConfig, UpdaterHandle, UpdaterStatus, register};

pub(crate) const WAIT: Duration = Duration::from_secs(10);
pub(crate) const ARTIFACT: &[u8] = b"signed app archive";

struct NoWindow;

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

struct NoOpener;

impl Opener for NoOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub(crate) struct Harness {
    pub dir: TempDir,
    pub app: App,
    pub handle: UpdaterHandle,
    pub server: Server,
    pub runner: Arc<RecordingRunner>,
    pub key: TestKey,
}

pub(crate) struct Options {
    pub kind: InstallKind,
    pub pubkey: bool,
    pub every: Option<Duration>,
    pub fail: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            kind: InstallKind::MacApp,
            pubkey: true,
            every: None,
            fail: false,
        }
    }
}

impl Harness {
    pub async fn boot(server: Server, options: Options) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (mut builder, settings, net) = builder(dir.path());
        let key = TestKey::new(9);
        let runner = Arc::new(RecordingRunner {
            fail: options.fail,
            ..RecordingRunner::default()
        });
        let updater = UpdaterConfig {
            manifests: vec![
                server.url("/github/latest.json"),
                server.url("/mirror/latest.json"),
            ],
            release: Some(server.url("/api/main")),
            release_en: Some(server.url("/api/en")),
            mirror: server.url("/m"),
            pubkey: options.pubkey.then(|| key.pubkey()),
            every: options.every,
            kind: Some(options.kind),
            exe: Some(bundle(dir.path()).join("Contents/MacOS/soundcloud-desktop")),
            args: ["/app", "--autostart", "--minimized"]
                .map(str::to_owned)
                .to_vec(),
            runner: runner.clone(),
            initial_skipped: None,
            on_skip: None,
        };
        let handle = register(&mut builder, updater, net, settings);
        let app = builder.build();
        Self {
            dir,
            app,
            handle,
            server,
            runner,
            key,
        }
    }

    pub async fn call(&self, method: &str) -> Result<UpdaterStatus, RpcError> {
        self.app
            .dispatch(method, Value::Null)
            .await
            .map(|raw| serde_json::from_value(raw).unwrap())
    }

    pub async fn until(&self, done: impl Fn(&UpdatePhase) -> bool) -> UpdaterStatus {
        let mut bus = self.app.store().bus().subscribe();
        tokio::time::timeout(WAIT, async {
            loop {
                let status = self.handle.status();
                if done(&status.phase) {
                    return status;
                }
                if let Err(RecvError::Closed) = bus.recv().await {
                    panic!("bus closed");
                }
            }
        })
        .await
        .expect("updater phase in time")
    }

    pub fn parts(&self) -> Vec<PathBuf> {
        std::fs::read_dir(self.dir.path().join("cache/updater"))
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.handle.shutdown();
    }
}

pub(crate) fn bundle(root: &Path) -> PathBuf {
    root.join("SoundCloud.app")
}

pub(crate) fn publish(server: &Server, key: &TestKey, version: &str, served: Reply) {
    let file = server.url("/files/app.tar.gz");
    let entry = json!({
        "url": mirrored(&server.base, &file),
        "signature": key.sign(ARTIFACT, &format!("timestamp:1764496800\tfile:soundcloud-desktop.app.tar.gz\tversion:{version}")),
    });
    let platform = targets(updater_os(), updater_arch(), InstallKind::MacApp)[0].clone();
    let manifest = json!({ "version": version, "pub_date": "2026-11-30T10:00:00Z", "platforms": { platform: entry } });
    server.serve("/github/latest.json", Reply::Status(404));
    server.serve(
        "/mirror/latest.json",
        Reply::Body(manifest.to_string().into_bytes()),
    );
    server.serve("/files/app.tar.gz", served);
    let release = |body: &str| {
        json!({
            "tag_name": format!("v{version}"),
            "name": format!("SoundCloud {version}"),
            "body": body,
            "html_url": "https://github.com/x/y/releases/tag/v9.2.0",
            "published_at": "2026-11-30T09:00:00Z",
            "assets": [{ "name": "soundcloud-desktop_9.2.0_amd64.deb", "browser_download_url": "https://github.com/x/y/d.deb", "size": 5 }],
        })
        .to_string()
        .into_bytes()
    };
    server.serve("/api/main", Reply::Body(release("ru notes")));
    server.serve("/api/en", Reply::Body(release("en notes")));
}

pub(crate) async fn ready_to_install(options: Options, served: Reply) -> Harness {
    let server = Server::start().await;
    let harness = Harness::boot(server, options).await;
    publish(&harness.server, &harness.key, "9.2.0", served);
    let status = harness.call("updater.check").await.unwrap();
    assert_eq!(status.phase, UpdatePhase::Available);
    harness
}

pub(crate) fn builder(dir: &Path) -> (Builder, SettingsHandle, Net) {
    let config = Config {
        version: "9.1.0".to_owned(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoWindow),
        opener: Arc::new(NoOpener),
        picker: Arc::new(NoPicker),
    };
    let runtime = tokio::runtime::Handle::current();
    let mut builder = App::builder(config, runtime.clone(), ports);
    let store = Store::new(dir.join("state"), runtime);
    let settings = sc_settings::register(&mut builder, &store, None).unwrap();
    let net = Net::new(NetConfig::new(dir, dir.join("cache"))).unwrap();
    (builder, settings, net)
}
