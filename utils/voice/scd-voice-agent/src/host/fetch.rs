use std::io::Read;
use std::time::Duration;

use bytes::Bytes;
use futures_util::StreamExt;
use sc_net::open::Chunks;
use sc_net::{FetchRequest, Net, NetKind};
use tokio::runtime::Handle;
use voice_models::{Fetch, FetchError, Response};

pub const STALL: Duration = Duration::from_secs(20);

fn stall_timeout() -> Duration {
    std::env::var("SCD_VOICE_FETCH_STALL_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&ms| ms > 0)
        .map(Duration::from_millis)
        .unwrap_or(STALL)
}

pub struct ModelFetch {
    pub net: Net,
    pub rt: Handle,
}

impl Fetch for ModelFetch {
    fn get(&self, url: &str, offset: u64) -> Result<Response, FetchError> {
        let mut headers = Vec::new();
        if offset > 0 {
            headers.push(("range".to_owned(), format!("bytes={offset}-")));
        }
        let request = FetchRequest {
            id: 0,
            url: url.to_owned(),
            method: "GET".to_owned(),
            headers,
            body: None,
            timeout_ms: None,
            route: None,
            long_poll: false,
            trace: None,
        };
        let opened = self
            .rt
            .block_on(self.net.open(request, stall_timeout()))
            .map_err(|failure| FetchError::Network(failure.message))?;
        if opened.status != 200 && opened.status != 206 {
            return Err(FetchError::Status(opened.status));
        }
        Ok(Response {
            start: opened.start,
            total: opened.total,
            body: Box::new(Body {
                chunks: opened.body,
                chunk: Bytes::new(),
                rt: self.rt.clone(),
            }),
        })
    }
}

struct Body {
    chunks: Chunks,
    chunk: Bytes,
    rt: Handle,
}

impl Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        while self.chunk.is_empty() {
            match self.rt.block_on(self.chunks.next()) {
                Some(Ok(bytes)) => self.chunk = bytes,
                Some(Err(failure)) => {
                    let text = match failure.kind {
                        NetKind::Timeout => "download stalled".to_owned(),
                        _ => failure.message,
                    };
                    return Err(std::io::Error::other(text));
                }
                None => return Ok(0),
            }
        }
        let n = buf.len().min(self.chunk.len());
        buf[..n].copy_from_slice(&self.chunk[..n]);
        self.chunk = self.chunk.slice(n..);
        Ok(n)
    }
}
