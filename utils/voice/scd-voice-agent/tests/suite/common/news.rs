use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use sc_api::Api;
use sc_app::{App, Config, Event, NoPicker, Opener, PortError, Ports, Window};
use sc_net::{Net, NetConfig};
use sc_news::{NewsConfig, NewsDeps, NewsHandle};
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_voice_agent::{AppBridge, OPEN_NEWS_EVENT};
use serde_json::json;
use tempfile::TempDir;

const REV: &str = "07bf2870204de17e0246aa1e2fd66bb6c3f7879c";
const HASH_OLD: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const HASH_NEW: &str = "2222222222222222222222222222222222222222222222222222222222222222";

struct DummyWindow;

impl Window for DummyWindow {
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

struct DummyOpener;

impl Opener for DummyOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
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

pub struct NewsRig {
    pub app: App,
    pub settings: SettingsHandle,
    pub news: Option<NewsHandle>,
    pub open_news: Event<()>,
    _runtime: OwnedRuntime,
    _dir: TempDir,
}

impl Drop for NewsRig {
    fn drop(&mut self) {
        if let Some(news) = &self.news {
            news.shutdown();
        }
    }
}

impl NewsRig {
    pub fn start(with_news: bool, index: Option<serde_json::Value>) -> Self {
        let dir = TempDir::new().unwrap();
        if let Some(index) = index {
            let news_dir = dir.path().join("news");
            fs::create_dir_all(&news_dir).unwrap();
            fs::write(
                news_dir.join("index.json"),
                serde_json::to_vec(&index).unwrap(),
            )
            .unwrap();
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let handle = runtime.handle().clone();
        let store = Store::new(dir.path().join("state"), handle.clone())
            .with_throttle(Duration::from_millis(20));
        let config = Config {
            version: "9.1.0".into(),
            data_dir: dir.path().to_path_buf(),
            cache_dir: dir.path().join("cache"),
        };
        let ports = Ports {
            window: Arc::new(DummyWindow),
            opener: Arc::new(DummyOpener),
            picker: Arc::new(NoPicker),
        };
        let mut builder = App::builder(config, handle, ports);
        let settings = sc_settings::register(&mut builder, &store, None).unwrap();
        let mut net_cfg = NetConfig::new(dir.path(), dir.path().join("cache"));
        net_cfg.images_upstream = "http://127.0.0.1:1".into();
        let net = Net::new(net_cfg).unwrap();
        let api = Api::new(net.clone(), sc_api::Endpoints::default());
        let auth = sc_auth::register(&mut builder, &store, &api).unwrap();
        let open_news = builder.event(OPEN_NEWS_EVENT);
        let news = with_news.then(|| {
            let cfg = NewsConfig {
                raw_base: "http://127.0.0.1:1".into(),
                startup_delay: Duration::from_secs(3600),
                ..NewsConfig::default()
            };
            sc_news::register(
                &mut builder,
                NewsDeps {
                    store,
                    net,
                    settings: settings.clone(),
                    auth,
                },
                cfg,
            )
            .unwrap()
        });
        let app = builder.build();
        if with_news {
            sc_news::bind(&app);
        }
        Self {
            app,
            settings,
            news,
            open_news,
            _runtime: OwnedRuntime(Some(runtime)),
            _dir: dir,
        }
    }

    pub fn bridge(&self) -> AppBridge {
        AppBridge::slices_only(self.app.clone(), None, Some(self.open_news.clone()))
    }
}

pub fn sample_index() -> serde_json::Value {
    let now = chrono::Utc::now();
    json!({
        "schema": 1,
        "generated": (now - chrono::Duration::days(0)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        "rev": REV,
        "items": [
            {
                "id": "older-post",
                "rev": REV,
                "hash": HASH_OLD,
                "kind": "chat",
                "publishedAt": (now - chrono::Duration::days(4)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                "priority": 0,
                "style": { "accent": "sky", "tone": "info" },
                "text": {
                    "en": { "title": "Older update", "body": "Older body text." },
                    "ru": { "title": "Старая новость", "body": "Старый текст." }
                },
                "media": [],
                "actions": []
            },
            {
                "id": "newest-post",
                "rev": REV,
                "hash": HASH_NEW,
                "kind": "chat",
                "publishedAt": (now - chrono::Duration::days(1)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                "priority": 0,
                "style": { "accent": "violet", "tone": "feature" },
                "text": {
                    "en": {
                        "title": "New Wave release",
                        "body": "## Highlights\n\nTry **New Wave** and read [the guide](https://getsoundcloud.app)."
                    },
                    "ru": {
                        "title": "Новая волна",
                        "body": "## Главное\n\nПопробуй **Новую волну** и открой [справку](https://getsoundcloud.app)."
                    }
                },
                "media": [],
                "actions": []
            }
        ],
        "revoked": []
    })
}
