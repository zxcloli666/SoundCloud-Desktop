use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::stream;
use sc_app::{
    App, Builder, Chunks, Event, Family, Opener, PortError, Request, Slice, Stream, Window,
};
use sc_rpc::{Raw, RpcError};
use serde_json::{Value, json};

pub const UPLOAD_LIMIT: usize = 48 * 1024 * 1024;

pub struct FakeWindow;

impl Window for FakeWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Err(PortError::new("window is gone"))
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(true)
    }
}

pub struct FakeOpener;

impl Opener for FakeOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub struct Parts {
    pub counter: Slice<u64>,
    pub ping: Event<String>,
    pub open: Slice<u64>,
    pub news: Event<String>,
    pub items: Family<u64>,
    pub hot: Stream,
    pub warm: Stream,
    pub private: Stream,
}

async fn upload(_: App, raw: Raw) -> Result<Value, RpcError> {
    let headers: Vec<&str> = raw.headers.iter().map(|(key, _)| key.as_str()).collect();
    Ok(json!({
        "len": raw.body.len(),
        "name": raw.header("x-test-name"),
        "headers": headers,
    }))
}

async fn look(_: App, _: ()) -> Result<String, RpcError> {
    Ok("shared".into())
}

pub fn module(builder: &mut Builder, dir: PathBuf) -> Parts {
    let parts = Parts {
        counter: builder.slice("test.counter", 0u64),
        ping: builder.event::<String>("test.ping"),
        open: builder.slice("test.open", 0u64),
        news: builder.event::<String>("test.news"),
        items: builder.family::<u64>("item:"),
        hot: builder.stream("test.hot"),
        warm: builder.stream("test.warm"),
        private: builder.stream("test.private"),
    };
    builder
        .route("test", move |_, request| serve(dir.clone(), request))
        .route("open", |_, _| async {
            sc_app::Response::bytes("text/plain", "shared")
        })
        .method("test.look", look)
        .method_bytes("test.upload", UPLOAD_LIMIT, &["x-test-name"], upload)
        .share("test.open")
        .share("test.news")
        .share("test.hot")
        .share("test.warm")
        .share("item:")
        .share("test.look")
        .share("open");
    parts
}

async fn serve(dir: PathBuf, request: Request) -> sc_app::Response {
    match request.path.as_str() {
        "bytes" => {
            sc_app::Response::bytes("text/plain", "hello").header("cache-control", "no-store")
        }
        "stream" => sc_app::Response::stream("application/octet-stream", slow_chunks()),
        "page" => sc_app::Response::bytes("text/html", "<script>parent.x = 1</script>"),
        path if path.starts_with("echo/") => {
            let seen = format!(
                "{}|{}|{}",
                request.path,
                request.query,
                request.header("cookie").is_some()
            );
            sc_app::Response::bytes("text/plain", seen)
        }
        name => sc_app::Response::file(&dir.join(name), "video/mp4", request.header("range")).await,
    }
}

fn slow_chunks() -> Chunks {
    Box::pin(stream::unfold(0u8, |at| async move {
        if at == 5 {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
        let chunk = Ok::<_, io::Error>(vec![at; 10].into());
        Some((chunk, at + 1))
    }))
}
