use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use tokio::task;

use super::{ByteStream, Bytes, FileByteStream};
use crate::error::Error;

#[derive(Clone)]
pub enum Input {
    Path(PathBuf),
    Bytes(Bytes),
    Stream(Arc<dyn ByteStream>),
}

impl Input {
    pub fn file_stream(path: impl Into<PathBuf>) -> Result<Self, Error> {
        let path = path.into();
        let stream = FileByteStream::open(&path).map_err(|error| Error::Read {
            path: path.display().to_string(),
            message: error.to_string(),
        })?;
        Ok(Self::Stream(Arc::new(stream)))
    }
}

#[derive(Clone)]
pub(crate) enum ActiveSource {
    Bytes(Bytes),
    Stream(Arc<dyn ByteStream>),
}

impl ActiveSource {
    pub(crate) fn as_bytes(&self) -> Option<Bytes> {
        match self {
            ActiveSource::Bytes(bytes) => Some(bytes.clone()),
            ActiveSource::Stream(_) => None,
        }
    }
}

impl Input {
    pub(crate) async fn resolve(self) -> Result<ActiveSource, Error> {
        match self {
            Input::Bytes(bytes) => Ok(ActiveSource::Bytes(bytes)),
            Input::Stream(stream) => Ok(ActiveSource::Stream(stream)),
            Input::Path(path) => task::spawn_blocking(move || {
                std::fs::read(&path)
                    .map(|data| ActiveSource::Bytes(Bytes::from(data)))
                    .map_err(|error| Error::Read {
                        path: path.display().to_string(),
                        message: error.to_string(),
                    })
            })
            .await
            .map_err(|error| Error::Task(error.to_string()))?,
        }
    }

    pub async fn read(self) -> Result<Bytes, Error> {
        match self {
            Input::Bytes(bytes) => Ok(bytes),
            Input::Path(path) => task::spawn_blocking(move || {
                std::fs::read(&path)
                    .map(Bytes::from)
                    .map_err(|error| Error::Read {
                        path: path.display().to_string(),
                        message: error.to_string(),
                    })
            })
            .await
            .map_err(|error| Error::Task(error.to_string()))?,
            Input::Stream(stream) => task::spawn_blocking(move || read_stream_all(stream.as_ref()))
                .await
                .map_err(|error| Error::Task(error.to_string()))?,
        }
    }
}

fn read_stream_all(stream: &dyn ByteStream) -> Result<Bytes, Error> {
    let cancel = AtomicBool::new(false);
    let mut out =
        Vec::with_capacity(stream.total_len().unwrap_or(0).min(16 * 1024 * 1024) as usize);
    let mut chunk = vec![0u8; 64 * 1024];
    let mut offset = 0u64;
    loop {
        let count = stream
            .read_at(offset, &mut chunk, &cancel)
            .map_err(|error| Error::Decode(error.to_string()))?;
        if count == 0 {
            break;
        }
        out.extend_from_slice(&chunk[..count]);
        offset += count as u64;
    }
    Ok(Bytes::from(out))
}
