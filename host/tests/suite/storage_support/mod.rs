use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::{Client, StatusCode};
use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use scd_opener::OpenAction;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

use crate::common;

pub const DEADLINE: Duration = Duration::from_secs(30);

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

pub struct StorageRig {
    pub host: Host,
    _api: Server,
    base: String,
    client: Client,
    pub opened: Arc<Mutex<Vec<OpenAction>>>,
}

impl StorageRig {
    pub async fn start(root: &Path, tweak: impl FnOnce(&mut Setup)) -> Self {
        let api = Server::start(common::answer).await;
        let status = Server::closed().await;
        let opened = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&opened);
        let mut setup = Setup::in_dir(root);
        setup.opener = setup.opener.with_runner(Arc::new(move |action| {
            sink.lock().unwrap().push(action);
            Ok(())
        }));
        setup.api = endpoints(&api.base, &api.base, &status);
        setup.bases = common::bases(&api.base);
        setup.images_upstream = status.clone();
        setup.pay.base = status.clone();
        setup.silent = true;
        setup.scrobble = sc_scrobble::Endpoints {
            lastfm_api: status.clone(),
            lastfm_auth_page: status.clone(),
            listenbrainz_api: status.clone(),
            listenbrainz_site: status,
        };
        tweak(&mut setup);
        let host = Host::start(setup, Arc::new(NoWindow), None).await.unwrap();
        let url = host.issue_url();
        let base = url.split_once("/#t=").unwrap().0.to_owned();
        Self {
            host,
            _api: api,
            base,
            client: Client::new(),
            opened,
        }
    }

    pub async fn login(&self) -> String {
        let url = self.host.issue_url();
        let token = url.split_once("/#t=").unwrap().1;
        let login = self
            .client
            .post(format!("{}/auth", self.base))
            .json(&json!({ "token": token }))
            .send()
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::NO_CONTENT);
        let cookie = login.headers()["set-cookie"].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }

    pub async fn rpc_ok(&self, cookie: &str, method: &str, args: Value) -> Value {
        let response = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", cookie)
            .json(&args)
            .send()
            .await
            .unwrap();
        let status = response.status();
        let body: Value = response.json().await.unwrap();
        assert_eq!(status, StatusCode::OK, "{method}: {body}");
        body
    }

    pub async fn socket(&self, cookie: &str) -> common::Socket {
        let url = self.base.replacen("http:", "ws:", 1);
        let mut request = format!("{url}/ws").into_client_request().unwrap();
        request
            .headers_mut()
            .insert("cookie", cookie.parse().unwrap());
        tokio_tungstenite::connect_async(request).await.unwrap().0
    }
}

pub fn with_runtime(run: impl FnOnce(&Path, &tokio::runtime::Runtime)) {
    let dir = TempDir::new().unwrap();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    run(dir.path(), &rt);
    rt.shutdown_timeout(DEADLINE);
    drop(dir);
}

pub async fn next_ws(socket: &mut common::Socket) -> Value {
    let message = tokio::time::timeout(DEADLINE, socket.next())
        .await
        .expect("no push message before deadline")
        .unwrap()
        .unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

pub fn write_file(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}
